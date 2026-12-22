# PLAN: „Pójdzie natywnie?” – zgodność sceny z rendererem `vizrs-render` w edytorze

> Stan: **zrobione – KN1 wydane w VizRS CG System 26.12.9, KN2–KN4 w VizRS CG Artist w `main` (2026-12-07; znacznik 26.12.11 bez wydania, wychodzi w następnym); plan zamknięty.** Decyzje D1–D4 przyjęte 2026-12-07. Etapy oznaczone KN (kanał natywny), żeby nie myliły się z N1–N5 planu `PLAN-native.md` w CG System. Etap S22 w [STATUS](../STATUS.md). Zakres: VizRS CG Artist (strona i okno) oraz VizRS CG System (`source/model`, `source/render` – kod sprawdzenia). Powód: analiza „Artist na egui?” z 2026-12-06 (sdorpl/VizRS `PLAN-appmanager.md` §2, wariant C) – mały krok, który od razu przydaje się operatorowi i pokazuje, czego `vizrs-render` jeszcze nie umie.

## 1. Problem

Kanał VizRS CG Playout (`renderer: auto`) rysuje scenę natywnie (`vizrs-render`, CPU, ułamek kosztu), gdy renderer ją obsługuje; inaczej scena idzie przez bezgłowego Chromium. Grafik w Artist tego nie widzi: o tym, że jeden preset ruchu, font spoza wbudowanych albo ticker w nieobsłużonym trybie przerzuca scenę do Chromium, dowiaduje się dopiero z `vizrs-render check --show show.json` na serwerze kanału (wiersz poleceń, w obrazie `vizrs-cg`) albo z obciążenia CPU.

## 2. Cel

Artist pokazuje przy każdej scenie, czy w kanale pójdzie **natywnie** czy przez **Chromium**, i **dlaczego** (element + powód), z przejściem do elementu na kanwie. Bez nowego procesu, bez sieci, bez serwera.

Miara sukcesu: grafik usuwa przyczyny przełączenia do Chromium (np. podmienia preset albo font) bez wychodzenia z Artist, a wynik zgadza się z `vizrs-render check` z tej samej wersji CG System.

## 3. Rozwiązanie – sprawdzenie w `vizrs-model`, nie w Artist

Dziś logika jest w `vizrs-render`: `check_scene` (`source/render/src/scene/mod.rs`) zbiera braki z `motion::unsupported` (presety i efekty ruchu), `image::supported_name` (formaty obrazów), trybów tickera (`crawl|roll|wipe|whip`) i znanych fontów (`FontDb::has_family`, pliki fontów, `SYSTEM_FAMILIES`).

| Wariant | Co | Ocena |
|---|---|---|
| **A (proponowany)** | Czysta część sprawdzenia przechodzi do `vizrs-model` (bez zależności, Artist już go używa – S5): `native::check_scene(scene, known_family) -> Vec<Issue>` (`known_family` – funkcja „czy renderer zna tę rodzinę”; wykonane w KN1). `vizrs-render` woła tę samą funkcję (zależność ścieżką w repo CG System), podając rodziny ze swojego `FontDb` | jedno źródło prawdy; w Artist bez nowej zależności, tylko podbicie znacznika `vizrs-model` |
| B | Artist zależy od crate'u `vizrs-render` (git, znacznik) i woła `check_scene` | nowe zależności w Artist (tiny-skia, rustybuzz, wuff, png, image-webp, jpeg-decoder) – decyzja użytkownika; większy program; przyda się dopiero, gdyby Artist rysował miniatury natywnie |
| C | Artist uruchamia binarkę `vizrs-render check` | odrzucony – binarki nie ma w paczkach okien (tylko obraz `vizrs-cg`, Linux) |
| D | Port listy braków do JS w Artist | odrzucony – trzecia kopia semantyki obok `renderer.js` i `source/render/` |

`Issue` jest strukturą (`node` – id węzła, `label` – nazwa węzła, `kind` – `motion|image|ticker|font`, `slot` – część ruchu `in|out|textIn|textOut|loop|bg`, przy innych pusto, `arg` – nazwa presetu / efektu / pliku / trybu / fontu; `Issue::to_json` dla strony), nie zdaniem: tekst powodu składa strona Artist po polsku z przekładem (zasada pakietu Z11, `i18n-<język>.js`). Wiersze `vizrs-render check` (CLI) składa z tej samej struktury sam renderer – wyjście CLI bez zmian.

## 4. Etapy

| Etap | Repo | Zakres | Gotowe, gdy |
|---|---|---|---|
| **KN1** – wydane w CG System 26.12.9 | VizRS CG System | `source/model/src/native.rs`: `Issue`, `check_scene`, lista obsługiwanych presetów / efektów / formatów / trybów tickera i `SYSTEM_FAMILIES` przeniesione z `source/render`; `vizrs-render` (`check`, flaga `unsupported` w klatce) korzysta z `vizrs-model`; testy jednostkowe na scenach INFO24 i R7 (wynik identyczny jak przed przeniesieniem); w `PLAN-native.md` zasada „zmiana obsługi w `source/render/` → ta sama w `source/model/src/native.rs`” | `cargo test` w obu workspace'ach, `vizrs-render check` na INFO24/R7 bez zmian w wyjściu; wydanie CG System (znacznik). **Stan:** `source/model/src/native.rs` (`check_scene`, `motion_unsupported`, `MOTION_TYPES`, `IMAGE_EXTS`, `FONT_EXTS`, `TICKER_MODES`, `SYSTEM_FAMILIES`, testy na INFO24/R7 i scenie z każdym rodzajem braku); renderer – `check` i flaga w klatce z `vizrs-model` (ruch liczony raz przy wczytaniu węzła); wyjście `check` identyczne na INFO24, R7, demo i scenie testowej, z `--fonts` i bez; zasada 5 w `PLAN-native.md`. Wydane: CG System 26.12.9 (2026-12-07) |
| **KN2** – zrobione, w wydaniu po 26.12.10 | VizRS CG Artist | `vizrs-model` na nowy znacznik; polecenie okna i trasa magazynu lokalnego (`local.rs` / `http.rs`) zwracają `Issue` dla sceny i całego show; rodziny fontów – wbudowane w renderer (lista z `vizrs-model`) + fonty magazynu (lokalnie) albo serwera (praca na serwerze) | test jednostkowy w Ruście i trasa w teście w działaniu. **Stan:** `vizrs-model` na `v26.12.9`; trasa `POST /api/native` (`src/native.rs`, `local::native_api`) zamiast osobnego polecenia okna – ta sama w magazynie i w pośredniku, bez nowego wiersza białej listy mostu; strona wysyła sceny (jedną albo całe show – D4), odpowiedź z listą powodów i licznikiem `native/total`; rodziny – `/api/fonts` serwera albo fonty okna; testy `native::tests`, `local::tests`, test dymny `smoke.js` |
| **KN3** – zrobione, w wydaniu po 26.12.10 | VizRS CG Artist | UI: znaczek przy scenie na liście scen (natywnie / Chromium z liczbą powodów), pigułka w pasku stanu dla otwartej sceny, okienko z powodami – klik zaznacza element; przeliczenie po zapisie sceny (nie przy każdym ruchu myszą); przełącznik w menu Widok (domyślnie włączony); teksty z przekładem w `i18n-en.js`; wygląd z komponentów `vizrs-ui.css` (Z14) | e2e `editor.js`: scena z presetem 3D → „Chromium: … / odwrócenie 3D”, po zmianie presetu → „natywnie”; `i18n-check.sh` zielony. **Stan:** `web/editor/native-check.js` (pigułka `#nativePill` na pasku stanu, dopisek „▲ Chromium (n)” na liście scen – lista to `<select>`, więc sceny natywne bez znaczka; okienko `.overlay .dialog` z `.list .item`), przeliczenie w `openScene` i `save` (`core.js`), komenda menu `nativeCheck` (Widok); `editor.js` – 5 kroków (serwer `vizrs` testu nie ma `/api/native`, odpowiedź podstawia test), test dymny okna – prawdziwe sprawdzenie (flip → „Chromium (1)”, fade → „natywnie”). L5 (sceny z ciągłym ruchem) – nie połączone, osobno |
| **KN4** – zrobione, w wydaniu po 26.12.10 | VizRS CG Artist, centrum | Opis: DOKUMENTACJA (nowy §), instrukcje użytkownika (`docs/GUIDE*.md` + przekład), CHANGELOG z minimalną wersją CG System; w centrum `STYKI.md` – Artist jako klient sprawdzenia `vizrs-model` (nie styk sieciowy – zależność crate'u) | wydanie Artist, wiersz w `ZGODNOSC.md`. **Stan:** DOKUMENTACJA §4.1 i §12 (trasa), README (+ `README.pl.md`; osobnych `docs/GUIDE*.md` Artist nie ma), CHANGELOG z minimalną wersją CG System 26.12.9; w centrum `STYKI.md` §2 (crate `vizrs-model`) i README §2.2. Wydane: Artist 26.12.11 (2026-12-07), wiersz w `ZGODNOSC.md` |

## 5. Granice i ryzyka

- **Wynik dotyczy wersji renderera.** Artist sprawdza według `vizrs-model` ze swojego znacznika; kanał używa `vizrs-render` z `VIZRS_REF` obrazu `vizrs-cg`. Przy różnych wersjach wynik może się różnić (nowszy renderer umie więcej). Okienko podaje wersję CG System, według której sprawdza; przy pracy na serwerze można później porównać z wersją serwera.
- **To nie jest podgląd natywnego obrazu.** „Natywnie” znaczy: renderer nie zgłasza braków; drobne różnice wyglądu (wygładzanie glifów, N2+ w PLAN-native) pokazuje dopiero `tools/native-compare.js`.
- **Fonty:** font z assets węzeł wskazuje nazwą pliku (`renderer.js` rejestruje `FontFace` pod nazwą pliku), więc sprawdzenie uznaje go po rozszerzeniu, bez czytania pliku. Listy rodzin potrzeba tylko dla fontów wskazanych nazwą rodziny (wbudowane w renderer, fonty `/fonts` serwera) – odczyt nazwy rodziny z pliku to dziś `ttf-parser` w rendererze, więc `vizrs-model` dostaje gotową listę (§6 D3).
- **Scena w Chromium nie jest błędem** – znaczek informuje, nie blokuje zapisu ani wysyłki (zasada 4 PLAN-native: grafika nigdy nie znika z powodu renderera natywnego).

## 6. Decyzje

| # | Pytanie | Decyzja (2026-12-07: przyjęte propozycje) |
|---|---|---|
| D1 | Gdzie logika sprawdzenia | wariant A (`vizrs-model`) |
| D2 | Czy znaczek widać zawsze, czy tylko w trybie „kanał” | zawsze, z wyłączeniem w menu Widok – większość scen Artist trafia do kanału albo OBS; w OBS informacja jest zbędna, ale nie przeszkadza |
| D3 | Skąd Artist bierze rodziny fontów wskazanych nazwą rodziny | rodziny wbudowane w renderer – stała w `vizrs-model` (KN1); fonty `/fonts` serwera – z listy, którą serwer już podaje stronie; bez parsowania plików w Ruście Artist. Sprawdzone w KN1: `GET /fonts` podaje nazwy rodzin (`source/src/fonts.rs`, z `FACES`). Renderer nie ma fontów wbudowanych poza zastępczymi dla `SYSTEM_FAMILIES` – rodziny pakietu (Inter, Roboto…) przychodzą z `/fonts` albo z `web/fonts` (`--fonts`), więc Artist podaje rodziny swoich `web/fonts` (lokalnie) albo `/fonts` serwera |
| D4 | Czy w KN2 sprawdzać też całe show (raport jak `check`: „13/16 scen natywnie”) | tak – w okienku, z listą scen |
