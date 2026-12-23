//! „Pójdzie natywnie?” (plan `docs/plany/PLAN-kanal-natywny.md`, S22 – KN2): które sceny kanał VizRS CG Playout
//! narysuje rendererem natywnym `vizrs-render`, a które pójdą przez Chromium i dlaczego. Sprawdzenie to
//! `vizrs_model::native::check_scene` z VizRS CG System (ta sama funkcja co `vizrs-render check`) – Artist podaje
//! tylko sceny i rodziny fontów, które renderer zna.
//!
//! Trasa `POST /api/native` (magazyn lokalny i pośrednik do serwera): treść `{"scenes":[…]}` (scena albo całe show),
//! odpowiedź `{"cg","fonts","native","total","scenes":[{"id","name","native","issues":[…]}]}`.

use serde_json::Value;
use vizrs_model::json::Json;

/// Wersja VizRS CG System, według której Artist sprawdza (znacznik `vizrs-model` w `Cargo.toml`; test pilnuje).
pub const CG_VERSION: &str = "26.12.10";

/// Najwięcej scen w jednym sprawdzeniu.
pub const MAX_SCENES: usize = 1000;

/// Najwięcej rodzin fontów przyjętych z serwera.
const MAX_FAMILIES: usize = 2000;

/// Skąd są rodziny fontów: `window` – fonty pakietu wbudowane w okno, `server` – `GET /api/fonts` serwera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fonts {
    Window,
    Server,
}

/// Rodziny fontów pakietu wbudowanych w okno (`web/fonts/fonts.css` – te same co `/fonts` serwera tej wersji).
pub fn window_families() -> Vec<String> {
    let css = crate::web::get("/fonts/fonts.css")
        .and_then(|(d, _)| std::str::from_utf8(d).ok())
        .unwrap_or("");
    let mut out: Vec<String> = Vec::new();
    for part in css.split("font-family:\"").skip(1) {
        if let Some(name) = part.split('"').next().filter(|n| !n.is_empty()) {
            if !out.iter().any(|f| f == name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Rodziny z odpowiedzi `GET /api/fonts` serwera (tablica nazw); inna treść – `None`.
pub fn server_families(v: &Value) -> Option<Vec<String>> {
    let a = v.as_array()?;
    let out: Vec<String> = a
        .iter()
        .filter_map(Value::as_str)
        .filter(|s| !s.is_empty() && s.len() <= 200)
        .take(MAX_FAMILIES)
        .map(str::to_string)
        .collect();
    (!out.is_empty()).then_some(out)
}

/// Sprawdza sceny z treści żądania; błąd – zła treść (400).
pub fn check(body: &[u8], families: &[String], fonts: Fonts) -> Result<Value, String> {
    let text = std::str::from_utf8(body).map_err(|_| "treść nie jest UTF-8".to_string())?;
    let req = Json::parse(text).map_err(|e| format!("JSON: {e}"))?;
    let scenes = match req.get("scenes") {
        Some(Json::Arr(a)) => a,
        _ => return Err("brak listy scenes".into()),
    };
    if scenes.len() > MAX_SCENES {
        return Err(format!("najwyżej {MAX_SCENES} scen"));
    }
    let known = |f: &str| families.iter().any(|k| k.eq_ignore_ascii_case(f));
    let mut list = Vec::with_capacity(scenes.len());
    let mut native = 0usize;
    for s in scenes {
        if !s.is_obj() {
            return Err("scena musi być obiektem".into());
        }
        let issues = vizrs_model::native::check_scene(s, &known);
        native += usize::from(issues.is_empty());
        list.push(
            Json::obj()
                .with("id", s.str("id").unwrap_or(""))
                .with("name", s.str("name").unwrap_or(""))
                .with("native", issues.is_empty())
                .with(
                    "issues",
                    Json::Arr(issues.iter().map(|i| i.to_json()).collect()),
                ),
        );
    }
    let out = Json::obj()
        .with("cg", CG_VERSION)
        .with(
            "fonts",
            match fonts {
                Fonts::Window => "window",
                Fonts::Server => "server",
            },
        )
        .with("native", native)
        .with("total", scenes.len())
        .with("scenes", Json::Arr(list));
    serde_json::from_str(&out.dump()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wersja_zgodna_ze_znacznikiem() {
        let toml = include_str!("../Cargo.toml");
        assert!(
            toml.contains(&format!("tag = \"v{CG_VERSION}\"")),
            "CG_VERSION ≠ znacznik vizrs-model w Cargo.toml"
        );
    }

    #[test]
    fn rodziny_okna() {
        let f = window_families();
        for name in ["Inter", "Oswald", "Bebas Neue", "Roboto Mono"] {
            assert!(f.iter().any(|x| x == name), "{name} w {f:?}");
        }
        assert_eq!(
            f.len(),
            f.iter().collect::<std::collections::HashSet<_>>().len()
        );
    }

    #[test]
    fn rodziny_serwera() {
        let v: Value = serde_json::json!(["Inter", "", 5, "Oswald"]);
        assert_eq!(server_families(&v).unwrap(), ["Inter", "Oswald"]);
        assert!(server_families(&serde_json::json!({"x": 1})).is_none());
        assert!(server_families(&serde_json::json!([])).is_none());
    }

    #[test]
    fn sceny_natywnie_i_przez_chromium() {
        let body = br#"{"scenes":[
            {"id":"s1","name":"Belka","nodes":[
                {"id":"t","name":"Tytul","type":"text","props":{"font":"Oswald"},"motion":{"in":{"type":"flip"}}},
                {"id":"p","type":"text","props":{"font":"Papyrus"}}]},
            {"id":"s2","nodes":[{"id":"x","type":"text"}]}]}"#;
        let fams = window_families();
        let v = check(body, &fams, Fonts::Window).unwrap();
        assert_eq!(v["cg"], CG_VERSION);
        assert_eq!(v["fonts"], "window");
        assert_eq!(
            (v["native"].as_u64(), v["total"].as_u64()),
            (Some(1), Some(2))
        );
        let s1 = &v["scenes"][0];
        assert_eq!(
            (s1["id"].as_str(), s1["native"].as_bool()),
            (Some("s1"), Some(false))
        );
        assert_eq!(
            s1["issues"][0],
            serde_json::json!({"node":"t","label":"Tytul","kind":"motion","slot":"in","arg":"flip"})
        );
        assert_eq!(s1["issues"][1]["arg"], "Papyrus");
        assert_eq!(s1["issues"].as_array().unwrap().len(), 2);
        assert_eq!(
            v["scenes"][1]["native"], true,
            "Inter domyślny – z fontów okna"
        );
        // bez fontów pakietu domyślny Inter jest brakiem
        let v = check(body, &[], Fonts::Server).unwrap();
        assert_eq!(v["native"], 0);
    }

    #[test]
    fn zla_tresc() {
        for b in [
            &b"nie json"[..],
            b"[]",
            b"{}",
            b"{\"scenes\":{}}",
            b"{\"scenes\":[1]}",
            b"\xff",
        ] {
            assert!(
                check(b, &[], Fonts::Window).is_err(),
                "{:?}",
                String::from_utf8_lossy(b)
            );
        }
        let many = format!("{{\"scenes\":[{}]}}", vec!["{}"; MAX_SCENES + 1].join(","));
        assert!(check(many.as_bytes(), &[], Fonts::Window).is_err());
        let ok = format!("{{\"scenes\":[{}]}}", vec!["{}"; MAX_SCENES].join(","));
        assert_eq!(
            check(ok.as_bytes(), &[], Fonts::Window).unwrap()["total"],
            MAX_SCENES
        );
    }
}
