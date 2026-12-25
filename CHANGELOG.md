# VizRS CG Artist – changelog

Entries up to 26.12.4 are in Polish.

## Unreleased

## 26.12.14 (2026-12-25)

- **Built with VizRS CG System 26.12.13:** the same drawing code and scene model as the current server; no changes in how the editor works. The "will it go native?" answers are the same.

## 26.12.13 (2026-12-24)

- **"Will it go native?" follows VizRS CG System 26.12.11:** 3D flips, text effects, attention loops, background effects, glitch, RGB split and animated WebP now count as native. The answer matches a channel running VizRS CG Playout 26.12.11 or newer; an older one still draws such scenes with Chromium.

## 26.12.12 (2026-12-23)

- **Backups can be restored in the window (File → Backups…):** the window has always kept 20 copies of the local show; now they are listed with date and scene count and one click restores them. The current state is saved to a new copy first, and a window holding a newer scene gets a conflict instead of silently overwriting the restored one.
- **Sending a changed file under the same name:** "Send to server" lists files whose content on the server differs (e.g. a new logo), with the other scenes and pages that use them. "Overwrite" replaces the file in place; without it the file goes up under a new name as before. Requires VizRS CG System 26.12.10 on the server; with an older server nothing changes.
- **Save a server without connecting:** the "Connect to server" window has "Save without connecting", enough to send scenes from local work.
- **Import scenes from the server on this computer (File menu):** brings scenes made earlier in Artist on a local `vizrs` server into the window, with their graphics and fonts, through the usual import plan. The server's data is only read.
- **Continuous motion marker (CG System PLAN-lekkie-output L5):** scenes that keep moving while on air (blink, loop, background effect, crawling ticker, video) get "↻" in the scene list, a note on the "Will it go native?" pill and a list of the elements in its dialog – they make the channel redraw every frame.
- **Flatpak package** (`pl.vizrs.CgArtist`, GNOME runtime from Flathub) next to AppImage, `.deb` and `.rpm`. Its data lives in `~/.var/app/pl.vizrs.CgArtist/`.
- **Security:** `serde_json` 1.0.157 – fixes RUSTSEC-2026-0649 and RUSTSEC-2026-0650 (stack overflow when parsing deeply nested JSON); the dependency audit is green again.
- **Release of the 26.12.11 changes** (below). The `v26.12.11` tag stayed without a release: GitHub did not provide a macOS arm64 runner, so `release.yml` stopped before publishing.
- **Weekly release check:** `tools/check-release.sh` (shared by the suite, run by `audit.yml`) fails when the newest version tag has no published GitHub release.

## 26.12.11 (2026-12-07, tag without a release – contents released in 26.12.12)

- **"Will it go native?" check (plan PLAN-kanal-natywny, KN2):** `POST /api/native` in the window (local store and server proxy) tells for a scene or the whole show which scenes the VizRS CG Playout channel draws with the native renderer and which go through Chromium, and why (node, kind, motion part, name) – the same check as `vizrs-render check`, from `vizrs-model`. Font families come from the server's `/api/fonts` when working on a server, otherwise from the fonts built into the window. Requires VizRS CG System 26.12.9 (`vizrs-model` tag).
- **"Will it go native?" in the editor (KN3):** a status-bar pill for the open scene ("native" or "Chromium (n)"), a "▲ Chromium (n)" mark in the scene list and a dialog with the reasons for this scene and the whole show ("n/m scenes native") – clicking a reason selects the element, in another scene after opening it. Recomputed when a scene is opened or saved; View → "Will it go native?" badges turns it off.
- **Timeline alert when OUT cannot play:** when the scene has animation (Motion presets or keyframes) but no stop point before its end, a warning pill next to the scene length says the OUT animation will not play (or that the last stop sits at the end of the scene). Clicking it places a stop point after the entrance and fits the scene length to the exit, like "Fit stop and length" in the Motion tab; for keyframe-only scenes it explains how to add a stop.

## 26.12.10 (2026-12-06)

- **UI consistency gate in CI (sdorpl/VizRS PLAN-ui U7):** `tools/ui-gate.mjs` from VizRS CG System checks that the editor's styles leave the look of core components to `vizrs-ui.css`; control-field pills are now the core `.pill.info`, docked panels and the anchor grid are documented exceptions.

- **Shared toast and context menu (sdorpl/VizRS PLAN-ui U5):** editor messages use the suite's `toast.js` (a hidden message no longer sits over the timeline) and the canvas, tree and timeline menus open through `menu.js` (one menu at a time, kept inside the window, closed by a click elsewhere, Esc or leaving the window). Modules and `vizrs-ui.css` from VizRS CG System 26.12.8 (broadcast command buttons `button.cmd` in the core).

## 26.12.9 (2026-12-06)

- **Shared suite components instead of local controls (sdorpl/VizRS PLAN-ui U4):** the context menu of the canvas, tree and timeline is the core `.ctxmenu`, the Properties / Motion / Data tabs are a `.seg-group`, the view tools above the canvas are a `.tb` toolbar, section headings in the guides, background and reference pop-ups are `.sec`; the editor's own copies of those rules are gone. In the browser, questions and name prompts use the suite's dialogs (`dialogs.js`) instead of the browser's `alert` / `confirm` / `prompt`; the window keeps system dialogs. Modules, `vizrs-ui.css` and `i18n.js` from VizRS CG System 26.12.7, including the ticker editor asking through the suite dialogs and fully translated, and translated hints of multi-line fields.

- **Animation preset library – the exit plays at OUT:** a preset now keeps entrance keyframes (inserted from the current time) apart from exit keyframes (inserted from the target scene's last stop point), so the exit no longer plays right after the entrance or past the end of a scene with a different hold time. Saving also takes the node's Motion tab presets (IN/OUT, text effects, loop; without "after node"). Applying adds a stop point after the entrance when the scene has none and extends the scene to fit the exit. Older presets apply as before.

## 26.12.8 (2026-12-04)

- **Consistent suite UI (sdorpl/VizRS PLAN-ui U1, U3):** the Inter UI font from VizRS CG System's `vizrs-ui.css`; the top bar in one row with the Artist icon as the logo, the connection status pill moved from the status bar next to the scene list, action buttons without a frame until hovered (the scene label is now the list's tooltip). `vizrs-ui.css` from VizRS CG System 26.12.5.

## 26.12.7 (2026-12-03)

- **Own app icon:** a motion curve with keyframes ◆ in a selection frame above the stylised **VizRS** wordmark (window and packages), from the suite icon family; 16–24 px – the sign alone. Source: `icons/icon.svg`.

## 26.12.6 (2026-12-03)

- **Keyframe management on the timeline.** Select all keyframes of the scene with **◆◆** in the timeline header or **Ctrl+A** on the timeline; double-click a row name to select all keyframes of that property (key row) or element (element row), Ctrl adds to the selection; Shift+drag box selection also starts on element rows, Ctrl adds. With several keyframes selected the key bar shows their count, sets the curve for all of them and deletes them; a click without dragging on a key from a larger selection narrows it to that key. **✕◆** deletes all keyframes of the scene after two confirmations (animation presets stay, Ctrl+Z restores). Delete now also removes a box selection without a primary key.
- **Keyframe editing like in After Effects / Blender.** ←/→ on the timeline move the selected keyframes by one frame (25 fps – the channel frame rate; Shift – 10 frames), within the scene. Dragged keyframes snap to the playhead, stop points, markers, scene start/end and other keyframes (pink line; Ctrl – no snapping). Alt+drag of the first or last selected keyframe stretches the selection in time around the opposite end. **⇄** time-reverses the selected keyframes (segment curves follow, in ↔ out). **Δ val.** offsets the value of all selected keyframes of one numeric property. Right-click a key row: select keyframes, delete the property's keyframes, delete the element's keyframes (one confirmation). **⏺ Auto-key** (red when on, remembered per window): every change of an animatable property creates a keyframe at the current time, also the first one of a property.
- **Delete on the timeline no longer deletes the element** when no keyframe is selected – it shows a hint instead.
- **English UI: timeline, key panels, Motion tab, menus, dialogs and status bar hints are translated.** Texts in templates nested in `${…}`, upper-case labels, `data-hint` attributes, property labels from `renderer.js` and motion labels from `motion.js` were invisible to the translation extractor; the extractor from VizRS CG System (synced, see its changelog) now reads them and the gate checks `renderer.js` and `motion.js`. User names in tooltips are pattern placeholders; element, scene, field, marker and preset names, the canvas and reference scenes are `translate="no"`, so dictionary words never replace graphics text or names. In the browser, confirmation dialogs translate the title and the message separately. A faded-out toast no longer blocks clicks on the timeline below it.
- **Deleting keyframes no longer corrupts the animation.** Clicking a key on the timeline left keyboard focus in the last edited field (e.g. X in the properties panel), so Delete / Backspace erased characters there and committing the field overwrote the selected key's value instead of deleting the key. The timeline now commits and leaves the focused field before handling the click. The trash button in the key panel also deletes the key when the click lands on its icon. E2E test in `tests/e2e/editor.js`.

## 26.12.5 (2026-12-03)

- **English is the default documentation language.** `README.md` is the English source and `README.pl.md` its Polish translation. Commits and this changelog are in English from now on; developer documentation stays in Polish.
- **Consistent suite look (sdorpl/VizRS ZASADY.md Z14):** the editor's own styles use `vizrs-ui.css` tokens instead of near-token hard-coded colors and the undefined `--fg` / `--warn` variables (canvas tool and timeline colors stay); `pack-ui.js` and `color-picker.js` from VizRS CG System 4629075. Help → About also shows © VizRS and the MIT license with `THIRD-PARTY.md`, like the other suite apps.
- **Suite rules:** `tools/check-en.sh` replaced by the language-neutral `tools/check-translations.sh`; `tools/check-docs.sh` expects a `## Unreleased` section.

## 26.12.4 – 2026-12-02

- **Wydanie osobnych, niezależnych okien (zmiany z 26.12.3 niżej).** Znacznik `v26.12.3` został bez wydania: test dymny sprawdzał blokadę katalogu danych od razu po zamknięciu okna, a zwalnia ją teraz magazyn (osobny proces) chwilę po ostatnim oknie.

## 26.12.3 – 2026-12-02 (bez wydania – zawartość w 26.12.4)

- **Każde okno to osobna instancja z własnym trybem pracy** – np. okno 1 pracuje lokalnie, okno 2 na serwerze. Plik → Nowe okno i kolejne uruchomienie programu otwierają nową instancję (osobny proces, `--instance`); Połącz z serwerem przełącza tylko swoje okno. **Kilka niezależnych okien lokalnych na tym samym katalogu danych:** magazyn działa w osobnym procesie bez okna (`--store-daemon`, jeden zapisujący na `show.json`), każde okno łączy się z nim jak z serwerem; zamknięcie jednego okna nie rusza pozostałych, magazyn kończy pracę po ostatnim oknie. Blokady scen jak w serwerze (scena otwarta w innym oknie – komunikat). Katalog trzymany przez inny program albo inny błąd pracy lokalnej – okno „Połącz z serwerem” z powodem (dawniej błąd przy starcie kończył program). Plik do importu (skojarzenie `.cgpack`) dalej trafia do działającego okna. **Schowek elementów wspólny dla instancji** (`/native/clip`, plik w katalogu stanu) – kopiowanie z okna lokalnego do okna serwera. DOKUMENTACJA §2, §3, §7, §12.

## 26.12.2 – 2026-12-02

- **Kopiowanie elementów i grup między scenami – pełniejsze.** Schowek elementów (Ctrl+C / X / V) zabiera opis użytych pól (`fieldMeta`: etykieta, typ, opcje wariantu), więc wklejone do innej sceny pola i warianty „pokaż, gdy” działają bez ponownego opisywania; opis pola, który scena docelowa już ma, zostaje jej. Menu kontekstowe (kopiuj, wytnij, wklej, grupuj…) także pod prawym klikiem na wierszu drzewa. DOKUMENTACJA §4.

## 26.12.1 – 2026-12-02

- **Aktualizacja AppImage przez menedżery AppImage (Gear Lever, AppImageUpdate) i VizRS AppManagera.** AppImage edytora ma w sekcji `.upd_info` informację o aktualizacji `gh-releases-zsync|sdorpl|VizRS-CG-Artist|latest|VizRS.CG.Artist_*_amd64.AppImage.zsync`, a wydanie – plik `.zsync` obok (pełna suma pliku, po której menedżer rozpoznaje nową wersję). Wpisuje ją `tools/appimage-update-info.sh` (kopia z VizRS CG System przez `tools/sync-cg.sh`) przed liczeniem `SHA256SUMS.txt`. Ten sam mechanizm czyta VizRS AppManager i aktualizuje taki AppImage na miejscu (sdorpl/VizRS `STYKI.md` §10).
- **Instrukcje po angielsku:** przekład README i instrukcji użytkownika (`README.en.md`) z przełącznikiem języka w pierwszym wierszu; GitHub domyślnie pokazuje polski. Bramka `tools/check-en.sh` (w `tools/check-docs.sh`) zatrzymuje zmianę polskiego źródła bez przekładu (zasada pakietu Z11).
- **VizRS CG Artist na macOS Intel.** Wydanie zawiera obok `VizRS.CG.Artist_<wersja>_aarch64.dmg` (Apple Silicon) obraz `…_x64.dmg` dla Maców z procesorem Intel (macOS 11+, bez podpisu Apple). Budowa i test dymny na natywnym runnerze `macos-15-intel` (CI, job `build`).

## 26.11.16 – 2026-11-29

- **Wydanie wielojęzycznego edytora (zmiany z 26.11.15 niżej).** Znacznik `v26.11.15` został bez wydania: testy okna i edytora sprawdzają polskie napisy, a runnery CI mają system po angielsku. Testy wymuszają teraz polski (przeglądarka `locale: pl-PL`, okna `VIZRS_LANG=pl`). Moduły strony i okna z VizRS CG System 26.11.19.

## 26.11.15 – 2026-11-29 (bez wydania – zawartość w 26.11.16)

- **Wielojęzyczny interfejs (sdorpl/VizRS PLAN-i18n I4).** Edytor jest po polsku albo po angielsku: w oknie język wybiera menu **Widok → Język · Language** („Auto” = język systemu; wybór w pliku `lang` katalogu konfiguracji pakietu, wspólny dla okien pakietu; `VIZRS_LANG`), okno przekazuje go stronie. Menu, okno połączenia, pytania strony i okna dialogowe w języku okna. Polski zostaje językiem źródłowym. Słownik `web/i18n-en.js`; z VizRS CG System (`tools/sync-cg.sh`) dochodzą `web/i18n.js`, `src/lang.rs` i `tools/i18n-extract.mjs`; bramka `tools/i18n-check.sh` w CI. Wymaga plików VizRS CG System 26.11.19 tylko do synchronizacji – działa z każdą wersją serwera `vizrs`.
- **Zasady pakietu (Z11):** UI jest wielojęzyczne – nowy tekst UI wchodzi z przekładem w każdym słowniku `i18n-<kod>.js`.
- **Wydanie: `SHA256SUMS.txt` z nazwami plików z wydania.** Paczki z bundlera Tauri mają spacje w nazwach („VizRS CG Artist_…”), a GitHub zapisuje je z kropkami – sumy liczone przed wgraniem nie pasowały do plików (VizRS AppManager nie mógł sprawdzić paczek, `sha256sum -c` też nie). Pliki dostają nazwy z kropkami przed liczeniem sum.

## 26.11.14 – 2026-11-29

- **Okno VizRS CG Artist na Tauri 2.13** (z 2.12.5; plan pakietu PLAN-gtk4 K0): `wry` 0.58, `gtk` 0.19, `glib` 0.22, `webkit2gtk` 3 (bezpośrednia zależność "2.0" → "3", bez zmian w kodzie). `cargo audit` bez ostrzeżenia *unsound* `glib` 0.18 (RUSTSEC-2024-0429) i bez `proc-macro-error`. `tauri-plugin-dialog` tymczasowo z gita (`[patch.crates-io]`, PR tauri-apps/plugins-workspace#3779 z `rfd` 0.18 – wydana wtyczka 2.8.4 ciągnie jeszcze `gtk` 0.18, z którym Tauri 2.13 się nie łączy; decyzja użytkownika 2026-11-29); po wydaniu wtyczki – powrót na crates.io.
- **Wydanie:** paczki AppImage tylko z `bundle/appimage/` – bez narzędzi `linuxdeploy` z `bundle/appimage/tools/`, które w 26.11.13 trafiły do wydania (usunięte z niego ręcznie razem z ich sumami).

## 26.11.13 – 2026-11-29

- **CSP strony (LUKI #14).** Serwer okna wysyła stronom HTML `Content-Security-Policy` ze `script-src 'self'` – bez skryptów inline i `eval` (jak strony VizRS CG System 26.11.15+); skrypt klas okna przeniesiony do `web/shell-class.js`. Obrazy i wideo scen z dowolnego adresu, fonty Google i most okna działają jak dotąd.
- **Nazwy:** „panel VizRS CG Playout” zamiast „VizRS Live” w komentarzach i dokumentacji; moduły strony z CG System e873624.
- **Audyt zależności:** `.github/workflows/audit.yml` – `cargo audit` (RustSec) co tydzień i przy zmianie zależności, osobno od CI i wydania; `cookie` 0.18.3 (RUSTSEC-2026-0594) i `url` 2.5.9 (RUSTSEC-2026-0592).
- **Wydanie z bramką CI:** `release.yml` wywołuje `ci.yml` i wydaje paczki z joba `build` dopiero po zielonym CI tego commita (bez drugiej budowy); znacznik zawsze `v<wersja>`. Test edytora `tests/e2e/editor.js` w CI, `drafts.yml` ze wspólnego workflow VizRS CG System.

## 26.11.12 – 2026-11-24

- **Logowanie kontem panelu w oknie „Połącz z serwerem”:** login i hasło konta panelu VizRS CG Playout zamiast tokenu (`POST /login` serwera `vizrs`); sesja `vizrs_session` jest poświadczeniem `session:<id>` (ciasteczko zamiast `Bearer` w pośredniku, `/events` i wysyłce) i jest zapamiętywana zamiast hasła. Bez tokenu `GET /login/info` podpowiada logowanie kontem. Wymaga VizRS CG System ≥ 26.11.11 z `--panel-login` i panelu VizRS CG Playout ≥ 26.11.15.
- **Walidacja `vizrs-model` w magazynie lokalnym:** zapis sceny i import show sprawdza crate `vizrs-model` z VizRS CG System v26.11.12 (zależność git) – ta sama walidacja co na serwerze; odczyt `show.json` przy starcie bez zmian (podstawowa kontrola). LUKI #7 zamknięta (plan PLAN-artist-osobny A1, STATUS S5).

_Uwaga: commit `93ebed9` przez pomyłkę opróżnił ten plik – historia odtworzona 2026-11-28 z `805403a`, wpis 26.11.12 z opisu commita._

## 26.11.11 – 2026-11-19

- **Bezpieczeństwo strony:** edytor buduje HTML tylko szablonem `html` z modułu `web/dom.js` (kopia z VizRS CG System), który escapuje każdą wstawianą wartość – nazwy, wartości i opcje ze sceny nie mogą dodać znaczników ani atrybutów. Bez zmian w wyglądzie i działaniu.
- **Poprawka:** zmiana rozmiaru okna, zanim wczytała się pierwsza scena, zgłaszała błąd strony (`renderTimeline` bez sceny); oś czasu rysuje się teraz dopiero ze sceną.

## 26.11.10 – 2026-11-16

- **Powiązania (dock) – reguła krawędzi** (plan PLAN-ruch-belek B1–B4, VizRS CG System 26.11.9): pole **zachowanie** – *stałe Δ* albo *nad / pod / z lewej / z prawej celu* z **odstępem** (`edge`, `gap`; przesunięcie z rzeczywistych obrysów celu i sceny, Δx / Δy jako zapas), pole **powrót** – *przy OUT* albo *po zejściu* celu (`back`). Podgląd 👁 liczy obrysy jak wyjście (`restRect`) i pozwala wybrać **dane celu** – stronę Trio sceny-celu (np. belka z 1 albo 2 wierszami). Ostrzeżenie o sumowaniu pomija pary reguł krawędzi (tam – największe przesunięcie). DOKUMENTACJA §4.
- **Powiązania (dock) – nowy edytor reguł** (plan PLAN-ruch-belek A2, VizRS CG System): cele wybierane z listy (sceny i warstwy z innych warstw, strona Trio po numerze) i pokazywane jako etykiety, kilka celów w jednej regule; pole **krzywa** (*zwykła* / *szybka*, `ease`); ostrzeżenie, gdy dwie reguły ze wspólnym celem sumują przesunięcie tej samej osi; cel jako tekst pod ✎. Podgląd 👁 liczy przesunięcie i krzywą tą samą funkcją co wyjście (`dockShift` z `renderer.js`). Wymaga VizRS CG System 26.11.9. DOKUMENTACJA §4.

## 26.11.9 – 2026-11-14

- **Plan importu paczki `.cgpack`** (wspólny z Trio, VizRS CG System – plan PLAN-przenoszenie): przed zapisem okno pokazuje stan każdej sceny, strony i pliku; scena w innej wersji albo o zajętej nazwie czeka na wybór – **Zaktualizuj** (strony zostają), **Kopia** („nazwa (2)”) albo **Pomiń**. Import zachowuje `id` sceny z paczki, więc **⇧ Wyślij** i ponowny import nie tworzą duplikatów. Po imporcie lista scen jest wczytywana od nowa; błąd odczytu paczki trafia do komunikatu (dotąd ginął). DOKUMENTACJA §5.
- **Wysyłka na serwer – stany jak w planie importu:** scena o tej samej treści na serwerze (np. po imporcie paczki) to *bez zmian*, nie „niewysłana stąd”; nowy stan *na serwerze jest inna scena o tej nazwie*; „nadpisz” tylko przy scenie zmienionej na serwerze. Odnośniki `/assets/…` zakodowane w adresie (`%20`) są przepisywane jak w paczce. Reguły plików sprawdza test na wspólnych wektorach z CG System (`tests/cgpack-placer.json`, kopiowany przez `tools/sync-cg.sh`). DOKUMENTACJA §13.

## 26.11.8 – 2026-11-14

- **Poprawka: puste, „rozjechane” okno na Linuksie z kartą NVIDIA** (zgłoszenie: KDE Plasma 125 %, Quadro P400, sterownik 580; od 26.11.5): rasteryzacja Skia na GPU wywracała proces strony WebKitGTK (`libnvidia-eglcore`) – po kilku sekundach albo przy zmianie rozmiaru okna treść znikała lub zostawała w starym rozmiarze. Przy NVIDIA warstwy rysuje teraz Skia na CPU, składa je dalej GPU (`WEBKIT_SKIA_ENABLE_CPU_RENDERING=1`; animacja bez zmian, 61–62 kl./s). Gdy proces strony mimo to padnie, okno samo wczytuje stronę od nowa zamiast zostawać puste. DOKUMENTACJA §3.
- **Poprawka: połączenie z serwerem zdalnym bez skutku** – przełączenie okna na serwer szło skryptem w stronie i ginęło, gdy proces strony właśnie padł albo się wczytywał: tytuł pokazywał serwer, a w oknie zostawała praca lokalna („Nowa scena”). Okno przełącza się teraz samo (nawigacja okna), tytuł zmienia się dopiero po udanym przełączeniu.
- **Poprawka: pośrednik nasłuchiwał dalej po rozłączeniu** – po przełączeniu na inny serwer albo na pracę lokalną poprzedni pośrednik zostawał na swoim porcie `127.0.0.1` (z tokenem starego serwera) aż do zamknięcia programu. Teraz zamyka gniazdo od razu. DOKUMENTACJA §8.
- Ten sam moduł `gpu.rs` i odzyskiwanie po awarii procesu strony – w oknie Trio (VizRS CG System 26.11.7) i aplikacji VizRS Live 26.11.10.

## 26.11.7 – 2026-11-14

- **Poprawka: skalowanie ułamkowe na Linuksie** (zgłoszenie: 1920×1080, KDE Plasma Wayland 125 %, NVIDIA): WebKitGTK rysował stronę ×2 i kompozytor ją zmniejszał – nierówne cienkie linie, 2,56× więcej pikseli. W KDE przy niecałkowitej skali okno otwiera się teraz przez XWayland: ostre piksele, ta sama wielkość interfejsu, animacja 18 zamiast 5 kl./s (pomiar). `VIZRS_GPU=wayland` – jak dawniej. DOKUMENTACJA §3.
- **Poprawka: „1:1” na kanwie** pokazywało scenę 1,25× za dużą przy skali 125 % – teraz piksel sceny = piksel ekranu, procent kanwy w pikselach ekranu; nowa zmienna `VIZRS_SCALE` dla pulpitów innych niż KDE. DOKUMENTACJA §3.
- **Poprawka: układ paneli ginął po każdym starcie** – serwer strony dostawał losowy port, a WebKit trzyma `localStorage` osobno dla portu (szerokości paneli, ustawienia podglądu kanwy, zwinięte sekcje). Port jest teraz stały dla użytkownika (zajęty – losowy). DOKUMENTACJA §12.
- **Poprawka:** pasek kanwy pokazywał „undefined×undefined” przed wczytaniem sceny; scena bez wymiaru nie psuje już zoomu kanwy (NaN w transformacji).
- **Panele do schowania:** Ctrl+1 / 2 / 3 – drzewo / właściwości / oś czasu, Tab i ▣ w rogu kanwy – tylko kanwa (Widok w menu). Na mniejszych ekranach (okno < 1700 px CSS) węższe panele domyślne – przy 125 % kanwa 57 % zamiast 41 %. Dół przewijanego panelu wygasa, gdy niżej jest treść; ucięta lista rozwijana pokazuje wybraną pozycję w podpowiedzi. DOKUMENTACJA §4.

## 26.11.6 – 2026-11-14

- **Strona z CG System v26.11.5** (`web/CG_SYSTEM`: commit wydania; moduły bez zmian względem `b5243dc`).
- **Poprawka: połączenie z serwerem zdalnym** (zgłoszenie – S2): start z `--connect` albo z zapisanym łączeniem przy uruchomieniu nie sprawdzał serwera – przy braku lub złym tokenie otwierał się pusty edytor z błędem „wymagany token”. Teraz serwer jest sprawdzany jak w oknie połączenia, a przy błędzie otwiera się okno połączenia z adresem i powodem. Puste pole tokenu (i `--connect` bez `--token`) bierze token zapisany dla tego adresu albo dla tego samego hosta pod innym adresem (`https://…` przez proxy i `http://…:8788` wprost). DOKUMENTACJA §8.
- **Poprawka: okno szersze niż ekran przy skalowaniu ułamkowym** (zgłoszenie: 1920×1080, KDE Plasma Wayland 125 %): okno bez maksymalizacji otwierało się w rozmiarze 1600×900 px logicznych, a ekran ma 1536×864 – interfejs wychodził poza krawędź. Rozmiar jest teraz przycinany do obszaru roboczego monitora (`src/screen.rs`, ten sam moduł w oknie Trio i aplikacji VizRS Live). DOKUMENTACJA §3.
- **Maska warstwy** – strona z CG System `b5243dc` (`web/CG_SYSTEM`; plan jednego ruchu J5): nowa właściwość **maska (węzeł)** w grupie „Maska” panelu Właściwości – nazwa węzła z tej samej grupy, którego prostokąt przycina element (także w ruchu presetów: treść wjeżdża zza krawędzi maski); kanwa rysuje to tak samo jak antena i renderer natywny. Opis: DOKUMENTACJA CG System §4.3.
- **Jedna oś czasu** (plan `../VizRS CG System/docs/plany/PLAN-jeden-ruch.md`, etapy J1–J4): presety ruchu jako klipy w wierszu elementu, a pod nim jego klucze – bez przełącznika „Sekwencja”. Klipy: przeciągnięcie (opóźnienie, czas), w pionie na inny element – „po węźle”, klik – zakładka Ruch na tej fazie, dwuklik w wiersz – dodaj fazę, prawy klik – rozbij na klucze / usuń. Klucze i presety tej samej właściwości razem (znacznik „+ preset”); „Rozbij na klucze” scala z istniejącymi kluczami zamiast odmawiać, „Z kluczy” – dla zaznaczonych kluczy. Zakładka Ruch: lista kluczy elementu ze skokiem do osi i fazy w kolejności czasu. DOKUMENTACJA §4.
## 26.11.5 – 2026-11-14

- **Edycja tekstu na kanwie** (plan `docs/plany/PLAN-edycja-na-kanwie.md`, etap K5): dwuklik w zaznaczony tekst albo Enter – pole w miejscu napisu (czcionka, rozmiar, wyrównanie, kolor, obrót), tekst surowy z `[[wyróżnieniem]]` i wierszami; Ctrl+Enter / klik obok zatwierdza, Esc anuluje, Ctrl+S zatwierdza i zapisuje. DOKUMENTACJA §4.
- **Menu kontekstowe kanwy i schowek elementów** (plan `docs/plany/PLAN-edycja-na-kanwie.md`, etap K4): prawy klik – duplikuj, kopiuj / wytnij / wklej, usuń, grupuj, kolejność (na wierzch … na spód), wyrównaj, zablokuj, ukryj, zaznacz grupę nadrzędną, pokaż w drzewie, **zaznacz pod kursorem** (także zasłonięte); na pustym miejscu – wklej, zaznacz wszystko, prowadnice, odniesienia, widok. Ctrl+C / X / V / A dla elementów (schowek działa między scenami i oknami). DOKUMENTACJA §4.
- **Wyrównaj i rozmieść zaznaczone** (plan `docs/plany/PLAN-edycja-na-kanwie.md`, etap K3): pasek na kanwie – wyrównanie krawędzi i środków do zaznaczenia, elementu kluczowego, kadru albo obszaru grafiki 90%; rozmieszczenie z równymi odstępami, rząd / kolumna z odstępem, szerokość / wysokość jak element kluczowy. DOKUMENTACJA §4.
- **Poprawka:** Ctrl+Z po zapisie przywracał stary znacznik zapisu sceny – kolejny zapis kończył się fałszywym pytaniem o konflikt („zmieniona przez kogoś innego”).
- **Edycja na kanwie – reszta etapu K2:** kilka zaznaczonych ma wspólną ramkę z 8 uchwytami – skalowanie położeń i ramek (Shift – proporcje, Alt – od środka; tekst – ramka, nie czcionka; grupy – tylko położenie); przy zmianie rozmiaru przeciągana krawędź przyciąga się do kadru, prowadnic, innych elementów i scen odniesienia (Ctrl – bez). DOKUMENTACJA §4.
- **Uchwyty na kanwie** (plan `docs/plany/PLAN-edycja-na-kanwie.md`, etap K2): 8 uchwytów rozmiaru (rogi i boki; przeciwległy róg / bok stoi, także w elemencie i grupie obróconej), Shift – proporcje, Alt – od środka, kółko obrotu (Shift – co 15°); etykieta z kątem pod obrysem. DOKUMENTACJA §4.
- **Poprawka:** uchwyt rozmiaru na kanwie nie działał (od 26.11.3) – kliknięcie w niego kończyło się błędem skryptu i nic się nie zmieniało.
- **Zaznaczanie ramką i edycja wielu zaznaczonych** (plan `docs/plany/PLAN-edycja-na-kanwie.md`, etap K1; P8 planu panelu z CG System): przeciągnięcie od pustego miejsca kanwy zaznacza ramką (Shift / Ctrl – dodaj, Ctrl+Shift – odejmij, Alt – tylko całe w ramce); całą scenę przesuwa teraz przytrzymany **S** + przeciągnięcie. Panel Właściwości przy kilku zaznaczonych pokazuje wspólne właściwości, „—” przy różnych wartościach, a zmiana trafia do wszystkich (x / y – przesunięcie o tyle samo) jednym krokiem cofania. DOKUMENTACJA §4.
- **Akceleracja sprzętowa na Linuksie z kartą NVIDIA** (sterownik własnościowy): okno wymusza renderer DMA-BUF WebKitGTK (`WEBKIT_FORCE_DMABUF_RENDERER=1`, `__NV_DISABLE_EXPLICIT_SYNC=1`) – dotąd WebKitGTK sam wyłączał akcelerację i kanwa rysowała się na CPU (animacja 5 → 61 kl./s; także AppImage). Nowa zmienna `VIZRS_GPU` (`auto`, `on`, `off`, `x11`, `system`); zmienne `WEBKIT_*` użytkownika mają pierwszeństwo. Ten sam moduł `gpu.rs` w oknie Trio (VizRS CG System) i w aplikacji VizRS Live. DOKUMENTACJA §3.
- **Strona z CG System v26.11.4** (`web/CG_SYSTEM`: `f88a487`): `renderer.js` – pierwsze ustawienie powiązania (dock) po powstaniu odtwarzacza bez przejścia, więc grafika wchodząca, gdy cel już jest na antenie, stoi od razu na miejscu (PLAN-ruch-belek A0). Pozostałe moduły bez zmian.
- **Powiązania (dock) z podglądu** (plan `docs/plany/PLAN-pozycjonowanie-scen.md`, etap P4): przy regule w ustawieniach sceny **👁 Podgląd** – cele reguły jako sceny odniesienia „na antenie” i scena przesunięta o wynik powiązań z animacją (▶ powtórz), **✋ Ustaw z kanwy** – przeciągnięcie sceny (z przyciąganiem) albo strzałki zmieniają Δx / Δy reguły zamiast położenia sceny, Enter zatwierdza, Esc anuluje; **＋ Z odniesienia** – reguła z celem z wybranych scen odniesienia. Format `dock` bez zmian. DOKUMENTACJA §4.

## 26.11.4 – 2026-11-13

- **Położenie scen względem siebie** (plan `docs/plany/PLAN-pozycjonowanie-scen.md`, etapy P1–P3 i część P4): DOKUMENTACJA §4.
  - **Sceny odniesienia** (⧉ w rogu kanwy, Shift+R): inne sceny show – np. ticker i logo przy belce – półprzezroczyście na kanwie, w kolejności warstw wyjścia i w stanie z pierwszego stop pointu; wybór osobny dla każdej sceny, krycie, kolejność (wg warstw / pod / nad), czas (stop point / głowica). Tylko podgląd, bez zmian w `show.json`.
  - **Przyciąganie do scen odniesienia** – elementów i całej sceny (przeciągnięcie pustego miejsca kanwy dotąd się nie przyciągało); turkusowa linia z nazwą celu.
  - **Położenie względem innej sceny** (ustawienia sceny i grupa „Względem innej sceny” elementu): dosuń nad / pod / z lewej / z prawej celu z odstępem, wyrównaj krawędzie i środki, „szerokość jak cel”; cel – cała scena albo jej element. Wariant **jako powiązanie (dock)** zapisuje regułę `scene:<cel>` z wyliczonym `dx` / `dy` zamiast przesuwać scenę.
  - **Pomiar odległości** (przytrzymaj Alt nad kanwą): odstępy w px od zaznaczenia (albo całej sceny) do najbliższych krawędzi elementów, scen odniesienia i kadru.
  - **Ostrzeżenie o nachodzeniu:** element zasłaniający element sceny odniesienia z innej warstwy – czerwony obszar na kanwie i komunikat z nazwami.
- **Kanwa – chwytanie i położenie:**
  - Elementy łapią kliknięcie tylko tam, gdzie coś rysują: grupa (np. kontener 1920×1080) i prostokąt bez wypełnienia nie chwytają już pustego miejsca swojej ramki, tekst – tylko obszar napisu, niewidoczny element – wcale. Zaznaczoną grupę dalej da się przeciągnąć z jej ramki.
  - Ramka zaznaczenia elementu obróconego obraca się z nim, uchwyt rozmiaru jest w rogu elementu (dawniej w rogu obrysu osiowego).
  - Przyciąganie, dosuwanie względem innej sceny i pomiar liczą obrys tego, co jest rysowane – niewidoczny kontener nie robi z belki pełnego kadru.
- **Czytelniejsze zaokrąglenie rogów:** zamiast dwóch wierszy z ośmioma polami „auto” (↖ ↗ ↘ ↙, L P G D) – pole „wszystkie rogi” i rozwijany schemat prostokąta z polami w narożnikach i na bokach, podglądem kształtu i wartością dziedziczoną w pustych polach; „wyczyść rogi i boki”. DOKUMENTACJA §4.
- **Poprawka:** siatka punktu zaczepienia (Transform → punkt) znów jest siatką 3×3 – po przejściu na wygląd VizRS Live przyciski rozciągały się w jeden pasek.

## 26.11.3 – 2026-11-13

- **Strona z CG System v26.11.3** (`web/CG_SYSTEM`: commit wydania; moduły bez zmian względem poprzedniej synchronizacji).
- **Artist w wyglądzie VizRS Live:** strona ładuje wspólny rdzeń `vizrs-ui.css` (tokeny i kontrolki panelu VizRS Live) przed `ui.css`; pasek górny z logo, pola, przyciski, pigułki stanu, okna pytań (także okno z polem tekstowym z `native.css`) jak w Live. Czcionka interfejsu to Inter na wszystkich systemach (dawniej czcionka systemu). Strona z CG System `4addb2c` (`ui.css` już tylko ze stylami Trio/Artist). DOKUMENTACJA §14.
- **Strona z CG System `1b03bdd`:** wspólny rdzeń wyglądu rodziny VizRS `vizrs-ui.css` (tokeny i kontrolki panelu VizRS Live; Artist przejdzie na niego w etapie W3 planu wyglądu), `ticker-items.js` i `ui.css` z jednej strony Trio (okna pytań na telefonie). `tools/sync-cg.sh` zapisuje w `web/CG_SYSTEM` pełny commit CG System (CI pobiera go do `--check`).

## 26.11.2 – 2026-11-12

- **Zaokrąglenie osobno dla każdego rogu i każdego boku:** w panelu Właściwości (Wygląd) nowe wiersze „zaokr. rogów” (↖ ↗ ↘ ↙) i „zaokr. boków” (L P G D) obok dotychczasowego „zaokr.” dla wszystkich rogów – dla prostokąta, kodu QR i obrazu. Dwa boki przy rogu dają róg eliptyczny; puste pole = jak „zaokr.”, więc dawne sceny bez zmian. `renderer.js` z CG System `5eb8463` (właściwości `radiusTL`…, `radiusT`…). DOKUMENTACJA §4.

## 26.11.1 – 2026-11-12

Pierwsze wydanie w numeracji rok.miesiąc.rewizja (`26.11.1` = listopad 2026, wydanie 1). Gałąź `main` = dawna `main` (0.3.1) scalona z `next-v`; poprzednia `main` zachowana jako `main-oldstable`.

- **Import:** Importuj… przyjmuje tylko paczki `.cgpack` VizRS i dawne `.vizrs.json`. Moduły strony zsynchronizowane z CG System (`tools/sync-cg.sh`), w tym lżejsze renderowanie stojących scen w `renderer.js`.

- **Przenoszenie grafiki tylko paczką `.cgpack`:** Eksportuj scenę (menu i ⇩ Eksport) zapisuje bieżącą scenę jako `.cgpack` z grafikami, czcionkami i stronami; plików `.vizrs.json` Artist już nie zapisuje, a dawne tylko czyta (ten sam import co paczka – scena zapisana, raport o brakujących plikach). Import paczki wspólny z Trio (`cgpack.importPack` z CG System). DOKUMENTACJA §5.
- **Wysyłka na serwer wg reguł plików paczki:** plik o zajętej na serwerze nazwie i innej treści idzie jako `nazwa_2.ext`, a odnośnik w wysłanej scenie jest przepisany (dawniej plik pomijano i scena na serwerze pokazywała cudzą grafikę lub czcionkę); czcionka już obecna na serwerze nie jest wysyłana drugi raz; ponowna wysyłka nie tworzy kolejnych kopii. Raport wymienia pliki pod inną nazwą. DOKUMENTACJA §13.

- **Własne czcionki bez duplikatów i bez nadpisywania:** czcionka wgrana ręcznie (⤒ przy polu font, „＋ Wgraj i dołącz”, przeciągnięcie, skojarzenie), z paczki `.cgpack`, która już jest w zasobach pod inną nazwą, nie jest wgrywana drugi raz – element dostaje istniejącą. Plik o zajętej nazwie (także różnej tylko wielkością liter) i innej treści dostaje nazwę `nazwa_2.ext` zamiast nadpisać plik używany przez inne sceny; odnośniki wskazują nazwę zapisaną przez magazyn. Pole font wpisane ręcznie (`moja czcionka`, `MOJAFONT.TTF`) wskazuje czcionkę z zasobów zamiast Google Fonts; brakujący plik – ostrzeżenie. `cgpack.js` z CG System. DOKUMENTACJA §5.

- **Drzewo sceny – grupowanie i przesuwanie:** zaznaczanie wielu elementów (Ctrl / Shift+klik w drzewie i na kanwie), **Grupuj** (Ctrl+G, ⊞) i **Rozgrupuj** (Ctrl+Shift+G, ⊟); przesuwanie, strzałki, duplikowanie i usuwanie działają na całym zaznaczeniu. Na kanwie klik w element zaznaczonej grupy przesuwa grupę, dwuklik zaznacza grupę nadrzędną, Esc odznacza.
- **Poprawki położenia:** zmiana rodzica (przeciągnięcie w drzewie, ⇥ / ⇤) nie przesuwa już elementu, gdy grupa ma punkt zaczepienia inny niż lewy górny albo element jest animowany (klucze `x` / `y` przesuwane razem). ⤢ Dopasuj grupę obejmuje elementy obrócone, przeskalowane i na ujemnych współrzędnych. Przeciąganie elementu w obróconej lub przeskalowanej grupie idzie za kursorem.
- **Prowadnice i przyciąganie:** obszary bezpieczne EBU R 95 (akcja 93%, grafika 90%, grafika 4:3), kadry 4:3 i 14:9, dawny tytuł SD 80%, środek, trójpodział, siatka (⌗ w rogu kanwy, ▢ Safe – pokaż / ukryj); przyciąganie do kadru, prowadnic, siatki i innych elementów (🧲, Ctrl w trakcie = bez).
- **Tło kanwy** (▦): szachownica ciemna / jasna, czarne, szare, białe, chroma, własny kolor albo obraz referencyjny z zasobów – tylko podgląd.

## 0.3.1 – 2026-11-09

- **Wygląd i zachowanie programu systemu zamiast strony WWW (Linux, Windows, macOS)** – DOKUMENTACJA §14:
  - Pytania strony w **systemowych oknach dialogowych** (GTK, TaskDialog, NSAlert) z własnymi przyciskami – nowy komunikat mostu `dialog` (biała lista, limity, test). Zamknięcie okna ze zmianami: „Zapisz · Nie zapisuj · Anuluj” zamiast okna w stronie; przejście do innej sceny – jedno pytanie zamiast dwóch. Naprawia macOS, gdzie WKWebView nie pokazywał `confirm()` (usunięcie sceny, nadpisanie, przywrócenie kopii roboczej były niemożliwe).
  - Pola tekstowe (nazwa sceny, markera, presetu…) w oknie w układzie przycisków systemu zamiast `prompt()` silnika z adresem `127.0.0.1` w tytule.
  - Ciemny motyw okien systemu: pasek tytułu i menu (Windows), ciemny wariant GTK (Linux – menu, okna dialogowe, „Zapisz jako”), ciemny wygląd programu (macOS). Okno pokazuje się po wczytaniu strony – bez białego mignięcia.
  - Menu wg konwencji systemu: macOS – menu aplikacji z Usługami i Zakończ (z pytaniem o niezapisane sceny), schowek w Edycji zamiast osobnego menu „Tekst”, menu Okno i Pomoc systemu, skróty symbolami; Windows – mnemoniki i kolumna skrótów, Zakończ bez Ctrl+Q; systemowe okno „O programie”. Nowe skróty: Importuj… (CmdOrCtrl+O), Nowe okno (CmdOrCtrl+Shift+N). „Odśwież” → „Wczytaj ponownie” z pytaniem przy niezapisanych zmianach; „Powiększ/Pomniejsz/Rozmiar 100%” → „… interfejs”.
  - Czcionka interfejsu systemu (Segoe UI, San Francisco, czcionka GTK), ciemne kontrolki silnika (`color-scheme`), paski przewijania Fluent na Windows. Kanwa bez zmian (rysuje jak antena).
  - Wyłączone zachowania przeglądarki: menu kontekstowe, skróty (szukaj, drukuj, odśwież, przeglądanie kursorem F7…), boczne przyciski myszy, przeciąganie obrazów, gesty powiększania, autouzupełnianie WebView2, podgląd odnośników macOS. Narzędzia deweloperskie tylko z `VIZRS_DEVTOOLS=1`.
  - Okno „Połącz z serwerem” jako okno dialogowe: stały rozmiar, wyśrodkowane, podrzędne wobec okna Artist, bez paska menu, przyciski w kolejności systemu.

## 0.3.0 – 2026-11-07

- **Przejście na Tauri 2 (wersja 0.3.0, Linux, Windows, macOS):**
  - Zastąpienie okna GTK 4 + WebKitGTK 6.0 programem Tauri 2 w korzeniu repozytorium (prototyp `proto/tauri` usunięty). Silniki WebView: Linux – WebKitGTK 4.1 (przez wry), Windows – WebView2, macOS – WKWebView.
  - Usunięto kod okna GTK, `src/desktop.rs`, `src/instance.rs`, `tools/webkit6-shim.sh`, `packaging/deb/build.sh` oraz `.github/workflows/proto-tauri.yml`.
  - Zależności: `tauri`, `tauri-plugin-dialog`, `tauri-plugin-single-instance`, `serde_json`, `ureq` (TLS rustls, klient HTTP/HTTPS – zastąpił klienta przez gio), `getrandom` (sekret magazynu), na Linuksie `webkit2gtk` (pisownia polska). Crate'y `gtk4` i `webkit6` usunięte.
  - Strona Artist jest zawsze serwowana z binarki przez wbudowany serwer strony w procesie okna (`127.0.0.1`, losowy port, sekret → ciasteczko). Podczas pracy na serwerze (`--connect`, okno połączenia, dołączenie do działającego `vizrs` na katalogu danych) serwer strony działa jako **pośrednik** (`/api`, `/assets`, `/events` przekazywane do serwera z tokenem okna; token nie trafia do strony w WebView, adres strony w oknie nie ulega zmianie; `src/local.rs`: `start_remote`, `proxy`).
  - Okno „Połącz z serwerem” jako strona aplikacji `ui/connect.html` (frontendDist Tauri) z uprawnieniem `capabilities/connect.json`; okna Artist mają `capabilities/artist.json` (komenda `ipc` ograniczona do `http://127.0.0.1:*/*`). Most: `window.__vizrsPost` → komenda Tauri `ipc` → biała lista `src/bridge.rs`.
  - Jedna instancja: wtyczka `tauri-plugin-single-instance` na Linux, Windows i macOS zamiast gniazda Unix (zamyka brak jednej instancji na Windows).
  - Pamięć wyglądu i rozmiaru okna (`window.json`) w `src/main.rs`.
  - Paczki generowane przez bundler Tauri (`npx @tauri-apps/cli@2 build`): Linux (.deb, .rpm, AppImage – Ubuntu 22.04+ / WebKitGTK 4.1), Windows (.msi, instalator NSIS .exe), macOS (.dmg – 11.0+). Skojarzenia `.cgpack` i plik typów MIME `packaging/pl.vizrs.CgArtist.xml`, wpis menu z szablonu `linux/desktop.hbs`.
  - Most strony `window.__vizrsPost` (z rezerwą `window.ipc.postMessage`), sekret magazynu z `getrandom`. Test dymny `tests/e2e/smoke.js`.
  - CI/CD (`ci.yml`, `release.yml`): bramka na Linuksie, budowa paczek i test dymny (`tests/e2e/smoke.js`) na trzech systemach (Linux, Windows, macOS); na Linuksie test w działaniu (`tests/e2e/okno.js` pod Xvfb). Wspólne wydania ze wszystkimi paczkami. Pliki bez zamiany końców wierszy (`.gitattributes`, `core.autocrlf false` w CI), więc strona w binarce Windows jest bajt w bajt ta sama co na Linuksie.

- **GitHub:** repozytorium `sdorpl/VizRS-CG-Artist`, wydania z `release.yml` (znacznik `v*` albo ręcznie; sumy SHA256), `drafts.yml` usuwa szkice wydań.

- **Wyślij na serwer** (pasek ⇧ Wyślij, Plik → Wyślij na serwer…): sceny z pracy lokalnej trafiają na zapisany serwer `vizrs` razem z brakującymi grafikami i czcionkami. Przed wysyłką stan każdej sceny na serwerze i ostrzeżenie „na antenie”; zmiana sceny na serwerze od ostatniej wysyłki = konflikt, który rozwiązuje świadome „nadpisz”. Token zostaje w oknie.
- **`https://` w oknie połączenia:** serwer jest sprawdzany przed przełączeniem także przez HTTPS (wcześniej tylko `http://`).

- **Praca bez serwera (magazyn lokalny):** Artist nie potrzebuje już programu `vizrs`. Strona jest wkompilowana, a sceny, zasoby i presety animacji zapisuje w katalogu danych (`show.json`, `assets/`, `animpresets.json` – format serwera) przez wbudowany serwer na `127.0.0.1` dostępny tylko dla okna. Kopie zapasowe w `kopie/`. Strony Trio nie są tworzone (przycisk „Utwórz stronę w Trio” i import stron z paczek tylko na serwerze). Gdy na katalogu danych pracuje `vizrs`, okno dołącza do niego; `vizrs` nie wystartuje na katalogu otwartym w Artist.
- **Zmiany opcji:** domyślny katalog danych to `~/.local/share/vizrs-cg-artist` (zmienna `VIZRS_ARTIST_DATA` zamiast `VIZRS_DATA`); usunięte `--port`, `--vizrs`, `VIZRS_PORT`, `VIZRS_BIN` (Artist nie uruchamia serwera). W oknie połączenia „Serwer lokalny” → „Praca lokalna (bez serwera)”, przycisk zawsze dostępny (wcześniej po `connect` był ukryty). Paczka `.deb`: `vizrs` tylko sugerowany.

- **Strona Artist w repo** (`web/`): `artist.html` i `native.js` rozwijane tutaj; moduły rysowania i fonty to kopie z VizRS CG System v2.0.19 pilnowane przez `tools/sync-cg.sh --check` (też w CI).

- **Artist bez Trio:** Artist staje się samodzielnym edytorem grafik i animacji. Z menu znikają Plik → Trio w przeglądarce, Wyjście (podgląd) w przeglądarce i Pomoc → Strona startowa i API; Trio i wyjście należą do VizRS CG System.

- **`connect` bez serwera lokalnego:** okno wyboru otwiera się bez uruchamiania `vizrs serve`; serwer lokalny powstaje dopiero po „Serwer lokalny”. Wcześniej `connect` bez programu `vizrs` kończył się błędem, zanim pokazał okno wyboru.
- **Test w działaniu** `tests/e2e/okno.js`: most okna, jedna instancja, serwer (dołączanie, blokada), okno połączenia (22/22 zaliczone).

## 0.1.0 – pierwsza wersja

- **Okno Artist na GTK 4 + WebKitGTK 6.0** (Linux): strona Artist z serwera `vizrs`, menu Plik / Edycja / Widok / Pomoc, powiększenie, pełny ekran, narzędzia deweloperskie, pisownia polska.
- **Serwer:** dołączanie do działającego `vizrs` na tym katalogu danych albo uruchamianie `vizrs serve --idle-exit` jako osobnego procesu; wolny port od 8088; serwer zdalny (`--connect`, okno „Połącz z serwerem”, zapisane połączenia, łączenie przy uruchomieniu).
- **Praca z plikami:** systemowe „Zapisz jako” dla eksportu sceny i paczki, Importuj…, przeciąganie i otwieranie `.cgpack` / `.vizrs.json` / obrazów / czcionek.
- **Bezpieczeństwo pracy:** pytanie o zapis przy zamykaniu, kopia robocza sceny po awarii, jedna instancja na katalog danych, pamięć rozmiaru okna, powiększenia i ostatniej sceny.
- **Integracja z pulpitem:** ikona i ukryty wpis `pl.vizrs.CgArtist.desktop` (Wayland).
- Narzędzie testowe `--probe` / `--probe-out`.
