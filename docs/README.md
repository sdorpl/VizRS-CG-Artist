# Dokumentacja VizRS CG Artist

## Użytkownicy

| Dokument | Zawartość |
|---|---|
| [../README.md](../README.md) | wprowadzenie, uruchomienie |
| [DOKUMENTACJA.md](DOKUMENTACJA.md) | pełny opis: architektura, opcje, menu i skróty, serwer, pliki, most strona–okno, budowa, kanwa i oś czasu (§4), akceleracja i rozmiar okna (§3) |
| [../CHANGELOG.md](../CHANGELOG.md) | historia zmian |

## Zespół i rozwój

| Dokument | Zawartość |
|---|---|
| [STATUS.md](STATUS.md) | bieżący etap prac, następne zadanie, blokery |
| [LUKI.md](LUKI.md) | znane braki, uszeregowane G1 → G2 → G3 |
| [../CLAUDE.md](../CLAUDE.md) | zasady pracy z kodem, testy, commity (programiści i agenci; `AGENTS.md` – wyciąg dla Gemini) |
| [STRUKTURA.md](STRUKTURA.md) | mapa plików repozytorium |
| [AGENCI.md](AGENCI.md), [../GEMINI.md](../GEMINI.md) | podział pracy Claude – Gemini (Antigravity CLI) |
| `../VizRS CG System/docs/` | strona Artist, serwer, model show, API – osobne repozytorium |

## Plany

Kolejność prac i stan – [STATUS.md](STATUS.md) „Następne zadanie”. Plany pakietu, które dotyczą Artist, leżą w VizRS CG System (`docs/plany/`: `PLAN-artist-osobny`, `PLAN-native`, `PLAN-jeden-ruch`, `PLAN-ruch-belek`, `PLAN-przenoszenie`) i w centrum sdorpl/VizRS (`PLAN-ui`, `PLAN-i18n`, `PLAN-gtk4`, `PLAN-appmanager`).

### Otwarte

| Dokument | Zawartość |
|---|---|
| [plany/PLAN-platformy.md](plany/PLAN-platformy.md) | plan: Windows i macOS – wdrożone na Tauri 2 (0.3.0); otwarty tylko P6 (Android) – odłożony |

### Zamknięte i raporty (historia)

| Dokument | Zawartość |
|---|---|
| [plany/PLAN-kanal-natywny.md](plany/PLAN-kanal-natywny.md) | plan S22: przy scenie – czy w kanale pójdzie natywnie (`vizrs-render`) czy przez Chromium i dlaczego; sprawdzenie w `vizrs-model` – zrobiony (KN1 w CG System 26.12.9, KN2–KN4 w Artist – `main`, znacznik 26.12.11 bez wydania) |
| [plany/PLAN-pozycjonowanie-scen.md](plany/PLAN-pozycjonowanie-scen.md) | plan: położenie scen względem siebie – sceny odniesienia, przyciąganie, dosuwanie, powiązania (dock) z podglądu; P1–P4 zrobione |
| [plany/PLAN-edycja-na-kanwie.md](plany/PLAN-edycja-na-kanwie.md) | plan: edycja na kanwie – ramka zaznaczenia, edycja wielu, uchwyty, wyrównanie, menu kontekstowe, tekst w miejscu; K1–K5 zrobione |
| [plany/RAPORT-tauri.md](plany/RAPORT-tauri.md) | raport z prototypu na Tauri 2: wyniki na Linuksie, obejścia, plan przejścia (wykonany 2026-11-07) |
| [plany/RAPORT-qt.md](plany/RAPORT-qt.md) | raport: czy Qt ułatwi Windows/macOS/Android (nie – porównanie z wry/Tauri 2) |
