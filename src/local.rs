//! Serwer strony w procesie okna na `127.0.0.1:<losowy port>`: strona Artist (`web`) zawsze z binarki, a API
//! z magazynu lokalnego (`store`, praca bez serwera) albo przez pośrednika z serwera `vizrs` (praca na serwerze:
//! `/api`, `/assets`, `/events` idą dalej z tokenem trzymanym w oknie). Strona mówi tym samym API
//! (`/api/show`, `/api/scenes`, `/api/assets`, `/events`…), więc nie zna różnicy. Dostęp tylko z okna: jednorazowy sekret (`?token=` → ciasteczko, jak w `vizrs`),
//! nagłówek `Host` równy adresowi (DNS rebinding), `Origin` przy zmianach. Katalog danych dostaje blokadę
//! `.vizrs.lock` w formacie serwera – `vizrs` nie wystartuje na katalogu otwartym w Artist.
//! Praca lokalna w kilku oknach: magazyn działa w osobnym procesie (`shared`), okna łączą się z nim pośrednikiem
//! z sekretem magazynu (`Authorization: Bearer`), blokady scen jak w serwerze.

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::http::{Body, Request, Response};
use crate::store::{Store, KINDS};

pub const APP_NAME: &str = "vizrs-cg-artist";
const COOKIE: &str = "vizrs_local";
/// Schowek elementów strony (`/native/clip`): jeden plik dla wszystkich okien (instancji) użytkownika.
const CLIP_FILE: &str = "artist-clip.json";
/// Limit schowka – jak kopia robocza sceny.
const MAX_CLIP: usize = 16 * 1024 * 1024;
/// Blokada sceny wygasa bez odświeżenia (strona odświeża co 15 s) – jak `LOCK_TTL_MS` serwera.
const LOCK_TTL_MS: u64 = 45_000;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Działający magazyn lokalny. Blokada katalogu znika przy zakończeniu (`Drop`).
pub struct Local {
    pub base: String,
    pub secret: String,
    lock: Option<PathBuf>,
    instance: String,
    /// zatrzymuje serwer strony – przy przełączeniu trybu stary pośrednik nie nasłuchuje dalej
    stop: crate::http::Stop,
    /// magazyn w osobnym procesie: chwila ostatniego sygnału okna (`POST /native/alive`)
    pub alive: Option<Arc<AtomicU64>>,
}

impl Drop for Local {
    fn drop(&mut self) {
        self.stop.stop();
        if let Some(p) = &self.lock {
            let ours = std::fs::read_to_string(p)
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .is_some_and(|v| v["instance"].as_str() == Some(self.instance.as_str()));
            if ours {
                std::fs::remove_file(p).ok();
            }
        }
    }
}

impl Local {
    pub fn instance(&self) -> &str {
        &self.instance
    }
    /// Flaga zatrzymania serwera strony (sygnał okna dla magazynu kończy się razem z pośrednikiem).
    pub fn stop_flag(&self) -> Arc<std::sync::atomic::AtomicBool> {
        self.stop.flag()
    }
}

/// Losowy tekst szesnastkowy z generatora systemu (Linux, Windows, macOS – `getrandom`).
pub fn random_hex(bytes: usize) -> Result<String, String> {
    let mut b = vec![0u8; bytes];
    getrandom::fill(&mut b).map_err(|e| format!("losowanie sekretu: {e}"))?;
    Ok(b.iter().map(|x| format!("{x:02x}")).collect())
}

/// Serwer zdalny dla pośrednika: adres i token (tylko w oknie).
struct Remote {
    url: String,
    token: Option<String>,
}

struct State {
    /// magazyn lokalny albo `None` (pośrednik do serwera)
    store: Option<Mutex<Store>>,
    remote: Option<Remote>,
    subs: Mutex<Vec<Sender<String>>>,
    secret: String,
    instance: String,
    hosts: [String; 2],
    origin: String,
    /// miękkie blokady scen: `kind:id` → (kto, chwila odświeżenia)
    locks: Mutex<HashMap<String, (String, u64)>>,
    alive: Option<Arc<AtomicU64>>,
}

impl State {
    fn broadcast(&self, ev: &Value) {
        let msg = ev.to_string();
        if let Ok(mut subs) = self.subs.lock() {
            subs.retain(|s| s.send(msg.clone()).is_ok());
        }
    }
}

/// Wynik operacji magazynu → odpowiedź (jak `res` w serwerze: konflikt 409, zapis 500, reszta 400).
fn res<T>(r: Result<T, String>, f: impl FnOnce(T) -> Response) -> Response {
    match r {
        Ok(v) => f(v),
        Err(e) if e.starts_with("zapis") => Response::err(500, &e),
        Err(e) if e.starts_with("konflikt") => Response::err(409, &e),
        Err(e) => Response::err(400, &e),
    }
}

fn handle(st: &State, req: Request) -> Response {
    let host = req.header("host").unwrap_or("");
    if !st.hosts.iter().any(|h| h == host) {
        return Response::err(403, "zły nagłówek Host");
    }
    let m = req.method.as_str();
    if req.path == "/health" && m == "GET" {
        return Response::json(
            &json!({ "status": "ok", "instance": st.instance, "app": APP_NAME }),
        );
    }
    let by_query = req.q("token") == Some(st.secret.as_str());
    // pośrednik okna do magazynu w osobnym procesie (przeglądarka nie wyśle nagłówka Authorization sama)
    let by_bearer = req.header("authorization") == Some(format!("Bearer {}", st.secret).as_str());
    if !(by_query || by_bearer || req.cookie(COOKIE) == Some(st.secret.as_str())) {
        return Response::err(401, "tylko okno VizRS CG Artist");
    }
    if req.path == "/native/alive" && m == "POST" {
        if let Some(a) = &st.alive {
            a.store(now_ms(), Ordering::SeqCst);
            return Response::ok();
        }
    }
    if !matches!(m, "GET" | "HEAD") && !by_bearer {
        if let Some(o) = req.header("origin") {
            if o != st.origin {
                return Response::err(403, "zmiany tylko ze strony Artist");
            }
        }
    }
    // schowek wspólny dla okien – każde okno to osobny proces z innym portem strony (osobne `localStorage`)
    let r = if req.path == "/native/clip" {
        clip(&crate::paths::state_dir().join(CLIP_FILE), &req)
    } else {
        route(st, &req)
    };
    if by_query {
        r.with(
            "Set-Cookie",
            format!("{COOKIE}={}; Path=/; HttpOnly; SameSite=Strict", st.secret),
        )
    } else {
        r
    }
}

/// `GET` – zawartość schowka elementów (`null`, gdy pusty); `PUT` – obiekt JSON z listą `nodes`, do 16 MB.
fn clip(path: &Path, req: &Request) -> Response {
    match req.method.as_str() {
        "GET" => match std::fs::read(path) {
            Ok(b) if b.len() <= MAX_CLIP && serde_json::from_slice::<Value>(&b).is_ok() => {
                Response::new(200, "application/json; charset=utf-8", b)
            }
            _ => Response::json(&Value::Null),
        },
        "PUT" => {
            if req.body.len() > MAX_CLIP {
                return Response::err(413, "schowek: za dużo danych");
            }
            match serde_json::from_slice::<Value>(&req.body) {
                Ok(v) if v["nodes"].is_array() => {
                    match crate::paths::write_atomic(path, &v.to_string()) {
                        Ok(()) => Response::ok(),
                        Err(e) => Response::err(500, &format!("zapis schowka: {e}")),
                    }
                }
                _ => Response::err(400, "schowek: oczekiwano obiektu z listą nodes"),
            }
        }
        _ => Response::err(405, "niedozwolona metoda"),
    }
}

/// Plik strony z binarki (wspólne dla magazynu i pośrednika).
fn page(req: &Request) -> Response {
    match crate::web::get(&req.path) {
        Some((d, t)) => Response {
            status: 200,
            ctype: t,
            headers: vec![],
            body: Body::Static(d),
        },
        None => Response::err(404, "nie znaleziono"),
    }
}

/// Query z powrotem w adresie (bez sekretu okna).
fn query_string(req: &Request) -> String {
    let enc = |s: &str| crate::url_escape(s);
    let q: Vec<String> = req
        .query
        .iter()
        .filter(|(k, _)| k != "token")
        .map(|(k, v)| format!("{}={}", enc(k), enc(v)))
        .collect();
    if q.is_empty() {
        String::new()
    } else {
        format!("?{}", q.join("&"))
    }
}

/// `POST /api/native` – „pójdzie natywnie?” (`crate::native`). Rodziny fontów: przy pracy na serwerze z jego
/// `GET /api/fonts` (to, co dostanie renderer kanału); serwer bez tej trasy albo niedostępny – fonty okna.
fn native_api(req: &Request, remote: Option<&Remote>) -> Response {
    if req.method != "POST" {
        return Response::err(405, "niedozwolona metoda");
    }
    let server = remote.and_then(|r| {
        let rep = crate::client::request(
            &r.url,
            "GET",
            "/api/fonts",
            r.token.as_deref(),
            None,
            1 << 20,
            std::time::Duration::from_secs(10),
        )
        .ok()
        .filter(|rep| rep.status == 200)?;
        crate::native::server_families(&rep.json().ok()?)
    });
    let (families, fonts) = match server {
        Some(f) => (f, crate::native::Fonts::Server),
        None => (
            crate::native::window_families(),
            crate::native::Fonts::Window,
        ),
    };
    res(crate::native::check(&req.body, &families, fonts), |v| {
        Response::json(&v)
    })
}

/// Pośrednik do serwera `vizrs`: strona z binarki, reszta do serwera z tokenem okna.
fn proxy(r: &Remote, req: &Request) -> Response {
    let m = req.method.as_str();
    let s = req.segs();
    let api = matches!(s.first(), Some(&"api") | Some(&"assets"));
    if m == "GET" && req.path == "/events" {
        let (tx, rx) = channel::<String>();
        let (url, token) = (r.url.clone(), r.token.clone());
        std::thread::spawn(move || {
            // koniec strumienia serwera = koniec strumienia strony; EventSource połączy się ponownie
            let _ = crate::client::events(&url, "/events", token.as_deref(), |d| {
                tx.send(d.to_string()).is_ok()
            });
        });
        return Response {
            status: 200,
            ctype: "text/event-stream",
            headers: vec![],
            body: Body::Events(rx),
        };
    }
    if m == "GET" && !api {
        return page(req);
    }
    if s == ["api", "native"] {
        return native_api(req, Some(r));
    }
    if !api {
        return Response::err(405, "niedozwolona metoda");
    }
    let path = s
        .iter()
        .map(|seg| crate::url_escape(seg))
        .collect::<Vec<_>>()
        .join("/");
    let target = format!("/{path}{}", query_string(req));
    let ctype = req
        .header("content-type")
        .unwrap_or("application/octet-stream");
    let body = (!matches!(m, "GET" | "HEAD")).then_some((ctype, req.body.as_slice()));
    match crate::client::request(
        &r.url,
        m,
        &target,
        r.token.as_deref(),
        body,
        crate::http::MAX_BODY,
        std::time::Duration::from_secs(60),
    ) {
        Ok(rep) => {
            let json = rep.ctype.as_deref().is_some_and(|t| t.contains("json"));
            let ctype = if json {
                "application/json; charset=utf-8"
            } else if s.first() == Some(&"assets") {
                crate::web::mime(s.last().unwrap_or(&""))
            } else {
                "text/plain; charset=utf-8"
            };
            Response::new(rep.status, ctype, rep.body)
        }
        Err(e) => Response::err(502, &e),
    }
}

fn route(st: &State, req: &Request) -> Response {
    if let Some(r) = &st.remote {
        return proxy(r, req);
    }
    let Some(store_m) = &st.store else {
        return Response::err(500, "magazyn niedostępny");
    };
    let m = req.method.as_str();
    let s = req.segs();
    if m == "GET" {
        if req.path == "/events" {
            let (tx, rx) = channel();
            if let Ok(mut subs) = st.subs.lock() {
                subs.push(tx);
            }
            return Response {
                status: 200,
                ctype: "text/event-stream",
                headers: vec![],
                body: Body::Events(rx),
            };
        }
        if let ["assets", name] = s.as_slice() {
            let data = store_m.lock().ok().and_then(|g| g.asset(name));
            return match data {
                Some(d) => Response::new(200, crate::web::mime(name), d),
                None => Response::err(404, "nie znaleziono"),
            };
        }
        if s.first() != Some(&"api") {
            return page(req);
        }
    }
    if s.first() != Some(&"api") {
        return Response::err(405, "niedozwolona metoda");
    }
    if s == ["api", "native"] {
        return native_api(req, None);
    }
    let Ok(store) = store_m.lock() else {
        return Response::err(500, "magazyn niedostępny");
    };
    let a = Api {
        st,
        req,
        store_m,
        m,
        rest: &s[1..],
    };
    match s.get(1).copied() {
        Some("show" | "state" | "backups") => show_api(&a, store),
        Some(k) if KINDS.contains(&k) => show_api(&a, store),
        Some("deploy") => deploy_api(&a, store),
        Some("legacy") => {
            let own = store.dir().to_path_buf();
            drop(store);
            legacy_api(&a, &own)
        }
        Some("lock" | "unlock" | "locks" | "animpresets" | "assets") => misc_api(&a, store),
        _ => Response::err(404, "nie znaleziono"),
    }
}

/// Jedno żądanie `/api/*` magazynu lokalnego.
struct Api<'a> {
    st: &'a State,
    req: &'a Request,
    store_m: &'a Mutex<Store>,
    m: &'a str,
    rest: &'a [&'a str],
}

impl Api<'_> {
    /// Treść żądania jako JSON (pusta = `null`).
    fn body(&self) -> Result<Value, String> {
        if self.req.body.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_slice(&self.req.body).map_err(|e| format!("zły JSON: {e}"))
    }
}

/// Show, stan i elementy show (sceny…).
fn show_api(a: &Api, mut store: std::sync::MutexGuard<'_, Store>) -> Response {
    let (st, req) = (a.st, a.req);
    let body = || a.body();
    match (a.m, a.rest) {
        ("GET", ["show"]) => Response::json(store.show()),
        ("PUT", ["show"]) => res(
            body().and_then(|b| store.put_show(b, req.q("force") == Some("1"))),
            |_| {
                st.broadcast(&json!({ "t": "show" }));
                Response::ok()
            },
        ),
        ("GET", ["state"]) => Response::json(&json!({
            "mode": "local", "rev": store.show()["rev"], "layers": [], "preview": [],
        })),
        ("GET", ["backups"]) => Response::json(&store.backups()),
        ("POST", ["backups", "restore", name]) => res(store.restore_backup(name), |_| {
            st.broadcast(&json!({ "t": "show" }));
            Response::ok()
        }),
        ("POST" | "PUT", [kind]) if KINDS.contains(kind) => {
            res(body().and_then(|b| store.upsert(kind, b)), |it| {
                st.broadcast(&json!({ "t": "show", "kind": kind, "id": it["id"] }));
                Response::json(&it)
            })
        }
        ("PUT", [kind, id]) if KINDS.contains(kind) => res(
            body().and_then(|mut b| {
                if !b.is_object() {
                    return Err("zły typ obiektu".to_string());
                }
                b["id"] = json!(id);
                store.upsert(kind, b)
            }),
            |it| {
                st.broadcast(&json!({ "t": "show", "kind": kind, "id": it["id"] }));
                Response::json(&it)
            },
        ),
        ("DELETE", [kind, id]) if KINDS.contains(kind) => res(store.delete(kind, id), |_| {
            st.broadcast(&json!({ "t": "show" }));
            Response::ok()
        }),
        _ => Response::err(404, "nie znaleziono"),
    }
}

/// Sceny serwera `vizrs` z tego komputera (`crate::legacy`, tylko odczyt).
fn legacy_api(a: &Api, own: &Path) -> Response {
    let Some(dir) = crate::legacy::dir(own) else {
        return Response::err(404, "na tym komputerze nie ma danych serwera VizRS");
    };
    match (a.m, a.rest) {
        ("GET", ["legacy", "show"]) => res(crate::legacy::show(&dir), |v| Response::json(&v)),
        ("GET", ["legacy", "assets", name]) => match crate::legacy::asset(&dir, name) {
            Some(d) => Response::new(200, crate::web::mime(name), d),
            None => Response::err(404, "nie znaleziono"),
        },
        _ => Response::err(404, "nie znaleziono"),
    }
}

/// Skróty zasobów magazynu (czytane po jednym; blokada tylko na odczyt pliku).
fn local_hashes(store_m: &Mutex<Store>, names: &[String]) -> Vec<(String, String)> {
    names
        .iter()
        .filter_map(|n| {
            let data = store_m.lock().ok()?.asset(n)?;
            Some((n.clone(), vizrs_model::sha256::hex_of(&data)))
        })
        .collect()
}

/// Nazwy plików z listy (do 1000).
fn names(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|n| n.as_str().map(String::from))
        .take(1000)
        .collect()
}

/// Wysyłka scen na zapisany serwer (sieć bez blokady magazynu).
fn deploy_api(a: &Api, store: std::sync::MutexGuard<'_, Store>) -> Response {
    let store_m = a.store_m;
    let body = || a.body();
    match (a.m, a.rest) {
        ("GET", ["deploy", "servers"]) => Response::json(&crate::deploy::servers()),
        ("POST", ["deploy", "check"]) => {
            let b = match body() {
                Ok(b) => b,
                Err(e) => return Response::err(400, &e),
            };
            let srv = match crate::deploy::server(b["server"].as_str().unwrap_or("")) {
                Ok(s) => s,
                Err(e) => return Response::err(400, &e),
            };
            let scenes: Vec<Value> = ids(&b["scenes"])
                .iter()
                .filter_map(|id| store.scene(id))
                .collect();
            let recorded = store.deployed(&srv.url);
            drop(store); // sieć bez blokady magazynu
            let hashes = || local_hashes(store_m, &names(&b["assets"]));
            res(
                crate::deploy::check(&srv, &scenes, &recorded, hashes),
                |j| Response::json(&j),
            )
        }
        ("POST", ["deploy"]) => {
            let b = match body() {
                Ok(b) => b,
                Err(e) => return Response::err(400, &e),
            };
            drop(store);
            deploy(store_m, &b)
        }
        _ => Response::err(404, "nie znaleziono"),
    }
}

/// Miękkie blokady scen (jak w serwerze: kilka okien na jednym magazynie), presety animacji, zasoby.
fn misc_api(a: &Api, store: std::sync::MutexGuard<'_, Store>) -> Response {
    let req = a.req;
    let body = || a.body();
    match (a.m, a.rest) {
        ("POST" | "PUT", ["lock", kind, id]) => {
            res(lock(a.st, kind, id, req.q("who").unwrap_or("")), |j| {
                Response::json(&j)
            })
        }
        ("POST" | "DELETE", ["unlock", kind, id]) => Response::json(&unlock(
            a.st,
            kind,
            id,
            req.q("who").unwrap_or(""),
            req.q("force") == Some("1"),
        )),
        ("GET", ["locks"]) => Response::json(&locks_json(a.st)),
        ("GET", ["animpresets"]) => Response::json(&store.anim_presets()),
        ("PUT", ["animpresets"]) => res(body().and_then(|b| store.put_anim_presets(b)), |j| {
            Response::json(&j)
        }),
        ("GET", ["assets"]) => Response::json(&store.assets()),
        ("POST", ["assets"]) => res(
            store.put_asset(req.q("name").unwrap_or(""), &req.body),
            |j| Response::json(&j),
        ),
        ("DELETE", ["assets", name]) => {
            store.delete_asset(name);
            Response::ok()
        }
        _ => Response::err(404, "nie znaleziono"),
    }
}

/// Zakłada albo odświeża blokadę; trzyma ją ktoś inny → `konflikt: edytuje …` (409), jak w serwerze.
fn lock(st: &State, kind: &str, id: &str, who: &str) -> Result<Value, String> {
    if !KINDS.contains(&kind) || id.is_empty() || id.len() > 100 {
        return Err("zły obiekt blokady".into());
    }
    let who: String = who.trim().chars().take(40).collect();
    if who.is_empty() {
        return Err("podaj nazwę operatora (who)".into());
    }
    let (key, now) = (format!("{kind}:{id}"), now_ms());
    let changed = {
        let mut m = st.locks.lock().unwrap_or_else(|p| p.into_inner());
        m.retain(|_, (_, at)| now.saturating_sub(*at) < LOCK_TTL_MS);
        if m.len() >= 10_000 && !m.contains_key(&key) {
            return Err("za dużo blokad".into());
        }
        if let Some((w, _)) = m.get(&key) {
            if *w != who {
                return Err(format!(
                    "konflikt: edytuje {w} (blokada wygasa po {} s bez aktywności)",
                    LOCK_TTL_MS / 1000
                ));
            }
        }
        m.insert(key, (who.clone(), now)).is_none()
    };
    if changed {
        st.broadcast(&json!({ "t": "state" }));
    }
    Ok(json!({ "ok": true, "who": who, "ttlS": LOCK_TTL_MS / 1000 }))
}

/// Zwalnia blokadę (tylko właściciel; `force` – cudzą).
fn unlock(st: &State, kind: &str, id: &str, who: &str, force: bool) -> Value {
    let key = format!("{kind}:{id}");
    let removed = {
        let mut m = st.locks.lock().unwrap_or_else(|p| p.into_inner());
        match m.get(&key) {
            Some((w, _)) if force || w == who.trim() => m.remove(&key).is_some(),
            _ => false,
        }
    };
    if removed {
        st.broadcast(&json!({ "t": "state" }));
    }
    json!({ "ok": true, "released": removed })
}

fn locks_json(st: &State) -> Value {
    let now = now_ms();
    let m = st.locks.lock().unwrap_or_else(|p| p.into_inner());
    let mut v: Vec<Value> = m
        .iter()
        .filter(|(_, (_, at))| now.saturating_sub(*at) < LOCK_TTL_MS)
        .map(|(k, (who, at))| {
            let (kind, id) = k.split_once(':').unwrap_or(("", ""));
            json!({ "kind": kind, "id": id, "who": who, "ageS": now.saturating_sub(*at) as f64 / 1000.0 })
        })
        .collect();
    v.sort_by(|a, b| {
        a["kind"]
            .as_str()
            .cmp(&b["kind"].as_str())
            .then(a["id"].as_str().cmp(&b["id"].as_str()))
    });
    Value::Array(v)
}

/// Identyfikatory scen z listy (do 500, bez pustych).
fn ids(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().or_else(|| x["id"].as_str()))
        .filter(|s| !s.is_empty() && s.len() <= 100)
        .take(500)
        .map(String::from)
        .collect()
}

/// Wysyłka scen: `{server, scenes: [{id, assets: [nazwy], overwrite}], replace: [nazwy]}` → wynik dla każdej sceny;
/// `replace` – pliki o innej treści na serwerze, które użytkownik świadomie zastępuje.
/// Wysyłana jest scena zapisana na dysku; zasoby z `assets/`; magazyn zablokowany tylko na odczyt danych.
fn deploy(store_m: &Mutex<Store>, b: &Value) -> Response {
    let srv = match crate::deploy::server(b["server"].as_str().unwrap_or("")) {
        Ok(s) => s,
        Err(e) => return Response::err(400, &e),
    };
    let remote_assets = match crate::deploy::remote_assets(&srv) {
        Ok(a) => a,
        Err(e) => return Response::err(502, &e),
    };
    let mut placer =
        crate::deploy::Placer::new(&srv, &remote_assets).replacing(&names(&b["replace"]));
    let mut results = vec![];
    for item in b["scenes"].as_array().into_iter().flatten().take(500) {
        let id = item["id"].as_str().unwrap_or_default().to_string();
        let names = names(&item["assets"]);
        let (scene, assets, expect) = {
            let Ok(store) = store_m.lock() else {
                return Response::err(500, "magazyn niedostępny");
            };
            let assets: Vec<(String, Vec<u8>)> = names
                .iter()
                .filter_map(|n| store.asset(n).map(|d| (n.clone(), d)))
                .collect();
            (
                store.scene(&id),
                assets,
                store.deployed(&srv.url)[&id].as_f64(),
            )
        };
        let Some(scene) = scene else {
            results.push(json!({ "id": id, "ok": false, "error": "scena niezapisana – zapisz ją przed wysyłką" }));
            continue;
        };
        let overwrite = item["overwrite"].as_bool().unwrap_or(false);
        match crate::deploy::send(&srv, &mut placer, &scene, &assets, expect, overwrite) {
            Ok(sent) => {
                let saved = store_m
                    .lock()
                    .map_err(|_| "magazyn niedostępny".to_string())
                    .and_then(|s| s.set_deployed(&srv.url, &id, sent.rev));
                results.push(json!({
                    "id": id, "ok": true, "rev": sent.rev, "uploaded": sent.uploaded, "skipped": sent.skipped,
                    "renamed": sent.renamed, "replaced": sent.replaced,
                    "warning": saved.err(),
                }));
            }
            Err(e) => results.push(
                json!({ "id": id, "ok": false, "conflict": e.starts_with("konflikt"), "error": e }),
            ),
        }
    }
    Response::json(&json!({ "server": srv.url, "results": results }))
}

/// Zakłada blokadę `.vizrs.lock` (format serwera). Błąd = katalog trzyma działający program.
fn take_lock(data: &Path, addr: &str, instance: &str) -> Result<Option<PathBuf>, String> {
    let path = data.join(crate::server::LOCK_FILE);
    let body = json!({
        "pid": std::process::id(), "addr": addr, "instance": instance,
        "version": env!("CARGO_PKG_VERSION"), "app": APP_NAME,
    })
    .to_string();
    for _ in 0..3 {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut f) => {
                return Ok(f
                    .write_all(body.as_bytes())
                    .and_then(|_| f.sync_all())
                    .is_ok()
                    .then_some(path));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if let Some(owner) = crate::server::lock_owner(data) {
                    return Err(format!(
                        "Katalog danych {} jest otwarty w innym programie ({owner}).",
                        data.display()
                    ));
                }
                std::fs::remove_file(&path).ok(); // martwa blokada (awaria, kill -9)
            }
            // katalog tylko do odczytu itp. – praca bez blokady, jak w serwerze
            Err(_) => return Ok(None),
        }
    }
    Ok(None)
}

/// Otwiera magazyn na `data` i uruchamia serwer strony w tym procesie (testy; okna – `start_daemon` w `shared`).
#[cfg(test)]
pub fn start(data: &Path) -> Result<Local, String> {
    let store = Store::open(data)?;
    serve(Some(store), None, Some(data), Some(false), None)
}

/// Magazyn w osobnym procesie (`shared`): losowy port, sygnały okien `POST /native/alive` (z sekretem).
pub fn start_daemon(data: &Path) -> Result<Local, String> {
    let store = Store::open(data)?;
    let alive = Arc::new(AtomicU64::new(now_ms()));
    serve(Some(store), None, Some(data), None, Some(alive))
}

/// Pośrednik okna do magazynu w osobnym procesie: strona na stałym porcie pracy lokalnej (układ paneli
/// w `localStorage` jak dotąd), API z magazynu z jego sekretem.
pub fn start_shared(url: &str, secret: String) -> Result<Local, String> {
    serve(
        None,
        Some(Remote {
            url: url.to_string(),
            token: Some(secret),
        }),
        None,
        Some(false),
        None,
    )
}

/// Pośrednik do serwera `vizrs` pod `url` (token tylko w oknie) – strona z binarki, API z serwera.
pub fn start_remote(url: &str, token: Option<String>) -> Result<Local, String> {
    crate::client::target(url)?;
    serve(
        None,
        Some(Remote {
            url: url.trim_end_matches('/').to_string(),
            token,
        }),
        None,
        Some(true),
        None,
    )
}

/// Stały port strony dla użytkownika: WebKit trzyma `localStorage` (szerokości paneli, ustawienia podglądu kanwy,
/// zwinięte sekcje) osobno dla każdego pochodzenia – z portem. Przy losowym porcie układ ginął po każdym starcie
/// (zgłoszenie 2026-11-14). Port wynika z katalogu domowego, osobny dla pracy lokalnej i pośrednika, w zakresie
/// 20000–31999 (poniżej portów efemerycznych Linuksa); zajęty – port losowy jak dawniej.
fn preferred_port(key: &str, remote: bool) -> u16 {
    // FNV-1a – stały między wydaniami (DefaultHasher nie gwarantuje stałości)
    let h = key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    20000 + (h % 6000) as u16 * 2 + u16::from(remote)
}

/// Klucz użytkownika do `preferred_port` (katalog domowy; bez niego – nazwa użytkownika).
fn user_key() -> String {
    ["HOME", "USERPROFILE", "USER", "USERNAME"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()))
        .unwrap_or_default()
}

/// Gniazdo na `127.0.0.1:port`; zajęty port (druga instancja na innym katalogu, inny program) – losowy.
fn bind(port: u16) -> Result<TcpListener, String> {
    TcpListener::bind(("127.0.0.1", port))
        .or_else(|_| TcpListener::bind("127.0.0.1:0"))
        .map_err(|e| format!("serwer strony: {e}"))
}

/// `port`: `Some(pośrednik?)` – stały port strony użytkownika (osobny dla pośrednika do serwera), `None` – losowy
/// (magazyn w osobnym procesie: jego adres zna tylko okno, nie WebView).
fn serve(
    store: Option<Store>,
    remote: Option<Remote>,
    data: Option<&Path>,
    port: Option<bool>,
    alive: Option<Arc<AtomicU64>>,
) -> Result<Local, String> {
    let listener = bind(port.map_or(0, |r| preferred_port(&user_key(), r)))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("serwer strony: {e}"))?
        .port();
    let addr = format!("127.0.0.1:{port}");
    let secret = random_hex(24)?;
    let instance = random_hex(12)?;
    let lock = match data {
        Some(d) => take_lock(d, &addr, &instance)?,
        None => None,
    };
    let base = format!("http://{addr}");
    let st = Arc::new(State {
        store: store.map(Mutex::new),
        remote,
        subs: Mutex::new(vec![]),
        secret: secret.clone(),
        instance: instance.clone(),
        hosts: [addr.clone(), format!("localhost:{port}")],
        origin: base.clone(),
        locks: Mutex::new(HashMap::new()),
        alive: alive.clone(),
    });
    let stop = crate::http::serve(listener, Arc::new(move |req| handle(&st, req)));
    Ok(Local {
        base,
        secret,
        lock,
        instance,
        stop,
        alive,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn staly_port_strony_osobny_dla_posrednika() {
        let (a, b) = (
            preferred_port("/home/a", false),
            preferred_port("/home/a", true),
        );
        assert_eq!(
            a,
            preferred_port("/home/a", false),
            "ten sam użytkownik – ten sam port"
        );
        assert_eq!(b, a + 1);
        assert!((20000..32000).contains(&a) && (20000..32000).contains(&b));
        assert_ne!(a, preferred_port("/home/b", false));
    }

    #[test]
    fn posrednik_po_zamknieciu_nie_nasluchuje() {
        let l = start_remote("http://127.0.0.1:9", None).unwrap();
        let addr = l.base.trim_start_matches("http://").to_string();
        assert!(std::net::TcpStream::connect(&addr).is_ok());
        drop(l);
        let mut closed = false;
        for _ in 0..50 {
            if std::net::TcpStream::connect(&addr).is_err() {
                closed = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(
            closed,
            "port {addr} dalej nasłuchuje po zamknięciu pośrednika"
        );
    }

    #[test]
    fn pojdzie_natywnie_z_fontami_okna_gdy_serwer_milczy() {
        let req = |m: &str, body: &str| Request {
            method: m.into(),
            path: "/api/native".into(),
            query: vec![],
            headers: vec![],
            body: body.as_bytes().to_vec(),
        };
        let dead = Remote {
            url: "http://127.0.0.1:9".into(),
            token: None,
        };
        let body = r#"{"scenes":[{"id":"s","nodes":[{"id":"t","type":"text"}]}]}"#;
        for remote in [None, Some(&dead)] {
            let r = native_api(&req("POST", body), remote);
            assert_eq!(r.status, 200);
            let crate::http::Body::Bytes(b) = r.body else {
                panic!("odpowiedź bez treści")
            };
            let v: Value = serde_json::from_slice(&b).unwrap();
            assert_eq!(
                (v["fonts"].as_str(), v["native"].as_u64()),
                (Some("window"), Some(1))
            );
        }
        assert_eq!(native_api(&req("GET", ""), None).status, 405);
        assert_eq!(native_api(&req("POST", "{}"), None).status, 400);
    }

    #[test]
    fn schowek_elementow() {
        let d = std::env::temp_dir().join(format!("vizrs-cg-artist-clip-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let p = d.join(CLIP_FILE);
        let req = |m: &str, body: &str| Request {
            method: m.into(),
            path: "/native/clip".into(),
            query: vec![],
            headers: vec![],
            body: body.as_bytes().to_vec(),
        };
        let body = |r: Response| match r.body {
            crate::http::Body::Bytes(b) => String::from_utf8(b).unwrap(),
            _ => panic!("odpowiedź bez treści"),
        };
        assert_eq!(body(clip(&p, &req("GET", ""))), "null", "pusty schowek");
        assert_eq!(clip(&p, &req("PUT", "[1]")).status, 400);
        assert_eq!(clip(&p, &req("PUT", "{\"nodes\":1}")).status, 400);
        assert_eq!(clip(&p, &req("PUT", "nie json")).status, 400);
        assert_eq!(clip(&p, &req("POST", "{}")).status, 405);
        let big = format!("{{\"nodes\":[\"{}\"]}}", "x".repeat(MAX_CLIP));
        assert_eq!(clip(&p, &req("PUT", &big)).status, 413);
        assert_eq!(
            clip(&p, &req("PUT", r#"{"scene":"a","nodes":[{"id":"n1"}]}"#)).status,
            200
        );
        let v: Value = serde_json::from_str(&body(clip(&p, &req("GET", "")))).unwrap();
        assert_eq!(v["nodes"][0]["id"], "n1");
        std::fs::write(&p, "uszkodzony").unwrap();
        assert_eq!(
            body(clip(&p, &req("GET", ""))),
            "null",
            "uszkodzony plik = pusty schowek"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn zajety_port_strony_daje_losowy() {
        let busy = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = busy.local_addr().unwrap().port();
        let l = bind(port).unwrap();
        assert_ne!(l.local_addr().unwrap().port(), port);
    }
    use std::io::{BufRead, Read};
    use std::net::TcpStream;

    fn call(addr: &str, raw: &str) -> (u16, String, String) {
        let mut s = TcpStream::connect(addr).unwrap();
        s.write_all(raw.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        let (head, body) = out.split_once("\r\n\r\n").unwrap();
        let code = head.split_whitespace().nth(1).unwrap().parse().unwrap();
        (code, head.to_string(), body.to_string())
    }

    /// Podział `route` według prefiksu: każdy prefiks API trafia do swojej funkcji.
    #[test]
    fn every_api_prefix_is_routed() {
        let d = std::env::temp_dir().join(format!("vizrs-cg-artist-prefix-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let l = start(&d).unwrap();
        let addr = l.base.trim_start_matches("http://").to_string();
        let ck = format!("Cookie: vizrs_local={}\r\n", l.secret);
        let req = |m: &str, path: &str| {
            call(
                &addr,
                &format!("{m} {path} HTTP/1.1\r\nHost: {addr}\r\n{ck}Origin: http://{addr}\r\nContent-Length: 0\r\n\r\n"),
            )
        };
        for (m, path) in [
            ("GET", "/api/show"),
            ("GET", "/api/state"),
            ("GET", "/api/deploy/servers"),
            ("POST", "/api/lock/scenes/x"),
            ("POST", "/api/unlock/scenes/x"),
            ("GET", "/api/locks"),
            ("GET", "/api/backups"),
            ("GET", "/api/animpresets"),
            ("GET", "/api/assets"),
            ("DELETE", "/api/assets/nie-ma.png"),
        ] {
            let (c, _, b) = req(m, path);
            assert_ne!(c, 404, "{m} {path}: {b}");
        }
        for (m, path) in [
            ("GET", "/api"),
            ("GET", "/api/show/x"),
            ("GET", "/api/scenes"),
            ("GET", "/api/deploy"),
            ("GET", "/api/backups/x"),
        ] {
            assert_eq!(req(m, path).0, 404, "{m} {path}");
        }
        drop(l);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn local_api_end_to_end() {
        let d = std::env::temp_dir().join(format!("vizrs-cg-artist-local-{}", std::process::id()));
        std::fs::remove_dir_all(&d).ok();
        let l = start(&d).unwrap();
        let addr = l.base.trim_start_matches("http://").to_string();
        let k = &l.secret;
        let get = |path: &str, extra: &str| {
            call(
                &addr,
                &format!("GET {path} HTTP/1.1\r\nHost: {addr}\r\n{extra}\r\n"),
            )
        };

        // blokada w formacie serwera, /health bez sekretu (vizrs sprawdza właściciela)
        let lock: Value =
            serde_json::from_str(&std::fs::read_to_string(d.join(".vizrs.lock")).unwrap()).unwrap();
        let (c, _, b) = get("/health", "");
        assert_eq!(c, 200);
        assert_eq!(
            serde_json::from_str::<Value>(&b).unwrap()["instance"],
            lock["instance"]
        );
        assert!(crate::server::lock_owner(&d)
            .unwrap()
            .starts_with("VizRS CG Artist"));
        assert!(start(&d).is_err(), "drugi magazyn na tym samym katalogu");

        // bez sekretu nic; zły Host (DNS rebinding) nic
        assert_eq!(get("/artist", "").0, 401);
        assert_eq!(get("/api/show", "Cookie: vizrs_local=zly\r\n").0, 401);
        assert_eq!(
            call(
                &addr,
                &format!("GET /artist?token={k} HTTP/1.1\r\nHost: evil.example:80\r\n\r\n")
            )
            .0,
            403
        );
        // sekret w adresie strony → ciasteczko; dalej samo ciasteczko
        let (c, head, html) = get(&format!("/artist?token={k}"), "");
        assert_eq!(c, 200);
        assert!(head.contains(&format!(
            "Set-Cookie: vizrs_local={k}; Path=/; HttpOnly; SameSite=Strict"
        )));
        assert!(html.contains("<title>"));
        let ck = format!("Cookie: vizrs_local={k}\r\n");
        assert_eq!(get("/renderer.js", &ck).0, 200);
        assert_eq!(get("/fonts/fonts.css", &ck).0, 200);
        assert_eq!(get("/trio", &ck).0, 404);

        // scena: zapis, konflikt rev → 409, strony Trio → 400
        let put = |path: &str, body: &str, origin: &str| {
            call(
                &addr,
                &format!(
                    "PUT {path} HTTP/1.1\r\nHost: {addr}\r\n{ck}{origin}Content-Length: {}\r\n\r\n{body}",
                    body.len()
                ),
            )
        };
        let (c, _, b) = put("/api/scenes/s1", r#"{"name":"Belka"}"#, "");
        assert_eq!(c, 200, "{b}");
        assert_eq!(
            serde_json::from_str::<Value>(&b).unwrap()["rev"],
            json!(1.0)
        );
        assert_eq!(put("/api/scenes/s1", r#"{"rev":7}"#, "").0, 409);
        assert_eq!(put("/api/pages/p1", r#"{"scene":"s1"}"#, "").0, 400);
        assert_eq!(
            put(
                "/api/scenes/s1",
                r#"{"rev":1}"#,
                "Origin: http://evil.example\r\n"
            )
            .0,
            403
        );
        assert_eq!(put("/api/scenes/s1", "{zły", "").0, 400);
        let (_, _, show) = get("/api/show", &ck);
        assert_eq!(
            serde_json::from_str::<Value>(&show).unwrap()["scenes"][0]["id"],
            json!("s1")
        );

        // zasoby
        let (c, _, b) = call(
            &addr,
            &format!("POST /api/assets?name=logo.png HTTP/1.1\r\nHost: {addr}\r\n{ck}Content-Length: 3\r\n\r\nPNG"),
        );
        assert_eq!(c, 200, "{b}");
        let (c, head, b) = get("/assets/logo.png", &ck);
        assert_eq!((c, b.as_str()), (200, "PNG"));
        assert!(head.contains("image/png"));
        assert_eq!(get("/assets/..%2fshow.json", &ck).0, 404);

        // zdarzenia: zapis sceny trafia do strumienia
        let mut es = TcpStream::connect(&addr).unwrap();
        write!(es, "GET /events HTTP/1.1\r\nHost: {addr}\r\n{ck}\r\n").unwrap();
        let mut r = std::io::BufReader::new(es);
        let mut line = String::new();
        while line != ": vizrs\n" {
            line.clear();
            r.read_line(&mut line).unwrap();
        }
        put("/api/scenes/s2", "{}", "");
        while line.trim().is_empty() || line.starts_with(':') {
            line.clear();
            r.read_line(&mut line).unwrap();
        }
        assert!(
            line.starts_with("data: {") && line.contains("\"s2\""),
            "{line}"
        );

        drop(l);
        assert!(!d.join(".vizrs.lock").exists(), "blokada zwolniona");
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn remote_proxy_forwards_with_token() {
        // serwer „vizrs”: zapamiętuje żądanie, oddaje JSON
        let up = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let up_addr = up.local_addr().unwrap();
        let srv = std::thread::spawn(move || {
            let (mut s, _) = up.accept().unwrap();
            let mut buf = vec![0u8; 8192];
            let n = s.read(&mut buf).unwrap();
            s.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 15\r\nConnection: close\r\n\r\n{\"scenes\":[11]}")
                .unwrap();
            String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase()
        });
        let l = start_remote(&format!("http://{up_addr}"), Some("tok-zdalny".into())).unwrap();
        let addr = l.base.trim_start_matches("http://").to_string();
        let ck = format!("Cookie: vizrs_local={}\r\n", l.secret);
        let (c, _, html) = call(
            &addr,
            &format!("GET /artist HTTP/1.1\r\nHost: {addr}\r\n{ck}\r\n"),
        );
        assert_eq!(c, 200);
        assert!(html.contains("<title>"), "strona z binarki, nie z serwera");
        let (c, head, body) = call(
            &addr,
            &format!("GET /api/show?x=a%20b&token=sekret HTTP/1.1\r\nHost: {addr}\r\n{ck}\r\n"),
        );
        assert_eq!((c, body.as_str()), (200, "{\"scenes\":[11]}"));
        assert!(head.contains("application/json"));
        let up_req = srv.join().unwrap();
        assert!(
            up_req.starts_with("get /api/show?x=a%20b http/1.1"),
            "{up_req}"
        );
        assert!(up_req.contains("authorization: bearer tok-zdalny"));
        // bez sekretu okna – nic nie idzie do serwera
        assert_eq!(
            call(
                &addr,
                &format!("GET /api/show HTTP/1.1\r\nHost: {addr}\r\n\r\n")
            )
            .0,
            401
        );
    }
}
