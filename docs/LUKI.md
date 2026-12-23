# LUKI – znane braki (uszeregowane: niezawodność → wierność → funkcje)

Zamykając pozycję, usuń wiersz i dopisz wersję w `CHANGELOG.md`. Nowe braki dopisuj od razu, z kolejnym wolnym numerem (numery nie są używane ponownie).

## G1 – niezawodność i bezpieczeństwo
| # | Luka | Uwagi |
|---|---|---|

## G2 – wierność
| # | Luka | Uwagi |
|---|---|---|
| 4 | Wayland nie podaje położenia okna – zapamiętany tylko rozmiar | ograniczenie systemu, nie do naprawienia w programie: protokół Waylanda nie daje aplikacji ani odczytu, ani ustawienia położenia; X11: rozmiar i położenie |

## G3 – funkcje
| # | Luka | Uwagi |
|---|---|---|
| 13 | Paczki Windows i macOS bez podpisu (SmartScreen, Gatekeeper) i niesprawdzone ręcznie (także wygląd natywny – DOKUMENTACJA §14); Android – kiedyś | CI: test dymny zielony na trzech systemach |
