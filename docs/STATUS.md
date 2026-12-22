# STATUS – stan prac

> Aktualizuj w tym samym commicie, który zmienia stan.
>
> **Ostatnia aktualizacja:** 2026-12-22

## Bieżący etap
**Ostatnie opublikowane wydanie: 26.12.10** (2026-12-06) – wspólne moduły `toast.js` i `menu.js`, bramka spójności UI. Historia – [CHANGELOG.md](../CHANGELOG.md).

**Gotowe w `main`, nieopublikowane:** znacznik `v26.12.11` (2026-12-07) został bez wydania – GitHub nie przydzielił maszyny macOS arm64, więc `release.yml` nie doszedł do publikacji (testy na pozostałych systemach zielone). Zawiera „Pójdzie natywnie?” (S22, KN2–KN4) i alert na osi czasu, gdy animacja OUT nie zagra z braku stop pointu. Po nim doszła poprawka bezpieczeństwa `serde_json` 1.0.157. Całość ma wyjść w następnym wydaniu (sdorpl/VizRS `PLAN-domkniecie.md` D1).

Artist to osobny edytor grafik i animacji pakietu VizRS, bez Trio, okno na Tauri 2 (Linux, Windows, macOS) od 0.3.0 (2026-11-07). Plan źródłowy: `../VizRS CG System/docs/plany/PLAN-artist-osobny.md`. Plany strony Artist – [docs/README.md](README.md) (otwarte i zamknięte osobno); numeracja wydań rok.miesiąc.rewizja; wersje sąsiadów – `ZGODNOSC.md` w [sdorpl/VizRS](https://github.com/sdorpl/VizRS/blob/main/ZGODNOSC.md).

## Następne zadanie
Jeden spis prac w kolejności. Szczegóły – w planie albo w [LUKI.md](LUKI.md); tu tylko kolejność i stan. Kolejność w całym pakiecie – sdorpl/VizRS [PLAN-domkniecie.md](https://github.com/sdorpl/VizRS/blob/main/PLAN-domkniecie.md).

0. **Wydanie** z zawartością 26.12.11 i poprawką `serde_json` (wyżej).
1. **L5** – wskaźnik scen z ciągłym ruchem w stanie ustalonym (`blink`, pętla, efekt tła, ticker `crawl`, wideo), kosztownych na kanale z Chromium (`../VizRS CG System/docs/plany/PLAN-lekkie-output.md` L5, LUKI CG System #20). Miejsce w UI – do decyzji: osobny znaczek albo część pigułki i okienka „Pójdzie natywnie?” (S22).
2. **LUKI #12** – „zapisz serwer bez łączenia” w oknie połączenia (tylko Artist).
3. **LUKI #8** – przywracanie kopii zapasowej magazynu w oknie (serwer ma już `/api/backups`).
4. **LUKI #13** – paczki Windows i macOS sprawdzone ręcznie na czystym systemie, także wygląd natywny (S11: ciemny pasek tytułu, TaskDialog/NSAlert, menu macOS, paski Fluent); podpis paczek – osobna decyzja.
5. **LUKI #11** – zmieniony zasób o tej samej nazwie przy wysyłce: zmiana styku (skrót pliku z serwera) po obu stronach.
6. **LUKI #4** – położenie okna na Waylandzie: system nie podaje położenia, zapamiętany jest tylko rozmiar; do sprawdzenia, co da się zrobić w granicach Waylanda (na X11 działa).
7. **LUKI #10** – przeniesienie scen zrobionych wcześniej w Artist na serwerze (`~/.local/share/vizrs`) do katalogu okna; dziś obejście `--data` albo paczka `.cgpack`.
8. **LUKI #5** – paczka Flatpak obok AppImage, `.deb` i `.rpm`.

**Do decyzji:** `/artist` w serwerze ze strony z wydań Artist zamiast zamrożonej (PLAN-artist-osobny §7 pkt 2); usunięcie `/artist` z serwera – T3, wydanie 3.0 CG System.

**Odłożone** (bez terminu):
- **S6 / A5** – import `.cgpack` w Ruście (decyzja 2026-12-07: na później; dziś `cgpack.js` współdzielony z Trio wystarcza; wymaga zależności ZIP/deflate albo własnego kodu).
- **S10 / P6** – Android (tablet) – [plany/PLAN-platformy.md](plany/PLAN-platformy.md).
- **GTK 4 na Linuksie** – sdorpl/VizRS `PLAN-gtk4.md` K2–K5, czeka na wydanie Tauri z GTK 4 (K1 – obserwacja).
- **Artist na egui** – sdorpl/VizRS `PLAN-appmanager.md` §2, wariant C – dopiero z kompletnym `vizrs-render`.

## Etapy otwarte

| Etap | Zakres | Stan |
|---|---|---|
| S6 | Import `.cgpack` w Ruście (plan A5 w CG System) | odłożone (2026-12-07) |
| S10 | Android (opcja, tablet) – PLAN-platformy P6 | odłożone |

## Etapy zrobione

| Etap | Zakres | Stan |
|---|---|---|
| S0 | Okno 0.1.0: menu, serwer, okno połączenia, pliki, kopia robocza, jedna instancja, CI, `.deb`, test w działaniu | zrobione |
| S1 | Okno bez Trio i wyjścia (menu, dokumentacja) | zrobione |
| S2 | Własna strona Artist w repo (`web/`); moduły rysowania pilnowane jako kopie z CG System (`tools/sync-cg.sh --check`, CI) | zrobione (kopia z v2.0.19); serwowanie z binarki – S3 |
| S3 | Lokalny magazyn w procesie okna (show, zasoby, fonty, presety) – Artist działa bez `vizrs` | zrobione (`local`, `store`, `http`, `web`; test w działaniu 16/16) |
| S4 | Serwer zdalny jako cel wysyłki scen (deploy, `rev`/409), nie miejsce edycji | zrobione (`client`, `deploy`, okno „Wyślij na serwer”; test w działaniu 22/22) |
| S5 | Walidacja show przez `vizrs-model` (A1 w CG System) | zrobione – wydanie 26.11.12 (zapis sceny i import show; `vizrs-model` z CG System v26.11.12) |
| S7 | Repo na GitHubie, CI z testem w działaniu, wydania (`release.yml`) | zrobione (CI zielone na Linux, Windows, macOS; wydania od 0.3.0) |
| S8 | AppImage; w CG System usunięcie Artist z `vizrs-shell` i pakietu `vizrs` (A7) | zrobione: AppImage (bundler Tauri); A7 w CG System 2026-11-07 – `vizrs-shell` tylko Trio/wyjście, `/artist` zamrożony |
| S9 | Windows i macOS – okno na Tauri 2 zamiast GTK ([plany/RAPORT-tauri.md](plany/RAPORT-tauri.md)) | zrobione – wydanie 0.3.0 (CI zielone na Linux, Windows, macOS; AppImage sprawdzony testem dymnym) |
| S11 | Wygląd i zachowanie programu systemu zamiast strony WWW (systemowe okna dialogowe, motyw, menu wg konwencji, czcionka, bez funkcji przeglądarki) – DOKUMENTACJA §14 | zrobione – wydanie 0.3.1 (CI zielone na Linux, Windows, macOS; zrzuty pod Xvfb); wygląd na Windows i macOS do sprawdzenia ręcznie (LUKI #13) |
| S12 | Wygląd VizRS Live (wspólny rdzeń `vizrs-ui.css`) | zrobione – wydanie 26.11.3 |
| S13 | Położenie scen względem siebie (plan `plany/PLAN-pozycjonowanie-scen.md`, P1–P4) | zrobione – 26.11.4 (P1–P3), 26.11.5 (P4) |
| S14 | Edycja na kanwie (plan `plany/PLAN-edycja-na-kanwie.md`, K1–K5) | zrobione – wydanie 26.11.5 |
| S15 | Akceleracja WebKitGTK na Linuksie z NVIDIA (`src/gpu.rs`, `VIZRS_GPU`) | zrobione – wydanie 26.11.5 |
| S16 | Jedna oś czasu (plan `../VizRS CG System/docs/plany/PLAN-jeden-ruch.md`, J1–J4 + maska warstwy J5) i rozmiar okna przy skalowaniu ułamkowym (`src/screen.rs`) | zrobione – wydania 26.11.6–26.11.7 |
| S17 | Niezawodność okna na Linuksie z NVIDIA (Skia na CPU, przeładowanie po awarii strony), przełączenie serwera nawigacją okna, zamykanie pośrednika | zrobione – wydanie 26.11.8 |
| S18 | Paczki `.cgpack`: plan importu (okno `pack-ui.js`, decyzja przy scenie w innej wersji / o zajętej nazwie), tożsamość sceny po `id`, stany wysyłki jak w planie, wspólne wektory reguł plików (`../VizRS CG System/docs/plany/PLAN-przenoszenie.md`) | zrobione – wydanie 26.11.9 |
| S19 | Powiązania (dock) – edytor reguł (cele z listy, krzywa, ostrzeżenie o sumowaniu) i reguła krawędzi (zachowanie, odstęp, powrót, podgląd z danymi strony celu); plan `../VizRS CG System/docs/plany/PLAN-ruch-belek.md` A2, B1–B4 | zrobione – wydanie 26.11.10 |
| S20 | Logowanie kontem panelu VizRS CG Playout w oknie połączenia (K21 pakietu) | zrobione – wydanie 26.11.12 |
| S21 | Wydanie z bramką CI (`release.yml` → `ci.yml`, paczki z joba `build`) | zrobione – wydanie 26.11.13 |
| S22 | „Pójdzie natywnie?” – przy scenie: w kanale natywnie (`vizrs-render`) czy przez Chromium i dlaczego; sprawdzenie w `vizrs-model` (plan `plany/PLAN-kanal-natywny.md`, KN1–KN4) | zrobione – KN1 w VizRS CG System 26.12.9, KN2–KN4 w `main` (znacznik 26.12.11 bez wydania) |
| – | Plany pakietu po stronie Artist: spójny UI (sdorpl/VizRS `PLAN-ui` U1, U3–U5, U7), wielojęzyczność (`PLAN-i18n` I4) | zrobione – wydania 26.11.16–26.12.10 |

## Blokery
`git push` i wydania – tylko na prośbę użytkownika (repozytorium publiczne). Repozytorium: https://github.com/sdorpl/VizRS-CG-Artist (`origin`).
