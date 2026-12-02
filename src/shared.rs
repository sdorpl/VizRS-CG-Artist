//! Praca lokalna w kilku oknach naraz. Magazyn katalogu danych działa w osobnym procesie bez okna
//! (`vizrs-cg-artist --store-daemon --data KAT`): jeden zapisujący na `show.json` (`.vizrs.lock`), a każde okno
//! lokalne łączy się z nim pośrednikiem jak z serwerem – okna są od siebie niezależne (zamknięcie jednego nie
//! rusza drugiego). Adres i sekret magazynu – plik w katalogu stanu, tylko dla właściciela. Okna dają znać, że
//! żyją (`POST /native/alive` co `beat()`); bez sygnału przez `idle()` magazyn zwalnia katalog i kończy pracę.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

/// Czas bez sygnału okna, po którym magazyn kończy pracę (`VIZRS_STORE_IDLE`, sekundy – dla testów).
pub fn idle() -> Duration {
    let s = std::env::var("VIZRS_STORE_IDLE")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|s| (1..=600).contains(s))
        .unwrap_or(20);
    Duration::from_secs(s)
}

/// Co ile okno daje znać magazynowi – kilka razy w czasie `idle()`.
pub fn beat() -> Duration {
    (idle() / 4).clamp(Duration::from_millis(250), Duration::from_secs(5))
}

/// Plik z adresem i sekretem magazynu dla katalogu danych (skrót ścieżki – kilka katalogów, kilka magazynów).
fn info_path(data: &Path) -> PathBuf {
    let d = std::fs::canonicalize(data).unwrap_or_else(|_| data.to_path_buf());
    let h = d
        .to_string_lossy()
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
    crate::paths::state_dir()
        .join("stores")
        .join(format!("{h:016x}.json"))
}

/// Zapis tylko dla właściciela (sekret magazynu), podmieniany atomowo.
fn write_private(path: &Path, text: &str) -> Result<(), String> {
    let dir = path.parent().ok_or("zła ścieżka")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    let mut opt = std::fs::OpenOptions::new();
    opt.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opt.mode(0o600);
    }
    use std::io::Write;
    opt.open(&tmp)
        .and_then(|mut f| f.write_all(text.as_bytes()).and_then(|_| f.sync_all()))
        .map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Działający magazyn katalogu: (adres, sekret), gdy plik jest i `/health` odpowiada tym samym `instance`.
fn running(data: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(info_path(data)).ok()?;
    let v: Value = serde_json::from_str(&text).ok()?;
    let (addr, secret, inst) = (
        v["addr"].as_str()?,
        v["secret"].as_str()?,
        v["instance"].as_str()?,
    );
    let (code, body) =
        crate::server::http_get(addr, "/health", None, Duration::from_millis(1500)).ok()?;
    let same = code == 200
        && serde_json::from_str::<Value>(&body).is_ok_and(|h| h["instance"].as_str() == Some(inst));
    same.then(|| (format!("http://{addr}"), secret.to_string()))
}

fn alive(url: &str, secret: &str) -> bool {
    crate::client::request(
        url,
        "POST",
        "/native/alive",
        Some(secret),
        Some(("application/json", b"{}")),
        64 * 1024,
        Duration::from_secs(3),
    )
    .is_ok_and(|r| r.status == 200)
}

/// Magazyn dla okna: działający albo nowo uruchomiony proces magazynu. Zwraca (adres, sekret).
pub fn attach(data: &Path) -> Result<(String, String), String> {
    for _ in 0..3 {
        if let Some((url, secret)) = running(data) {
            // od razu sygnał – magazyn bez okien nie zakończy się w chwili dołączania
            if alive(&url, &secret) {
                return Ok((url, secret));
            }
        }
        let exe = std::env::current_exe().map_err(|e| format!("magazyn lokalny: {e}"))?;
        let mut cmd = std::process::Command::new(exe);
        cmd.arg("--store-daemon")
            .arg("--data")
            .arg(data)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        // Windows: proces bez okna konsoli (CREATE_NO_WINDOW)
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("magazyn lokalny: {e}"))?;
        let t0 = Instant::now();
        let mut exited = false;
        while t0.elapsed() < Duration::from_secs(8) {
            std::thread::sleep(Duration::from_millis(100));
            if running(data).is_some() {
                break;
            }
            if let Ok(Some(_)) = child.try_wait() {
                exited = true; // np. katalog trzyma inny program albo drugi magazyn wygrał wyścig
                break;
            }
        }
        if !exited {
            // zakończony magazyn nie zostaje jako „zombie”
            std::thread::spawn(move || child.wait());
        }
    }
    if let Some(owner) = crate::server::lock_owner(data) {
        return Err(format!(
            "Katalog danych {} jest otwarty w innym programie ({owner}).",
            data.display()
        ));
    }
    Err(format!(
        "Nie udało się uruchomić magazynu lokalnego dla katalogu {}.",
        data.display()
    ))
}

/// Sygnał okna dla magazynu co `beat()`, dopóki pośrednik okna działa (`stop` – jego zatrzymanie).
pub fn heartbeat(url: String, secret: String, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || loop {
        std::thread::sleep(beat());
        if stop.load(Ordering::SeqCst) {
            return;
        }
        alive(&url, &secret);
    });
}

/// Proces magazynu (`--store-daemon`): blokada katalogu, plik z adresem i sekretem, koniec po `idle()` bez okien.
pub fn run_daemon(data: &Path) -> ! {
    let l = match crate::local::start_daemon(data) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let path = info_path(data);
    let body = json!({
        "addr": l.base.trim_start_matches("http://"), "secret": l.secret, "instance": l.instance(),
        "pid": std::process::id(), "data": data.to_string_lossy(),
    });
    if let Err(e) = write_private(&path, &body.to_string()) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    let last = l.alive.clone().expect("magazyn z sygnałem okien");
    let idle = idle().as_millis() as u64;
    loop {
        std::thread::sleep(Duration::from_millis(250));
        if crate::local::now_ms().saturating_sub(last.load(Ordering::SeqCst)) > idle {
            break;
        }
    }
    // najpierw plik adresu (nowe okno nie dołączy do kończącego się magazynu), potem blokada (Drop)
    let ours = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .is_some_and(|v| v["instance"].as_str() == Some(l.instance()));
    if ours {
        std::fs::remove_file(&path).ok();
    }
    drop(l);
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plik_magazynu_per_katalog() {
        assert_eq!(info_path(Path::new("/a/b")), info_path(Path::new("/a/b")));
        assert_ne!(info_path(Path::new("/a/b")), info_path(Path::new("/a/c")));
        assert!(info_path(Path::new("/a/b")).ends_with(
            Path::new("stores").join(info_path(Path::new("/a/b")).file_name().unwrap())
        ));
    }

    #[test]
    fn czasy_sygnalu() {
        assert!(beat() < idle());
        assert!(beat() >= Duration::from_millis(250));
    }

    /// Dwa okna na jednym magazynie: sekret magazynu w pośredniku, blokada sceny drugiego okna = konflikt.
    #[test]
    fn dwa_okna_jeden_magazyn() {
        let d = std::env::temp_dir().join(format!("vizrs-cg-artist-shared-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let store = crate::local::start_daemon(&d).unwrap();
        let (a, b) = (
            crate::local::start_shared(&store.base, store.secret.clone()).unwrap(),
            crate::local::start_shared(&store.base, store.secret.clone()).unwrap(),
        );
        let call = |l: &crate::local::Local, m: &str, path: &str| {
            crate::client::request(
                &l.base,
                m,
                &format!(
                    "{path}{}token={}",
                    if path.contains('?') { "&" } else { "?" },
                    l.secret
                ),
                None,
                Some(("application/json", b"")),
                1 << 20,
                Duration::from_secs(5),
            )
            .unwrap()
        };
        assert_eq!(
            call(&a, "GET", "/api/state").status,
            200,
            "okno A przez pośrednika"
        );
        assert_eq!(call(&a, "POST", "/api/lock/scenes/s1?who=A").status, 200);
        assert_eq!(
            call(&a, "POST", "/api/lock/scenes/s1?who=A").status,
            200,
            "odświeżenie"
        );
        let c = call(&b, "POST", "/api/lock/scenes/s1?who=B");
        assert_eq!(c.status, 409, "scena edytowana w oknie A");
        assert!(String::from_utf8_lossy(&c.body).contains("edytuje A"));
        let locks: Value = serde_json::from_slice(&call(&b, "GET", "/api/locks").body).unwrap();
        assert_eq!(locks[0]["who"], "A");
        assert_eq!(call(&b, "POST", "/api/unlock/scenes/s1?who=B").status, 200);
        assert_eq!(
            call(&b, "POST", "/api/lock/scenes/s1?who=B").status,
            409,
            "cudza blokada zostaje"
        );
        call(&a, "POST", "/api/unlock/scenes/s1?who=A");
        assert_eq!(
            call(&b, "POST", "/api/lock/scenes/s1?who=B").status,
            200,
            "po zwolnieniu"
        );
        // sygnał okna tylko z sekretem magazynu
        assert!(alive(&store.base, &store.secret));
        assert!(!alive(&store.base, "zly"));
        drop((a, b, store));
        std::fs::remove_dir_all(&d).ok();
    }
}
