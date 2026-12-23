//! Wysyłka scen z pracy lokalnej na serwer `vizrs` (VPS, studio). Tylko na serwery z listy zapisanych
//! (okno „Połącz z serwerem”); token bierzemy stamtąd i nie trafia do strony.
//!
//! Rewizje: serwer numeruje `rev` każdej sceny osobno. Po udanej wysyłce zapamiętujemy rewizję sceny na serwerze
//! (`deploy.json` w katalogu danych). Kolejna wysyłka podaje ją serwerowi – gdy ktoś zmienił scenę na serwerze
//! w międzyczasie, serwer odpowiada 409 i scena czeka na świadome „nadpisz”. Zasoby sceny idą wg reguł plików
//! paczki `.cgpack` (`cgpack.assetPlacer` w `web/cgpack.js`, ta sama kolejność): czcionka już obecna na serwerze
//! (ta sama treść) nie jest wysyłana drugi raz, plik o tej samej nazwie i treści jest pomijany, nic nie jest
//! nadpisywane (zajęta nazwa z inną treścią → `nazwa_2.ext`), a odnośniki w wysyłanej scenie wskazują plik na serwerze.
//! Wyjątek: pliki wskazane świadomie w oknie wysyłki („nadpisz”) zastępują te na serwerze pod tą samą nazwą.
//!
//! Treść pliku serwera znamy ze skrótu (`GET /api/assets?hash=1`, CG System 26.12.10+). Starszy serwer skrótów nie podaje –
//! wtedy treść jest porównywana przez pobranie, a lista zmienionych plików się nie pojawia.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use serde_json::{json, Value};

use crate::client;
use crate::connect::Saved;

const TIMEOUT: Duration = Duration::from_secs(20);
/// Lista zasobów ze skrótami: serwer liczy je przy pierwszym pytaniu (do 2 GB plików).
const HASH_TIMEOUT: Duration = Duration::from_secs(120);
/// Największy show czytany z serwera (jak limit treści serwera).
const MAX_SHOW: usize = 64 * 1024 * 1024;
const MAX_SMALL: usize = 4 * 1024 * 1024;

/// Serwer wysyłki: adres z listy zapisanych i jego token.
pub struct Server {
    pub url: String,
    token: Option<String>,
}

/// Lista dla strony: adresy i to, czy token jest zapamiętany (bez tokenów).
pub fn servers() -> Value {
    Value::Array(
        Saved::load()
            .servers
            .iter()
            .map(|(u, t)| json!({ "url": u, "hasToken": t.is_some() }))
            .collect(),
    )
}

pub fn server(url: &str) -> Result<Server, String> {
    let saved = Saved::load();
    if !saved.servers.iter().any(|(u, _)| u == url) {
        return Err("serwer spoza listy zapisanych – dodaj go w Plik → Połącz z serwerem → „Zapisz bez łączenia”".into());
    }
    Ok(Server {
        url: url.to_string(),
        token: saved.token_for(url),
    })
}

impl Server {
    fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<(&str, &[u8])>,
        max: usize,
    ) -> Result<client::Reply, String> {
        self.call_for(TIMEOUT, method, path, body, max)
    }

    fn call_for(
        &self,
        timeout: Duration,
        method: &str,
        path: &str,
        body: Option<(&str, &[u8])>,
        max: usize,
    ) -> Result<client::Reply, String> {
        let r = client::request(
            &self.url,
            method,
            path,
            self.token.as_deref(),
            body,
            max,
            timeout,
        )?;
        match r.status {
            401 => Err(if self.token.is_some() {
                "serwer odrzucił zapamiętany token".into()
            } else {
                "serwer wymaga tokenu – zapisz go w Plik → Połącz z serwerem („zapamiętaj token”)"
                    .into()
            }),
            403 => Err("ten token nie pozwala edytować (to token wyjścia OBS?)".into()),
            _ => Ok(r),
        }
    }

    fn get_json(&self, path: &str, max: usize) -> Result<Value, String> {
        self.json_of(path, self.call("GET", path, None, max)?)
    }

    fn json_of(&self, path: &str, r: client::Reply) -> Result<Value, String> {
        if r.status != 200 {
            return Err(format!("{path}: {}", r.error()));
        }
        r.json()
    }
}

/// Treść sceny bez `rev` (porównanie wersji lokalnej i serwera; kolejność kluczy nie ma znaczenia).
fn content(v: &Value) -> Value {
    let mut c = v.clone();
    if let Some(o) = c.as_object_mut() {
        o.remove("rev");
    }
    c
}

/// Stan sceny wobec serwera – te same nazwy co plan importu paczki (`cgpack.planImport`): `new`, `same`, `changed`,
/// `name-taken`, a do tego `foreign` (scena o tym id na serwerze, niewysłana stąd – np. import paczki – i inna niż lokalna).
/// `same` – serwer bez zmian od ostatniej wysyłki albo scena na serwerze ma tę samą treść co lokalna.
fn status(
    remote: Option<&Value>,
    recorded: Option<f64>,
    local: &Value,
    name_taken: bool,
) -> &'static str {
    match (remote, recorded) {
        (None, _) if name_taken => "name-taken",
        (None, _) => "new",
        (Some(r), _) if content(r) == content(local) => "same",
        (Some(r), Some(rev)) if r["rev"].as_f64() == Some(rev) => "same",
        (Some(_), Some(_)) => "changed",
        (Some(_), None) => "foreign",
    }
}

/// Sprawdzenie przed wysyłką: dla każdej sceny stan na serwerze i warstwy, na których jest na antenie.
/// `recorded` – zapamiętane rewizje dla tego serwera (`{id: rev}`); `local` – skróty zasobów wysyłanych scen, liczone
/// tylko dla serwera, który też je podaje. `changed` – pliki o innej treści na serwerze i co jeszcze ich tam używa.
pub fn check(
    srv: &Server,
    scenes: &[Value],
    recorded: &Value,
    local: impl FnOnce() -> Vec<(String, String)>,
) -> Result<Value, String> {
    let show = srv.get_json("/api/show", MAX_SHOW)?;
    let state = srv.get_json("/api/state", MAX_SMALL).unwrap_or(Value::Null);
    let assets = remote_assets(srv)?;
    let remote = show["scenes"].as_array().cloned().unwrap_or_default();
    let list: Vec<Value> = scenes
        .iter()
        .map(|s| {
            let id = s["id"].as_str().unwrap_or_default();
            let r = remote.iter().find(|x| x["id"].as_str() == Some(id));
            let name_taken = remote
                .iter()
                .any(|x| x["id"].as_str() != Some(id) && x["name"] == s["name"]);
            let on_air: Vec<Value> = state["layers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|l| l["page"]["scene"].as_str() == Some(id))
                .map(|l| l["layer"].clone())
                .collect();
            json!({
                "id": id, "name": s["name"],
                "status": status(r, recorded[id].as_f64(), s, name_taken),
                "remoteName": r.map(|r| r["name"].clone()),
                "onAir": on_air,
            })
        })
        .collect();
    let sent: Vec<&str> = scenes.iter().filter_map(|s| s["id"].as_str()).collect();
    let changed = if assets.iter().any(|a| a.sha256.is_some()) {
        changed_assets(&local(), &assets, &show, &sent)
    } else {
        vec![]
    };
    let names: Vec<&str> = assets.iter().map(|a| a.name.as_str()).collect();
    Ok(json!({ "server": srv.url, "scenes": list, "assets": names, "changed": changed }))
}

/// Pliki, które na serwerze mają inną treść: `{name, scenes, pages}` – nazwy innych scen i numery stron Trio,
/// które ich używają (nadpisanie zmieni też je).
fn changed_assets(
    local: &[(String, String)],
    remote: &[RemoteAsset],
    show: &Value,
    sent: &[&str],
) -> Vec<Value> {
    let list = |k: &str| show[k].as_array().cloned().unwrap_or_default();
    let (scenes, pages) = (list("scenes"), list("pages"));
    local
        .iter()
        .filter_map(|(name, sha)| {
            let r = remote
                .iter()
                .find(|r| r.name.to_lowercase() == name.to_lowercase())?;
            if r.sha256.as_ref().is_none_or(|h| h == sha) {
                return None;
            }
            let in_scenes: Vec<Value> = scenes
                .iter()
                .filter(|s| !s["id"].as_str().is_some_and(|id| sent.contains(&id)))
                .filter(|s| uses_asset(s, &r.name))
                .map(|s| s["name"].clone())
                .collect();
            let in_pages: Vec<Value> = pages
                .iter()
                .filter(|p| uses_asset(&p["values"], &r.name))
                .map(|p| p["number"].clone())
                .collect();
            Some(json!({ "name": name, "scenes": in_scenes, "pages": in_pages }))
        })
        .collect()
}

/// Czy w wartości jest odnośnik do pliku (te same miejsca, które zmienia `rename_assets`).
fn uses_asset(v: &Value, name: &str) -> bool {
    let mut c = v.clone();
    rename_assets(
        &mut c,
        &HashMap::from([(name.to_string(), format!("{name}\u{1}"))]),
    );
    c != *v
}

/// Zasób na serwerze; `sha256` – `None` przy serwerze starszym niż 26.12.10.
pub struct RemoteAsset {
    pub name: String,
    pub sha256: Option<String>,
}

pub fn remote_assets(srv: &Server) -> Result<Vec<RemoteAsset>, String> {
    let path = "/api/assets?hash=1";
    let r = srv.call_for(HASH_TIMEOUT, "GET", path, None, MAX_SMALL)?;
    Ok(srv
        .json_of(path, r)?
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| {
                    Some(RemoteAsset {
                        name: x["name"].as_str()?.to_string(),
                        sha256: x["sha256"]
                            .as_str()
                            .filter(|h| h.len() == 64)
                            .map(str::to_ascii_lowercase),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

/// Wynik wysyłki jednej sceny.
pub struct Sent {
    pub rev: f64,
    pub uploaded: Vec<String>,
    pub skipped: Vec<String>,
    /// `[nazwa lokalna, nazwa na serwerze]` – plik zapisany pod inną nazwą albo zastąpiony istniejącym.
    pub renamed: Vec<(String, String)>,
    /// pliki serwera zastąpione na życzenie użytkownika
    pub replaced: Vec<String>,
}

/// Serwer widziany przez reguły plików (w testach – atrapa).
pub trait Remote {
    /// Treść zasobu, gdy ma najwyżej `max` bajtów (większy albo niedostępny → `None`).
    fn get(&self, name: &str, max: usize) -> Option<Vec<u8>>;
    /// Zapis zasobu; zwraca nazwę zapisaną przez serwer.
    fn put(&self, name: &str, data: &[u8]) -> Result<String, String>;
}

impl Remote for Server {
    fn get(&self, name: &str, max: usize) -> Option<Vec<u8>> {
        let r = self
            .call(
                "GET",
                &format!("/assets/{}", crate::url_escape(name)),
                None,
                max,
            )
            .ok()?;
        (r.status == 200).then_some(r.body)
    }
    fn put(&self, name: &str, data: &[u8]) -> Result<String, String> {
        let r = self.call(
            "POST",
            &format!("/api/assets?name={}", crate::url_escape(name)),
            Some(("application/octet-stream", data)),
            MAX_SMALL,
        )?;
        if r.status != 200 {
            return Err(format!("zasób {name}: {}", r.error()));
        }
        Ok(r.json()
            .ok()
            .and_then(|j| j["name"].as_str().map(String::from))
            .unwrap_or_else(|| name.to_string()))
    }
}

/// Największa czcionka porównywana z serwerem (większe traktujemy jako różne).
const MAX_FONT: usize = 32 * 1024 * 1024;

fn ext_of(n: &str) -> String {
    n.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}
fn is_font(n: &str) -> bool {
    matches!(ext_of(n).as_str(), "ttf" | "otf" | "woff" | "woff2")
}

/// Jak umieszczono plik: `same` – był już pod tą nazwą, `reused` – ta sama treść pod inną nazwą,
/// `new` / `renamed` – wysłany (pod tą samą / inną nazwą), `replaced` – zastąpił plik o tej nazwie (świadome „nadpisz”).
#[derive(Debug, PartialEq)]
pub enum Placed {
    Same(String),
    Reused(String),
    New(String),
    Renamed(String),
    Replaced(String),
}
impl Placed {
    pub fn name(&self) -> &str {
        match self {
            Placed::Same(n)
            | Placed::Reused(n)
            | Placed::New(n)
            | Placed::Renamed(n)
            | Placed::Replaced(n) => n,
        }
    }
}

/// Reguły plików paczki (`cgpack.assetPlacer`) wobec jednego serwera; jedna instancja na całą wysyłkę.
pub struct Placer<'a, R: Remote> {
    remote: &'a R,
    /// nazwa małymi literami → nazwa (Windows i macOS nie rozróżniają wielkości liter)
    taken: HashMap<String, String>,
    /// czcionki na serwerze z treścią albo skrótem (zebrane przy pierwszej czcionce)
    fonts: Option<Vec<(String, Content)>>,
    /// nazwa na serwerze → skrót (serwer 26.12.10+)
    hashes: HashMap<String, String>,
    /// nazwy (małymi literami) plików, które wolno zastąpić
    replace: HashSet<String>,
}

/// Treść pliku na serwerze: pobrana albo znana ze skrótu.
enum Content {
    Data(Vec<u8>),
    Hash(String),
}
impl Content {
    fn is(&self, data: &[u8], sha: &str) -> bool {
        match self {
            Content::Data(d) => d == data,
            Content::Hash(h) => h == sha,
        }
    }
}

impl<'a, R: Remote> Placer<'a, R> {
    pub fn new(remote: &'a R, existing: &[RemoteAsset]) -> Self {
        Placer {
            remote,
            taken: existing
                .iter()
                .map(|a| (a.name.to_lowercase(), a.name.clone()))
                .collect(),
            fonts: None,
            hashes: existing
                .iter()
                .filter_map(|a| Some((a.name.clone(), a.sha256.clone()?)))
                .collect(),
            replace: HashSet::new(),
        }
    }

    /// Pliki, które mają zastąpić te na serwerze (zamiast trafić obok jako `nazwa_2.ext`).
    pub fn replacing(mut self, names: &[String]) -> Self {
        self.replace = names.iter().map(|n| n.to_lowercase()).collect();
        self
    }

    fn same_remote(&self, name: &str, data: &[u8], sha: &str) -> bool {
        if let Some(h) = self.hashes.get(name) {
            return h == sha;
        }
        // +1: klient zgłasza przekroczenie limitu już przy treści równej limitowi
        self.remote
            .get(name, data.len() + 1)
            .is_some_and(|d| d == data)
    }

    pub fn place(&mut self, from: &str, data: &[u8]) -> Result<Placed, String> {
        let want =
            crate::store::safe_name(from).ok_or_else(|| format!("niedozwolona nazwa {from}"))?;
        if data.is_empty() {
            return Err(format!("{from}: pusty plik"));
        }
        let sha = vizrs_model::sha256::hex_of(data);
        let lc = want.to_lowercase();
        let replace = self.replace.contains(&from.to_lowercase());
        let (stem, ext) = want.rsplit_once('.').unwrap_or((want.as_str(), ""));
        let (stem, ext) = (
            stem.to_string(),
            if ext.is_empty() {
                String::new()
            } else {
                format!(".{ext}")
            },
        );
        if is_font(&want) {
            if self.fonts.is_none() {
                let names: Vec<String> = self
                    .taken
                    .values()
                    .filter(|n| is_font(n))
                    .cloned()
                    .collect();
                let list = names
                    .into_iter()
                    .filter_map(|n| match self.hashes.get(&n) {
                        Some(h) => Some((n, Content::Hash(h.clone()))),
                        None => self.remote.get(&n, MAX_FONT).map(|d| (n, Content::Data(d))),
                    })
                    .collect();
                self.fonts = Some(list);
            }
            let fonts = self.fonts.as_deref().unwrap_or_default();
            let mut hits: Vec<&String> = fonts
                .iter()
                .filter(|(n, d)| ext_of(n) == ext_of(&want) && d.is(data, &sha))
                .map(|(n, _)| n)
                .collect();
            hits.sort_by_key(|n| n.to_lowercase() != lc); // najpierw ta sama nazwa
                                                          // „nadpisz”: bliźniak pod inną nazwą nie zastępuje pliku, który użytkownik kazał podmienić
            if let Some(n) = hits.first().filter(|n| !replace || n.to_lowercase() == lc) {
                return Ok(if n.to_lowercase() == lc {
                    Placed::Same((*n).clone())
                } else {
                    Placed::Reused((*n).clone())
                });
            }
        }
        let mut target = want.clone();
        if let Some(cur) = self.taken.get(&lc).cloned() {
            if !is_font(&want) && self.same_remote(&cur, data, &sha) {
                return Ok(Placed::Same(cur));
            }
            if replace {
                let got = self.put(&cur, data, &sha)?;
                return Ok(Placed::Replaced(got));
            }
            // wcześniejsza kopia pod nazwą `nazwa_N.ext` (np. poprzednia wysyłka) – użyj jej zamiast kolejnej
            let mut i = 2;
            loop {
                let keep = 120usize.saturating_sub(ext.len() + i.to_string().len() + 1);
                let cand = format!("{}_{i}{ext}", &stem[..stem.len().min(keep)]);
                match self.taken.get(&cand.to_lowercase()).cloned() {
                    Some(n) => {
                        if !is_font(&want) && self.same_remote(&n, data, &sha) {
                            return Ok(Placed::Reused(n));
                        }
                    }
                    None => {
                        target = cand;
                        break;
                    }
                }
                i += 1;
            }
        }
        let got = self.put(&target, data, &sha)?;
        Ok(if got == from {
            Placed::New(got)
        } else {
            Placed::Renamed(got)
        })
    }

    /// Zapis na serwerze i zapamiętanie treści – kolejne sceny tej samej wysyłki widzą nowy plik.
    fn put(&mut self, name: &str, data: &[u8], sha: &str) -> Result<String, String> {
        let got = self.remote.put(name, data)?;
        self.taken.insert(got.to_lowercase(), got.clone());
        self.hashes.insert(got.clone(), sha.to_string());
        if is_font(&got) {
            if let Some(f) = self.fonts.as_mut() {
                f.retain(|(n, _)| *n != got);
                f.push((got.clone(), Content::Hash(sha.to_string())));
            }
        }
        Ok(got)
    }
}

/// Podmienia nazwy plików w scenie (jak `cgpack.renameAssets`): teksty równe nazwie i odnośniki `/assets/<nazwa>`.
/// Nazwy są bezpieczne (`safe_name`), więc w adresie wyglądają tak samo jak w tekście.
pub fn rename_assets(v: &mut Value, map: &HashMap<String, String>) {
    if map.is_empty() {
        return;
    }
    match v {
        Value::String(s) => {
            if let Some(n) = map.get(s.as_str()) {
                *s = n.clone();
            } else if s.contains("/assets/") {
                let mut out = String::with_capacity(s.len());
                let mut rest = s.as_str();
                while let Some(i) = rest.find("/assets/") {
                    out.push_str(&rest[..i + 8]);
                    rest = &rest[i + 8..];
                    let end = rest
                        .find(|c: char| {
                            matches!(c, '"' | '\'' | ')' | '?' | '#') || c.is_whitespace()
                        })
                        .unwrap_or(rest.len());
                    // jak `decodeURIComponent` w `cgpack.renameAssets`: `/assets/Moja%20Czcionka.ttf` to plik `Moja Czcionka.ttf`
                    match map
                        .get(&rest[..end])
                        .or_else(|| map.get(&percent_decode(&rest[..end])))
                    {
                        Some(n) => out.push_str(&crate::url_escape(n)), // jak `encodeURIComponent`; nazwy z `safe_name` bez zmian
                        None => out.push_str(&rest[..end]),
                    }
                    rest = &rest[end..];
                }
                out.push_str(rest);
                *s = out;
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rename_assets(x, map)),
        Value::Object(o) => o.values_mut().for_each(|x| rename_assets(x, map)),
        _ => {}
    }
}

/// `%XX` → bajty (UTF-8); niepoprawne sekwencje zostają bez zmian.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%' && i + 2 < b.len() {
            if let (Some(h), Some(l)) = (hex(b[i + 1]), hex(b[i + 2])) {
                out.push((h * 16 + l) as u8);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| s.to_string())
}

/// Wysyła zasoby wg reguł plików i scenę (z odnośnikami do plików na serwerze). `expect` – zapamiętana rewizja
/// na serwerze (konflikt → błąd zaczynający się od „konflikt”), `overwrite` – świadome nadpisanie bez sprawdzania rewizji.
pub fn send<R: Remote>(
    srv: &Server,
    placer: &mut Placer<R>,
    scene: &Value,
    assets: &[(String, Vec<u8>)],
    expect: Option<f64>,
    overwrite: bool,
) -> Result<Sent, String> {
    let id = scene["id"].as_str().ok_or("scena bez id")?;
    let (mut uploaded, mut skipped, mut renamed, mut replaced) = (vec![], vec![], vec![], vec![]);
    let mut map = HashMap::new();
    for (name, data) in assets {
        let p = placer.place(name, data)?;
        if p.name() != name {
            map.insert(name.clone(), p.name().to_string());
            renamed.push((name.clone(), p.name().to_string()));
        }
        match p {
            Placed::Same(n) | Placed::Reused(n) => skipped.push(n),
            Placed::New(n) | Placed::Renamed(n) => uploaded.push(n),
            Placed::Replaced(n) => replaced.push(n),
        }
    }
    let mut body = scene.clone();
    rename_assets(&mut body, &map);
    match (overwrite, expect) {
        (false, Some(rev)) => body["rev"] = json!(rev),
        _ => {
            if let Some(o) = body.as_object_mut() {
                o.remove("rev");
            }
        }
    }
    let text = body.to_string();
    let r = srv.call(
        "PUT",
        &format!("/api/scenes/{}", crate::url_escape(id)),
        Some(("application/json", text.as_bytes())),
        MAX_SHOW,
    )?;
    match r.status {
        200 => Ok(Sent {
            rev: r.json()?["rev"].as_f64().unwrap_or(0.0),
            uploaded,
            skipped,
            renamed,
            replaced,
        }),
        409 => Err(format!(
            "konflikt: scena zmieniona na serwerze ({})",
            r.error()
        )),
        _ => Err(r.error()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statuses() {
        let r = json!({ "id": "a", "rev": 3.0, "nodes": [1] });
        let other = json!({ "id": "a", "nodes": [2] });
        let same = json!({ "id": "a", "rev": 9.0, "nodes": [1] });
        assert_eq!(status(None, None, &other, false), "new");
        assert_eq!(status(None, Some(2.0), &other, false), "new");
        assert_eq!(status(None, None, &other, true), "name-taken");
        assert_eq!(status(Some(&r), Some(3.0), &other, false), "same");
        assert_eq!(status(Some(&r), Some(2.0), &other, false), "changed");
        assert_eq!(status(Some(&r), None, &other, false), "foreign");
        // ta sama treść (np. scena trafiła na serwer importem paczki) – bez „nadpisz”
        assert_eq!(status(Some(&r), None, &same, false), "same");
        assert_eq!(status(Some(&r), Some(1.0), &same, false), "same");
    }

    /// Wspólne wektory reguł plików z VizRS CG System (`tests/cgpack-placer.json`, kopia przez `tools/sync-cg.sh`).
    #[test]
    fn placer_vectors() {
        let v: Value = serde_json::from_str(include_str!("../tests/cgpack-placer.json")).unwrap();
        for c in v["cases"].as_array().unwrap() {
            let name = c["name"].as_str().unwrap();
            let files: Vec<(String, Vec<u8>)> = c["existing"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(n, d)| (n.clone(), d.as_str().unwrap().as_bytes().to_vec()))
                .collect();
            let srv = Fake(std::cell::RefCell::new(files.into_iter().collect()));
            let mut p = Placer::new(&srv, &srv.names());
            for st in c["steps"].as_array().unwrap() {
                if st["fresh"].as_bool() == Some(true) {
                    p = Placer::new(&srv, &srv.names());
                }
                let from = st["from"].as_str().unwrap();
                let got = p
                    .place(from, st["data"].as_str().unwrap().as_bytes())
                    .unwrap();
                let status = match &got {
                    Placed::Same(_) => "same",
                    Placed::Reused(_) => "reused",
                    Placed::New(_) => "new",
                    Placed::Renamed(_) => "renamed",
                    Placed::Replaced(_) => "replaced",
                };
                assert_eq!(
                    (status, got.name()),
                    (st["status"].as_str().unwrap(), st["name"].as_str().unwrap()),
                    "{name}: {from}"
                );
            }
            let now: HashMap<String, String> = srv
                .0
                .borrow()
                .iter()
                .map(|(n, d)| (n.clone(), String::from_utf8(d.clone()).unwrap()))
                .collect();
            let want: HashMap<String, String> = c["files"]
                .as_object()
                .unwrap()
                .iter()
                .map(|(n, d)| (n.clone(), d.as_str().unwrap().to_string()))
                .collect();
            assert_eq!(now, want, "{name}: stan assets");
        }
    }

    /// Atrapa serwera: katalog zasobów z regułą nazw serwera.
    struct Fake(std::cell::RefCell<HashMap<String, Vec<u8>>>);
    impl Fake {
        fn new(files: &[(&str, &[u8])]) -> Self {
            Fake(std::cell::RefCell::new(
                files
                    .iter()
                    .map(|(n, d)| (n.to_string(), d.to_vec()))
                    .collect(),
            ))
        }
        /// Lista jak ze starszego serwera (bez skrótów).
        fn names(&self) -> Vec<RemoteAsset> {
            let mut v: Vec<RemoteAsset> = self
                .0
                .borrow()
                .keys()
                .map(|n| RemoteAsset {
                    name: n.clone(),
                    sha256: None,
                })
                .collect();
            v.sort_by(|a, b| a.name.cmp(&b.name));
            v
        }
        /// Lista ze skrótami (CG System 26.12.10+).
        fn hashed(&self) -> Vec<RemoteAsset> {
            let mut v = self.names();
            for a in &mut v {
                a.sha256 = Some(vizrs_model::sha256::hex_of(&self.0.borrow()[&a.name]));
            }
            v
        }
    }
    impl Remote for Fake {
        fn get(&self, name: &str, max: usize) -> Option<Vec<u8>> {
            self.0
                .borrow()
                .get(name)
                .filter(|d| d.len() <= max)
                .cloned()
        }
        fn put(&self, name: &str, data: &[u8]) -> Result<String, String> {
            let n = crate::store::safe_name(name).ok_or("nazwa")?;
            self.0.borrow_mut().insert(n.clone(), data.to_vec());
            Ok(n)
        }
    }

    #[test]
    fn placer_rules() {
        let srv = Fake::new(&[("Oswald_Bold.woff2", b"FONT"), ("logo.png", b"IMG1")]);
        let mut p = Placer::new(&srv, &srv.names());
        // czcionka już na serwerze pod inną nazwą → istniejąca, nic nie wysłane
        assert_eq!(
            p.place("kopia.woff2", b"FONT").unwrap(),
            Placed::Reused("Oswald_Bold.woff2".into())
        );
        // ta sama nazwa i treść → pominięta
        assert_eq!(
            p.place("logo.png", b"IMG1").unwrap(),
            Placed::Same("logo.png".into())
        );
        // zajęta nazwa (też inną wielkością liter), inna treść → nowa nazwa, stary plik nietknięty
        assert_eq!(
            p.place("Logo.png", b"IMG2").unwrap(),
            Placed::Renamed("Logo_2.png".into())
        );
        assert_eq!(srv.get("logo.png", 99).unwrap(), b"IMG1");
        // ponowna wysyłka tej samej treści → wcześniejsza kopia, nie kolejna
        let mut p2 = Placer::new(&srv, &srv.names());
        assert_eq!(
            p2.place("logo.png", b"IMG2").unwrap(),
            Placed::Reused("Logo_2.png".into())
        );
        // inne rozszerzenie czcionki nie jest łączone
        assert_eq!(
            p2.place("Oswald_Bold.ttf", b"FONT").unwrap(),
            Placed::New("Oswald_Bold.ttf".into())
        );
        assert_eq!(srv.names().len(), 4);
    }

    /// Serwer ze skrótami: treść porównana bez pobierania; „nadpisz” zastępuje plik pod tą samą nazwą.
    #[test]
    fn placer_hashes_and_replace() {
        struct NoGet(Fake);
        impl Remote for NoGet {
            fn get(&self, name: &str, _: usize) -> Option<Vec<u8>> {
                panic!("pobieranie {name} mimo skrótów")
            }
            fn put(&self, name: &str, data: &[u8]) -> Result<String, String> {
                self.0.put(name, data)
            }
        }
        let srv = NoGet(Fake::new(&[
            ("a.woff2", b"FONT"),
            ("logo.png", b"IMG1"),
            ("b.ttf", b"TTF1"),
        ]));
        let mut p = Placer::new(&srv, &srv.0.hashed());
        assert_eq!(
            p.place("logo.png", b"IMG1").unwrap(),
            Placed::Same("logo.png".into())
        );
        assert_eq!(
            p.place("kopia.woff2", b"FONT").unwrap(),
            Placed::Reused("a.woff2".into())
        );
        assert_eq!(
            p.place("logo.png", b"IMG2").unwrap(),
            Placed::Renamed("logo_2.png".into())
        );
        let mut p =
            Placer::new(&srv, &srv.0.hashed()).replacing(&["logo.png".into(), "b.ttf".into()]);
        // „nadpisz” wygrywa z wcześniejszą kopią logo_2.png
        assert_eq!(
            p.place("logo.png", b"IMG2").unwrap(),
            Placed::Replaced("logo.png".into())
        );
        // druga scena z tym samym plikiem – już bez wysyłania
        assert_eq!(
            p.place("logo.png", b"IMG2").unwrap(),
            Placed::Same("logo.png".into())
        );
        assert_eq!(
            p.place("b.ttf", b"TTF2").unwrap(),
            Placed::Replaced("b.ttf".into())
        );
        assert_eq!(
            p.place("b.ttf", b"TTF2").unwrap(),
            Placed::Same("b.ttf".into())
        );
        assert_eq!(srv.0.get("logo.png", 99).unwrap(), b"IMG2");
        assert_eq!(srv.0.names().len(), 4);
    }

    #[test]
    fn changed_files_and_their_users() {
        let asset = |n: &str, d: Option<&[u8]>| RemoteAsset {
            name: n.into(),
            sha256: d.map(vizrs_model::sha256::hex_of),
        };
        let show = json!({
            "scenes": [
                { "id": "s1", "name": "Wysyłana", "nodes": [{ "props": { "src": "logo.png" } }] },
                { "id": "s2", "name": "Inna", "nodes": [{ "props": { "text": "url(/assets/logo.png)" } }] },
                { "id": "s3", "name": "Bez pliku", "nodes": [{ "props": { "src": "logo.png.jpg" } }] },
            ],
            "pages": [{ "number": "1001", "scene": "s3", "values": { "foto": "logo.png" } }],
        });
        let local = |d: &[u8]| vec![("logo.png".to_string(), vizrs_model::sha256::hex_of(d))];
        let remote = [asset("logo.png", Some(b"IMG1"))];
        assert_eq!(
            changed_assets(&local(b"IMG2"), &remote, &show, &["s1"]),
            vec![json!({ "name": "logo.png", "scenes": ["Inna"], "pages": ["1001"] })]
        );
        assert!(changed_assets(&local(b"IMG1"), &remote, &show, &["s1"]).is_empty());
        // starszy serwer bez skrótów i plik, którego na serwerze nie ma
        assert!(
            changed_assets(&local(b"IMG2"), &[asset("logo.png", None)], &show, &["s1"]).is_empty()
        );
        assert!(changed_assets(&local(b"IMG2"), &[], &show, &["s1"]).is_empty());
    }

    #[test]
    fn rename_in_scene() {
        let mut s = json!({ "nodes": [{ "props": { "font": "a.ttf", "text": "url(/assets/a.ttf) /assets/a.ttfx" } }], "packAssets": ["a.ttf"] });
        let map = HashMap::from([("a.ttf".to_string(), "b.ttf".to_string())]);
        rename_assets(&mut s, &map);
        assert_eq!(s["nodes"][0]["props"]["font"], "b.ttf");
        assert_eq!(
            s["nodes"][0]["props"]["text"],
            "url(/assets/b.ttf) /assets/a.ttfx"
        );
        assert_eq!(s["packAssets"][0], "b.ttf");
        // odnośnik zakodowany jak w adresie (`encodeURIComponent`) – jak `cgpack.renameAssets`
        let mut t = json!({ "text": "url(/assets/Moja%20Czcionka.ttf)" });
        let map = HashMap::from([(
            "Moja Czcionka.ttf".to_string(),
            "Moja_Czcionka.ttf".to_string(),
        )]);
        rename_assets(&mut t, &map);
        assert_eq!(t["text"], "url(/assets/Moja_Czcionka.ttf)");
        assert_eq!(percent_decode("a%2"), "a%2");
        assert_eq!(percent_decode("%C5%81"), "Ł");
    }
}
