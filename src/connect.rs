//! Okno „Połącz z serwerem”: adres i token serwera VizRS (np. na VPS), lista zapisanych połączeń.
//!
//! Strona okna jest wbudowana w powłokę (nie pochodzi z serwera), więc tylko ona może wysłać przez most
//! komunikat `connect:` – strona Artist nie może przełączyć okien na inny adres.
//! Lista leży w `connections.json` w katalogu konfiguracji użytkownika (Linux `~/.config/vizrs`,
//! Windows `%APPDATA%\VizRS`, macOS `~/Library/Application Support/VizRS`); token tylko na życzenie.

use std::path::PathBuf;

use serde_json::{json, Value};

pub use crate::conn_url::{normalize_url, valid_token};

/// Najwięcej zapisanych serwerów.
const MAX_SAVED: usize = 20;

/// Zapisane połączenia.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Saved {
    /// (adres, token, jeśli zapamiętany)
    pub servers: Vec<(String, Option<String>)>,
    /// adres, z którym okno łączy się przy uruchomieniu (bez `--connect`)
    pub auto: Option<String>,
}

/// Plik `connections.json`.
pub fn config_path() -> Option<PathBuf> {
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    if let Some(p) = env("VIZRS_CONFIG") {
        return Some(p.join("connections.json"));
    }
    let dir = if cfg!(windows) {
        env("APPDATA")?.join("VizRS")
    } else if cfg!(target_os = "macos") {
        env("HOME")?.join("Library/Application Support/VizRS")
    } else {
        env("XDG_CONFIG_HOME")
            .or_else(|| env("HOME").map(|h| h.join(".config")))?
            .join("vizrs")
    };
    Some(dir.join("connections.json"))
}

impl Saved {
    pub fn parse(text: &str) -> Saved {
        let Ok(v) = serde_json::from_str::<Value>(text) else {
            return Saved::default();
        };
        let servers = v["servers"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|s| {
                        let url = normalize_url(s["url"].as_str()?).ok()?;
                        let token = s["token"]
                            .as_str()
                            .filter(|t| valid_token(t) || crate::client::is_session(t))
                            .map(str::to_string);
                        Some((url, token))
                    })
                    .take(MAX_SAVED)
                    .collect()
            })
            .unwrap_or_default();
        let auto = v["auto"].as_str().and_then(|u| normalize_url(u).ok());
        Saved { servers, auto }
    }

    pub fn to_json(&self) -> String {
        let servers: Vec<Value> = self
            .servers
            .iter()
            .map(|(u, t)| json!({ "url": u, "token": t }))
            .collect();
        serde_json::to_string_pretty(&json!({ "servers": servers, "auto": self.auto }))
            .unwrap_or_default()
    }

    pub fn load() -> Saved {
        config_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| Saved::parse(&t))
            .unwrap_or_default()
    }

    /// Zapis z prawami tylko dla właściciela (plik może zawierać token).
    pub fn save(&self) -> Result<(), String> {
        let p = config_path().ok_or("brak katalogu konfiguracji użytkownika")?;
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
        }
        let mut opt = std::fs::OpenOptions::new();
        opt.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opt.mode(0o600);
        }
        use std::io::Write;
        opt.open(&p)
            .and_then(|mut f| f.write_all(self.to_json().as_bytes()))
            .map_err(|e| format!("{}: {e}", p.display()))
    }

    /// Serwer na początek listy (ostatnio używany).
    pub fn remember(&mut self, url: &str, token: Option<&str>, keep_token: bool, auto: bool) {
        self.servers.retain(|(u, _)| u != url);
        self.servers.insert(
            0,
            (
                url.to_string(),
                token.filter(|_| keep_token).map(str::to_string),
            ),
        );
        self.servers.truncate(MAX_SAVED);
        if auto {
            self.auto = Some(url.to_string());
        } else if self.auto.as_deref() == Some(url) {
            self.auto = None;
        }
    }

    pub fn forget(&mut self, url: &str) {
        self.servers.retain(|(u, _)| u != url);
        if self.auto.as_deref() == Some(url) {
            self.auto = None;
        }
    }

    pub fn token_for(&self, url: &str) -> Option<String> {
        self.servers
            .iter()
            .find(|(u, _)| u == url)
            .and_then(|(_, t)| t.clone())
    }

    /// Token dla adresu, a gdy go nie zapisano – token zapisany dla tego samego hosta pod innym adresem
    /// (np. `https://cg.pl` przez proxy i `http://cg.pl:8788` wprost to ten sam serwer).
    pub fn token_for_or_host(&self, url: &str) -> Option<String> {
        self.token_for(url).or_else(|| {
            let h = host_of(url)?;
            self.servers
                .iter()
                .find(|(u, t)| t.is_some() && host_of(u).as_deref() == Some(h.as_str()))
                .and_then(|(_, t)| t.clone())
        })
    }
}

/// Sama nazwa hosta z adresu `http(s)://host[:port][/…]` (małe litery).
fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://")?.1;
    let hp = rest.split(['/', '?', '#']).next()?;
    let host = hp.rsplit_once('@').map_or(hp, |(_, h)| h);
    let host = if host.starts_with('[') {
        host.split(']').next().map(|x| &x[1..]).unwrap_or(host)
    } else {
        host.split(':').next().unwrap_or(host)
    };
    (!host.is_empty()).then(|| host.to_ascii_lowercase())
}

/// Żądanie połączenia z serwerem.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub url: String,
    /// token albo – po zalogowaniu kontem – `session:<id>` (`client::SESSION`)
    pub token: Option<String>,
    /// login i hasło konta panelu (tylko do `POST /login`, nie zapisywane)
    pub login: Option<(String, String)>,
    /// zapamiętaj token (sesję) w `connections.json`
    pub keep_token: bool,
    /// łącz przy uruchomieniu
    pub auto: bool,
}

/// Komunikat z okna połączenia.
#[derive(Debug, PartialEq)]
pub enum Msg {
    Connect(Request),
    /// zapis na liście bez łączenia (np. serwer do wysyłki scen)
    Save(Request),
    Local,
    Forget(String),
    Cancel,
}

pub fn parse_msg(body: &str) -> Result<Msg, String> {
    let v: Value = serde_json::from_str(body).map_err(|_| "zły komunikat".to_string())?;
    match v["action"].as_str() {
        Some(action @ ("connect" | "save")) => {
            let url = normalize_url(v["url"].as_str().unwrap_or(""))?;
            let token = v["token"].as_str().map(str::trim).filter(|t| !t.is_empty());
            let user = v["user"].as_str().map(str::trim).filter(|u| !u.is_empty());
            let login = match (user, v["password"].as_str()) {
                (Some(u), Some(p)) if !p.is_empty() && u.len() <= 64 && p.len() <= 1024 => {
                    Some((u.to_string(), p.to_string()))
                }
                (Some(_), _) => return Err("podaj hasło konta".into()),
                _ => None,
            };
            if let Some(t) = token {
                if !valid_token(t) {
                    return Err(
                        "token może zawierać tylko litery A–Z a–z, cyfry i znaki - _ .".into(),
                    );
                }
            }
            let req = Request {
                url,
                token: token.map(str::to_string),
                login,
                keep_token: v["keepToken"].as_bool().unwrap_or(false),
                auto: v["auto"].as_bool().unwrap_or(false),
            };
            Ok(if action == "save" {
                Msg::Save(req)
            } else {
                Msg::Connect(req)
            })
        }
        Some("local") => Ok(Msg::Local),
        Some("forget") => Ok(Msg::Forget(v["url"].as_str().unwrap_or("").to_string())),
        Some("cancel") => Ok(Msg::Cancel),
        _ => Err("zły komunikat".into()),
    }
}

/// Dane dla strony okna (`window.__vizrsConn`).
pub fn page_data(
    saved: &Saved,
    current: &str,
    current_token: Option<&str>,
    local: Option<&str>,
) -> String {
    let remote = !current.is_empty() && local != Some(current);
    let data = json!({
        "current": current,
        "remote": remote,
        // sesja konta nie trafia do pola tokenu
        "token": if remote { current_token.filter(|t| !crate::client::is_session(t)) } else { None },
        "local": local,
        "auto": saved.auto,
        "servers": servers(saved),
    });
    format!("window.__vizrsConn = {data};")
}

/// Zapisane serwery dla strony okna (bez tokenów).
fn servers(saved: &Saved) -> Vec<Value> {
    saved
        .servers
        .iter()
        .map(|(u, t)| json!({ "url": u, "hasToken": t.as_deref().is_some_and(|t| !crate::client::is_session(t)), "hasSession": t.as_deref().is_some_and(crate::client::is_session) }))
        .collect()
}

/// Nowa lista po zapisie bez łączenia (`window.__vizrsConnSaved`).
pub fn saved_data(saved: &Saved, url: &str) -> Value {
    json!({ "url": url, "auto": saved.auto, "servers": servers(saved) })
}

// Strona okna połączenia: `ui/connect.html` (Tauri serwuje ją jako stronę aplikacji; dane – `page_data`).

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages() {
        let m = parse_msg(r#"{"action":"connect","url":"cg.pl","token":" abc ","keepToken":true}"#)
            .unwrap();
        assert_eq!(
            m,
            Msg::Connect(Request {
                url: "https://cg.pl".into(),
                token: Some("abc".into()),
                login: None,
                keep_token: true,
                auto: false
            })
        );
        assert!(parse_msg(r#"{"action":"connect","url":"cg.pl","token":"a&b"}"#).is_err());
        // konto panelu: login i hasło (bez hasła – błąd); sesja w liście zapisanych zostaje, w polu tokenu nie
        match parse_msg(r#"{"action":"connect","url":"cg.pl","user":"jan","password":"x"}"#)
            .unwrap()
        {
            Msg::Connect(r) => assert_eq!(r.login, Some(("jan".into(), "x".into()))),
            _ => panic!(),
        }
        assert!(parse_msg(r#"{"action":"connect","url":"cg.pl","user":"jan"}"#).is_err());
        let s = Saved::parse(
            r#"{"servers":[{"url":"https://cg.pl","token":"session:ab12"},{"url":"https://x.pl","token":"session:a b"}]}"#,
        );
        assert_eq!(
            s.token_for("https://cg.pl").as_deref(),
            Some("session:ab12")
        );
        assert_eq!(s.token_for("https://x.pl"), None);
        assert!(
            page_data(&s, "https://cg.pl", Some("session:ab12"), None).contains(r#""token":null"#)
        );
        assert!(page_data(&s, "", None, None).contains(r#""hasSession":true"#));
        // zapis bez łączenia: te same reguły adresu i tokenu co przy łączeniu
        match parse_msg(r#"{"action":"save","url":"cg.pl","token":"abc","keepToken":true}"#)
            .unwrap()
        {
            Msg::Save(r) => {
                assert_eq!(
                    (r.url.as_str(), r.token.as_deref()),
                    ("https://cg.pl", Some("abc"))
                );
                let mut s = Saved::default();
                s.remember(&r.url, r.token.as_deref(), r.keep_token, r.auto);
                let d = saved_data(&s, &r.url);
                assert_eq!(d["servers"][0]["hasToken"], json!(true));
                assert!(!d.to_string().contains("abc"), "token nie trafia do strony");
            }
            _ => panic!(),
        }
        assert!(parse_msg(r#"{"action":"save","url":""}"#).is_err());
        assert_eq!(parse_msg(r#"{"action":"local"}"#).unwrap(), Msg::Local);
        assert!(parse_msg("probe:{}").is_err());
    }

    #[test]
    fn page_data_current_server() {
        let data = |cur, tok, local| {
            let js = page_data(&Saved::default(), cur, tok, local);
            let v: Value = serde_json::from_str(
                js.strip_prefix("window.__vizrsConn = ")
                    .and_then(|j| j.strip_suffix(';'))
                    .unwrap(),
            )
            .unwrap();
            (v["remote"].as_bool().unwrap(), v["token"].clone())
        };
        // `connect` przed wyborem: brak serwera – nie „zdalny”, token nie trafia do strony
        assert_eq!(data("", Some("t"), None), (false, Value::Null));
        let local = Some("http://127.0.0.1:8088");
        assert_eq!(
            data("http://127.0.0.1:8088", Some("t"), local),
            (false, Value::Null)
        );
        assert_eq!(data("https://cg.pl", Some("t"), local), (true, json!("t")));
    }

    #[test]
    fn saved_roundtrip() {
        let mut s = Saved::default();
        s.remember("https://a", Some("t1"), true, true);
        s.remember("https://b", Some("t2"), false, false);
        s.remember("https://a", Some("t3"), true, false);
        assert_eq!(
            s.servers,
            vec![
                ("https://a".into(), Some("t3".into())),
                ("https://b".into(), None)
            ]
        );
        assert_eq!(s.auto, None);
        s.remember("https://b", None, false, true);
        let back = Saved::parse(&s.to_json());
        assert_eq!(back, s);
        s.forget("https://b");
        assert_eq!(s.auto, None);
        assert_eq!(Saved::parse("{zły"), Saved::default());
        assert_eq!(
            Saved::parse(r#"{"servers":[{"url":"https://x","token":"z ł y"}]}"#).servers,
            vec![("https://x".into(), None)]
        );
    }

    #[test]
    fn connect_page_talks_through_window_bridge() {
        let page = include_str!("../ui/connect.html");
        for id in [
            "url", "token", "keep", "auto", "list", "err", "local", "cancel", "go", "now",
        ] {
            assert!(page.contains(&format!("id=\"{id}\"")), "{id}");
        }
        assert!(page.contains("window.__vizrsPost"));
        assert!(page.contains("window.__vizrsConn"));
    }

    #[test]
    fn token_tego_samego_hosta_gdy_adres_bez_tokenu() {
        let s = Saved {
            servers: vec![
                ("https://s2.example.pl".into(), None),
                ("http://s2.example.pl:8788".into(), Some("tok2".into())),
                ("http://s1.example.pl:8788".into(), Some("tok1".into())),
            ],
            auto: None,
        };
        assert_eq!(
            s.token_for_or_host("https://s2.example.pl").as_deref(),
            Some("tok2")
        );
        assert_eq!(
            s.token_for_or_host("http://s1.example.pl:8788").as_deref(),
            Some("tok1")
        );
        assert_eq!(s.token_for_or_host("https://s3.example.pl"), None);
        assert_eq!(
            host_of("https://User@S2.Example.pl:443/a?b").as_deref(),
            Some("s2.example.pl")
        );
    }
}
