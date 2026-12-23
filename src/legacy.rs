//! Sceny zrobione wcześniej na serwerze `vizrs` uruchamianym na tym komputerze (dawny Artist w przeglądarce, LUKI #10):
//! odczyt jego domyślnego katalogu danych. Tylko do odczytu – strona składa z tego paczkę i importuje ją tak samo
//! jak plik `.cgpack` (`web/editor/scenes.js`), z planem konfliktów. Działający serwer niczego nie zauważa.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

/// Największy `show.json` (jak limit treści serwera).
const MAX_SHOW: u64 = 64 * 1024 * 1024;

fn env(k: &str) -> Option<PathBuf> {
    std::env::var_os(k)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

/// Domyślne katalogi danych serwera i okna VizRS CG System (jak `paths::default_data` w `source/shell`).
fn candidates() -> Vec<PathBuf> {
    let dirs = if cfg!(windows) {
        vec![
            env("LOCALAPPDATA").map(|d| d.join("VizRS")),
            env("APPDATA").map(|d| d.join("VizRS").join("vizrs-data")),
        ]
    } else if cfg!(target_os = "macos") {
        vec![env("HOME").map(|h| h.join("Library/Application Support/VizRS/data"))]
    } else {
        // Flatpak podstawia XDG_DATA_HOME katalogiem programu; prawdziwy (gdy ustawiony) – HOST_XDG_DATA_HOME
        let own = if env("FLATPAK_ID").is_some() {
            "HOST_XDG_DATA_HOME"
        } else {
            "XDG_DATA_HOME"
        };
        vec![env(own)
            .or_else(|| env("HOME").map(|h| h.join(".local/share")))
            .map(|d| d.join("vizrs"))]
    };
    dirs.into_iter().flatten().collect()
}

/// Katalog danych serwera z zapisanym show; `own` – katalog danych tego okna (ten sam = nie ma czego przenosić).
pub fn dir(own: &Path) -> Option<PathBuf> {
    find(candidates(), own)
}

fn find(list: Vec<PathBuf>, own: &Path) -> Option<PathBuf> {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    list.into_iter()
        .find(|d| d.join("show.json").is_file() && real(d) != real(own))
}

/// Sceny i nazwy zasobów; strony, playlisty i rundowny zostają w Trio.
pub fn show(dir: &Path) -> Result<Value, String> {
    let p = dir.join("show.json");
    let err = |e: String| format!("{}: {e}", p.display());
    let len = std::fs::metadata(&p).map_err(|e| err(e.to_string()))?.len();
    if len > MAX_SHOW {
        return Err(err("plik większy niż 64 MB".into()));
    }
    let text = std::fs::read_to_string(&p).map_err(|e| err(e.to_string()))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| err(e.to_string()))?;
    let scenes = v["scenes"].as_array().cloned().unwrap_or_default();
    let mut assets: Vec<String> = std::fs::read_dir(dir.join("assets"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().is_file())
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| crate::store::safe_name(n).as_deref() == Some(n.as_str()))
                .collect()
        })
        .unwrap_or_default();
    assets.sort();
    Ok(json!({ "dir": dir.display().to_string(), "scenes": scenes, "assets": assets }))
}

/// Treść zasobu (tylko pliki o bezpiecznej nazwie z `assets/`).
pub fn asset(dir: &Path, name: &str) -> Option<Vec<u8>> {
    let n = crate::store::safe_name(name).filter(|n| n == name)?;
    std::fs::read(dir.join("assets").join(n)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_scenes_and_assets_only() {
        let base = std::env::temp_dir().join(format!("vizrs-artist-legacy-{}", std::process::id()));
        std::fs::remove_dir_all(&base).ok();
        let (srv, own) = (base.join("vizrs"), base.join("own"));
        std::fs::create_dir_all(srv.join("assets")).unwrap();
        std::fs::create_dir_all(&own).unwrap();
        assert_eq!(find(vec![srv.clone()], &own), None, "bez show.json");
        std::fs::write(
            srv.join("show.json"),
            r#"{"scenes":[{"id":"s1","name":"Belka"}],"pages":[{"id":"p1"}]}"#,
        )
        .unwrap();
        std::fs::write(srv.join("assets/logo.png"), "PNG").unwrap();
        assert_eq!(
            find(vec![base.join("nie-ma"), srv.clone()], &own),
            Some(srv.clone())
        );
        assert_eq!(find(vec![srv.clone()], &srv), None, "ten sam katalog");
        let v = show(&srv).unwrap();
        assert_eq!(v["scenes"][0]["name"], json!("Belka"));
        assert_eq!(v["assets"], json!(["logo.png"]));
        assert!(v.get("pages").is_none());
        assert_eq!(asset(&srv, "logo.png").as_deref(), Some(&b"PNG"[..]));
        assert_eq!(asset(&srv, "../show.json"), None);
        std::fs::write(srv.join("show.json"), "{zły").unwrap();
        assert!(show(&srv).is_err());
        std::fs::remove_dir_all(base).ok();
    }
}
