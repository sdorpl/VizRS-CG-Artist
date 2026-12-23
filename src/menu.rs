//! Menu okna Artist: komendy strony (`PAGE_CMDS`) ze skrótami w zapisie systemu, budowa i odświeżanie menu, akcje.

use super::*;

/// Komendy menu wysyłane do strony (`__vizrsCmd`): akcja, etykieta, skrót. Skróty obsługuje strona (akcelerator
/// menu przechwyciłby je też w polach tekstowych), więc menu tylko je pokazuje – w sposób danego systemu (`shortcut_label`).
pub(crate) const PAGE_CMDS: &[(&str, &str, &str)] = &[
    ("new", "Nowa scena", ""),
    ("save", "Zapisz", "Ctrl+S"),
    ("export", "Eksportuj scenę (.cgpack)…", ""),
    ("pack", "Paczka .cgpack…", ""),
    ("deploy", "Wyślij na serwer…", ""),
    ("backups", "Kopie zapasowe…", ""),
    ("legacy", "Importuj sceny z serwera na tym komputerze…", ""),
    ("undo", "Cofnij", "Ctrl+Z"),
    ("redo", "Ponów", "Ctrl+Y"),
    ("dup", "Duplikuj", "Ctrl+D"),
    ("del", "Usuń", "Delete"),
    ("fit", "Dopasuj kanwę", "Shift+1"),
    ("z100", "Kanwa 100%", "Shift+2"),
    ("zsel", "Kanwa do zaznaczenia", "Shift+3"),
    ("panelL", "Panel drzewa", "Ctrl+1"),
    ("panelR", "Panel właściwości", "Ctrl+2"),
    ("panelT", "Oś czasu", "Ctrl+3"),
    ("canvasOnly", "Tylko kanwa", "Tab"),
    ("nativeCheck", "Znaczki „Pójdzie natywnie?”", ""),
    ("play", "Odtwórz / zatrzymaj", "Spacja"),
    ("marker", "Dodaj marker", "M"),
];

/// Skrót w etykiecie menu tak, jak pokazuje go system: Windows – w kolumnie skrótów (tabulator, jak w Win32),
/// macOS – symbolami (⌘ ⇧ ⌫), Linux – w nawiasie.
pub(crate) fn shortcut_label(label: &str, keys: &str) -> String {
    if keys.is_empty() {
        return label.to_string();
    }
    if cfg!(target_os = "windows") {
        format!("{label}\t{keys}")
    } else if cfg!(target_os = "macos") {
        let k = keys
            .replace("Ctrl+", "⌘")
            .replace("Shift+", "⇧")
            .replace("Delete", "⌫");
        format!("{label}   {k}")
    } else {
        format!("{label} ({keys})")
    }
}

/// Podmenu „Język”: Auto (język systemu) i języki okna; zaznaczony bieżący wybór (lang.rs).
fn lang_menu(app: &AppHandle) -> tauri::Result<Submenu<tauri::Wry>> {
    let auto = lang::is_auto();
    let mut items = vec![CheckMenuItem::with_id(
        app,
        "lang:auto",
        format!("Auto · {}", lang::name(lang::detected())),
        true,
        auto,
        None::<&str>,
    )?];
    for l in lang::langs() {
        items.push(CheckMenuItem::with_id(
            app,
            format!("lang:{l}"),
            lang::name(l),
            true,
            !auto && lang::code() == l,
            None::<&str>,
        )?);
    }
    let refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> = items
        .iter()
        .map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>)
        .collect();
    Submenu::with_items(app, format!("{} · Language", lang::t("Język")), true, &refs)
}

/// Wybór w menu „Język”: zapis, nowe menu, strony w nowym języku (niezapisane sceny – strona pyta sama,
/// `beforeunload`; kopia robocza i tak zostaje).
fn choose_lang(app: &AppHandle, choice: &str) {
    if let Err(e) = lang::choose(choice) {
        return error(app, &e);
    }
    if let Ok(m) = build_menu(app) {
        let _ = app.set_menu(m);
    }
    sync_menu(app);
    let v = if lang::is_auto() {
        "auto"
    } else {
        lang::code()
    };
    for w in app.webview_windows().values() {
        let _ = w.eval(format!(
            "window.VizRSI18n ? window.VizRSI18n.set({}) : location.reload()",
            serde_json::Value::from(v)
        ));
    }
}

pub(crate) fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    type Item = dyn tauri::menu::IsMenuItem<tauri::Wry>;
    let mac = cfg!(target_os = "macos");
    let item = |id: &str, label: &str, accel: Option<&str>| {
        MenuItem::with_id(app, id, lang::t(label), true, accel)
    };
    let cmd = |id: &str| -> tauri::Result<MenuItem<tauri::Wry>> {
        let (label, keys) = PAGE_CMDS
            .iter()
            .find(|(i, ..)| *i == id)
            .map(|(_, l, k)| (*l, *k))
            .unwrap_or((id, ""));
        MenuItem::with_id(
            app,
            format!("page:{id}"),
            shortcut_label(&lang::t(label), &lang::t(keys)),
            true,
            None::<&str>,
        )
    };
    let sep = || PredefinedMenuItem::separator(app);
    let about_meta = AboutMetadata {
        name: Some("VizRS CG Artist".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        // treść jak w pozostałych aplikacjach pakietu (sdorpl/VizRS ZASADY.md Z14)
        comments: Some(format!(
            "{}\n{}\n{}\n\n{}",
            lang::t("Edytor grafik i animacji VizRS"),
            lang::tf(
                "Moduły rysowania: VizRS CG System {v}",
                &[("v", web::cg_version())]
            ),
            lang::tf(
                "Dane: {d}",
                &[("d", &state(app).data.display().to_string())]
            ),
            lang::t("© VizRS · licencja MIT, składniki zewnętrzne: THIRD-PARTY.md")
        )),
        copyright: Some("© VizRS".into()),
        license: Some("MIT".into()),
        website: Some(RELEASES.into()),
        website_label: Some(lang::t("Wydania na GitHubie")),
        icon: app.default_window_icon().cloned(),
        ..Default::default()
    };
    // macOS: „O programie” i „Zakończ” są w menu aplikacji; Windows/Linux – w Pomocy i w Pliku.
    // Zakończ to własna pozycja (nie systemowa), żeby niezapisane sceny dostały pytanie.
    let about = PredefinedMenuItem::about(
        app,
        Some(&lang::t(if mac {
            "O programie VizRS CG Artist"
        } else {
            "O programie"
        })),
        Some(about_meta),
    )?;
    // Windows zamyka program Alt+F4 (system); Ctrl+Q to zwyczaj Linuksa, Cmd+Q – macOS
    let quit_accel = if cfg!(target_os = "windows") {
        None
    } else {
        Some("CmdOrCtrl+Q")
    };
    let quit = item(
        "quit",
        if mac {
            "Zakończ VizRS CG Artist"
        } else {
            "Zakończ"
        },
        quit_accel,
    )?;

    let (new, save, import, export, pack, deploy) = (
        cmd("new")?,
        cmd("save")?,
        item("import", "Importuj…", Some("CmdOrCtrl+O"))?,
        cmd("export")?,
        cmd("pack")?,
        cmd("deploy")?,
    );
    let (backups, legacy) = (cmd("backups")?, cmd("legacy")?);
    let connect = item("connect", "Połącz z serwerem…", Some("CmdOrCtrl+Shift+K"))?;
    let new_window = item("new-window", "Nowe okno", Some("CmdOrCtrl+Shift+N"))?;
    let close = item("close", "Zamknij okno", Some("CmdOrCtrl+W"))?;
    let (s1, s2, s3, s4) = (sep()?, sep()?, sep()?, sep()?);
    let mut file: Vec<&Item> = vec![
        &new_window,
        &new,
        &s1,
        &import,
        &legacy,
        &s2,
        &save,
        &export,
        &pack,
        &deploy,
        &backups,
        &s3,
        &connect,
        &s4,
        &close,
    ];
    let s_quit = sep()?;
    if !mac {
        file.extend([&s_quit as &Item, &quit]);
    }

    let (undo, redo, dup, del) = (cmd("undo")?, cmd("redo")?, cmd("dup")?, cmd("del")?);
    let s5 = sep()?;
    let mut edit: Vec<&Item> = vec![&undo, &redo, &s5, &dup, &del];
    // macOS: schowek w Edycji (standard systemu; działa w polach tekstowych strony)
    let (cut, copy, paste, all, s_clip) = (
        PredefinedMenuItem::cut(app, Some(lang::t("Wytnij").as_str()))?,
        PredefinedMenuItem::copy(app, Some(lang::t("Kopiuj").as_str()))?,
        PredefinedMenuItem::paste(app, Some(lang::t("Wklej").as_str()))?,
        PredefinedMenuItem::select_all(app, Some(lang::t("Zaznacz wszystko").as_str()))?,
        sep()?,
    );
    if mac {
        edit.splice(2..2, [&s_clip as &Item, &cut, &copy, &paste, &all]);
    }

    let (fit, z100, zsel) = (cmd("fit")?, cmd("z100")?, cmd("zsel")?);
    let (p_l, p_r, p_t, p_all) = (
        cmd("panelL")?,
        cmd("panelR")?,
        cmd("panelT")?,
        cmd("canvasOnly")?,
    );
    let native_check = cmd("nativeCheck")?;
    let reload = item("reload", "Wczytaj ponownie", Some("F5"))?;
    let full = item("fullscreen", "Pełny ekran", Some("F11"))?;
    let zin = item("zoom-in", "Powiększ interfejs", Some("CmdOrCtrl+="))?;
    let zout = item("zoom-out", "Pomniejsz interfejs", Some("CmdOrCtrl+-"))?;
    let z0 = item("zoom-reset", "Interfejs 100%", Some("CmdOrCtrl+0"))?;
    let dev = item(
        "devtools",
        "Narzędzia deweloperskie",
        Some("CmdOrCtrl+Shift+I"),
    )?;
    let (s5, s6, s7, s8) = (sep()?, sep()?, sep()?, sep()?);
    let language = lang_menu(app)?;
    let s_lang = sep()?;
    let mut view: Vec<&Item> = vec![
        &fit,
        &z100,
        &zsel,
        &s5,
        &p_l,
        &p_r,
        &p_t,
        &p_all,
        &native_check,
        &s6,
        &zin,
        &zout,
        &z0,
        &s7,
        &language,
        &s_lang,
        &reload,
    ];
    // macOS: pełny ekran jest w menu Okno (systemowy, ⌃⌘F)
    if !mac {
        view.push(&full);
    }
    if devtools_enabled() {
        view.extend([&s8 as &Item, &dev]);
    }

    let (play, marker) = (cmd("play")?, cmd("marker")?);
    let logs = item("logs", "Pokaż logi", None)?;
    let data_dir = item("data-dir", "Otwórz katalog danych", None)?;
    let updates = item("updates", "Sprawdź aktualizacje", None)?;
    let (s9, s10) = (sep()?, sep()?);
    let mut help: Vec<&Item> = vec![&logs, &data_dir, &s9, &updates];
    if !mac {
        help.extend([&s10 as &Item, &about]);
    }

    // „&” – mnemonik (Alt+litera) na Windows i Linuksie; macOS go pomija
    let help_menu = Submenu::with_items(app, lang::t("Pomo&c"), true, &help)?;
    #[allow(unused_mut)]
    let mut subs = vec![
        Submenu::with_items(app, lang::t("&Plik"), true, &file)?,
        Submenu::with_items(app, lang::t("&Edycja"), true, &edit)?,
        Submenu::with_items(app, lang::t("&Widok"), true, &view)?,
        Submenu::with_items(app, lang::t("&Scena"), true, &[&play as &Item, &marker])?,
    ];
    #[cfg(target_os = "macos")]
    {
        let app_menu = Submenu::with_items(
            app,
            "VizRS CG Artist",
            true,
            &[
                &about as &Item,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::services(app, Some(lang::t("Usługi").as_str()))?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::hide(app, Some(lang::t("Ukryj VizRS CG Artist").as_str()))?,
                &PredefinedMenuItem::hide_others(app, Some(lang::t("Ukryj pozostałe").as_str()))?,
                &PredefinedMenuItem::show_all(app, Some(lang::t("Pokaż wszystkie").as_str()))?,
                &PredefinedMenuItem::separator(app)?,
                &quit,
            ],
        )?;
        let window_menu = Submenu::with_items(
            app,
            lang::t("Okno"),
            true,
            &[
                &PredefinedMenuItem::minimize(app, Some(lang::t("Minimalizuj").as_str()))? as &Item,
                &PredefinedMenuItem::maximize(app, Some(lang::t("Powiększ").as_str()))?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::fullscreen(app, Some(lang::t("Pełny ekran").as_str()))?,
                &PredefinedMenuItem::separator(app)?,
                &PredefinedMenuItem::bring_all_to_front(
                    app,
                    Some(lang::t("Wszystkie na wierzch").as_str()),
                )?,
            ],
        )?;
        window_menu.set_as_windows_menu_for_nsapp()?;
        help_menu.set_as_help_menu_for_nsapp()?;
        subs.insert(0, app_menu);
        subs.push(window_menu);
    }
    subs.push(help_menu);
    {
        let mut a = state(app);
        a.undo_item = Some(undo.clone());
        a.redo_item = Some(redo.clone());
    }
    let refs: Vec<&Item> = subs.iter().map(|s| s as &Item).collect();
    Menu::with_items(app, &refs)
}

/// Cofnij / Ponów zgodnie ze stanem aktywnego okna Artist.
pub(crate) fn sync_menu(app: &AppHandle) {
    let a = state(app);
    let w = a.target_label().and_then(|l| a.wins.get(&l));
    let (u, r) = w.map(|w| (w.undo, w.redo)).unwrap_or((false, false));
    if let Some(i) = &a.undo_item {
        let _ = i.set_enabled(u);
    }
    if let Some(i) = &a.redo_item {
        let _ = i.set_enabled(r);
    }
}

pub(crate) fn on_menu(app: &AppHandle, id: &str) {
    if let Some(l) = id.strip_prefix("lang:") {
        return choose_lang(app, l);
    }
    let target = state(app).target_label();
    if let Some(cmd) = id.strip_prefix("page:") {
        if let Some(l) = target {
            eval_in(
                app,
                &l,
                &format!("window.__vizrsCmd && window.__vizrsCmd('{cmd}')"),
            );
        }
        return;
    }
    let win = target.as_deref().and_then(|l| app.get_webview_window(l));
    let zoom = |f: fn(f64) -> f64| {
        let (Some(l), Some(w)) = (target.as_deref(), win.as_ref()) else {
            return;
        };
        let z = {
            let mut a = state(app);
            let Some(st) = a.wins.get_mut(l) else { return };
            st.zoom = f(st.zoom).clamp(0.3, 3.0);
            st.zoom
        };
        let _ = w.set_zoom(z);
        let _ = w.eval(zoom_js(z));
    };
    match id {
        "new-window" => spawn_instance(app, &[]),
        "connect" => open_connect(app),
        "import" => {
            let app2 = app.clone();
            app.dialog()
                .file()
                .set_title(lang::t("Importuj"))
                .add_filter(
                    lang::t("Paczka, scena, obraz, czcionka"),
                    &[
                        "cgpack", "json", "png", "jpg", "jpeg", "webp", "gif", "svg", "mp4",
                        "webm", "ttf", "otf", "woff", "woff2",
                    ],
                )
                .pick_file(move |f| {
                    if let Some(p) = f.and_then(|f| f.into_path().ok()) {
                        open_file(&app2, p);
                    }
                });
        }
        "close" => {
            if let Some(w) = win {
                let _ = w.close();
            }
        }
        "quit" => {
            state(app).quitting = true;
            quit_step(app);
        }
        "zoom-in" => zoom(|z| z * 1.1),
        "zoom-out" => zoom(|z| z / 1.1),
        "zoom-reset" => zoom(|_| 1.0),
        "reload" => {
            // wczytanie strony od nowa porzuca niezapisane zmiany – najpierw systemowe pytanie
            let dirty = target
                .as_deref()
                .and_then(|l| state(app).wins.get(l).map(|w| w.dirty))
                .unwrap_or(false);
            let Some(w) = win else { return };
            if !dirty {
                let _ = w.eval("location.reload()");
                return;
            }
            app.dialog()
                .message(lang::t("Niezapisane zmiany sceny zostaną utracone."))
                .title(lang::t("Wczytać scenę ponownie?"))
                .kind(MessageDialogKind::Warning)
                .buttons(MessageDialogButtons::OkCancelCustom(
                    lang::t("Wczytaj ponownie"),
                    lang::t("Anuluj"),
                ))
                .parent(&w)
                .show_with_result(move |r| {
                    if r == MessageDialogResult::Custom(lang::t("Wczytaj ponownie"))
                        || r == MessageDialogResult::Ok
                    {
                        let _ = w.eval("location.reload()");
                    }
                });
        }
        "fullscreen" => {
            if let Some(w) = win {
                let _ = w.set_fullscreen(!w.is_fullscreen().unwrap_or(false));
            }
        }
        "devtools" => {
            if let Some(w) = win {
                w.open_devtools();
            }
        }
        "logs" => open_external(&paths::state_dir().to_string_lossy()),
        "data-dir" => {
            let d = state(app).data.clone();
            std::fs::create_dir_all(&d).ok();
            open_external(&std::fs::canonicalize(&d).unwrap_or(d).to_string_lossy());
        }
        "updates" => open_external(RELEASES),
        _ => {}
    }
}
