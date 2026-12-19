🌐 [English](Web-Server-and-API) · **Polski** · [简体中文](Web-Server-and-API-ZH) · [한국어](Web-Server-and-API-KO)

# Serwer WWW i API

![Opcje](https://raw.githubusercontent.com/michalsarna/LightCreator/main/docs/screenshots/36-options-web-server.png)

**Ustawienia → Opcje programu… → Serwer WWW i API** włącza mały serwer WWW wbudowany w LightCreator. Jest **domyślnie wyłączony**. Pokazuje w przeglądarce (także na telefonie) stan maszyny, projekt i kamerę oraz udostępnia API dla innych programów.

**Każde żądanie wymaga hasła dostępu** (ustawianego w tych samych opcjach przyciskiem *Zapisz* obok pola; na początku to `LightCreator`, zmień je, zanim wpuścisz inne komputery). Przeglądarka o nie zapyta (dowolna nazwa użytkownika, hasło w polu hasła); programy wysyłają je jako uwierzytelnianie HTTP Basic, np. `curl -u dowolny:LightCreator http://localhost:8765/api/status`. Złe hasło kończy się odpowiedzią 401 po krótkim oczekiwaniu. **Nie ma szyfrowania**, więc hasło i dane może przeczytać każdy, kto podsłuchuje sieć, a hasło leży w `app.ron` zapisane jako base64 (nie widać go na pierwszy rzut oka, ale base64 to kodowanie, a nie szyfrowanie). Domyślnie serwer nasłuchuje tylko na tym komputerze (`http://localhost:8765`). *Dostępny z innych komputerów w sieci* włącza nasłuch na wszystkich interfejsach: wtedy każdy w sieci może zobaczyć maszynę oraz ją zatrzymać lub poruszyć. Używaj tego tylko w sieci, której ufasz, i nigdy nie otwieraj portu do internetu.

Ten sam serwer mają MillCreator, PenCreator i BaseCreator, każdy na swoim porcie, żeby wszystkie mogły działać na jednym komputerze: **8765** LightCreator, **8766** MillCreator, **8767** PenCreator, **8768** BaseCreator (BaseCreator pokazuje tylko projekt).

## Strona WWW
`http://localhost:<port>/` ma pasek z urządzeniem, jego stanem, położeniem, czasem pracy zadania na tle szacowanego i paskiem postępu oraz listę **Theme**: strona zaczyna w schemacie kolorów programu (do wyboru są wszystkie 18 schematów; wybór zostaje w przeglądarce).

Na komputerze strona ma dwie kolumny: po lewej, na dwóch trzecich szerokości, **kamera** (lista wybiera aktywną kamerę, co zmienia aktywną kamerę urządzenia; bez kamery jest duża przekreślona kamera), po prawej, na jednej trzeciej, **panel sterowania** (STOP, Home, Cancel jog i osiem strzałek przesuwania, jeden krok przesuwania urządzenia), a pod nim **projekt** jako obraz. Dwukrotne kliknięcie obrazu (albo przycisk pełnego ekranu) powiększa go na całe okno, z przyciskami przybliżania, oddalania, przesuwania i resetowania widoku; działają też kółko myszy, przeciąganie i szczypanie dwoma palcami, a Esc zamyka widok.

Obraz z kamery jest obrócony tak jak w programie: domyślnie obowiązuje **Obrót kamery** (Camera rotation) z ustawień urządzenia (0°, 90°, 180°, 270° w prawo), a lista nad obrazem pozwala wybrać inny obrót, który przeglądarka zapamiętuje dla każdej kamery. `GET /api/cameras` podaje dla kamery `rotation` oraz `rotated` (ile z tego obrotu ma już zdjęcie).

Na telefonie strona ma jedną kolumnę: status, kamera, projekt, a na dole panel sterowania.

## API
Wszystkie odpowiedzi to JSON, o ile nie napisano inaczej. Polecenia wymagają `POST`.

| Żądanie | Działanie |
|---|---|
| `GET /api/status` | program, urządzenie (nazwa, sterownik, połączenie, stan, X, Y), zadanie (praca, wykonane / wszystkie linie, sekundy upłynęły i szacowane) i projekt (nazwa pliku, rewizja, opis) |
| `GET /api/project.svg` | projekt jako SVG |
| `GET /api/cameras` | kamery: numer, nazwa, włączona, aktywna, `url` (własny adres http / https kamery albo `null`, także gdy w adresie jest login i hasło: nie są podawane, a obrazem jest wtedy `snapshot`) i `snapshot` |
| `GET /api/camera.jpg` | najnowszy obraz widoku kamery jako JPEG (tylko gdy Widok kamery jest otwarty w programie; inaczej 503) |
| `POST /api/stop` | zatrzymuje trwające zadanie (jak STOP) |
| `POST /api/home` | bazowanie, tylko przy połączeniu i bez trwającego zadania |
| `POST /api/cancel-jog` | anuluje ruch ręczny |
| `POST /api/jog?dir=…` | jeden krok: `up`, `down`, `left`, `right`, `up-left`, `up-right`, `down-left`, `down-right`; tylko przy połączeniu i bez trwającego zadania, w dozwolonym obszarze |
| `POST /api/camera/select?index=N` | ustawia kamerę N jako aktywną |

Polecenia podlegają regułom przycisków, które zastępują. Nic z tego nie było jeszcze próbowane na prawdziwym sprzęcie; sam serwer jest pokryty testami.

## Narzędzia rysunku dla asystentów AI (MCP)

`lightcreator --mcp` uruchamia serwer [Model Context Protocol](https://modelcontextprotocol.io) na standardowym wejściu i wyjściu: asystent AI,
który mówi MCP (Claude Desktop, Claude Code i inne), może nim tworzyć i zmieniać rysunki i zapisywać je jako projekty, które LightCreator
otwiera. **Tylko rysunek**: nie ma żadnego narzędzia do maszyny (połączenia, przesuwu, zadania ani konsoli), nie otwiera się żadne
okno, a projekty chronione hasłem nie są ani otwierane, ani nadpisywane. Serwer WWW opisany wyżej nie musi być włączony.

Narzędzia: `new_drawing`, `open_project`, `save_project`, `describe`, `picture` (PNG obrysów), `add_rectangle`, `add_ellipse`,
`add_polyline`, `add_text`, `add_svg`, `move_shapes`, `rotate_shapes`, `scale_shapes`, `set_layer`, `delete_shapes`, `list_fonts`.
Długości w milimetrach, x w prawo, y w dół od lewego górnego rogu obszaru roboczego; warstwy od 0 do 63.

Claude Code: `claude mcp add lightcreator -- lightcreator --mcp` (z pełną ścieżką programu, gdy nie ma go w `PATH`, np.
`/Applications/LightCreator.app/Contents/MacOS/lightcreator` na Macu). Claude Desktop, w `claude_desktop_config.json`:

```json
{ "mcpServers": { "lightcreator": { "command": "/ścieżka/do/lightcreator", "args": ["--mcp"] } } }
```

**Wyłączanie**: *Opcje programu*, *Serwer MCP*, pod serwerem WWW (na początku włączony). Wyłączony: `lightcreator --mcp` się nie uruchamia (mówi dlaczego), a serwer, który już działa, odmawia każdego narzędzia.
