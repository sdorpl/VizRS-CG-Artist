# VizRS CG Artist – dokumentacja

Opis działania programu. Model sceny, rysowanie (`renderer.js`), serwer `vizrs` i jego API opisuje dokumentacja
repozytorium **VizRS CG System** (`docs/DOKUMENTACJA.md`).

## 1. Czym jest VizRS CG Artist

Samodzielny edytor grafik i animacji pakietu VizRS – odpowiednik Viz Artist. Projektuje sceny (szablony) z animacją;
na antenę wydaje je Trio z VizRS CG System, które **nie jest dostarczane z Artist**.

Natywny program wieloplatformowy na **Tauri 2** (Linux, Windows, macOS; silniki WebView: Linux – WebKitGTK 4.1 przez wry, Windows – WebView2, macOS – WKWebView; od wersji 0.3.0). Strona **Artist** (kanwa, panele) jest wkompilowana w binarkę i domyślnie
pracuje **bez serwera** – na magazynie lokalnym w katalogu danych. Okno dodaje menu, „Zapisz jako”, pytanie przy zamknięciu,
kopię roboczą, osobne okna (każde – własna instancja: lokalnie albo inny serwer), skojarzenia plików, przeciąganie plików i połączenie z serwerem `vizrs` (lokalnym albo VPS).

Most strona–okno opiera się na komendzie Tauri `ipc` wywoływanej przez `window.__vizrsPost` i zachowuje strukturę komunikatów znaną z `vizrs-shell`.

**Edytor w skrócie:** kanwa ([§4](#4-menu-i-skróty)) ma zaznaczanie ramką, edycję wielu elementów naraz we właściwościach, 8 uchwytów rozmiaru i obrót, pasek wyrównywania i rozmieszczania, menu kontekstowe ze schowkiem między scenami oraz bezpośrednią edycję tekstu w miejscu. Sceny odniesienia umożliwiają podgląd innych scen show na kanwie, przyciąganie, pomiar odległości i ustawianie powiązań (dock) bezpośrednio z podglądu ([§4](#4-menu-i-skróty)). Jedna oś czasu ([§4](#4-menu-i-skróty)) łączy presety ruchu jako klipy w wierszu elementu z kluczami poszczególnych właściwości w jednym widoku. Właściwość maski warstwy pozwala przycinać elementy prostokątem innego węzła, działając wspólnie z ruchem presetów ([§4](#4-menu-i-skróty)).

### Pakiet VizRS – zgodność aplikacji

VizRS CG Artist to jedna z trzech aplikacji pakietu VizRS, które mają być **zawsze ze sobą zgodne**: bieżące wersje wszystkich aplikacji działają razem.

| Repozytorium (katalogi obok, `../`) | Rola | Styk z tą aplikacją |
|---|---|---|
| [VizRS CG System](https://github.com/sdorpl/VizRS-CG-System) | silnik grafiki (Rust): Trio (playout stron), wyjście `/output` (też anteny kanałów `bus=ch-N`), API TCP 6100 / HTTP / SSE, serwer `vizrs`; zamrożony zapasowy Artist w przeglądarce | wysyłanie scen na serwer `vizrs` (pośrednik `/api`, `/assets`, `/events`, eksport i deploy scen oraz zasobów, format `show.json`; dostawca styku: CG System) |
| [VizRS CG Playout](https://github.com/sdorpl/VizRS-CG-Playout) | grafika VizRS i sloty na żywo (live ingest RTMP/SRT) na kanałach ErsatzTV (sidecar `cg`, bez zmian w ErsatzTV) oraz panel kanału nad ErsatzTV legacy (`panel/`, dawny VizRS Live) | brak bezpośredniego styku – sceny z Artist trafiają na antenę przez VizRS CG System |
| **VizRS CG Artist** (to repo) | samodzielny edytor grafik i animacji (Tauri 2), projektuje sceny; sceny wysyła na serwer `vizrs` (VizRS CG System); działa też bez serwera | – |

Zasady zgodności:

- **Styk zmienia się w obu repozytoriach naraz.** Zmiana API, formatu scen (`show.json`), protokołu lub modułów rysowania po jednej stronie wymaga dostosowania drugiej strony i jej dokumentacji, zanim wejdzie do wydania. Dostawcą styku API, formatu scen i modułów rysowania jest VizRS CG System (jego `docs/API.md` i `docs/DOKUMENTACJA.md`); w Artist – jak okno i strona z nich korzystają (§2 pośrednik, §5 pliki, §12 magazyn lokalny).
- **Starsza wersja sąsiada nie psuje aplikacji.** W razie braku nowszych pól lub wersji API serwera `vizrs` Artist zachowuje stabilność i czytelnie informuje o błędach komunikacji lub konfliktach zamiast przerywać pracę okna.
- **Wydania razem.** Przed wydaniem VizRS CG Artist sprawdź z bieżącymi wersjami pozostałych aplikacji pakietu; zmianę wymagającą nowszego serwera `vizrs` lub modułów CG System odnotuj w `CHANGELOG.md` z minimalną wersją.

## 2. Architektura

```
vizrs-cg-artist (proces Tauri 2 = jedno okno Artist = jedna instancja z własnym trybem pracy)
 ├─ okno Artist (artist-*) ── WebView ──► serwer strony 127.0.0.1:<port> (strona z binarki, pośrednik /api, /assets, /events)
 │                                          ├─ praca lokalna: ──► magazyn lokalny katalogu danych (osobny proces, niżej)
 │                                          ├─ praca na serwerze: ──► vizrs (token w oknie)
 │                                          └─ /native/clip – schowek elementów wspólny dla wszystkich instancji
 ├─ okno „Połącz z serwerem” (connect) ── strona ui/connect.html (frontendDist)
 └─ pierwsza instancja odbiera kolejne uruchomienia (tauri-plugin-single-instance) i otwiera je jako osobne (--instance)

vizrs-cg-artist --store-daemon --data KAT (proces bez okna, jeden na katalog danych – §7, §12)
 └─ magazyn lokalny 127.0.0.1:<losowy port>: show.json, assets/, blokady scen, .vizrs.lock; koniec po ostatnim oknie
```

- **Strona Artist z binarki:** strona jest zawsze serwowana z binarki przez serwer strony w procesie okna (`127.0.0.1`, stały port użytkownika – niżej, sekret → ciasteczko). Praca lokalna: API z magazynu lokalnego. Praca na serwerze (`--connect`, okno połączenia, dołączenie do `vizrs` pracującego na katalogu danych): ten sam serwer strony działa jako **pośrednik** (`src/local.rs`: `start_remote`, `proxy`) – `/api`, `/assets`, `/events` idą do serwera `vizrs` z tokenem trzymanym w oknie; **token nie trafia do strony**, a adres strony w oknie się nie zmienia (wcześniej okno wczytywało `/artist` bezpośrednio z serwera).
- **Kolejność wyboru:** `--connect URL` → zapisane „łącz przy uruchomieniu” (o ile nie `--local`) → serwer `vizrs` działający
  na katalogu danych (plik `.vizrs.lock` + zgodny `instance` w `/health`; okno dołącza przez pośrednika, żeby `show.json` miał jednego
  zapisującego) → **magazyn lokalny**. Artist nie uruchamia `vizrs`.
- **Magazyn lokalny** (§12) odpowiada tym samym API co serwer, więc strona nie zna różnicy poza `GET /api/state` → `mode: "local"`.
- **Odnośniki** poza serwerem okna i nowe okna strony otwiera przeglądarka systemowa. Okno nie otwiera Trio ani wyjścia –
  należą do VizRS CG System.
- Okno ustawia znacznik okna natywnego (`__vizrsShell`, z systemem `os`) – strona chowa zakładki „Artist / Trio / Wyjście” i zachowuje się jak program, nie strona (§14).

## 3. Uruchamianie i opcje

```
vizrs-cg-artist [connect] [opcje] [PLIK]
```

| Opcja | Zmienna | Znaczenie |
|---|---|---|
| `connect` | – | najpierw okno wyboru serwera; magazyn lokalny powstaje dopiero po wyborze „Praca lokalna (bez serwera)” |
| `PLIK` | – | `.cgpack` albo dawny `.vizrs.json` – tylko odczyt (też obraz, czcionka) – import w oknie Artist |
| `--data KAT` | `VIZRS_ARTIST_DATA` | katalog danych Artist; domyślnie katalog danych użytkownika/vizrs-cg-artist |
| `--token T` | `VIZRS_TOKEN` | token serwera (`--connect` albo dołączenie do serwera `vizrs` na katalogu danych) |
| `--connect URL` | `VIZRS_CONNECT` | serwer zdalny (np. https://cg.example.pl) |
| `--local` | – | praca lokalna mimo zapisanego łączenia przy uruchomieniu |
| `--instance` | – | osobna instancja: nie przekazuje uruchomienia do działającego okna (tak otwiera się Plik → Nowe okno; §7) |
| `--store-daemon` | `VIZRS_STORE_IDLE` | proces magazynu lokalnego bez okna – uruchamia go okno (§7); kończy pracę po `VIZRS_STORE_IDLE` s (1–600, domyślnie 20) bez sygnału żadnego okna |
| `--probe JS --probe-out JSON` | – | test: po wczytaniu strony wykonaj skrypt, zapisz wynik `probe:…`, zakończ (pytania strony dostają od razu ostatni przycisk – „Anuluj”) |
| – | `VIZRS_DEVTOOLS=1` | narzędzia deweloperskie WebView (Widok → Narzędzia deweloperskie, CmdOrCtrl+Shift+I); bez tej zmiennej tylko w kompilacji testowej |
| – | `VIZRS_GPU` | akceleracja WebKitGTK na Linuksie: `auto` (domyślnie), `on`, `off`, `x11`, `wayland`, `system` – niżej |
| – | `VIZRS_SCALE` | skala ekranu (np. `1.25`) do „1:1” na kanwie, gdy okno jej nie wykrywa (pulpity inne niż KDE) – niżej |
| – | `VIZRS_CONFIG` | katalog konfiguracji z `connections.json` i `window.json`; domyślnie Linux `~/.config/vizrs`, Windows `%APPDATA%\VizRS`, macOS `~/Library/Application Support/VizRS` |
| `--help`, `-h` | – | pomoc |
| `--version`, `-V` | – | wersja programu |

**Rozmiar okna a skalowanie ekranu** – `src/screen.rs` (ten sam plik w VizRS CG Artist, VizRS CG System i VizRS CG Playout): okno otwierane bez maksymalizacji dostaje najwyżej 92 % szerokości i 90 % wysokości obszaru roboczego monitora w pikselach logicznych – przy skalowaniu ułamkowym (1920×1080 przy 125 % = 1536×864) domyślne 1600×900 albo rozmiar zapisany na innym ekranie nie wychodzi poza krawędź.

**Akceleracja sprzętowa (Linux, WebKitGTK)** – `src/gpu.rs`, ten sam plik w VizRS CG Artist, VizRS CG System (`source/shell`) i VizRS CG Playout (`panel/desktop/`): przy starcie, przed GTK, okno ustawia zmienne WebKitGTK. Sterownik własnościowy **NVIDIA** (węzeł `renderD*` sterownika `nvidia`, `nvidia-drm.modeset` nie „N”): `WEBKIT_FORCE_DMABUF_RENDERER=1` i `__NV_DISABLE_EXPLICIT_SYNC=1` – bez tego WebKitGTK sam wyłącza akcelerację („Policy: never” w `webkit://gpu`) i rysuje na CPU (pomiar 2026-11-13, Quadro P400, sterownik 580, KDE Wayland: animacja 5 → 61 kl./s; samo wymuszenie DMA-BUF na Waylandzie kończy się błędem protokołu 71). Przy NVIDIA także `WEBKIT_SKIA_ENABLE_CPU_RENDERING=1`: warstwy rasteryzuje Skia na CPU, składa je GPU – rasteryzacja Skia na GPU wywracała proces strony w `libnvidia-eglcore` (zgłoszenie 2026-11-14, sterownik 580, WebKitGTK 2.52: pusta albo nieaktualna treść okna po kilku sekundach lub przy zmianie rozmiaru; pomiar: 3 awarie w 3 uruchomieniach → 0, animacja dalej 61–62 kl./s). Gdy proces strony mimo to padnie, okno wczytuje stronę od nowa z adresu startowego bieżącego trybu (najwyżej 3 razy na minutę; komunikat `proces strony zakończył się …` na wyjściu błędów). Inne karty (Mesa: Intel, AMD, nouveau) i maszyny bez GPU – wybór zostaje przy WebKitGTK. Zmienne `WEBKIT_*` ustawione przez użytkownika mają pierwszeństwo. `VIZRS_GPU`: `auto` (domyślnie; `on` – to samo), `off` – bez akceleracji (zepsuty sterownik), `x11` – okno przez XWayland (`GDK_BACKEND=x11`) z akceleracją, `wayland` – bez przełączania na XWayland przy skali ułamkowej, `system` – bez zmian. Decyzja trafia na standardowe wyjście błędów (`GPU: …`). Windows (WebView2) i macOS (WKWebView) – akceleracja systemu, bez zmian.

**Skala ułamkowa (Linux, KDE Plasma Wayland)** – `src/scale.rs`, `src/gpu.rs`: GTK 3 / WebKitGTK 4.1 nie zna skalowania ułamkowego Waylanda – przy 125 % zaokrągla do 2, rysuje stronę w buforze ×2 (`devicePixelRatio` 2), a kompozytor zmniejsza ją ×0,625: cienkie linie mają raz 1, raz 2 px, a bufor ma 2,56× więcej pikseli (pomiar 2026-11-14, 1920×1080 przy 125 %, Quadro P400: animacja 5 kl./s, przez XWayland 18). W trybie `auto` sesja Wayland z niecałkowitą skalą programów X11 w `kwinrc` (`[Xwayland] Scale`, np. 1.25 – KDE ustawia ją, gdy programy X11 „skalują się same”, domyślnie w Plasmie 6) otwiera okno przez XWayland: natywne piksele, a WebKitGTK sam powiększa stronę o `Xft.dpi / 96` (interfejs ma tę samą wielkość). Wyłączenie: `VIZRS_GPU=wayland` albo `GDK_BACKEND=wayland`. Innych pulpitów okno nie przełącza (GNOME rozmywa programy X11 przy skali ułamkowej).

**„1:1” na kanwie** – piksel sceny = piksel ekranu: okno podaje stronie skalę ekranu (`__vizrsShell.px`: `VIZRS_SCALE`, inaczej skala KDE z `kwinrc`, inaczej 1) i powiększenie interfejsu (`__vizrsShell.zoom`, zdarzenie `vizrs-zoom`), bo `devicePixelRatio` przy skali ułamkowej nie mówi prawdy. Procent kanwy jest w pikselach ekranu – przy 125 % „100%” to skala 0,8 pikseli CSS.

Błędne argumenty: komunikat na stderr, kod wyjścia 1.

## 4. Menu i skróty

| Menu | Pozycje |
|---|---|
| Plik | Nowe okno (CmdOrCtrl+Shift+N) · Nowa scena · Importuj… (CmdOrCtrl+O) · Zapisz (Ctrl+S) · Eksportuj scenę (.cgpack)… · Paczka .cgpack… · Wyślij na serwer… · Kopie zapasowe… (§12) · Importuj sceny z serwera na tym komputerze… (§5) · Połącz z serwerem… (CmdOrCtrl+Shift+K) · Zamknij okno (CmdOrCtrl+W) · Zakończ (Linux: Ctrl+Q; Windows: bez skrótu – Alt+F4 zamyka okno) |
| Edycja | Cofnij (Ctrl+Z) · Ponów (Ctrl+Y) · Duplikuj (Ctrl+D) · Usuń (Delete) |
| Widok | Dopasuj kanwę (Shift+1) · Kanwa 100% (Shift+2) · Kanwa do zaznaczenia (Shift+3) · Panel drzewa (Ctrl+1) · Panel właściwości (Ctrl+2) · Oś czasu (Ctrl+3) · Tylko kanwa (Tab) · Znaczki „Pójdzie natywnie?” (włącza / wyłącza, §4.1) · Powiększ interfejs (CmdOrCtrl+=) · Pomniejsz interfejs (CmdOrCtrl+−) · Interfejs 100% (CmdOrCtrl+0) · Język · Language · Wczytaj ponownie (F5; przy niezapisanych zmianach najpierw pytanie) · Pełny ekran (F11) · Narzędzia deweloperskie (tylko z `VIZRS_DEVTOOLS=1`) |
| Scena | Odtwórz / zatrzymaj (Spacja) · Dodaj marker (M) |
| Pomoc | Pokaż logi · Otwórz katalog danych · Sprawdź aktualizacje · O programie |

### 4.1. „Pójdzie natywnie?” – scena w kanale natywnie czy przez Chromium

Kanał VizRS CG Playout (`renderer: auto`) rysuje scenę rendererem natywnym `vizrs-render` (CPU, ułamek kosztu), gdy obsługuje on wszystko w scenie; inaczej przez Chromium. Artist pokazuje to przy scenie (plan `plany/PLAN-kanal-natywny.md`, S22; `web/editor/native-check.js`):
- **Pigułka na pasku stanu** dla otwartej sceny: „natywnie” (zielona) albo „Chromium (n)” (pomarańczowa, n – liczba powodów). Klik otwiera okienko.
- **Lista scen** (górny pasek): przy scenie, która pójdzie przez Chromium, dopisek „▲ Chromium (n)”.
- **Okienko „Pójdzie natywnie?”**: powody dla bieżącej sceny (element i powód: preset ruchu wejścia/wyjścia, efekt tekstu, pętla uwagi, efekt tła, obraz w formacie innym niż PNG/JPEG/WebP, ticker w nieobsłużonym trybie, font spoza fontów kanału) i całe show („n/m scen natywnie”) z powodami pozostałych scen; klik w powód zaznacza element (w innej scenie – najpierw ją otwiera, z pytaniem o niezapisane zmiany). Podaje wersję VizRS CG System, według której sprawdza, i źródło fontów.
- **Ciągły ruch** (plan `PLAN-lekkie-output.md` L5 w CG System): scena, w której coś rusza się także wtedy, gdy grafika stoi na wizji (miganie, pętla uwagi, efekt tła, ticker przewijany, wideo), ma na liście scen znak „↻”, na pigułce dopisek „· ciągły ruch”, a w okienku listę takich elementów. Kanał rysuje wtedy każdą klatkę od nowa – najwięcej kosztuje to przez Chromium. Liczy to strona (`steadyMotion`), bez pytania okna.
- **Kiedy:** po otwarciu i po zapisie sceny – wynik dotyczy wersji zapisanej (przy niezapisanych zmianach okienko o tym uprzedza). Sprawdza okno (`POST /api/native`, §12), bez sieci przy pracy lokalnej.
- **Wyłączenie:** Widok → Znaczki „Pójdzie natywnie?” (zapamiętywane w stronie, `localStorage` `vizrs.nativeCheck`). Scena przez Chromium nie jest błędem – znaczek nie blokuje zapisu ani wysyłki.

Menu trzyma się konwencji systemu:
- **Windows:** mnemoniki (Alt+P – Plik, Alt+E – Edycja, Alt+W – Widok, Alt+S – Scena, Alt+C – Pomoc); skróty strony w kolumnie skrótów menu (etykieta z tabulatorem, jak w Win32), ciemne menu i pasek tytułu.
- **macOS:** pierwsze podmenu to menu aplikacji **VizRS CG Artist** (O programie VizRS CG Artist, Usługi, Ukryj, Ukryj pozostałe, Pokaż wszystkie, Zakończ VizRS CG Artist ⌘Q – własna pozycja, więc niezapisane sceny dostają pytanie); Edycja ma też Wytnij, Kopiuj, Wklej, Zaznacz wszystko; menu **Okno** (Minimalizuj, Powiększ, Pełny ekran ⌃⌘F, Wszystkie na wierzch) jest menu okien systemu, Pomoc – menu pomocy (z wyszukiwaniem). Skróty strony pokazane symbolami (⌘S, ⇧1, ⌫). Zakończ i Pełny ekran F11 nie występują w Pliku/Widoku.
- **Linux:** mnemoniki jak na Windows, skróty strony w nawiasie, ciemny wariant motywu GTK.
- **O programie:** systemowe okno „O programie” (macOS – panel z ikoną, Linux – GtkAboutDialog, Windows – okno komunikatu): wersja, wersja modułów CG System, katalog danych, © VizRS, licencja MIT ze składnikami zewnętrznymi (`THIRD-PARTY.md`), odnośnik do wydań – treść jak w pozostałych aplikacjach pakietu (sdorpl/VizRS `ZASADY.md` Z14).

### Drzewo sceny i kanwa (skróty strony)

| Działanie | Drzewo | Kanwa |
|---|---|---|
| Zaznacz kilka | Ctrl+klik (dodaj / zdejmij), Shift+klik (zakres) | Ctrl / Shift+klik; **ramka** – przeciągnięcie od pustego miejsca (Shift / Ctrl – dodaj, Ctrl+Shift – odejmij, Alt – tylko całe w ramce) |
| Grupuj / rozgrupuj | Ctrl+G / Ctrl+Shift+G, przyciski ⊞ / ⊟ | jak w drzewie |
| Przesuń | przeciągnij wiersz (kolejność, rodzic), ⇥ / ⇤ (włóż / wyjmij) | przeciągnij; strzałki = 1 px (Shift = 10 px) |
| Edytuj tekst w miejscu | – | dwuklik w zaznaczony tekst albo Enter; Ctrl+Enter / klik obok – zatwierdź, Esc – anuluj |
| Grupa nadrzędna | – | dwuklik (kolejny dwuklik – poziom wyżej; w zaznaczony tekst – edycja); klik w element zaznaczonej grupy przesuwa grupę, klik bez ruchu zaznacza sam element |
| Odznacz | – | Esc albo klik w puste miejsce |
| Kopiuj / wytnij / wklej elementy | – | Ctrl+C / Ctrl+X / Ctrl+V (także między scenami i oknami; w tej samej scenie kopia +20 px) |
| Zaznacz wszystko | – | Ctrl+A (bez zablokowanych) |
| Przesuń całą scenę | – | przytrzymany **S** + przeciągnięcie (kursor ✋); strzałki bez zaznaczenia |

- **Położenie przy zmianie rodzica** (przeciągnięcie w drzewie, ⇥ / ⇤, grupowanie, rozgrupowanie, ⤢ dopasowanie grupy) zostaje na ekranie bez zmian: liczone z punktem zaczepienia grupy (`anchorX` / `anchorY`) i wartościami w bieżącym czasie; klucze animacji `x` / `y` przesuwają się razem z wartością. Obrót i skala grupy nie są przenoszone na element (komunikat).
- **⤢ Dopasuj grupę**: wymiar = obrys zawartości (także elementy obrócone, przeskalowane i na ujemnych współrzędnych); początek grupy przechodzi na lewy górny róg zawartości, dzieci przesuwają się odwrotnie.
- **Rozgrupowanie** grupy z własną animacją, przekształceniem, kryciem, maską albo polem kontrolnym pyta o zgodę – te cechy giną.
- **Chwytanie na kanwie** – tylko to, co element rysuje: grupa i prostokąt / elipsa bez wypełnienia i ramki (pojemniki) nie łapią kliknięć w puste miejsce swojej ramki (klik tam = pusta kanwa, przeciągnięcie zaczyna ramkę); tekst i zegar łapią w obszarze napisu, nie całego pola; niewidoczne w bieżącym czasie (krycie 0, ukryte) – wcale. Zaznaczony pojemnik (z drzewa albo dwuklikiem) da się przeciągnąć z dowolnego miejsca jego ramki. Zablokowane elementy są dla myszy przezroczyste.
- **Zaznaczanie ramką** – zaznacza elementy, które coś rysują (jak chwytanie: pojemniki bez wypełnienia nie), przecinane przez ramkę, także w grupach; zablokowane i niewidoczne pomija. Dotąd przeciągnięcie pustego miejsca przesuwało scenę – teraz robi to **S** + przeciągnięcie.
- **Kilka zaznaczonych w panelu Właściwości** – nagłówek „Właściwości – 3 elementy” i skład („2 × Tekst, 1 × Prostokąt”); widać tylko właściwości wspólne dla ich typów. Zmiana (pole, przeciąganie etykiety, kolor, punkt zaczepienia, przyciski) trafia do wszystkich zaznaczonych, które mają tę właściwość: **x / y** przesuwają wszystkie o tyle samo (układ zostaje), inne właściwości dostają tę samą wartość; jedno Ctrl+Z cofa całość. Pole z różnymi wartościami jest puste z „—”, przełącznik – nieokreślony. Klucze animacji ◆, pola kontrolne, zakładki Ruch i Dane – tylko dla jednego elementu.
- **Ramka zaznaczenia** obraca się razem z elementem (obrót własny i grup nadrzędnych); etykieta z położeniem, wymiarem i kątem stoi pod obrysem (nad nim jest kółko obrotu).
- **Uchwyty** (jeden zaznaczony, niezablokowany element): 8 uchwytów rozmiaru w rogach i na bokach – przeciwległy róg / bok stoi w miejscu, także gdy element albo grupa nadrzędna jest obrócona; **Shift** – proporcje (na boku druga oś zmienia się od środka), **Alt** – od środka. Kółko nad górnym bokiem – **obrót** wokół środka ramki (jak w rendererze), Shift – co 15°. Uchwyty tylko dla właściwości, które typ ma (bez szerokości / wysokości / obrotu – bez odpowiednich uchwytów). **Przyciąganie** przeciąganej krawędzi do tych samych celów co przy przesuwaniu (kadr, prowadnice, inne elementy, sceny odniesienia; Ctrl – bez) – gdy element i jego grupy nie są obrócone. Jedno przeciągnięcie = jeden krok cofania; elementy z kluczami dostają klucz w bieżącym czasie.
- **Edycja tekstu na kanwie** – dwuklik w zaznaczony element tekstowy (albo Enter, gdy zaznaczony jest jeden tekst): pole w miejscu napisu – ta sama czcionka, rozmiar, grubość, kursywa, wersaliki, interlinia, wyrównanie (także w pionie), kolor i obrót (własny i grup); napis na kanwie jest na ten czas ukryty, ramka zaznaczenia i pasek wyrównania też. Edytuje się tekst surowy – `[[wyróżnienie]]` i nowe wiersze zostają (Enter = nowy wiersz). **Ctrl+Enter** albo klik obok – zatwierdza (jeden krok cofania), **Esc** – anuluje, Ctrl+S – zatwierdza i zapisuje. Gdy tekst jest polem kontrolnym, zmienia się wartość domyślna (w Trio operator wpisuje wartość strony). Dwuklik w niezaznaczony element – jak dotąd grupa nadrzędna.
- **Menu kontekstowe kanwy** (prawy klik): na elemencie (zaznacza go, jeśli nie był) – duplikuj, kopiuj, wytnij, wklej, usuń, grupuj / rozgrupuj, **kolejność** (na wierzch, wyżej, niżej, na spód), wyrównaj (jak pasek, względem wybranego tam odniesienia), zablokuj / odblokuj, ukryj / pokaż, zaznacz grupę nadrzędną, pokaż w drzewie oraz **zaznacz pod kursorem** – lista elementów rysujących w tym miejscu (od wierzchu), także zasłoniętych. Na pustym miejscu – wklej, zaznacz wszystko, prowadnice, sceny odniesienia, dopasuj widok, ustawienia sceny. Esc albo klik obok zamyka. To samo menu daje prawy klik na **wierszu drzewa** (wiersz sceny – jak puste miejsce).
- **Schowek elementów** – plik wspólny dla wszystkich okien (instancji) Artist (`/native/clip`, §7; w przeglądarce – `localStorage` `vizrs.clipNodes`), więc działa między scenami, oknami, pracą lokalną i serwerami; wklejenie trafia do korzenia sceny w to samo miejsce na ekranie (położenie grupy nadrzędnej doliczone, bez jej obrotu i skali), w tej samej scenie – przesunięte o 20 px i z nazwą `…_kopia`. Kopiują się elementy i grupy z całą zawartością, kluczami, ruchem i powiązaniami z polami; razem z nimi **opis użytych pól** (etykieta, typ, opcje i wartość domyślna wariantu – `fieldMeta`), więc w innej scenie pola i warianty „pokaż, gdy” działają od razu. Pole, które scena docelowa już opisuje, zachowuje jej opis (komunikat podaje, ile takich). Ctrl+C / Ctrl+V na osi czasu dalej kopiują klucze.
- **Wyrównaj i rozmieść** – pasek w lewym górnym rogu kanwy, gdy coś jest zaznaczone: lista **względem** (zaznaczenia, elementu kluczowego – główny zaznaczony, z pełną ramką; kadru; obszaru grafiki EBU R 95 90%; przy jednym elemencie – tylko kadr i obszar grafiki), wyrównanie lewych / środków / prawych i górnych / środków / dolnych krawędzi, **rozmieść** w poziomie ⋯ / w pionie ⋮ – równe odstępy (3 i więcej), **rząd** / **kolumna** – kolejno z odstępem w px (od lewego / górnego), **szer.= / wys.=** – jak element kluczowy (bez obróconych i grup). Obrysy jak przy chwytaniu (pojemniki bez wypełnienia się nie liczą); elementy przesuwają się w układzie swoich grup razem z kluczami x / y. Jedna operacja = jeden krok cofania.
- **Kilka zaznaczonych – wspólna ramka** (obrys wszystkich, etykieta „3 elementy 600×200”) z 8 uchwytami, bez obrotu: skalowanie względem przeciwległego rogu / boku (Alt – środka), Shift – proporcje, przyciąganie krawędzi jak wyżej. Środek każdego elementu skaluje się względem punktu stałego, ramka (szerokość / wysokość) – o współczynnik osi (element obrócony o 90° – osie zamienione, o inny kąt – średnia); tekst zmienia ramkę, nie wielkość czcionki; grupy i typy bez wymiaru tylko się przesuwają. Jeden krok cofania.
- **Przeciąganie na kanwie** uwzględnia obrót i skalę grup nadrzędnych (element idzie za kursorem). **Przyciąganie** (🧲, domyślnie włączone; Ctrl w trakcie = bez): krawędzie i środek kadru, widoczne prowadnice, siatka, krawędzie i środki innych elementów oraz elementów scen odniesienia; linia przyciągania jest różowa, do sceny odniesienia – turkusowa z nazwą celu („Ticker › pas”). Przeciągnięcie pustego miejsca (cała scena, `scene.x` / `scene.y`) też się przyciąga – obrysem wszystkich elementów sceny. Obrysy (przyciąganie, pomiar, dosuwanie) liczone są z tego, co elementy rysują – niewidoczne pojemniki (np. grupa 1920×1080) się nie liczą.
- **Pomiar odległości** (przytrzymaj **Alt** nad kanwą): żółte linie i liczby w px od obrysu zaznaczenia do najbliższej krawędzi w każdym z czterech kierunków – innych elementów sceny, elementów scen odniesienia albo kadru. Bez zaznaczenia mierzy obrys całej sceny do odniesień i kadru.
- **Ostrzeżenie o nachodzeniu** (sceny odniesienia, domyślnie włączone; wyłącznik w ⧉): gdy element bieżącej sceny zachodzi na element sceny odniesienia z **innej** warstwy (grają razem na antenie), część wspólna jest zaznaczona na czerwono, a w rogu kanwy komunikat „⚠ Nachodzi na grafikę z innej warstwy: tlo ↔ Ticker › pas”. Tylko ostrzeżenie – nic nie blokuje.
- **Sceny odniesienia** (⧉ w rogu kanwy, liczba = wybrane; Shift+R pokaż / ukryj; klik w „⧉ …” w wierszu sceny w drzewie): inne sceny show narysowane półprzezroczyście na kanwie tak, jak złożą się na wyjściu – w kolejności warstw (`back` < `main` < `z<N>_…` < `front`, jak `layerZ` w rendererze), z własnym położeniem sceny, w stanie z pierwszego stop pointu (albo „jak głowica” osi czasu). Kolejność: wg warstw, wszystkie pod albo wszystkie nad bieżącą sceną; krycie 10–100%; przyciąganie do odniesień można wyłączyć. Odniesienia nie reagują na mysz (zaznaczanie zostaje w bieżącej scenie). Sceny tej samej warstwy zastępują się na antenie – okienko to podpowiada; inna rozdzielczość sceny = rysowana w px kadru, z ostrzeżeniem ⚠. Wybór jest **osobny dla każdej sceny** (ticker otwiera się zawsze z belką).
- **Położenie względem innej sceny** – ustawienia sceny (klik w puste tło) i grupa **Względem innej sceny** w panelu Właściwości elementu: cel (scena i opcjonalnie jej element; domyślnie obrys całej sceny), **odstęp** w px, **dosuń** nad / pod / z lewej / z prawej celu, **wyrównaj krawędzie** (lewe, środki, prawe, góry, środki, doły); dla elementu także **↔ szerokość jak cel** (jeden element bez obrotu; lewe krawędzie wyrównane). Scena przesuwa się przez położenie sceny (animacje bez zmian), element – razem z kluczami `x` / `y`. Z polem **jako powiązanie (dock)** przycisk zamiast przesuwać sceny dodaje albo poprawia regułę `dock` `scene:<nazwa celu>` z wyliczonym `dx` / `dy` (przesunięcie tylko, gdy cel jest na antenie). Obrysy liczone jak na kanwie (cel w pierwszym stop poincie, bieżąca scena w bieżącym czasie); jedno Ctrl+Z cofa.
- **Powiązania (dock)** – ustawienia sceny → **Powiązania (dock)**; każda reguła to blok:
  - **cele** jako etykiety (scena, `warstwa …`, `strona …`; czerwona – nie ma takiej sceny / warstwy w show, × usuwa cel); **＋ cel…** dopisuje scenę albo warstwę z innej warstwy niż bieżąca scena albo stronę Trio o podanym numerze. Kilka celów w jednej regule = jedno przesunięcie, gdy na antenie jest którykolwiek (`a|b`). **✎** – cel jako tekst (`layer:…`, `page:…`, `scene:…`);
  - **zachowanie**: *stałe Δ* – przesunięcie o Δx / Δy; *nad celem*, *pod celem*, *z lewej celu*, *z prawej celu* – odsunięcie od krawędzi celu o **odstęp px** (`edge`, `gap`), liczone na wyjściu z rzeczywistych obrysów celu (z danymi jego strony) i tej sceny; tylko gdy nachodzą na siebie. Δx / Δy są wtedy **zapasem** – przesunięciem, gdy celu nie da się zmierzyć, i dla starszego serwera; kilka celów i reguł krawędzi tej samej osi daje największe przesunięcie, nie sumę, a cel przesunięty swoim powiązaniem pcha dalej (łańcuch);
  - **powrót**: *przy OUT* (domyślnie) albo *po zejściu* – dopiero po animacji wyjścia celu (`back: "end"`);
  - **Δx / Δy px**, **czas s**, **krzywa**: *zwykła* (domyślna) albo *szybka* – szybki start i miękkie hamowanie (`ease: "out"`), dla odjazdu i powrotu;
  - **⚠ ostrzeżenie**, gdy dwie reguły mają wspólny cel i ich przesunięcia tej samej osi się sumują (dwie reguły stałe albo stała z krawędzią; dwie reguły krawędzi – największe, bez ostrzeżenia); jedno przesunięcie dla kilku celów daje jedna reguła z kilkoma celami;
  - **👁 Podgląd** – cele reguły (`scene:<nazwa>`; `layer:<warstwa>` – jedna scena tej warstwy, najpierw wybrana jako odniesienie) pojawiają się jako sceny odniesienia „na antenie”, a bieżąca scena przesuwa się o wynik **wszystkich** reguł, które te cele wyzwalają – tak jak na wyjściu (reguły się sumują, własna warstwa nie wyzwala), z animacją `czas s`. Pasek na dole kanwy: kto jest na antenie, wynikowe przesunięcie, **▶ Powtórz** (ruch jeszcze raz), **✕** / Esc – koniec. Cele `page:<numer>` są pomijane (strony zna tylko serwer).
  - **✋ Ustaw z kanwy** – przeciągnięcie sceny (w dowolnym miejscu kanwy, z przyciąganiem do scen odniesienia; Ctrl – bez) i strzałki (1 px, Shift – 10 px) zmieniają **Δx / Δy tej reguły**, nie położenie sceny. **Enter** albo ✓ zatwierdza (jeden krok cofania), **Esc** albo ✕ anuluje.
  - **＋ Z odniesienia** – nowa reguła z celem z wybranych scen odniesienia z innych warstw (`scene:A|scene:B` – przesunięcie, gdy na antenie jest którakolwiek), od razu w trybie „Ustaw z kanwy”. Przykład: belka, odniesienie ticker, ＋ Z odniesienia, przeciągnięcie belki w górę, aż przyciągnie się nad tickerem, Enter.
  - W podglądzie 👁 pasek na dole kanwy ma przy każdej scenie-celu listę **danych celu**: *domyślne* albo strona Trio tej sceny (np. belka z dwoma wierszami) – scena odniesienia i obrys celu w regułach krawędzi biorą jej wartości.
  - Podgląd i ustawianie to tylko widok kanwy – do sceny trafia wyłącznie zatwierdzona reguła (`dock[{target, dx, dy, dur, ease, edge, gap, back}]`). Przesunięcie i obrysy w podglądzie liczą te same funkcje co wyjście (`dockShift`, `restRect` z `renderer.js`); łańcucha celów (przesunięcia scen odniesienia z ich własnych powiązań) podgląd nie pokazuje. Pola `ease`, `edge`, `gap`, `back` wymagają VizRS CG System 26.11.9 – starszy serwer odrzuci zapis sceny z nimi.
- **Prowadnice** (⌗ w rogu kanwy; ▢ Safe pokazuje / ukrywa): EBU R 95 akcja 93% i grafika 90%, kadr 4:3 (center cut) i grafika 4:3 (67,5% × 90%), kadr 14:9, dawny tytuł SD 80%, środek, trójpodział, siatka 10–200 px.
- **Tło kanwy** (▦): szachownica ciemna / jasna, czarne, szare, białe, chroma zieleń / niebieski, własny kolor albo obraz referencyjny z zasobów (np. kadr programu). Tylko podgląd – nie trafia do sceny ani na wyjście.
- **Zaokrąglenie rogów i boków** (prostokąt, kod QR, obraz; panel Właściwości → Wygląd → **zaokrąglenie**): pole **wszystkie rogi** (`radius`) i przycisk **▸ osobno** rozwijający schemat prostokąta – pola rogów w narożnikach (↖ róg, róg ↗, ↙ róg, róg ↘), pola boków na krawędziach (bok górny / dolny / lewy / prawy – oba rogi przy boku: bok górny = 20 → zaokrąglona tylko góra), w środku podgląd kształtu rogów (w skali krótszego boku elementu). Schemat jest rozwinięty sam, gdy któryś róg albo bok jest użyty (• przy „osobno”). Róg, przy którym ustawione są dwa boki, jest eliptyczny (poziomo bok górny/dolny, pionowo lewy/prawy); ustawiony róg ma pierwszeństwo przed bokami. Puste pole (w scenie `-1`; prawy klik na etykiecie) dziedziczy: róg → z boków → „wszystkie rogi”; szara wartość w pustym polu to wynik dziedziczenia. **wyczyść rogi i boki** usuwa wszystkie nadpisania jednym krokiem cofania. Przeciąganie etykiety zaczyna od bieżącego zaokrąglenia. Właściwości `radiusTL`…`radiusBL`, `radiusL`…`radiusB` są animowalne i rysowane tak samo na antenie (CG System, także renderer natywny).
- Ustawienia prowadnic, przyciągania i tła pamięta strona w `localStorage` (`vizrs.canvas`), scen odniesienia – `vizrs.refs` (wybór per scena, krycie, kolejność, czas, przyciąganie, ostrzeżenie), położenia względem innej sceny – `vizrs.rel` (cel, odstęp, tryb dock); dla tej instalacji okna, nie w `show.json`.

Pozycje strony wywołują `window.__vizrsCmd(akcja)`. Ich skróty (Ctrl+S, Ctrl+Z, Ctrl+Y, Ctrl+D, Delete, Shift+1/2/3, Ctrl+1/2/3, Tab, Shift+R, Alt – pomiar, Spacja, M; na osi czasu także Ctrl+A / C / V i ←/→ dla kluczy) obsługuje strona, nie powłoka okna – dzięki temu działają prawidłowo także w polach tekstowych; menu je tylko pokazuje. Na macOS strona przyjmuje też ⌘ zamiast Ctrl.

**Układ paneli:** rozdzielacze między panelami (przeciągnięcie; dwuklik – rozmiar domyślny). Okno węższe niż 1700 px CSS (np. 1920×1080 przy 125 % = 1536 px) startuje z węższymi panelami: drzewo 260 px, właściwości 300 px, oś czasu 210 px (zamiast 270 / 350 / 260). Ctrl+1 / 2 / 3 chowa i pokazuje drzewo / właściwości / oś czasu, Tab (i ▣ w rogu kanwy) – tylko kanwa, drugi raz wszystko jak było. Rozmiary i panele schowane pojedynczo są zapamiętane (`localStorage` strony: `vizrs.artistLayout`, `vizrs.artistPanels`); „tylko kanwa” nie przechodzi na następny start. Przewijane panele wygaszają dół, dopóki niżej jest treść (paski przewijania WebKitGTK są nakładane i widać je dopiero przy ruchu kursora); lista rozwijana ucięta w wąskim panelu pokazuje wybraną pozycję w podpowiedzi. Cofnij / Ponów w menu synchronizują się ze stanem aktywności zgłaszanym przez stronę (`sync_menu`).

### Oś czasu – ruch i klucze w jednym widoku

Plan: `../VizRS CG System/docs/plany/PLAN-jeden-ruch.md` (J1–J4). Format sceny bez zmian: presety ruchu to `node.motion`, klucze – `anim`; renderer składa jedno z drugim.

- **Jeden widok** (dawny przełącznik „≣ Sekwencja” usunięty): każdy element z ruchem albo kluczami ma **wiersz elementu** z klipami presetów – wejście (niebieski), efekt tekstu IN / OUT (cieńszy pasek pod spodem), pętla (kreskowany pas od końca wejścia do ostatniego stopu), wyjście (pomarańczowy, od ostatniego stop pointu); czasy liczone jak w rendererze (`motion.js`: opóźnienie, „po węźle”, rozłożenie tekstu). Pod wierszem elementu – wiersze kluczy jego właściwości; ▾ / ▸ zwija je (zwinięty wiersz pokazuje „◆ liczba”). Zaznaczony element jest na górze i ma wiersz zawsze (także bez ruchu – żeby dodać preset).
- **Klipy myszą:** przeciągnięcie – opóźnienie, prawa krawędź – czas (Shift – co 0,05 s); klip wejścia przeciągnięty **w pionie** na wiersz innego elementu ustawia „po węźle” (wchodzi po jego wejściu; pętla sekwencji jest odrzucana), ↳ na klipie i przy nazwie. **Klik** w klip – głowica na jego początku i zakładka **Ruch** na tej fazie. **Dwuklik** albo prawy klik w pusty wiersz elementu – menu „＋ wejście / wyjście / efekt tekstu IN / OUT / pętla” (tylko brakujące) i „Zrób preset z kluczy”. **Prawy klik** w klip – „Rozbij na klucze”, „Pokaż w zakładce Ruch”, „Usuń”.
- **Klucze i presety razem:** wiersz klucza właściwości, którą zmienia też preset, ma znacznik **„+ preset”** (składają się). **Rozbij na klucze** (jedna faza; „◆ Na klucze” w pasku – obie) nie odmawia przy istniejących kluczach: preset dodaje się do ścieżki – położenie, skos, rozmycie, przycięcie przez różnicę, krycie i skala przez iloraz względem spoczynku w chwili startu fazy. Typy bez odpowiednika w kluczach (przesłony, obroty, odwrócenia, pętle, efekty tekstu) – pozycja nieaktywna z podpowiedzią. **Z kluczy** (◇ w pasku albo menu wiersza) bierze zaznaczone klucze (klik, Shift, ramka na osi) – tylko ich właściwości; odmawia, gdy element ma już preset tej fazy.
- **Zakładka Ruch:** na górze **Klucze (◆)** – przycisk na każdą właściwość z kluczami (skok do ścieżki, zaznaczenie pierwszego klucza, głowica na nim); niżej fazy w kolejności czasu: wejście, tekst IN, pętla, wyjście, tekst OUT, efekt tła, punkt ruchu, „po węźle”.
- **Maska warstwy** (J5, właściwość „maska (węzeł)” w panelu Właściwości – grupa Maska): nazwa węzła z tej samej grupy; jego prostokąt przycina element razem z ruchem presetów. Format i zachowanie opisuje DOKUMENTACJA CG System §4.3; kanwa rysuje to rendererem z CG System. Automatyczna szerokość tła względem tekstu – istniejące Autofollow (`follow`, oś, margines, minimum).
- **Zaznaczanie i usuwanie kluczy:** klik – jeden klucz (klik bez przesunięcia w klucz z większego zaznaczenia zawęża je do niego), Shift+klik – dołóż / odejmij; **ramka** – Shift+przeciągnięcie od wiersza klucza albo elementu (Ctrl – dołóż do zaznaczenia); **dwuklik w nazwę** wiersza klucza – wszystkie klucze tej właściwości, wiersza elementu – wszystkie klucze elementu (Ctrl – dołóż); **◆◆** w nagłówku osi albo **Ctrl+A** na osi – wszystkie klucze sceny. Przy kilku zaznaczonych pasek klucza pokazuje ich liczbę, **krzywą dla wszystkich**, **Δ wart.**, **⇄** i usuwanie; przeciągnięcie jednego przesuwa wszystkie. **Delete** / Backspace albo kosz – usuwa zaznaczone klucze; na osi bez zaznaczonych kluczy Delete **nie usuwa elementu** (jak Dope Sheet w Blenderze) – tylko podpowiedź, element usuwa się na kanwie albo w drzewie. **✕◆** – usuwa **wszystkie klucze sceny** po dwóch potwierdzeniach (presety ruchu zostają; Ctrl+Z przywraca). Kliknięcie osi najpierw zatwierdza edytowane pole (właściwość, czas), żeby Delete nie trafiał w to pole.
- **Przesuwanie kluczy:** przeciągnięcie (Shift – przesunięcie co 0,05 s) albo **←/→** na osi – zaznaczone klucze o **klatkę**, Shift+←/→ – o 10 klatek (jak Alt+←/→ w After Effects; z Alt też działa); ↑/↓ przy zaznaczonych kluczach nic nie robią (nie przesuwają elementu). Klatka = 1/25 s: scena nie zapisuje klatkażu, kanał nadaje 25 kl./s (`/output?fps=25`, domyślne `--fps 25` `vizrs-render` w CG System). Zaznaczenie przesuwa się razem – nie schodzi poniżej 0 ani za koniec sceny (odstępy kluczy zostają); każde naciśnięcie i każde przeciągnięcie to jeden krok cofania.
- **Przyciąganie kluczy:** przeciągany klucz przyciąga się (8 px, niezależnie od powiększenia osi) do głowicy, stop pointów, markerów, początku i końca sceny oraz kluczy spoza zaznaczenia – różowa linia jak na kanwie; **Ctrl** / ⌘ w trakcie – bez przyciągania.
- **Rozciąganie w czasie** (After Effects): **Alt+przeciągnięcie** pierwszego albo ostatniego klucza zaznaczenia (co najmniej dwa klucze w różnych czasach) skaluje czasy wszystkich zaznaczonych względem przeciwnego skraju (kotwica); przeciągany skraj przyciąga się jak wyżej, nie mija kotwicy (najmniej klatka), zostaje w scenie. Po puszczeniu komunikat z procentem rozciągnięcia. Alt+przeciągnięcie środkowego klucza – zwykłe przesunięcie. Na Linuksie menedżer okien może przechwytywać Alt+przeciągnięcie (przesuwanie okna) – wtedy trzeba zmienić jego klawisz w ustawieniach pulpitu.
- **⇄ Odwróć w czasie** (pasek kilku kluczy; After Effects „Time-Reverse Keyframes”): czasy zaznaczonych kluczy odbite w zakresie całego zaznaczenia (wartości jadą „od końca”). Krzywa klucza (`e`) dotyczy odcinka do następnego klucza, więc na każdej ścieżce przechodzi na klucz, który po odwróceniu zaczyna ten sam odcinek, z zamianą **in ↔ out** (inout, linear bez zmian); ostatni klucz zaznaczenia na ścieżce dostaje krzywą odcinka wychodzącego poza zaznaczenie. `back` (przeskok na końcu) i `hold` zostają – odwrotności w krzywych sceny nie mają.
- **Δ wart.** (pasek kilku kluczy): liczba dodana do wartości wszystkich zaznaczonych kluczy (np. `+50`, `-10`, Enter), z granicami właściwości – tylko gdy zaznaczone klucze należą do **jednej właściwości liczbowej** (także kilku elementów). Przy kluczach różnych właściwości albo właściwości nieliczbowej pole jest wyłączone, a podpowiedź mówi dlaczego (różne jednostki – jak w After Effects).
- **Menu wiersza klucza** (prawy klik w nazwę albo pas wiersza właściwości): **Zaznacz klucze** (jak dwuklik w nazwę), **Usuń klucze tej właściwości** (bez pytania – Ctrl+Z), **Usuń klucze elementu** (jedno potwierdzenie; presety ruchu zostają).
- **⏺ Auto-klucz** (nagłówek osi, czerwony – włączony; pasek osi ma wtedy czerwoną linię): każda zmiana animowalnej właściwości – panel Właściwości, przeciąganie i uchwyty na kanwie, strzałki – tworzy albo poprawia klucz w bieżącym czasie, **także gdy właściwość nie ma jeszcze ścieżki** (pierwszy klucz; wartość sprzed zmiany zostaje w `props`, jak przy ◆). Bez auto-klucza klucz dopisuje się tylko do istniejącej ścieżki. Domyślnie wyłączony; stan okna w `localStorage` (`vizrs.autoKey`), nie w scenie.
- Pasek **SEKWENCJA** (kaskada, po kolei, kopiuj ruch, na klucze, z kluczy, usuń ruch, dopasuj) i pasek zaznaczonego klucza są widoczne zawsze.

## 5. Pliki

- **Zapisz jako:** pobrania strony (eksport sceny, paczka) otwierają systemowe okno zapisu (wtyczka `tauri-plugin-dialog`).
- **Import:** Importuj…, przeciągnięcie na okno, `PLIK` w wierszu poleceń albo otwarcie skojarzonego pliku.
  Plik (do 512 MB) trafia do strony porcjami po 3 MB (`window.__vizrsFile.begin/chunk/end`); o imporcie decyduje strona.
  Rozszerzenia: `cgpack`, `json`, `png`, `jpg`, `jpeg`, `webp`, `gif`, `svg`, `mp4`, `webm`, `ttf`, `otf`, `woff`, `woff2`.
- **Przenoszenie grafiki – tylko `.cgpack`:** Eksportuj scenę zapisuje bieżącą scenę jako paczkę (z grafikami, czcionkami
  i stronami), Paczka .cgpack… – wybrane sceny. Importuj… przyjmuje paczkę `.cgpack` i dawny eksport
  sceny `.vizrs.json` (tylko odczyt, ten sam import co paczka, raport o brakujących plikach). Zasady: DOKUMENTACJA CG System §8.7.
- **Plan importu** (okno `pack-ui.js`, wspólne z Trio): przed zapisem stan każdej sceny i pliku; scena o tym samym `id` w innej wersji
  albo inna scena o tej samej nazwie czeka na wybór – **Zaktualizuj istniejącą** (strony zostają), **Dodaj jako kopię** („nazwa (2)”)
  albo **Pomiń**; nowa scena dostaje `id` z paczki (późniejsza **⇧ Wyślij** i ponowny import rozpoznają ją bez duplikatu). W pracy
  na serwerze plan obejmuje też strony (numer, nowy numer, przesunięcie, pominięcie); w pracy lokalnej strony pomija – zaimportuje je
  Trio z tej samej paczki. Po imporcie lista scen jest wczytywana od nowa (zaktualizowana scena nie dubluje się na liście).
- **Sceny z serwera na tym komputerze** (Plik → Importuj sceny z serwera na tym komputerze…): sceny zrobione dawniej w Artist na serwerze `vizrs` uruchamianym na tym samym komputerze. Okno czyta jego domyślny katalog danych (Linux `~/.local/share/vizrs`; `src/legacy.rs`, tylko odczyt), składa paczkę z grafikami i czcionkami i pokazuje zwykły plan importu. Danych serwera nie zmienia, serwer może działać. Gdy katalogu nie ma – komunikat.
- **Własne czcionki i grafiki** (⤒ przy polu, „＋ Wgraj i dołącz”, przeciągnięcie, skojarzenie, import paczki) trafiają do zasobów
  wg reguł plików paczki z CG System (`cgpack.assetPlacer`, DOKUMENTACJA CG System §8.7): nazwa jak na serwerze, czcionka już wgrana
  (ta sama treść, pod dowolną nazwą) nie powstaje drugi raz – element dostaje istniejącą, nic nie jest nadpisywane (zajęta nazwa,
  także różna tylko wielkością liter → `nazwa_2.ext`). Komunikat mówi, który plik został użyty.
- **Pole font wpisane ręcznie:** nazwa bez rozszerzenia, w innej wielkości liter albo sprzed poprawienia przez serwer
  (`moja czcionka` → `Moja_Czcionka.ttf`) wskazuje czcionkę z zasobów, a wbudowana rodzina dostaje kanoniczną pisownię
  (`barlow condensed` → `Barlow Condensed`); inna nazwa zostaje (Google Fonts). Nazwa pliku czcionki, której nie ma w zasobach – ostrzeżenie.

## 6. Zamykanie i kopia robocza

- Zamknięcie okna ze zmianami pyta stronę (ona zna stan i umie zapisać); strona pokazuje **systemowe okno dialogowe**
  „Zapisać zmiany przed zamknięciem?” (Zapisz · Nie zapisuj · Anuluj) i odpowiada `close` albo `stay`.
  Gdy strona nie odpowie w 5 s, kolejne zamknięcie nie pyta.
- Zakończ (Ctrl+Q): okna bez zmian zamykają się od razu, ze zmianami – po kolei.
- **Kopia robocza:** strona zapisuje niezapisaną scenę komunikatem `draft`; okno trzyma ją w `drafts/<skrót>.json` w katalogu stanu
  (skrót z adresu serwera – w pracy lokalnej z katalogu danych – i identyfikatora sceny, do 16 MB). Po otwarciu tej sceny okno oddaje kopię stronie (`__vizrsCmd('draft', …)`).

## 7. Osobne instancje okien

Każde okno Artist to **osobna instancja** (osobny proces) z własnym trybem pracy – np. okno 1 pracuje lokalnie, okno 2 na serwerze VPS, okno 3 na innym serwerze. Plik → Połącz z serwerem… przełącza tylko swoje okno.

- **Plik → Nowe okno** (CmdOrCtrl+Shift+N) uruchamia nową instancję (`--instance`, ten sam katalog danych; token z wiersza poleceń przez `VIZRS_TOKEN`, nie w argumentach). Kolejność wyboru trybu – jak przy starcie (§2): `--connect`, zapisane „łącz przy uruchomieniu”, praca lokalna.
- **Kilka okien lokalnych naraz, niezależnych od siebie:** magazyn lokalny katalogu danych działa w **osobnym procesie bez okna** (`--store-daemon`, `src/shared.rs`) – jedyny zapisujący na `show.json` (`.vizrs.lock`), a każde okno lokalne łączy się z nim własnym pośrednikiem, jak z serwerem. Zamknięcie (albo awaria) jednego okna nie rusza pozostałych. Okno daje znać magazynowi co kilka sekund (`POST /native/alive`); bez sygnału przez 20 s (`VIZRS_STORE_IDLE`) magazyn zwalnia katalog i kończy pracę. Adres i sekret magazynu – `stores/<skrót katalogu>.json` w katalogu stanu (tylko dla właściciela); okno, które go nie znajdzie (albo magazyn nie odpowiada), uruchamia nowy. Zmiany z jednego okna widać w pozostałych (zdarzenia `/events`), a **blokady scen** działają jak w serwerze: scena otwarta w innym oknie – komunikat „Scena jest edytowana przez Operator NNN – zapis może zostać odrzucony” (nazwa operatora strony, osobna dla każdego okna); jednoczesne zapisy tej samej sceny rozstrzyga rewizja (konflikt 409). Katalog trzymany przez inny program (`vizrs` – okno dołącza do niego; starszy Artist) albo inny błąd pracy lokalnej – nowa instancja otwiera „Połącz z serwerem” z powodem pod nagłówkiem (dawniej – komunikat i koniec programu).
- **Kolejne uruchomienie programu** (ikona, menu systemu, `vizrs-cg-artist connect`): pierwsza instancja odbiera je przez `tauri-plugin-single-instance` (Linux, Windows, macOS) i otwiera jako nową instancję z tymi argumentami; **plik** (`.cgpack`, skojarzenie, Finder) importuje u siebie, w aktywnym oknie. Pierwsza instancja bez połączenia (samo okno „Połącz z serwerem”) wysuwa to okno.
- **Schowek elementów** jest wspólny dla instancji – plik `artist-clip.json` w katalogu stanu (`/native/clip`, §12): kopiowanie z okna lokalnego i wklejanie w oknie serwera (i odwrotnie) działa. Ustawienia strony w `localStorage` (układ paneli) zależą od portu strony – pierwsze okno lokalne i pierwsze serwerowe mają stałe porty, kolejne – losowe.

## 8. Połączenie z serwerem

Okno „Połącz z serwerem” (Plik → Połącz z serwerem…, CmdOrCtrl+Shift+K, `connect`) jest wbudowaną stroną aplikacji `ui/connect.html` (frontendDist Tauri) z uprawnieniem `capabilities/connect.json` pozwalającym na komunikację przez komendę `ipc`. Lista do 20 serwerów w `connections.json` (prawa tylko dla właściciela); token zapisywany tylko na życzenie; opcja „łącz przy uruchomieniu”. Przed przełączeniem okno sprawdza `GET /api/state` z tokenem – `http://` i `https://` przez klienta `ureq` (TLS rustls; zły certyfikat = błąd) – i zgłasza brak serwera, zły token albo token wyjścia (403). **Konto panelu VizRS CG Playout** (serwer z `--panel-login` i włączonym logowaniem w pakiecie): zamiast tokenu login i hasło – program woła `POST /login`, zatrzymuje identyfikator sesji z ciasteczka `vizrs_session` (hasło nie zostaje w programie) i od tej chwili dokleja `Cookie: vizrs_session=…` zamiast `Authorization: Bearer` (pośrednik strony, zdarzenia `/events`, wysyłka scen). Sesja zapisuje się w `connections.json` w miejscu tokenu jako `session:<id>` przy „zapamiętaj token albo sesję konta” (znak `:` nie występuje w tokenach); lista zapisanych pokazuje „zalogowano kontem”, a pole tokenu sesji nie pokazuje. Bez tokenu i bez konta okno sprawdza `GET /login/info` i prosi o login i hasło, gdy serwer je przyjmuje; wygasła sesja – „zaloguj się ponownie”.

Po przełączeniu na serwer zdalny (lub dołączeniu do serwera `vizrs` na katalogu danych) wbudowany serwer strony w procesie okna działa jako **pośrednik** (`src/local.rs`: `start_remote`, `proxy`). Zapytania `/api`, `/assets`, `/events` są przekazywane do serwera zdalnego z tokenem trzymanym w procesie okna. **Token nie trafia do strony w WebView**, a adres strony w oknie pozostaje niezmienny (`http://127.0.0.1:<port>`). Przy przełączeniu na inny serwer albo na pracę lokalną poprzedni pośrednik zamyka gniazdo (`http::Stop`) – nie nasłuchuje dalej i nie trzyma tokenu starego serwera.

Uruchomione jako `connect` (bez `--connect` i bez zapisanego łączenia przy uruchomieniu) okno nie ma jeszcze serwera:
nagłówek pokazuje „Teraz: nie połączono”, a prośba kolejnego uruchomienia tylko wysuwa okno połączenia. Zamknięcie okna bez wyboru kończy program.

Przycisk **Zapisz bez łączenia** dopisuje adres i token do listy bez łączenia się i bez zamykania okna – wystarcza do wysyłki z pracy lokalnej (§13). Serwera nie sprawdza; wymaga „zapamiętaj token”, żeby zapisać token.

Przycisk **Praca lokalna (bez serwera)** wraca do magazynu lokalnego (albo do `vizrs` pracującego na katalogu danych).

**Token i sprawdzenie serwera:** puste pole tokenu (i `--connect` bez `--token`, i łączenie przy uruchomieniu) = token zapisany dla tego adresu, a gdy go nie ma – token zapisany dla **tego samego hosta** pod innym adresem (np. `https://cg.pl` przez proxy i `http://cg.pl:8788` wprost). Przed przełączeniem okno pyta serwer `GET /api/state` z tokenem (brak serwera, „Serwer wymaga tokenu.”, „Serwer odrzucił token.”, token tylko do wyjścia OBS). To samo przy starcie z `--connect` albo z zapisanym łączeniem przy uruchomieniu: gdy się nie uda, otwiera się okno połączenia z wpisanym adresem i powodem (dawniej – pusty edytor z błędem „wymagany token” na pasku).

## 9. Most strona → okno

Strona wysyła komunikaty przez `window.__vizrsPost(tekst)`. W Tauri obiekt `window.ipc` należy do wry/Tauri i jest niezapisywalny, więc okno wstrzykuje `IPC_SHIM`:
```javascript
(() => {
  window.__vizrsPost = (m) => { window.__TAURI_INTERNALS__.invoke('ipc', { body: String(m) }).catch((e) => console.error('ipc', e)); };
  window.__vizrsShell = { version: '__VERSION__', app: 'cg-artist' };
})();
```

Uprawnienia dostępu do komendy Tauri `ipc` definiują pliki w `capabilities/`:
- `capabilities/connect.json`: uprawnienie dla okna `connect` (`ui/connect.html`),
- `capabilities/artist.json`: uprawnienie dla okien `artist-*` ograniczone do `http://127.0.0.1:*/*`.

Komenda `ipc` przekazuje komunikat do białej listy w `src/bridge.rs`:

| Prefiks | Od kogo | Komunikaty |
|---|---|---|
| `app:` | tylko strona z serwera w oknie (magazyn lokalny albo pośrednik serwera – `http://127.0.0.1:*`) | `state` (tytuł ≤ 200 znaków, `dirty`, `undo`, `redo`, `scene` ≤ 128), `close`, `stay`, `draft` (`id` ≤ 128, `data` ≤ 16 MB albo `null` = usuń), `dialog` (`id` u32, `kind` info/warning/error, `title` ≤ 200, `text` ≤ 4000 znaków, `buttons` 1–3 różne etykiety ≤ 40 znaków) |
| `connect:` | tylko okno połączenia (`ui/connect.html`) | wybór, zapis i usunięcie serwera |
| `probe:` | skrypt `--probe` | wynik testu |

Wszystko inne jest ignorowane. Okno → strona: `window.__vizrsCmd(akcja[, dane])`, `window.__vizrsFile`, `window.__vizrsDialog(id, n)` –
numer wybranego przycisku okna dialogowego (pierwszy = 0; zamknięcie okna dialogowego = ostatni, „anuluj”).
Okno dialogowe (`tauri-plugin-dialog`: GTK, TaskDialog, NSAlert) jest modalne dla okna strony; pierwszy przycisk jest domyślny.

## 10. Pliki użytkownika

| Plik | Linux | Windows | macOS |
|---|---|---|---|
| dane Artist | `--data`, domyślnie `~/.local/share/vizrs-cg-artist/`: `show.json`, `assets/`, `animpresets.json`, `kopie/` (§12) | `%LOCALAPPDATA%\VizRS CG Artist` | `~/Library/Application Support/VizRS CG Artist` |
| zapisane serwery | `~/.config/vizrs/connections.json` (`VIZRS_CONFIG` – inny katalog) | `%APPDATA%\VizRS\connections.json` | `~/Library/Application Support/VizRS/connections.json` |
| wygląd okna | `~/.config/vizrs/window.json` | `%APPDATA%\VizRS\window.json` | `~/Library/Application Support/VizRS/window.json` |
| kopie robocze | `~/.local/state/vizrs/drafts/` | `%LOCALAPPDATA%\VizRS\drafts\` | `~/Library/Logs/VizRS/drafts/` |
| skojarzenia plików | `packaging/pl.vizrs.CgArtist.xml`, `linux/desktop.hbs` (.deb, .rpm, AppImage) | rejestr (.msi, instalator NSIS) | `Info.plist` (.dmg) |

Klucz w `window.json`: `cg-artist` (rozmiar, położenie, maksymalizacja, powiększenie, ostatnia scena). Bez zapisanego wyglądu okno Artist otwiera się zmaksymalizowane. Zapisy są atomowe; uszkodzony plik = wartości domyślne.

## 11. Budowa i testy

Kompilacja programu na Linuksie:

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libxdo-dev libssl-dev
cargo build --release
```

Budowa paczek instalacyjnych (bundler Tauri):

```bash
npx --yes @tauri-apps/cli@2 build
```

Paczki instalacyjne generowane przez bundler:
- **Linux:** `.deb`, `.rpm`, `AppImage` (wymaga Ubuntu 22.04+ / WebKitGTK 4.1); `.flatpak` – niżej. W paczkach zawarty jest wpis menu z szablonu `linux/desktop.hbs`, skojarzenia `.cgpack` i plik typów MIME `packaging/pl.vizrs.CgArtist.xml`.
- **Windows:** instalator NSIS (`.exe`) oraz pakiet `.msi` (WebView2).
- **macOS:** obraz dysku `.dmg` – `_aarch64.dmg` (Apple Silicon) i `_x64.dmg` (Intel, od 26.12.1); wymaga macOS 11.0+, WKWebView.

**Flatpak:** `tools/flatpak.sh PACZKA.deb WYNIK.flatpak` układa pliki z gotowej paczki `.deb` w paczce Flatpak `pl.vizrs.CgArtist` (sam program `flatpak`, bez kompilacji; przy budowie potrzebny runtime `org.gnome.Platform//50` z Flathuba). U użytkownika runtime instaluje się razem z paczką. Dane, zapisane serwery i logi leżą w `~/.var/app/pl.vizrs.CgArtist/`, osobno od `.deb` i AppImage – sceny między nimi przenosi `.cgpack`. Uprawnienia: sieć, ekran, GPU i katalog domowy (pliki przeciągnięte i podane w wierszu poleceń).

Strona Artist leży w `web/`. `artist.html` (z modułami skryptu w `web/editor/`), `native.js` i `native.css` rozwija to repo; reszta (moduły rysowania, `ui.css`, `vizrs-ui.css` – wspólny rdzeń wyglądu rodziny VizRS, wzór: panel VizRS CG Playout –, fonty i `fonts.css`)
to kopie z VizRS CG System – `tools/sync-cg.sh [katalog-CG]` kopiuje, `tools/sync-cg.sh --check` sprawdza identyczność
(CI pobiera CG System w wersji z `web/CG_SYSTEM`). Zmiana rysowania zawsze najpierw w CG System.

Bramka przed commitem: `tools/sync-cg.sh --check`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build --release`.
Testy jednostkowe: `cargo test`.

CI (`.github/workflows/ci.yml`; wypchnięcie na `main`, PR, ręcznie; wywoływany też przez `release.yml`):
- `gate`: Ubuntu 22.04 – sprawdzenie modułów CG System, fmt, clippy, `cargo test`,
- `build`: macierz trzech systemów (Linux `ubuntu-22.04`, Windows `windows-latest`, macOS `macos-latest` – Apple Silicon – i `macos-15-intel` – Intel) – kompilacja release, paczki bundlera Tauri oraz test dymny `tests/e2e/smoke.js` na wszystkich trzech platformach,
- `e2e`: test w działaniu pod Xvfb na Linuksie z serwerem `vizrs` zbudowanym z CG System w wersji z `web/CG_SYSTEM` oraz edytor scen w Chromium (`tests/e2e/editor.js`, Playwright).

**Wydanie** (`.github/workflows/release.yml`): podnieś `version` w `Cargo.toml` i `tauri.conf.json` oraz sekcję w `CHANGELOG.md`, potem
`git tag v<wersja> && git push origin v<wersja>` – albo Actions → Release → Run workflow (bez `publish` = szkic; szkice usuwa
Actions → Usuń szkic wydania). Workflow uruchamia całe CI tego commita i dopiero po zielonym przebiegu dołącza paczki z joba
`build` (bez drugiej budowy) do jednego wydania GitHub Release wraz z `SHA256SUMS.txt`. Wersja ze znacznika (bez części po
łączniku) musi się zgadzać z `Cargo.toml` i `tauri.conf.json`, łącznik (`-rc1`) = wydanie wstępne; znacznik zawsze `v<wersja>`.

Test dymny (bez serwera, na dowolnym z 3 systemów):
```bash
node tests/e2e/smoke.js ŚCIEŻKA-DO-PROGRAMU
```
Sprawdza uruchomienie, magazyn lokalny, zapis sceny, przekazanie pliku od okna i zwolnienie blokady.

Test w działaniu (okna na kilka sekund; na Linuksie test sam uruchamia się na ekranie wirtualnym `xvfb-run` z `dbus-run-session`, jak w CI – okno zasłonięte na pulpicie, zwłaszcza na Waylandzie, nie odświeża nakładek kanwy (WebKit wstrzymuje `requestAnimationFrame`) i sondy dawały fałszywe błędy; `VIZRS_E2E_DESKTOP=1` – okna na pulpicie):

```bash
node tests/e2e/okno.js [ścieżka-do-vizrs] [ścieżka-do-vizrs-cg-artist]
```

Domyślnie `../VizRS CG System/source/target/release/vizrs` (albo `VIZRS_BIN`) i `target/release/vizrs-cg-artist`.
Sprawdza pracę lokalną bez serwera (strona z binarki, zapis do `show.json`, zasoby, brak stron Trio), most okna (pytanie
przy zamykaniu, plik od okna), osobne instancje okien (nowe okno jako osobny proces, dwa okna lokalne na wspólnym magazynie z blokadą sceny, zwolnienie katalogu po ostatnim oknie, wspólny schowek), wzajemną blokadę katalogu z `vizrs`, dołączanie do `vizrs` na katalogu danych
przez pośrednika, okno połączenia (token, zapis, prawa pliku, „Praca lokalna”) i to, że strona serwera nie przełącza okna na inny adres.
Bez programu `vizrs` kroki z serwerem są pomijane. Katalogi konfiguracji i stanu są tymczasowe (`KEEP_TMP=1` – zostaw je do wglądu).

## 12. Magazyn lokalny

Praca bez serwera: magazyn katalogu danych działa w osobnym procesie bez okna (`--store-daemon`, `src/shared.rs`, §7) – serwer HTTP na `127.0.0.1:<losowy port>` z API na katalogu danych (`src/store.rs`, `src/local.rs`). Okno uruchamia w swoim procesie serwer strony na `127.0.0.1:<stały port>` (wyliczony z katalogu domowego, 20000–31999, osobny dla pośrednika do serwera; zajęty – losowy, np. drugie okno; stały, bo WebKit trzyma `localStorage` – układ paneli, ustawienia podglądu – osobno dla każdego portu) (`src/http.rs`, `src/local.rs`),
który podaje stronę z binarki (`web/`) i jako pośrednik (`src/local.rs`: `proxy`) przekazuje `/api`, `/assets` i strumień `/events` do magazynu (z jego sekretem, `Authorization: Bearer`) albo do serwera zdalnego (z tokenem okna).

| Adres | Działanie |
|---|---|
| `/artist`, `/<moduł>.js`, `/ui.css`, `/vizrs-ui.css`, `/fonts/fonts.css`, `/fonts/<plik>.woff2` | strona i fonty z binarki |
| `GET/PUT /api/show` | cały show; `PUT` z rozbieżnym `rev` → 409 (`?force=1` nadpisuje) |
| `POST /api/scenes`, `PUT /api/scenes/<id>`, `DELETE /api/scenes/<id>` | sceny z rewizją `rev` jak w serwerze (konflikt → 409); usunięcie sceny usuwa też jej strony Trio z pliku |
| `/api/pages`, `/api/playlists`, `/api/rundowns`, `/api/macros` | **400** – obiekty Trio; Artist ich nie tworzy, a istniejące w `show.json` zostawia |
| `GET /api/state` | `{"mode":"local", "rev", "layers":[]}` – strona chowa „Utwórz stronę w Trio” i nie importuje stron z paczek |
| `GET/PUT /api/animpresets` | presety animacji (`animpresets.json`, do 500) |
| `GET/POST/DELETE /api/assets`, `GET /assets/<nazwa>` | zasoby w `assets/`: nazwy jak w serwerze, rozszerzenia obrazów, wideo i fontów, łącznie do 2 GB |
| `POST /api/lock/<rodzaj>/<id>?who=`, `POST /api/unlock/…`, `GET /api/locks` | miękkie blokady jak w serwerze (kilka okien na jednym magazynie): wygasają po 45 s bez odświeżenia, cudza → 409 „konflikt: edytuje …”; `force=1` zwalnia cudzą; do 10 000 |
| `POST /native/alive` | sygnał okna dla magazynu w osobnym procesie (tylko z sekretem magazynu) |
| `GET /events` | zdarzenia zmian (`text/event-stream`) dla wszystkich okien Artist |
| `GET /health` | `instance` blokady – bez sekretu (sprawdza go `vizrs`) |
| `GET/PUT /native/clip` | schowek elementów wspólny dla okien (instancji; także w pośredniku): plik `artist-clip.json` w katalogu stanu, obiekt JSON z listą `nodes`, do 16 MB (więcej → 413, inny kształt → 400); `GET` pustego albo uszkodzonego – `null` |
| `GET /api/backups`, `POST /api/backups/restore/<nazwa>` | kopie zapasowe show od najnowszej: `[{"name", "time" (ms), "scenes"}]` (`scenes: null` – plik uszkodzony); przywrócenie kopii |
| `GET /api/legacy/show`, `GET /api/legacy/assets/<nazwa>` | sceny i pliki serwera `vizrs` z tego komputera, tylko odczyt (§5): `{"dir", "scenes", "assets"}`; brak katalogu → 404 |
| `GET /api/deploy/servers`, `POST /api/deploy/check`, `POST /api/deploy` | wysyłka scen na serwer (§13) |
| `POST /api/native` | „pójdzie natywnie?” (S22, `src/native.rs`; także w pośredniku – odpowiada okno, nie serwer): treść `{"scenes":[…]}` (scena albo całe show, do 1000 scen; inny kształt → 400), odpowiedź `{"cg", "fonts", "native", "total", "scenes":[{"id", "name", "native", "issues"}]}`. Sprawdzenie to `vizrs_model::native::check_scene` z VizRS CG System w wersji `cg` – ta sama lista braków co `vizrs-render check` (powód: `node`, `label`, `kind` – `motion|image|ticker|font`, `slot` – część ruchu, `arg`). Rodziny fontów: przy pracy na serwerze z jego `GET /api/fonts` (`"fonts":"server"`), lokalnie albo gdy serwer jej nie poda – fonty pakietu wbudowane w okno (`"fonts":"window"`) |

- **Dostęp tylko z okna:** jednorazowy sekret (24 bajty generowane przez `getrandom`) w adresie strony (`?token=`) zamienia się
  w ciasteczko `HttpOnly; SameSite=Strict`; bez niego 401. Pośrednik okna do magazynu w osobnym procesie podaje sekret magazynu
  w `Authorization: Bearer` (bez sprawdzania `Origin` – przeglądarka nie wyśle tego nagłówka sama). Nagłówek `Host` musi być adresem magazynu (403 – ochrona przed
  DNS rebinding), zmiany z innego `Origin` → 403. Treść do 64 MB, nagłówki do 64 KB, do 64 połączeń.
- **Blokada katalogu:** `.vizrs.lock` w formacie serwera (`pid`, `addr`, `instance`, `app: "vizrs-cg-artist"`). Serwer `vizrs`
  nie wystartuje na katalogu otwartym w Artist; po awarii martwą blokadę rozpoznaje po `/health`.
- **Zapis:** `show.json` atomowo; przed zapisem kopia `kopie/show-<czas>.json` najwyżej co 5 min, ostatnie 20.
  Przywrócenie: Plik → Kopie zapasowe… – kopia zastępuje wszystkie sceny, a obecny stan najpierw trafia do nowej kopii.
  Sceny inne niż obecne dostają wyższy `rev`, więc okno z otwartą nowszą wersją dostanie konflikt, a nie cicho nadpisze kopię.
  Uszkodzony `show.json` = komunikat przy starcie, plik nie jest nadpisywany.
- **Walidacja:** zapis sceny i import show – pełna walidacja serwera z crate'u `vizrs-model` (VizRS CG System, zależność git
  z tagiem; te same komunikaty co przy wysyłce); odczyt `show.json` przy starcie – kontrola podstawowa (typy, długości, rozmiar
  sceny), żeby surowsza walidacja nie zablokowała otwarcia zapisanych danych.

## 13. Wysyłka na serwer

Praca lokalna → serwer `vizrs` (studio, VPS), z którego Trio wydaje grafikę: **⇧ Wyślij** na pasku albo Plik → Wyślij na serwer…
(przy pracy na serwerze przycisku nie ma – zapis od razu zmienia scenę na serwerze).

- **Serwery:** tylko z listy zapisanych w oknie „Połącz z serwerem”; token bierze okno z `connections.json` („zapamiętaj token”),
  strona widzi tylko adresy. Dodanie serwera: Połącz z serwerem → adres, token, „zapamiętaj token” → **Zapisz bez łączenia**. Ostatnio wybrany serwer strona pamięta (`localStorage`).
- **Sprawdzenie** (`/api/deploy/check`, przy każdej zmianie wyboru): stan każdej sceny na serwerze – te same nazwy co plan importu
  paczki: *nowa* (`new`), *bez zmian* (`same` – serwer bez zmian od ostatniej wysyłki albo scena na serwerze ma tę samą treść, np. po
  imporcie paczki), *zmieniona na serwerze od ostatniej wysyłki* (`changed`), *na serwerze jest scena o tym id, niewysłana stąd*
  (`foreign`, inna treść), *na serwerze jest inna scena o tej nazwie – powstanie druga* (`name-taken`) – oraz warstwy, na których scena
  jest **na antenie** (pytanie przed wysłaniem), i liczba zasobów do wysłania. **nadpisz** pojawia się tylko przy `changed` i `foreign`.
- **Wysyłka** (`/api/deploy`): scena zapisana na dysku (niezapisane zmiany strona najpierw zapisuje), `PUT /api/scenes/<id>`
  z rewizją zapamiętaną po poprzedniej wysyłce (`deploy.json` w katalogu danych, osobno dla każdego serwera). Gdy scenę zmieniono na
  serwerze w międzyczasie, serwer odpowiada 409 – scena czeka na zaznaczenie **nadpisz** (wysyłka bez rewizji). Zasoby sceny
  (`cgpack.sceneAssets`) idą przed sceną wg reguł plików paczki (`deploy::Placer`, ta sama kolejność co `cgpack.assetPlacer`):
  czcionka już obecna na serwerze (ta sama treść) nie jest wysyłana drugi raz, plik o tej samej nazwie i treści jest pomijany,
  nic nie jest nadpisywane bez zgody – zajęta nazwa z inną treścią → `nazwa_2.ext` (a przy ponownej wysyłce ta sama kopia, nie kolejna).
  Odnośniki w scenie na serwerze wskazują plik na serwerze (także zakodowane w adresie, `/assets/Moja%20Czcionka.ttf`); scena lokalna
  zostaje bez zmian. Przypadki reguł plików sprawdza test na wspólnych wektorach z CG System (`tests/cgpack-placer.json`).
- **Pliki o innej treści na serwerze** (np. zmienione logo): serwer od VizRS CG System 26.12.10 podaje skróty plików
  (`GET /api/assets?hash=1`), więc sprawdzenie wymienia takie pliki razem z innymi scenami i stronami, które ich używają (`changed`).
  **nadpisz** przy pliku zastępuje go pod tą samą nazwą (`replace` w `POST /api/deploy`); wyjścia pokażą nowy plik do minuty później
  (pamięć podręczna). Starszy serwer: listy nie ma, plik idzie pod nową nazwą jak dotąd.
- Raport: wysłane sceny i zasoby, pominięte (już na serwerze), pliki zapisane na serwerze pod inną nazwą, konflikty i błędy serwera (walidacja `validate.rs`).
- Klient: HTTP/1.1 przez `ureq` z TLS rustls (`src/client.rs`), `http://` i `https://`, token w `Authorization: Bearer`, odpowiedź do 64 MB, 20 s na żądanie, bez przekierowań (czysty Rust, jednakowy na Linux, Windows i macOS).

## 14. Wygląd natywny

Okno ma wyglądać i zachowywać się jak program systemu, nie jak strona w przeglądarce. Co robi okno (`src/window.rs`: `native_look`, `src/menu.rs`:
`build_menu`, `src/main.rs`: `ask`) i strona (`web/native.js`, `web/native.css` – pliki tego repo):

| Obszar | Linux (WebKitGTK) | Windows (WebView2) | macOS (WKWebView) |
|---|---|---|---|
| Motyw okna | ciemny wariant motywu GTK (pasek menu, okna dialogowe, „Zapisz jako”) | ciemny pasek tytułu i menu | ciemny wygląd programu (także NSAlert, NSSavePanel) |
| Start okna | okno niewidoczne do wczytania strony (najwyżej 3 s) – bez pustej białej strony | to samo + tło okna jak strony | to samo + tło okna jak strony |
| Pytania strony | `confirm`/`alert` → systemowe okno dialogowe z własnymi przyciskami (Zapisz / Nie zapisuj / Anuluj, Usuń…) zamiast okna silnika z adresem `127.0.0.1` w tytule; na macOS WKWebView w wry w ogóle nie pokazuje `confirm` (zwracał „Anuluj”) | | |
| Pole tekstowe | `prompt` → okno strony w układzie przycisków systemu: Linux, macOS – Anuluj, OK; Windows – OK, Anuluj; na macOS wysuwa się spod paska tytułu jak arkusz | | |
| Wygląd i czcionka interfejsu | wspólny wygląd pakietu (zasada Z14, sdorpl/VizRS `PLAN-ui.md`; rdzeń `vizrs-ui.css` z CG System + `ui.css`): ciemne powierzchnie, bursztynowy akcent, pigułki stanu z kropką, okna jak w panelu; czcionka Inter z pakietu (`@font-face` w `vizrs-ui.css`, pliki `/fonts/inter-*.woff2`). Nagłówek w jednym wierszu: logo z ikoną Artist (`web/artist-icon.svg`), lista scen, stan połączenia (pigułka – przeniesiona z paska stanu), akcje bez ramki, Zapisz, język. Kontrolki wspólne z rdzenia, bez lokalnych definicji (PLAN-ui U4): menu kontekstowe `.ctxmenu`, zakładki panelu właściwości `.seg-group`, narzędzia widoku `.tb`, nagłówki okienek widoku `.sec`; w przeglądarce pytania i pola nazwy – okna pakietu `dialogs.js` (w oknie – systemowe, S11); komunikaty i menu kontekstowe – moduły pakietu `toast.js` i `menu.js` (PLAN-ui U5) | | |
| Kontrolki | `color-scheme: dark` – pokrętła liczb, pola wyboru, listy i paski przewijania w ciemnym wariancie | | |
| Paski przewijania | wąskie, ciemne | systemowe nakładane Fluent (Windows 11, WebView2 ≥ 125) | widoczne dopiero nad przewijanym obszarem |
| Funkcje przeglądarki | wyłączone: menu kontekstowe silnika (poza polami tekstowymi), skróty przeglądarki (F3, F5, F7, F12, Ctrl+F/G/H/J/P/R, Ctrl+±/0, Alt+←/→), boczne przyciski myszy (Wstecz/Dalej), przeciąganie obrazów i odnośników z okna, gesty powiększania, „opuścić stronę?” przy wczytaniu ponownie; narzędzia deweloperskie tylko z `VIZRS_DEVTOOLS=1` | + autouzupełnianie formularzy WebView2 | + podgląd odnośników (Force Touch) |
| Okno „Połącz z serwerem” | okno dialogowe: stały rozmiar, wyśrodkowane, nad oknem Artist (okno podrzędne), bez paska menu programu (Windows, Linux), kolejność przycisków systemu | | |

Kanwa (`#stage`) rysuje dokładnie jak antena (`renderer.js`); wygląd interfejsu wokół niej daje rdzeń `vizrs-ui.css`.

## 15. Język interfejsu

Interfejs VizRS CG Artist obsługuje wiele języków (obecnie polski i angielski). Językiem źródłowym w kodzie programu i widokach jest polski, a przekład zapewnia słownik `web/i18n-en.js` (dodanie nowego języka to utworzenie odpowiedniego słownika bez zmian w kodzie widoków). Rdzeń tłumaczeń `web/i18n.js` oraz moduł okna `src/lang.rs` są kopiowane z repozytorium VizRS CG System za pomocą skryptu `tools/sync-cg.sh`. Kompletność słowników weryfikuje bramka `tools/i18n-check.sh` uruchamiana w CI.

**Teksty w kodzie edytora – tak, żeby objął je słownik:** ekstraktor (`tools/i18n-extract.mjs`, kopia z CG System) czyta napisy, szablony (także zagnieżdżone we wstawce `${…}` – osobny tekst; wstawka z HTML dzieli tekst jak znacznik), atrybuty `title` / `placeholder` / `aria-label` / `alt` / `data-hint`, słowa i wersaliki między znacznikami, wartości obiektów `…LABELS` oraz pól `label` / `title` / `placeholder` / `hint` / `short` (także pojedyncze słowa – etykiety `PROPS` z `renderer.js`, ruchu z `motion.js`; obie kopie są w źródłach bramki `tools/i18n-check.sh`). Tekst sklejany operatorem `+` jest dla słownika osobnymi kawałkami – piszemy szablon (`` `Właściwości – ${def.label}` `` daje wzorzec „Właściwości – {label}”, a wstawka-etykieta tłumaczy się dokładnym kluczem). Część stała i jej liczby w jednym szablonie (`` `ściśnięcie: ${pct}%` ``), nie w kilku wstawkach. **Treść użytkownika poza słownikiem:** kanwa i sceny odniesienia (`#stage`, `#refsU`, `#refsO`) oraz nazwy elementów, scen, pól, markerów i presetów są w `translate="no"` – słownik ma też pojedyncze słowa („tekst”, „grupa”), które inaczej podmieniłyby treść grafiki albo nazwę elementu. W podpowiedzi (atrybut) nazwa to wstawka `{name}` wzorca. Wzorzec z dwoma podziałami (nawias w wartości: „maska (węzeł) (mask)”) – `i18n.js` wybiera podział, w którym więcej wstawek ma przekład.

W oknie aplikacji językiem steruje menu **Widok → Język · Language**. Pozycja **Auto** dopasowuje język do ustawień systemu operacyjnego (Linux: zmienne `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG`; macOS: `AppleLanguages`; Windows: `LocaleName`). Wybór ręczny jest zapisywany w pliku `lang` w katalogu konfiguracji pakietu (`~/.config/vizrs`, `%APPDATA%\VizRS`, `~/Library/Application Support/VizRS` lub `VIZRS_CONFIG`), który jest wspólny dla okien wszystkich aplikacji pakietu VizRS. Język można również wymusić zmienną środowiskową `VIZRS_LANG` (kod języka lub `auto`). Okno przekazuje wybrany język stronie przez parametr `?lang=`.

Gdy strona edytora zostanie otwarta bezpośrednio w przeglądarce, lista wyboru języka pojawia się w pasku strony. W oknie aplikacji lista ta jest automatycznie ukrywana, ponieważ wyborem zarządza menu okna.

