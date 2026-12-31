🌐 [English](Settings-and-Files) · **Polski** · [简体中文](Settings-and-Files-ZH) · [한국어](Settings-and-Files-KO)

# Ustawienia i pliki

Język, schemat kolorów, profile urządzeń, ostatnio używany profil i rozmiar okna są zapisane w jednym pliku, `app.ron`:

| System | Położenie |
|---|---|
| macOS | `~/Library/Application Support/baseCreator/apps/lightcreator/app.ron` |
| Windows | `%APPDATA%\baseCreator\apps\lightcreator\app.ron` |
| Linux | `$XDG_DATA_HOME/baseCreator/apps/lightcreator/app.ron`, domyślnie `~/.local/share/baseCreator/apps/lightcreator/app.ron` |

* **Wspólny folder.** LightCreator, MillCreator i PenCreator trzymają dane w jednym folderze, `baseCreator` (tabela pokazuje ustawienia danego programu w jego wnętrzu). **Galeria clipartów jest wspólna**: obrazek zapisany lub pobrany w jednym programie pojawia się w pozostałych (folder `clipart` obok `apps`, z plikiem `index.json` zawierającym nazwę, kategorię, źródło, licencję i autora). Każdy program trzyma własne ustawienia, profile urządzeń, materiały i narzędzia w `apps/<program>/app.ron`. Zmienna środowiskowa `BASECREATOR_DIR` wskazuje inny folder.
* Plik jest zapisywany przy zamknięciu programu. **Usuń go, aby przywrócić domyślne ustawienia**; okno startowe znów poprosi o profil urządzenia.
* Projekty (`.cre`), SVG i G-code zapisujesz tam, gdzie wskażesz. Plik `.cre` jest wspólny z MillCreatorem i innymi programami na baseCreatorze: zawiera rysunek, opis i po jednej sekcji na program. LightCreator zapisuje własną sekcję `laser` (nazwę i obszar roboczy X/Y/Z maszyny, dla której powstał projekt, wybrany materiał z jego warstwami, kolejność warstw) i przy zapisie zostawia nietknięte sekcje innych programów. Nigdy nie zapisuje sterownika, połączenia, portu, kamer ani innych ustawień urządzenia; otwarcie projektu zrobionego dla maszyny o innym obszarze roboczym pokazuje ostrzeżenie, a używane urządzenie pozostaje wybrane przez Ciebie. **Plik → Otwórz ostatnie** (File → Open recent) pokazuje ostatnie 10 otwartych lub zapisanych projektów i plików SVG (też w `app.ron`; **Wyczyść listę** czyści listę; okno startowe pokazuje pierwsze pięć). Plik projektu zawiera też notatki zakładki **Opis** (zapisywane w G-code jako komentarze `; Note:`) i obraz nakładki z kamery.
* W czasie wysyłania zadania do maszyny komputer sam się nie usypia (zamknięcie klapy laptopa nadal go usypia).
* Projekt, który ma już plik, zapisuje się do niego w tle, bez komunikatu; okno pojawia się tylko wtedy, gdy zapis się nie uda, a projekt pozostaje wtedy niezapisany. Po zapisie pod nową nazwą przez 5 sekund widać komunikat **Zapisano plik**. **Ustawienia → Opcje programu…** (Settings → Program options…) ustawia **automatyczny zapis** (domyślnie co 120 sekund): praca bez nazwy pliku trafia do katalogu tymczasowego, plik z nazwą jest zapisywany w miejscu. Każdy otwarty rysunek ma **kartę** nad obszarem roboczym (**Plik → Nowy**, **Otwórz…** i **+** na pasku tworzą kartę, do 10; kropka oznacza kartę z niezapisaną pracą; Ctrl+1 … Ctrl+0 je pokazują, a Ctrl+W zamyka). Obszar roboczy można podzielić na najwyżej trzy panele kart, zobacz [Narzędzia projektowe](Narzedzia-projektowe#widok-i-nawigacja). Zamknięcie programu z niezapisaną pracą pyta, karta po karcie: **Zapisz**, **Odrzuć** (kasuje plik tymczasowy i kończy) lub **Anuluj** (powrót do programu).
* **Pomoc → Pobierz kopię zapasową…** (Help → Download backup…) pyta, gdzie zapisać plik zip z Twoimi ustawieniami (`app.ron`, w obecnym stanie) i całą wspólną galerią `clipart`, z README. **Pomoc → Przywróć z kopii zapasowej…** wczytuje taki plik z powrotem (ustawienia są zastępowane po potwierdzeniu, a obrazki **dodawane** do galerii, więc nic, co w międzyczasie zapisał MillCreator lub PenCreator, nie ginie; MillCreator i PenCreator mają te same dwie pozycje i odrzucają kopię zrobioną w innym programie); gdy przy starcie nie znaleziono plików profili, okno startowe proponuje to zielonym przyciskiem. W pliku są też presety warstw; przywracanie zastępuje nimi obecną listę, a starsza kopia bez presetów ich nie rusza. W pliku są też urządzenia sterujące; przywracanie zastępuje nimi obecne we wszystkich trzech programach.
* **Pomoc → Eksportuj diagnostykę (zip)…** pyta, gdzie zapisać plik zip do dołączenia do zgłoszenia błędu: `info.txt` (wersja, system, urządzenie, połączenie), `device.json` (urządzenie, z ukrytymi hasłami w adresach), `settings.txt` (bez klucza serwera WWW i listy ostatnich plików), `console.txt` (to, co przeszło przez łącze z maszyną, bez odpytywań o stan) i `project.cre` (otwarty projekt). Przejrzyj go przed wysłaniem: zawiera Twój projekt.
* **Aktualizacje:** przy uruchomieniu program sprawdza, czy na GitHubie jest nowsze wydanie (**Ustawienia → Opcje programu…** to wyłącza); **Pomoc → Sprawdź aktualizacje…** robi to ręcznie, a nowsza wersja otwiera stronę z paczkami.
* Okno ma **własną, płaską, prostokątną ramkę**: pasek tytułu z ikoną, tytułem i otwartym plikiem oraz przyciski minimalizacji / maksymalizacji / zamknięcia. Przeciągnij pasek, by przesunąć okno, dwuklik maksymalizuje, rozmiar zmieniasz za krawędzie (na macOS za prawą i dolną krawędź).
* Menu **Ustawienia** (Settings): **Opcje widoku…** (siatki, tło pola roboczego, kolor obszaru wokół niego, grubość linii, nazwy warstw, nazwy zmiennych, podgląd G-code po zapisaniu), **Opcje programu…** (automatyczny zapis, sprawdzanie aktualizacji, serwer WWW i API), **Wtyczki…**, **Język** (domyślnie angielski) i **Schemat kolorów** (Ciemny, Jasnociemny, Średnio jasny, Jasny oraz ciemny i jasny w kolorach niebieskim, zielonym, fioletowym, brązowym i pomarańczowym; domyślnie Jasnociemny; w okolicy Bożego Narodzenia, sylwestra, Halloween, Wielkanocy i Chińskiego Nowego Roku dochodzi ciemny i jasny schemat świąteczny). Zobacz [Menu](Menu#ustawienia-settings).
* Języki interfejsu (38): English, Polski, Deutsch, Italiano, Suomi, 简体中文, हिन्दी; 日本語, 한국어, 繁體中文, Türkçe, Tiếng Việt, Bahasa Indonesia, Српски, Bosanski; oraz 23 kolejne języki europejskie: Български, Català, Hrvatski, Čeština, Dansk, Nederlands, Eesti, Français, Ελληνικά, Magyar, Íslenska, Gaeilge, Latviešu, Lietuvių, Malti, Norsk bokmål, Português, Română, Slovenčina, Slovenščina, Español, Svenska, Українська. Teksty języków po pierwszych siedmiu są w `assets/lang/` (po jednym pliku na język). Wszystkie języki poza angielskim i polskim powstały z pomocą tłumaczenia maszynowego, więc poprawki od native speakerów są mile widziane. Ikony to pliki SVG, a czcionki (Noto Sans, Mono, SC, KR, Devanagari) są osadzone z `assets/`, więc wygląd jest taki sam na każdym systemie.

## Pasek statusu i kolory przycisków

Pasek statusu na dole pokazuje stan urządzenia (z kropką: zielona po połączeniu) i serwera WWW (wyłączony, włączony z numerem portu albo błąd). Przyciski zapisu są **zielone**, importu **niebieskie**, a usuwania **czerwone** z koszem.

## Drukowanie
**Plik → Drukuj…** (Ctrl+P) drukuje projekt na papierowej drukarce. Strona to jednostronicowy PDF tworzony przez LightCreator: całe pole robocze w skali (przerywana ramka) albo tylko obiekty, jak największe na stronie; tylko obiekty na widocznych warstwach albo wszystkie; A4 lub Letter; margines 0–40 mm. Strona obraca się do poziomej, gdy drukowana część jest szersza niż wyższa, a linia na dole podaje skalę. Warstwy są rysowane swoimi kolorami, wypełnione kształty lekko podbarwione, obrazy w szarości. Gdy obiekty wychodzą poza pole robocze, pojawia się ostrzeżenie (przy opcji całego pola robocze są obcięte na jego krawędzi).

**Drukuj** wysyła stronę do drukarki systemowej: `lp` w macOS i Linuksie (z wyborem drukarek wylistowanych przez system) oraz czasownik **Drukuj** (Print) domyślnej przeglądarki PDF w Windows (drukarka domyślna). Alternatywą są **Zapisz jako PDF…** i **Otwórz PDF** (drukowanie z przeglądarki z większą liczbą opcji). Podglądem wydruku jest sam PDF. Nic z tego nie było jeszcze próbowane na prawdziwych drukarkach.

## Obrazek projektu

Każdy zapis umieszcza w pliku mały obrazek rysunku (PNG, na początku pliku, robiony od nowa przy każdym zapisie). W projekcie chronionym hasłem jest wewnątrz szyfrowania, więc bez hasła nic z rysunku nie widać.

* **Ekran startowy** pokazuje go przy każdym ostatnim projekcie; wskazanie projektu pokazuje większy, z miejscem pliku.
* **macOS**: Finder pokazuje projekt zapisany przez program z ikoną programu, w którym projekt powstał (LightCreator, MillCreator, PenCreator lub BaseCreator).
* **Linux**: pakiety (.deb, .rpm) przynoszą typ pliku `application/x-creator-project` i program miniatur, więc menedżery plików (Pliki, Dolphin, Thunar…) pokazują plik `.cre` z ikoną programu, w którym powstał. Ręcznie: `lightcreator --thumbnail projekt.cre obrazek.png [rozmiar]`.
* **Projekt chroniony hasłem** ma ikonę rodzaju pliku: to, kto go zrobił, jest wewnątrz szyfrowania.
* **Windows**: Eksplorator pokazuje ikonę rodzaju pliku.

## Ochrona hasłem

Projekt można chronić hasłami: w **Ustawieniach projektu…** LightCreatora, MillCreatora i PenCreatora oraz w **Plik → Ustawienia strony…** BaseCreatora, w części **Ochrona**.

* **Hasło właściciela**: wszystko (edycja, kopiowanie, eksport, zmiana lub usunięcie ochrony).
* **Hasło otwarcia** (opcjonalne): projekt można otworzyć, oglądać, zamienić w G-code i uruchomić na maszynie, można też zmienić materiał i ustawienia warstw (prędkość, moc, przejścia, głębokość, frez, pisak), ale rysunku nie da się edytować, kopiować, eksportować jako rysunku (SVG, DXF, Illustrator, LightBurn …) ani drukować. Wbudowana strona WWW nie pokazuje wtedy rysunku.
* Gdy jest tylko hasło właściciela, nikt inny nie otworzy pliku. Bez hasła pliku nie da się w ogóle odczytać, a **zapomnianego hasła nie da się odzyskać**.
* Projekt otwarty hasłem otwarcia można odblokować hasłem właściciela bez ponownego otwierania: w części **Ochrona** ustawień (**Hasło właściciela**, **Odblokuj**) albo poleceniem **Odblokuj hasłem właściciela…** z menu jego karty (prawy przycisk). To menu ma też **Informacje o projekcie…** i ustawienia projektu.

Plik pozostaje tekstem JSON z kluczem `protected_cre`; projekt w nim jest zaszyfrowany **XChaCha20-Poly1305** losowym kluczem 256-bitowym, zapisanym raz dla każdego hasła i zaszyfrowanym kluczem zrobionym z hasła przez **Argon2id** (64 MiB, 3 przebiegi, własna sól). Każdy zapis ma nowy nonce; zmieniony plik się nie otworzy. Hasła muszą mieć co najmniej 8 znaków, a hasło otwarcia musi być inne niż hasło właściciela.

To, czego zabrania hasło otwarcia, egzekwują programy, tak jak hasło właściciela w PDF: kto je zna, może w zasadzie odszyfrować projekt innymi narzędziami. Hasło właściciela zachowaj dla siebie.

## Jedna kopia naraz

Program działa w jednej kopii: uruchomiony jeszcze raz, także przez otwarcie projektu z przeglądarki plików, otwiera projekt w oknie, które już jest, i wysuwa je na wierzch. BaseCreator, LightCreator, MillCreator i PenCreator nadal działają obok siebie. Kopia z własnym folderem danych (zmienna środowiskowa `BASECREATOR_DIR`) liczy się jako inny program.
