# VizRS CG Artist – mapa plików

Co gdzie leży w repozytorium (wyjęte z `CLAUDE.md` 2026-11-28 – czytaj na żądanie; najpierw graf `/graphify`). Nowy albo przeniesiony plik = wiersz tutaj w tym samym commicie. Opis działania: [DOKUMENTACJA.md](DOKUMENTACJA.md).

## Struktura

| Ścieżka | Rola |
|---|---|
| `src/main.rs` | opcje CLI i `VIZRS_*`, stan aplikacji i tryb pracy (lokalnie / serwer), start aplikacji Tauri, osobne instancje okien (wtyczka odbiera kolejne uruchomienia, `--instance`), `--probe` |
| `src/menu.rs` | menu i akcje, komendy strony (`PAGE_CMDS`) ze skrótami w zapisie systemu |
| `src/lang.rs` | język okna (kopia z CG System) |
| `src/window.rs` | okna: Artist (skrypt mostu `IPC_SHIM`, powiększenie, wygląd systemu, pisownia, odzyskiwanie po awarii strony), okno połączenia, przełączanie serwera, zamykanie, „Zapisz jako” dla pobrań, `window.json` |
| `src/ipc.rs` | komenda `ipc` (komunikaty z białej listy `bridge`), komunikaty okna połączenia i sprawdzenie serwera, przekazywanie plików do strony |
| `src/bridge.rs` | most strona → okno: biała lista komunikatów `app:`, limity, ścieżka kopii roboczej, base64 |
| `src/connect.rs` | okno „Połącz z serwerem”: wbudowana strona, `connections.json`, normalizacja adresu, sprawdzenie serwera |
| `src/native.rs` | „pójdzie natywnie?” (S22): `POST /api/native` – sprawdzenie scen `vizrs_model::native`, rodziny fontów okna i serwera |
| `src/local.rs` | magazyn lokalny i serwer strony okna (pośrednik): serwer na `127.0.0.1`, trasy API, blokady scen, schowek `/native/clip`, sekret, `Host`/`Origin`, `/events`, blokada `.vizrs.lock` |
| `src/store.rs` | `show.json` (rewizje, konflikty, kopie `kopie/` z przywracaniem), `assets/`, `animpresets.json`; tylko sceny |
| `src/legacy.rs` | odczyt show i plików serwera `vizrs` z tego komputera do importu (bez zapisu) |
| `src/http.rs` | minimalny serwer HTTP/1.1 (`std`): parsowanie z limitami, odpowiedzi, strumień zdarzeń |
| `src/web.rs`, `build.rs` | strona `web/` wkompilowana w binarkę, typy plików |
| `src/client.rs` | klient HTTP/1.1 do serwera `vizrs` przez `ureq` (`http`/`https` z rustls, limity, bez przekierowań) |
| `src/deploy.rs` | wysyłka scen na zapisany serwer: stan scen, zasoby, rewizje (`deploy.json`), konflikty |
| `src/shared.rs` | praca lokalna w kilku oknach: proces magazynu bez okna (`--store-daemon`), plik adresu i sekretu w katalogu stanu, sygnał okien, koniec po ostatnim oknie |
| `src/server.rs` | właściciel `.vizrs.lock` (`vizrs` albo inne okno Artist), `GET /health` na `127.0.0.1` |
| `src/paths.rs` | katalogi użytkownika (dane, stan, logi), `window.json`, zapis atomowy |
| `web/artist-icon.svg` | ikona Artist w nagłówku strony (`--logo`), wersja przeglądarkowa `icons/icon.svg` |
| `assets/vizrs-256.png`, `icons/` | ikona okna; ikony paczek (bundler Tauri; źródło `icons/icon.svg`, pliki: `npx @tauri-apps/cli@2 icon`) |
| `tauri.conf.json`, `capabilities/`, `ui/connect.html`, `linux/desktop.hbs` | konfiguracja Tauri i paczek, uprawnienia komendy `ipc`, okno połączenia, wpis menu Linux |
| `tests/e2e/okno.js`, `tests/e2e/smoke.js` | test w działaniu przez `--probe` (kroki z `vizrs`, gdy jest); test dymny na każdym systemie |
| `web/editor/` | moduły edytora: `core.js` (DOM, API, stan, geometria grup, ładowanie), `props.js` (panel Właściwości), `timeline.js` (rysowanie osi czasu), `edit.js` (edycja właściwości, kluczy, pól), `tree.js`, `canvas.js` (płótno, prowadnice, przyciąganie), `refs.js` (sceny odniesienia), `handles.js` (uchwyty, wyrównywanie, menu kontekstowe, edycja tekstu, ramka), `dock.js` (powiązania), `keys.js` (oś czasu: mysz, markery, schowek kluczy), `treedrag.js`, `presets.js`, `scenes.js` (górny pasek, paczka, raport), `keyboard.js` (klawiatura, pasek stanu, rozdzielacze), `native-check.js` („pójdzie natywnie?”: pigułka, znaczek na liście scen, okienko z powodami), `main.js` (wejście: `init()` modułów po kolei, okno natywne, wysyłka, połączenie); zmienne innego modułu przypisuje się przez `set…()` |
| `tests/e2e/editor.js` | edytor scen w Chromium (Playwright) na serwerze `vizrs --web web` |
| `.github/workflows/` | `ci.yml` – bramka, paczki i test dymny na Linux/Windows/macOS, test w działaniu pod Xvfb; `release.yml` – wydanie (znacznik `v*`): wywołuje `ci.yml`, po zielonym wydaje paczki z joba `build`; `drafts.yml` – usuwanie szkiców (wspólny workflow z CG System) |
| `packaging/pl.vizrs.CgArtist.xml` | typy MIME `.cgpack` / `.vizrs.json` (do paczek Linux) |
| `web/` | strona Artist: `artist.html` (HTML i style) i `editor/` (moduły ES skryptu), `native.js`, `native.css` (tego repo; wygląd natywny – DOKUMENTACJA §14) + kopie modułów i fontów z CG System; `CG_SYSTEM` – wersja źródła |
| `web/i18n.js` | rdzeń języków (kopia z CG System) |
| `web/i18n-en.js` | słownik angielski strony i okna |
| `tools/flatpak.sh` | paczka `.flatpak` z gotowej paczki `.deb` (bez kompilacji) |
| `tools/sync-cg.sh` | kopiowanie i `--check` modułów strony i modułów okna (`src/gpu.rs`, `scale.rs`, `screen.rs`, `conn_url.rs`, `lang.rs` z `source/shell/src`) z CG System; kopiuje też `web/i18n.js`, `src/lang.rs` i `tools/i18n-extract.mjs` |
| `tools/i18n-extract.mjs` | narzędzie słowników (kopia) |
| `tools/i18n-check.sh` | bramka słowników języków w CI |
| `tools/sync-zasady.sh`, `docs/ZASADY_CG_SYSTEM` | zasady pakietu (bloki `pakiet:*` w `CLAUDE.md`, `GEMINI.md`, `docs/AGENCI.md`, `AGENTS.md` = kopia) z CG System; wersja źródła |
| `LICENSE`, `THIRD-PARTY.md` | licencja MIT; składniki zewnętrzne (fonty SIL OFL, crate'y Tauri) |
| `gen/`, `permissions/autogenerated/` | wygenerowane przez `tauri-build` — nie commituj |
