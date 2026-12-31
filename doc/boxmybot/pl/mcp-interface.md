# Interfejs MCP

Pełny opis tego, co aplikacja oferuje agentowi przez MCP. Narzędzi używa agent
sam, wystarczy mu powiedzieć, co ma zrobić. Opis przyda się prowadzącym kursy
i każdemu, kto chce rozumieć, co robi agent.

Aplikacja oferuje tylko **narzędzia** (tools). Dwóch innych rodzajów oferty,
które zna MCP, nie ma: żadnych **resources** (zasobów) ani **prompts**
(gotowych instrukcji). Przy połączeniu wysyła agentowi dodatkowo zasady pracy,
które streszczają ten dokument.

<a id="common-rules"></a>

## Wspólne zasady

**Prośba o projekt i token.** Agent pracuje tylko w projektach, na które
użytkownik zezwolił w oknie aplikacji. Na początku czatu prosi o projekt
narzędziem `request_project` i po zezwoleniu dostaje **token** (tekst
zaczynający się od `bmb_`). Każde wywołanie poza `list_projects`
i `request_project` ma wymagany parametr `token`; token działa tylko dla
swojego projektu. Agent pamięta token osobno dla każdego projektu, aplikacja
nie pamięta między wywołaniami żadnego wybranego projektu. Token przestaje
działać, gdy użytkownik usunie zezwolenie w oknie albo gdy przez 7 dni nic się
z nim nie dzieje. Wtedy wywołanie zwraca `project_access_required` i agent
prosi ponownie.

**Wstrzymanie pracy.** Odpowiedź `user_stopped` oznacza, że użytkownik
wstrzymał w aplikacji całą pracę. Agent nie ponawia wywołania i czeka na
użytkownika.

**Ścieżki.** Narzędzia do plików działają tylko w folderze projektu. Ścieżkę
podaje się względem niego, na przykład `obrazky/logo.png`. To samo miejsce
oznacza też `~/project/obrazky/logo.png`. `read_file` odczyta dodatkowo pliki
tymczasowe z `~/tmp/`. Wszystko inne kończy się błędem.

**Miejsca w Linuxie.** Polecenia widzą więcej miejsc niż narzędzia do plików:

| Miejsce | Do czego służy | Trwałe |
|---|---|---|
| `~/project` | folder projektu, te same pliki co w Windows | tak, należy do Ciebie |
| `~` (katalog domowy projektu) | narzędzia i środowisko Pythona, umówione miejsce to `~/venv` | przetrwa restart, ale trzeba liczyć się z tym, że może zniknąć |
| `~/tmp` | pliki tymczasowe, pełne wyniki poleceń w `~/tmp/output/`; jest w pamięci Linuxa, najwyżej 1 GB na projekt | nie, znika po wyłączeniu Linuxa |

Gdy aplikacja utworzyła katalog domowy projektu od nowa pusty (na przykład po
jego usunięciu), odpowiedź zawiera `home_recreated: true` ze wskazówką. Agent
powinien zainstalować środowisko (`~/venv`, pakiety) ponownie. Znacznik znika
po pierwszym udanym `run_command`.

**Pliki tylko do odczytu.** Niektóre pliki w projekcie agent odczyta, ale nie
zmieni, bo na ich podstawie programy na komputerze same uruchamiają polecenia:
`.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer`, a w gicie `hooks`, `config`, `config.worktree` i `commondir`.
To samo dotyczy poleceń w Linuxie. Zmienić je możesz tylko Ty, poza aplikacją.

**Długość odpowiedzi.** Odpowiedź tekstowa ma najwyżej 20 000 znaków. Dłuższą
aplikacja skraca, dodaje `"truncated": true` i w `how_to_continue` podaje, jak
uzyskać resztę.

**Czas.** Polecenie może trwać najwyżej 200 sekund, domyślnie 120. Dłuższa
praca należy do tła.

**Start Linuxa.** Linux uruchamia się dopiero przy pierwszym poleceniu.
Wywołanie czeka na start najwyżej 30 sekund, a potem od razu się wykonuje.
Jeśli start trwa dłużej (zwykle za pierwszym razem po instalacji, gdy pliki
sprawdza antywirus), agent dostaje odpowiedź, która **nie jest błędem**,
i od razu ponawia wywołanie:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

Wywołanie przy tym się nie wykonało; ponowione znów czeka do 30 sekund. Tak odpowiadają narzędzia do poleceń i odczytu
z `~/tmp`. Narzędzia do plików projektu nie potrzebują Linuxa i odpowiadają od razu.

**Potwierdzenie przez użytkownika.** W tej wersji aplikacja o nic nie pyta.
Pytać może sam agent, czy może użyć narzędzia.

**Współbieżność.** Kilku agentów może pracować jednocześnie. Dwie zmiany tego
samego pliku aplikacja wykona po kolei.

**Postać odpowiedzi.** Odpowiedź to jeden lub więcej tekstów. Przykłady poniżej
pokazują je jeden pod drugim. Błąd to odpowiedź ze znacznikiem `isError`
i angielskim wyjaśnieniem.

<a id="common-errors"></a>

## Wspólne błędy

| Błąd | Przyczyna i następny krok |
|---|---|
| `project_access_required: …` | brak tokenu albo jest cudzy, usunięty lub wygasły; poprosić ponownie narzędziem `request_project` |
| `project_closing: …` | projekt jest właśnie zamykany; poczekać na użytkownika i powtórzyć wywołanie |
| `the folder of project … was not found …` | folder dozwolonego projektu zniknął; użytkownik połączy go w oknie z innym folderem |
| `the folder for projects is not chosen yet …` | w oknie aplikacji nie wybrano jeszcze folderu; wybiera go użytkownik |
| `the projects folder is not available: …` | folder na projekty zniknął lub jest niedostępny; naprawia to użytkownik w oknie |
| `the project folder cannot be opened: …` | folder projektu jest niedostępny; sprawdzić uprawnienia |
| `project folder not found: …` | folder projektu zniknął; przywrócić go na miejsce |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | ścieżka prowadzi poza projekt; użyć ścieżki względem folderu projektu |
| `invalid name "…": …` | nazwa niedozwolona w Windows, na przykład z dwukropkiem; wybrać inną |
| `"…" already exists and differs only in letter case …` | istnieje ta sama nazwa z inną wielkością liter; użyć tamtej |
| `"…" is protected: …` | plik tylko do odczytu (zob. wyżej); zmienić go może tylko użytkownik |
| `too many links in the path` | odnośniki w folderze tworzą pętlę; użyć rzeczywistej ścieżki |
| `the file is used by another program` | plik jest otwarty w innym programie; zamknąć go i ponowić |
| `failed to deserialize parameters: …` | brak wymaganego parametru lub jest nieznany nadmiarowy; poprawić wywołanie |
| `Linux cannot run: …` | Linux się nie uruchomił, komunikat podaje dlaczego; kolejne wywołanie spróbuje ponownie |
| `Linux ended unexpectedly …` | Linux uległ awarii; ponowić wywołanie, uruchomi go ponownie |
| `too many projects run commands at once …` | polecenia działają w zbyt wielu projektach (najwyżej 30); część zatrzymać |
| `BoxMyBot nie działa …` | uruchomić aplikację |
| `Połączenie z BoxMyBot zostało przerwane …` | wywołanie mogło się wykonać; najpierw sprawdzić wynik |
| `Narzędzie zawiodło z powodu błędu w aplikacji.` | błąd aplikacji; zgłosić go NašeApka |

Gdy plik nie istnieje lub nie ma do niego dostępu, agent dostaje komunikat
systemu, na przykład `No such file or directory (os error 2)`. W Windows ma on
inne brzmienie.

<a id="list-projects"></a>

## list_projects

Wypisuje nazwy wszystkich projektów i przy każdym, czy agent ma do niego
zezwolenie.

Parametry: brak.

**Zwraca:** `{"projects": [{"access": true, "name": "web"}, …]}`. Gdy nie ma
żadnego projektu, zdanie z radą, by poprosić o nowy.

**Błędy:** wspólne błędy dotyczące folderu na projekty.

**Ograniczenia:** projekt to tylko folder bezpośrednio w folderze na projekty.
Pliki i odnośniki do innych folderów nie są wypisywane. Bez zezwolenia agent
nie dowie się o projektach nic poza nazwami.

<a id="request-project"></a>

## request_project

Prosi użytkownika o dostęp do projektu, z `create: true` o utworzenie nowego.
Użytkownik zobaczy prośbę w oknie aplikacji z uzasadnieniem agenta i wybierze
Zezwól lub Odmów. Wywołanie czeka na decyzję najwyżej 60 s.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `name` | tekst | tak | nazwa projektu |
| `create` | tak/nie | nie | `true` tworzy nowy projekt; domyślnie `false` |
| `template` | tekst | nie | `template_id` lub nazwa szablonu z `list_templates` dla nowego projektu (tylko z `create: true`) |
| `reason` | tekst | nie | po co agentowi projekt, dla użytkownika; najwyżej 500 znaków |

**Zwraca:** `{"status": "granted", "project": "web", "token": "bmb_…", …}` po
zezwoleniu; `{"status": "denied", …}` po odmowie; `{"status": "pending",
"request_id": 1, …}`, gdy użytkownik jeszcze nie zdecydował. Wtedy agent mówi
użytkownikowi, aby zajrzał do okna, i wywołuje narzędzie ponownie z tymi samymi
parametrami; nawiązuje tym do tej samej prośby.

**Błędy:** `unknown project "…"; …see list_projects` — projekt nie istnieje.
`project "…" already exists; …` — z `create: true` dla istniejącej nazwy.
`invalid name "…": …` — nazwa niedozwolona w Windows. `unknown template "…"` —
szablon nie jest dodany; `template needs create: true`.

**Ograniczenia:** folder nowego projektu powstaje dopiero po zezwoleniu.
Projekt z szablonu dostaje zawartość zipu szablonu, git i pierwszy zapisany
stan. Po odmowie
aplikacja przez 10 minut odrzuca bez pytania kolejną prośbę o ten sam projekt
od tego samego agenta. Wielkość liter w nazwie nie ma znaczenia.

<a id="list-directory"></a>

## list_directory

Wypisuje zawartość jednego folderu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `path` | tekst | nie | folder; domyślnie folder projektu |

**Zwraca:** wiersze z rodzajem (`file` plik, `dir` folder, `link` odnośnik),
rozmiarem w bajtach, czasem ostatniej zmiany (UTC) i nazwą, oddzielone
tabulatorem. Na końcu liczba pozycji `{"total": …}`.

**Błędy:** wspólne; nieistniejący folder zwraca komunikat systemu.

**Ograniczenia:** nie wypisuje zawartości podfolderów. Od 20 000 znaków lista
jest skracana i agent powinien użyć `find_files`.

<a id="read-file"></a>

## read_file

Odczytuje plik, część jego wierszy albo tylko jego koniec.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `path` | tekst | tak | plik w projekcie lub `~/tmp/…` |
| `start_line` | liczba | nie | pierwszy wiersz, liczony od 1 |
| `end_line` | liczba | nie | ostatni wiersz włącznie |
| `tail_lines` | liczba | nie | tylko tyle ostatnich wierszy; nie łączy się ze `start_line` ani `end_line` |

**Zwraca:** tekst, a za nim numer pierwszego zwróconego wiersza i liczbę
wierszy pliku, na przykład `{"first_line": 1, "total_lines": 5}`. Obraz PNG
i JPEG do 5 MB zwraca jako obraz. Przy pozostałych plikach tylko rodzaj
i rozmiar, na przykład `binary file, 1024 bytes`.

**Błędy:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — poprawić numery wierszy. Poza tym
wspólne.

**Ograniczenia:** tekst musi być w kodowaniu UTF-8, inny plik jest zgłaszany
jako binarny. Dłuższy tekst jest skracany po całych wierszach. Z `~/tmp`
odczytywane jest najwyżej pierwsze 20 MB pliku.

<a id="write-file"></a>

## write_file

Tworzy plik albo zastępuje całą jego zawartość. Brakujące foldery tworzy.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `path` | tekst | tak | plik w projekcie |
| `content` | tekst | tak | cała nowa zawartość |

**Zwraca:** `Written … bytes.`

**Błędy:** wspólne, głównie plik chroniony, nieprawidłowa nazwa i plik otwarty
w innym programie.

**Ograniczenia:** dotychczasowa zawartość jest nadpisywana, a aplikacja nie
robi jej kopii. Zapisuje tylko tekst i tylko w projekcie, nie w `~/tmp`. Plik
jest wymieniany naraz, więc nie zostanie zapisany do połowy.

<a id="edit-file"></a>

## edit_file

Zastępuje w pliku jeden fragment tekstu innym.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `path` | tekst | tak | plik w projekcie |
| `old_text` | tekst | tak | dokładny tekst, który występuje w pliku dokładnie raz |
| `new_text` | tekst | tak | tekst, który go zastąpi |

**Zwraca:** `Edited.`

**Błędy:** `old_text was not found …` — fragmentu nie ma w pliku, odczytać plik
ponownie. `old_text occurs … times …` — fragment występuje w pliku kilka razy,
dodać otaczający tekst. `old_text must not be empty` i `the file is not UTF-8
text`. Przy każdym błędzie plik pozostaje bez zmian.

**Ograniczenia:** tylko pliki tekstowe w UTF-8. Końce wierszy z Windows
zostają zachowane.

<a id="search-text"></a>

## search_text

Znajduje tekst w plikach projektu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `pattern` | tekst | tak | szukany tekst |
| `regex` | tak/nie | nie | `true`: `pattern` to wyrażenie regularne; domyślnie `false` |
| `path` | tekst | nie | szukać tylko w tym pliku lub folderze |
| `glob` | tekst | nie | szukać tylko w plikach pasujących do maski, na przykład `*.html` |

**Zwraca:** wiersze w postaci `plik:wiersz:tekst` i liczbę trafień `{"total": …}`.

**Błędy:** `invalid regular expression: …`, `invalid file pattern: …` —
poprawić zapytanie. Poza tym wspólne.

**Ograniczenia:** rozróżnia wielkość liter. Pomija folder `.git`, pliki
binarne, pliki, których nie da się odczytać, i odnośniki. Z długiego wiersza
zwraca pierwsze 500 znaków.

<a id="find-files"></a>

## find_files

Znajduje pliki według maski ścieżki.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `pattern` | tekst | tak | maska; `*.html` szuka tylko bezpośrednio w folderze, `**/*.html` także w podfolderach |
| `path` | tekst | nie | szukać tylko w tym folderze |

**Zwraca:** ścieżki względem folderu projektu, każdą w osobnym wierszu, i liczbę
trafień `{"total": …}`.

**Błędy:** `invalid file pattern: …` — poprawić maskę. Poza tym wspólne.

**Ograniczenia:** szuka plików, nie folderów. Nie przechodzi przez odnośniki.

<a id="run-command"></a>

## run_command

Uruchamia polecenie w Linuxie w folderze `~/project` i czeka na jego koniec.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `command` | tekst | tak | polecenie dla bash |
| `timeout_seconds` | liczba | nie | najdłuższy czas działania w sekundach, od 1 do 200; domyślnie 120 |

**Zwraca:** kod wyjścia i czas działania, na przykład
`{"duration_seconds": 0.9, "exit_code": 0}`, oraz osobno zwykłe wyjście
(`stdout`) i wyjście błędów (`stderr`), jeśli nie są puste. Kod wyjścia inny
niż 0 oznacza, że zgłasza problem uruchomiony program, nie aplikacja. Gdy czas
minie, odpowiedź ma `"timed_out": true` i dotychczasowe wyjście. Jeśli
aplikacja zablokowała w trakcie polecenia jakieś połączenie, odpowiedź ma
`blocked_connections` z tymi samymi danymi co `list_blocked_connections` i radę,
jak poprosić o adres. Jeśli Linux zakończył polecenie z braku pamięci,
odpowiedź ma `"out_of_memory": true` i radę, by dodać Linuxowi pamięci
w Ustawieniach.

Sekrety projektu polecenie dostaje jako zmienne środowiskowe (na przykład
`$API_KEY`); każde wystąpienie ich wartości w wyjściu jest zastępowane przez
`***`. To samo dotyczy `start_background_command` i wyjścia zapisanego do
`~/tmp/output/`.

**Błędy:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, gdy nie da się odczytać Menedżera poświadczeń; poza tym wspólne
błędy dotyczące projektu i Linuxa.

**Ograniczenia:**

- internet tylko pod dozwolone adresy (domyślnie: pakiety dla Pythona i Debiana),
- bez uprawnień administratora i bez możliwości zadawania pytań w trakcie,
- po upływie czasu polecenie kończy się wraz ze wszystkim, co uruchomiło,
- z długiego wyjścia przychodzi początek i koniec; całe, najwyżej 10 MB, jest
  w pliku w `~/tmp/output/`, ścieżkę podaje odpowiedź,
- polecenie może zmieniać i usuwać pliki projektu.

<a id="start-background-command"></a>

## start_background_command

Uruchamia polecenie, które działa dalej, nawet gdy agent robi coś innego.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `command` | tekst | tak | polecenie dla bash |

**Zwraca:** oznaczenie polecenia, na przykład `{"command_id": "c1"}`.

**Błędy:** wspólne błędy dotyczące projektu i Linuxa. Błąd samego polecenia
widać dopiero w jego wyjściu.

**Ograniczenia:** działa, dopóki się nie zakończy, agent go nie zatrzyma albo
Linux się nie wyłączy, na przykład po zamknięciu aplikacji. Bez internetu.
Stronę uruchomioną w ten sposób zobaczysz w swojej przeglądarce dopiero po
`publish_server`.

<a id="read-background-output"></a>

## read_background_output

Odczytuje wyjście polecenia w tle i podaje, czy jeszcze działa.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `command_id` | tekst | tak | oznaczenie ze `start_background_command` |
| `offset` | liczba | nie | skąd czytać: `next_offset` z poprzedniej odpowiedzi; domyślnie 0, czyli od początku |

**Zwraca:** stan (`running` działa, `ended` zakończone), `next_offset` do
dalszego odczytu, po zakończeniu `exit_code` (`null`, gdy polecenie zostało
przerwane) i wyjście. Zwykłe wyjście i wyjście błędów są połączone.

**Błędy:** `unknown command_id "…" …` — oznaczenie nie należy do tego projektu
lub zostało już zapomniane. `no background command runs: Linux is turned off …`
— Linux w międzyczasie się wyłączył, uruchomić polecenie ponownie.

**Ograniczenia:** aplikacja przechowuje ostatnie 5 MB wyjścia; jeśli brakuje
starszej części, odpowiedź ma `"older_part_lost": true`. Dla projektu pamięta
najwyżej 20 zakończonych poleceń, po wyłączeniu Linuxa żadnego.

<a id="stop-background-command"></a>

## stop_background_command

Zatrzymuje polecenie w tle i wszystko, co uruchomiło.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `command_id` | tekst | tak | oznaczenie ze `start_background_command` |

**Zwraca:** `Stopped.`, nawet gdy polecenie zakończyło się wcześniej.

**Błędy:** takie same jak `read_background_output`.

**Ograniczenia:** zatrzymuje tylko polecenie tego samego projektu.

<a id="request-domain"></a>

## request_domain

Prosi użytkownika o zezwolenie na adres dla projektu. Zezwolić może tylko
człowiek w oknie aplikacji.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `domain` | tekst | tak | domena, na przykład `registry.npmjs.org`; `*.example.com` tylko przy `https` i `http` |
| `protocol` | tekst | tak | `https`, `http`, `ssh` (także SFTP), `ftps` lub `tcp` dla innego połączenia |
| `port` | liczba | nie | port; domyślnie 443 dla `https`, 80 `http`, 22 `ssh`, 21 `ftps`; przy `tcp` wymagany |
| `reason` | tekst | tak | po co to projektowi, najwyżej 500 znaków; użytkownik zobaczy to jako tekst agenta |

**Zwraca:** `{"status": "allowed"}`, `{"status": "denied"}` albo po 45
sekundach bez decyzji `{"status": "pending"}` z radą, by wywołać ponownie z tymi
samymi danymi. Adres już dozwolony zwraca `allowed` od razu, bez pytania.

**Błędy:** nieprawidłowa domena, gwiazdka przy protokole innym niż `https`
i `http`, `tcp` bez portu, brak lub zbyt długie uzasadnienie; poza tym błędy
dotyczące projektu.

**Ograniczenia:** okno pokaże projekt, adres, protokół, port i uzasadnienie
agenta. Jeśli adres należy do zestawu (GitHub, npm), zaproponuje też
zezwolenie na cały zestaw. Zezwolenie obowiązuje dla projektu na stałe, dopóki
go nie usuniesz. Restart aplikacji anuluje oczekującą prośbę. Adresu w sieci
lokalnej nie można w ten sposób dopuścić.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Wypisuje połączenia projektu zablokowane przez aplikację w ciągu ostatnich
24 godzin.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** listę `blocked_connections` z domeną (lub adresem), portem,
rozpoznanym protokołem (`unknown`, gdy nie dało się go rozpoznać), przyczyną,
jej wyjaśnieniem, liczbą i czasem ostatniej próby. Przyczyny: `not_allowed`
(domena nie jest dozwolona), `protocol_not_allowed` (dozwolona tylko dla innego
protokołu lub portu), `local_network`, `this_computer` i `address_without_name`.
Przy ostatnich trzech prośba nie pomoże.

**Błędy:** wspólne błędy dotyczące projektu.

**Ograniczenia:** zablokowane połączenie nigdy o nic nie pyta; o zezwolenie
agent musi poprosić sam przez `request_domain`.

<a id="publish-server"></a>

## publish_server

Udostępnia na tym komputerze serwer, który działa w projekcie w Linuxie.
Zwraca adres, który otworzysz w przeglądarce, albo agent otworzy go we
wbudowanej przeglądarce swojej aplikacji.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `port` | liczba | tak | port, na którym serwer nasłuchuje w Linuxie |

**Zwraca:** adres i numer portu na tym komputerze, na przykład
`{"port": 6020, "url": "http://localhost:6020/"}`. Jeśli stały numer projektu
jest akurat zajęty przez inny program, adres jest tymczasowy, a odpowiedź ma
`"temporary": true` z wyjaśnieniem.

**Błędy:** `nothing listens on port … in the project …` — na porcie nic nie
nasłuchuje, trzeba najpierw uruchomić serwer. Poza tym wspólne błędy.

**Ograniczenia:** adres jest dostępny tylko z tego komputera, nie z innych
urządzeń w sieci. Każdy projekt ma stały numer od 6020 w górę, taki sam także
po restarcie i aktualizacji aplikacji; kolejny równoczesny serwer projektu
dostaje następny numer. Udostępnienie kończy się, gdy serwer przestaje
nasłuchiwać lub Linux się wyłącza; wtedy agent udostępnia go ponownie, a adres
pozostaje ten sam. Aplikacja nigdy sama nie otwiera przeglądarki.

<a id="take-screenshot"></a>

## take_screenshot

Otwiera stronę serwera projektu w przeglądarce bez okna i zapisuje zrzut PNG
w `~/tmp/screenshots/`.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `port` | liczba | tak | port serwera projektu w Linuxie |
| `path` | tekst | nie | ścieżka strony, domyślnie `/` |
| `device` | tekst | nie | `desktop` (1280 × 800, domyślnie) lub `mobile` (390 × 844, gęstość 3, dotyk, przeglądarka mobilna) |
| `width` | liczba | nie | szerokość strony w punktach CSS, 320–3840; zastępuje `device` |
| `height` | liczba | nie | wysokość strony w punktach CSS, 240–2160; zastępuje `device` |
| `full_page` | tak/nie | nie | cała długość strony, najwyżej 16 000 px |

**Zwraca:** ścieżkę do zrzutu, szerokość i wysokość w pikselach. Zrzut agent
obejrzy narzędziem `read_file`. Jeśli strona wczytywała się jeszcze po 30 s,
odpowiedź ma `still_loading`. Dłuższą stronę przycina i podaje `cut_at_px`.
Zablokowane połączenia są w `blocked_connections`.

**Dodatek Przeglądarka.** Przeglądarka (Chromium) nie jest częścią instalacji,
to dodatek. Jeśli go brakuje, aplikacja pokaże w oknie prośbę z przyciskami
Zainstaluj i Odrzuć, a wywołanie poczeka najwyżej 30 s. Jeśli dodatek będzie
do tego czasu gotowy, wywołanie od razu się wykona. W przeciwnym razie zwróci
zwykły wynik, nie błąd: `{"status": "addon_preparing", "message": …}`. Agent
wtedy od razu powtarza wywołanie i próbuje co najmniej 5 minut. Przeglądarka
działa tylko w Linuxie, w sieci projektu i jako osobny użytkownik, nigdy
bezpośrednio na komputerze.

**Błędy:** niedozwolone wartości `device`, `width`, `height` i `path`;
`addon_denied`, gdy użytkownik odrzucił instalację dodatku (agent nie ponawia
i mówi użytkownikowi, że dodatek można zainstalować w Ustawieniach aplikacji;
odrzuconego dodatku aplikacja więcej nie proponuje); `addon_install_failed`
z przyczyną `no_internet` (brak internetu), `repository_error` (repozytorium
Debiana nie wydało pakietów), `disk_full` (za mało miejsca na dysku) lub
`check_failed` (dodatek po instalacji nie działał); wspólne błędy dotyczące
projektu i Linuxa. Jeśli serwer nie działa, odpowiedź ma `navigation_error`.

**Ograniczenia:** strona sięga tylko do serwerów tego projektu (adres
`localhost`) i do domen dozwolonych dla projektu; inny projekt, inny port
komputera, pliki lokalne ani pobieranie nie działają. Dla każdego wywołania uruchamia się nowa przeglądarka z profilem podłączonym do projektu albo bez profilu z pustym tymczasowym profilem i kończy się po wyniku. W Linuksie działa naraz najwyżej jedna przeglądarka ([narzędzia przeglądarki](#browser-tools)).

<a id="get-page-status"></a>

## get_page_status

Otwiera stronę serwera projektu w przeglądarce bez okna i opisuje, co się na
niej stało. Nie robi zrzutu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `port` | liczba | tak | port serwera projektu w Linuxie |
| `path` | tekst | nie | ścieżka strony, domyślnie `/` |
| `device` | tekst | nie | `desktop` (domyślnie) lub `mobile` |
| `width` | liczba | nie | szerokość strony; zastępuje `device` |
| `height` | liczba | nie | wysokość strony; zastępuje `device` |

**Zwraca:** stan HTTP, tytuł, błędy i ostrzeżenia konsoli, nieobsłużone wyjątki
i odrzucone Promise ze źródłem i wierszem, nieudane żądania
(`failed_requests`) i zablokowane połączenia (`blocked_connections`).

**Dodatek Przeglądarka:** tak samo jak przy `take_screenshot`, łącznie
z wynikiem `addon_preparing`.

**Błędy:** takie same jak przy `take_screenshot`, łącznie z `addon_denied`
i `addon_install_failed`.

**Ograniczenia:** takie same jak przy `take_screenshot`.

<a id="browser-tools"></a>

## browser_open, browser_snapshot i inne narzędzia przeglądarki

Przeglądarka projektu, która pozostaje otwarta między wywołaniami. Używa
profilu przeglądarki, który użytkownik podłączył do projektu w jego
szczegółach, i jego trybu dla agenta. Bez profilu działa z pustym tymczasowym
profilem, a agent ma pełną kontrolę. Wszystkie narzędzia mają `token`
i potrzebują dodatku Przeglądarka tak jak `take_screenshot`.

| Narzędzie | Inne parametry | Tryb | Co robi |
|---|---|---|---|
| `browser_open` | `url` | przeglądanie | otwiera adres `http` lub `https` (`localhost:<port>` to serwer projektu) i zwraca to samo co `browser_snapshot` |
| `browser_snapshot` | – | przeglądanie | adres, tytuł i tekst strony; odnośniki i kontrolki mają oznaczenia `e<N>` |
| `browser_screenshot` | `full_page` | przeglądanie | zrzut strony do `~/tmp/screenshots/` |
| `browser_page_status` | – | przeglądanie | adres i tytuł strony oraz zablokowane połączenia |
| `browser_back` | – | przeglądanie | wstecz w historii |
| `browser_click` | `ref` | pełna kontrola | klika element `e<N>` z ostatniego `browser_snapshot` |
| `browser_fill` | `ref`, `value`, `submit` | pełna kontrola | czyści pole i wpisuje tekst; `submit: true` naciska potem Enter |
| `browser_select` | `ref`, `option` | pełna kontrola | wybiera pozycję listy według wartości lub tekstu |
| `browser_download` | `ref` | pełna kontrola | pobiera plik z odnośnika do `~/tmp/downloads/`, najwyżej 1 GB i 5 minut; zwraca ścieżkę i rozmiar |
| `browser_close` | – | – | zamyka przeglądarkę |

**Tryb:** w trybie „tylko przeglądanie” narzędzia pełnej kontroli zwracają
`browser/view_only`, a strona nie dostaje żadnego wejścia. Pełną kontrolę
włącza użytkownik w Ustawieniach przy profilu. Nawet samo otwarcie strony nie
gwarantuje, że w usłudze nic się nie zmieni.

**Błędy:** `browser/stale_ref` (strona zmieniła się od ostatniego
`browser_snapshot`; wywołaj go ponownie), `browser/in_use_by_user`
(użytkownik właśnie używa przeglądarki projektu w swoim oknie),
`browser/out_of_memory` (Linux ma za mało pamięci dla przeglądarki; użytkownik zwiększa ją w Ustawieniach do co najmniej 1024 MB), `browser/busy` (przeglądarki używa inny projekt; spróbuj za chwilę; gdy działa sesja przeglądarki tego projektu, `take_screenshot` i `get_page_status` od razu zwracają `browser/busy` – zrób zrzut w sesji przez `browser_screenshot` albo zakończ ją `browser_close`),
`browser/bad_url` (schemat inny niż `http` i `https`), błędy pobierania
z rozmiarem i błędy wspólne.

**Ograniczenia:** adresy ograniczają tylko reguły sieci projektu;
niedozwolona domena kończy się zablokowanym połączeniem. Po 10 minutach bez
wywołania przeglądarka się zamyka. W Linuksie działa naraz najwyżej jedna
przeglądarka.

<a id="browser-open"></a>

## browser_open

Otwiera adres w przeglądarce projektu. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `url` | tekst | tak | adres `http` lub `https`; `localhost:<port>` to serwer projektu |

**Zwraca:** adres, tytuł i tekst strony z oznaczeniami jak `browser_snapshot` oraz zablokowane połączenia.

**Błędy:** `browser/bad_url` dla schematu innego niż `http` i `https`; poza tym jak inne narzędzia przeglądarki.

**Ograniczenia:** Niedozwolona domena kończy się zablokowanym połączeniem. Nawet otwarcie strony nie gwarantuje, że w usłudze nic się nie zmieni.

<a id="browser-snapshot"></a>

## browser_snapshot

Opisuje bieżącą stronę przeglądarki projektu. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** adres, tytuł i tekst strony z drzewa dostępności; odnośniki i kontrolki mają oznaczenia `e<N>`.

**Błędy:** `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Oznaczenia obowiązują tylko do następnej zmiany strony.

<a id="browser-screenshot"></a>

## browser_screenshot

Zapisuje zrzut bieżącej strony do `~/tmp/screenshots/`. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `full_page` | tak/nie | nie | cała długość strony, najwyżej 16 000 px |

**Zwraca:** ścieżkę zrzutu, szerokość i wysokość; agent ogląda go narzędziem `read_file`.

**Błędy:** `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Dłuższą stronę przycina do 16 000 px i podaje `cut_at_px`.

<a id="browser-page-status"></a>

## browser_page_status

Mówi, na jakiej stronie jest przeglądarka projektu. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** adres i tytuł strony oraz połączenia zablokowane od ostatniego wywołania.

**Błędy:** `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Nie wczytuje strony ponownie.

<a id="browser-back"></a>

## browser_back

Cofa się o stronę w historii przeglądarki projektu. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** adres i tytuł poprzedniej strony.

**Błędy:** `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Bez poprzedniej strony zwraca `browser/no_history`.

<a id="browser-click"></a>

## browser_click

Klika środek elementu z ostatniego `browser_snapshot`. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `ref` | tekst | tak | oznaczenie `e<N>` elementu z ostatniego `browser_snapshot` |

**Zwraca:** adres i tytuł strony po kliknięciu.

**Błędy:** `browser/view_only` w trybie tylko przeglądanie, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Wymaga pełnej kontroli w profilu projektu; bez profilu agent ma ją zawsze.

<a id="browser-fill"></a>

## browser_fill

Wypełnia pole z ostatniego `browser_snapshot`. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `ref` | tekst | tak | oznaczenie `e<N>` elementu z ostatniego `browser_snapshot` |
| `value` | tekst | tak | tekst wpisywany do pola; pole jest najpierw czyszczone |
| `submit` | tak/nie | nie | potem naciska Enter |

**Zwraca:** adres i tytuł strony potem.

**Błędy:** `browser/view_only` w trybie tylko przeglądanie, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` i błędy wspólne.

**Ograniczenia:** Wymaga pełnej kontroli w profilu projektu; bez profilu agent ma ją zawsze.

<a id="browser-select"></a>

## browser_select

Wybiera pozycję listy z ostatniego `browser_snapshot`. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `ref` | tekst | tak | oznaczenie `e<N>` elementu z ostatniego `browser_snapshot` |
| `option` | tekst | tak | wartość lub widoczny tekst pozycji listy |

**Zwraca:** adres i tytuł strony potem.

**Błędy:** `browser/view_only` w trybie tylko przeglądanie, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` i błędy wspólne; `browser/no_option`, gdy lista nie ma takiej pozycji.

**Ograniczenia:** Wymaga pełnej kontroli w profilu projektu; bez profilu agent ma ją zawsze.

<a id="browser-download"></a>

## browser_download

Klika odnośnik i czeka na pobranie pliku. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `ref` | tekst | tak | oznaczenie `e<N>` elementu z ostatniego `browser_snapshot` |

**Zwraca:** ścieżkę pliku w `~/tmp/downloads/` i jego rozmiar.

**Błędy:** `browser/view_only` w trybie tylko przeglądanie, `browser/stale_ref`, `browser/in_use_by_user`, `browser/busy` i błędy wspólne; błąd z rozmiarem, gdy plik nie mieści się w `~/tmp`, jest większy niż 1 GB albo nie pobierze się w 5 minut.

**Ograniczenia:** Wymaga pełnej kontroli w profilu projektu; bez profilu agent ma ją zawsze.

<a id="browser-close"></a>

## browser_close

Zamyka przeglądarkę projektu otwartą narzędziami przeglądarki. Zobacz [narzędzia przeglądarki](#browser-tools).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** `closed`: czy przeglądarka działała.

**Błędy:** błędy wspólne dotyczące projektu.

**Ograniczenia:** Dane przeglądarki bez profilu znikają; podłączony profil zapisuje się przy włączonej kopii.

<a id="init-git"></a>

## init_git

Tworzy w projekcie git, aby można było zapisywać wersje plików.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** `created` albo `already_exists`, gdy projekt ma już git. Wtedy nic
się nie zmienia.

**Błędy:** wspólne.

**Ograniczenia:** nie zapisuje wersji i niczego nigdzie nie wysyła, wersję
zapisuje agent poleceniem `git commit`. Tworzy gałąź `main` i plik
`.gitignore`, jeśli go brakuje. Ten wyklucza z wersji hasła, klucze, pobrane
pakiety i pliki tymczasowe. Polecenie `git init` w projekcie się nie powiedzie,
dlatego jest to narzędzie.

<a id="enable-backup"></a>

## enable_backup

Włącza kopię zapasową projektu w nowym prywatnym repozytorium na GitHubie
użytkownika.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** `enabled` albo `already_enabled`, gdy kopia już działa. Wtedy nic
się nie zmienia. Jeśli projekt ma własny git lub kopię wyłączył użytkownik,
decyduje użytkownik w oknie: narzędzie czeka najwyżej 45 s i zwraca `enabled`,
`denied` lub `pending` z radą, by wywołać je później (prośba w oknie zostaje).

**Błędy:** GitHub nie jest połączony (użytkownik połączy go w oknie Kopia na
GitHubie); błąd GitHuba. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** wymaga Linuxa. Gdy projekt nie ma gita, tworzy go z gałęzią
`main` i domyślnym `.gitignore`, zapisuje pierwszy stan i go wysyła. Każdy
kolejny `git push` projektu trafia do kopii; nadpisanie historii, usunięcie
gałęzi i zmiana tagu są odrzucane. Tokenu do GitHuba nigdy nie ma w Linuxie.

<a id="close-project"></a>

## close_project

Zamyka projekt, na przykład na polecenie „na dziś kończymy”. Kończy jego
polecenia, także działające w tle, przeglądarkę, udostępnione serwery
i połączenie z Linuxem oraz odłącza folder projektu. Niczego nie zapisuje
ani nie wysyła.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** `status: "closed"`, zakończone polecenia (`ended_commands`),
porty zakończonych udostępnionych serwerów (`ended_published_servers`), czy
przeglądarka została zamknięta (`browser_ended`), co stało się z profilem
przeglądarki (`profile`) i stan gita (`git`: liczba niezapisanych plików
`unsaved_files` i stanów niewysłanych na GitHub `unpushed_states`). Jeśli
takie zmiany są, `git.note` mówi, że aplikacja ich nie zapisuje ani nie wysyła.

**Błędy:** wspólne błędy projektu; `project_closing`, gdy projekt jest
właśnie zamykany.

**Ograniczenia:** nie uruchamia Linuxa. Pracę, którą chcesz zachować, zapisz
przed wywołaniem. Zezwolenie zostaje: następne wywołanie z tym samym tokenem
od razu znów użyje projektu. Gdy projekt nie działa, stan gita jest ostatnim
znanym oknu.

Ostatni znany stan gita ma czas ustalenia (`last_known_at`); jeśli go nie ma, odpowiedź zawiera `git_status: "unknown"`, a stan zostanie ustalony przy następnej pracy w projekcie. Linux nie uruchamia się z powodu zamknięcia, profil jest tylko odłączany.

<a id="get-environment"></a>

## get_environment

Opisuje środowisko projektu. Nie czeka na start Linuxa.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** ścieżki (`paths`: projekt, katalog domowy, `~/tmp`) i które z nich
są trwałe; wersję Pythona (`python`) lub `not_known_yet`, gdy Linux nie działa;
dozwolone domeny (`allowed_domains`: domyślne, wyjątki projektu, zestawy);
nazwy sekretów (`secret_names`, nigdy wartości); doinstalowane pakiety
(`installed_packages`); preinstalowane narzędzia obrazu z wersją i opisem
(`tools`); działające polecenia w tle; udostępnione serwery;
stan kopii; `home_recreated`, gdy katalog domowy utworzono od nowa pusty.

Zwraca też szablon projektu (`template`) z wdrożoną wersją i tym samym stanem co `check_template_update`; w projekcie bez szablonu nic.

**Błędy:** wspólne błędy dotyczące projektu.

**Ograniczenia:** stan kopii (`backup`) podaje, czy jest włączona, repozytorium,
zdalne repozytorium w gicie, czas ostatniego wysłania i czy wyłączył ją
użytkownik.

<a id="install-package"></a>

## install_package

Instaluje pakiet Debiana (na przykład `ffmpeg`) z oficjalnego repozytorium
Debiana w systemowej części Linuxa. Pakiet jest wspólny dla wszystkich projektów.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `name` | tekst | tak | nazwa pakietu Debiana: małe litery, cyfry i `+ _ . -`, na początku litera lub cyfra; bez opcji, wersji i adresów |

**Zwraca:** `{"installed": "ffmpeg"}`; pakiet już zainstalowany to także
sukces.

**Błędy:** nazwę z opcją, adresem lub innymi znakami odrzuca; `Linux refused
…`, gdy pakiet nie istnieje. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** zainstalowany pakiet przetrwa ponowne uruchomienie Linuxa.
Po aktualizacji aplikacji, która przynosi nowego Linuxa, część systemowa
zostaje wymieniona i pakiety z `install_package` znikają; agent instaluje je
ponownie. Katalogi domowe projektów zostają.

<a id="get-git-status"></a>

## get_git_status

Podaje, w jakim stanie są zmiany i wersje projektu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** tylko odczytuje; wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="start-change"></a>

## start_change

Tworzy zmianę (gałąź `change/<datum>-<název>`) i przełącza się na nią. Rozpoczętą zmianę wcześniej zapisuje i odkłada, niezapisane poprawki gałęzi głównej przenosi do nowej zmiany.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `name` | tekst | tak | zrozumiała nazwa zmiany |

**Zwraca:** `{"started": "change/…"}` oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="save-state"></a>

## save_state

Zapisuje stan rozpoczętej zmiany (wszystkie poprawki) ze zrozumiałym opisem.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `message` | tekst | tak | co zawiera stan |
| `change_name` | tekst | nie | gdy żadna zmiana nie jest rozpoczęta, najpierw ją tworzy |

**Zwraca:** `{"saved": true}` albo `false` z przyczyną, gdy nie było czego zapisać; oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** bez rozpoczętej zmiany i bez `change_name` błąd z radą, by utworzyć zmianę; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="show-diff"></a>

## show_diff

Pokazuje różnice względem gałęzi głównej albo względem podanego zapisanego stanu lub wersji. Niezapisane poprawki są osobno.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `against` | tekst | nie | zapisany stan (commit), `main` lub `v<N>` |
| `include_content` | tak/nie | nie | także treść różnic, nie tylko pliki |

**Zwraca:** listy plików z liczbą dodanych i usuniętych wierszy (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), opcjonalnie `content`; oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** długa treść jest skracana według długości odpowiedzi; wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="postpone-change"></a>

## postpone_change

Zapisuje rozpoczętą zmianę i przełącza na gałąź główną.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** bez rozpoczętej zmiany błąd; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="resume-change"></a>

## resume_change

Zapisuje i odkłada rozpoczętą zmianę i przełącza na wybraną odłożoną.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `change` | tekst | tak | nazwa lub gałąź zmiany z `get_git_status` |

**Zwraca:** Wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** nieznana zmiana; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** Wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="accept-change"></a>

## accept_change

Zapisuje rozpoczętą zmianę i przyjmuje ją do gałęzi głównej (scalenie z komunikatem `Accept change: <název>`).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** Wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej. Przy konflikcie `accepted: false`, `conflict_files` i sposób postępowania; gałąź główna i zmiana pozostają bez zmian.

**Błędy:** bez rozpoczętej zmiany błąd; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** Wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="discard-change"></a>

## discard_change

Odrzuca zmianę. Jej zapisane stany zostają w historii w gałęzi `discarded/<název>`.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `change` | tekst | tak | nazwa lub gałąź zmiany |

**Zwraca:** `discarded` i `kept_in`; oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** nieznana zmiana; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** Wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="restore-state"></a>

## restore_state

Przywraca pliki projektu do zapisanego stanu, gałęzi głównej lub wersji jako nowy zapisany stan; historia nie jest nadpisywana, powrót można cofnąć.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `target` | tekst | tak | zapisany stan (commit), `main` lub `v<N>` |

**Zwraca:** `restored_to`, ewentualnie `protected_files_unchanged` z plikami, które się nie zmieniły, bo są chronione; oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** nieznany cel; projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** pliki pominięte w `.gitignore` ani pliki chronione się nie zmieniają; wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="create-version"></a>

## create_version

Wydaje wersję: tag `v<N>` na ostatnim stanie gałęzi głównej. Agent wywołuje to tylko na polecenie użytkownika.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** `{"created": "v3"}` albo `false` z przyczyną, gdy ostatni stan jest już wersją; oraz wynik operacji i `project_git_status`: gałąź główna, rozpoczęta zmiana (nazwa, gałąź, data, liczba zapisanych stanów), odłożone zmiany, liczba niezapisanych plików i niewysłanych stanów, ostatnia wersja, czy w gałęzi głównej są przyjęte zmiany bez wersji, oraz `next_steps` z zaleceniem, co dalej.

**Błędy:** Projekt bez gita jest odrzucany z radą, by wywołać `init_git`; rozpoczęte scalanie lub odłączony `HEAD` jest odrzucany z opisem, jak je dokończyć. Poza tym wspólne błędy dotyczące projektu i Linuxa.

**Ograniczenia:** Wymaga Linuxa; data w nazwie zmiany jest według czasu Linuxa (UTC). Nic nie jest wysyłane na GitHub samo; przy włączonej kopii stany wysyła agent poleceniem `git push`.

<a id="remote-list"></a>

## remote_list

Wypisuje pliki na serwerze zdalnym projektu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `server` | tekst | tak | nazwa serwera zdalnego projektu |
| `path` | tekst | nie | folder względem folderu serwera; pusty oznacza folder serwera |
| `recursive` | tak/nie | nie | wszystkie pliki pod nim wraz ze ścieżkami |

**Zwraca:** projekt, serwer, folder na serwerze (`remote_dir`), folder lokalny (`local_dir`) oraz `entries` z nazwą, typem, rozmiarem i czasem zmiany.

**Błędy:** `unknown_server`, gdy projekt nie ma serwera o tej nazwie (serwera innego projektu nie można użyć); serwer czekający na potwierdzenie przez użytkownika; `unknown_host_key` z odciskiem, który potwierdzi tylko użytkownik w oknie; niedostępny serwer, odrzucone logowanie, nieważny certyfikat FTPS; ścieżka poza folderem serwera lub projektu; niewystarczające uprawnienia na serwerze. Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** Transfer wykonuje aplikacja poza Linuxem, bezpośrednio z sieci komputera; zasady dozwolonych adresów Linuxa go nie dotyczą, zakres wyznacza tylko ustawiony serwer. Hasła ani klucza agent nigdy nie dostaje.

<a id="remote-download"></a>

## remote_download

Pobiera plik z serwera zdalnego do folderu projektu.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `server` | tekst | tak | nazwa serwera zdalnego projektu |
| `remote_path` | tekst | tak | plik względem folderu serwera |
| `local_path` | tekst | tak | plik w folderze projektu |

**Zwraca:** projekt, serwer, folder na serwerze (`remote_dir`), folder lokalny (`local_dir`), liczbę plików i bajtów.

**Błędy:** `unknown_server`, gdy projekt nie ma serwera o tej nazwie (serwera innego projektu nie można użyć); serwer czekający na potwierdzenie przez użytkownika; `unknown_host_key` z odciskiem, który potwierdzi tylko użytkownik w oknie; niedostępny serwer, odrzucone logowanie, nieważny certyfikat FTPS; ścieżka poza folderem serwera lub projektu; niewystarczające uprawnienia na serwerze. Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** plików chronionych projektu nie można zapisać; transfer wykonuje aplikacja poza Linuxem, bezpośrednio z sieci komputera; zasady dozwolonych adresów Linuxa go nie dotyczą, zakres wyznacza tylko ustawiony serwer. Hasła ani klucza agent nigdy nie dostaje.

<a id="remote-upload"></a>

## remote_upload

Wgrywa plik projektu na serwer zdalny; istniejący plik nadpisuje.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `server` | tekst | tak | nazwa serwera zdalnego projektu |
| `local_path` | tekst | tak | plik w folderze projektu |
| `remote_path` | tekst | tak | plik względem folderu serwera |

**Zwraca:** projekt, serwer, folder na serwerze (`remote_dir`), folder lokalny (`local_dir`), liczbę plików i bajtów.

**Błędy:** `unknown_server`, gdy projekt nie ma serwera o tej nazwie (serwera innego projektu nie można użyć); serwer czekający na potwierdzenie przez użytkownika; `unknown_host_key` z odciskiem, który potwierdzi tylko użytkownik w oknie; niedostępny serwer, odrzucone logowanie, nieważny certyfikat FTPS; ścieżka poza folderem serwera lub projektu; niewystarczające uprawnienia na serwerze. Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** tylko z serwerem z uprawnieniem do czytania i wgrywania; plik jest wgrywany pod tymczasową nazwą i zmieniana jest jego nazwa dopiero po wgraniu całości; transfer wykonuje aplikacja poza Linuxem, bezpośrednio z sieci komputera; zasady dozwolonych adresów Linuxa go nie dotyczą, zakres wyznacza tylko ustawiony serwer. Hasła ani klucza agent nigdy nie dostaje.

<a id="remote-sync"></a>

## remote_sync

Synchronizuje folder na serwerze z folderem projektu: wgrywa tylko zmienione pliki (według rozmiaru i czasu zmiany).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `server` | tekst | tak | nazwa serwera zdalnego projektu |
| `local_dir` | tekst | nie | folder projektu; pusty oznacza cały projekt |
| `version` | tekst | nie | wersja `v<N>` zamiast `local_dir`; folder projektu się nie zmienia, wymaga Linuxa |
| `remote_dir` | tekst | nie | folder względem folderu serwera |
| `dry_run` | tak/nie | nie | tylko powiedzieć, co by się stało |

**Zwraca:** projekt, serwer, folder na serwerze (`remote_dir`), folder lokalny (`local_dir`) oraz `result`: wgrane, liczba pominiętych, usunięte (pliki i puste foldery), błędy i bajty.

**Błędy:** `unknown_server`, gdy projekt nie ma serwera o tej nazwie (serwera innego projektu nie można użyć); serwer czekający na potwierdzenie przez użytkownika; `unknown_host_key` z odciskiem, który potwierdzi tylko użytkownik w oknie; niedostępny serwer, odrzucone logowanie, nieważny certyfikat FTPS; ścieżka poza folderem serwera lub projektu; niewystarczające uprawnienia na serwerze. Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** tylko na serwerze z uprawnieniem do czytania i wysyłania (`read_write`); przy `read` kończy się błędem `permission_denied`, zanim cokolwiek przeniesie; po wgraniu usuwa w folderze docelowym na serwerze wszystkie pliki i puste foldery, których nie ma w źródle, niezależnie od tego, kto je utworzył; `dry_run` je tylko wypisze; przerwaną synchronizację dokończy kolejne wywołanie; `local_dir` i `version` naraz to błąd; przy `version` przy tym samym rozmiarze pliku decyduje jego treść; transfer wykonuje aplikacja poza Linuxem, bezpośrednio z sieci komputera; zasady dozwolonych adresów Linuxa go nie dotyczą, zakres wyznacza tylko ustawiony serwer. Hasła ani klucza agent nigdy nie dostaje.

<a id="remote-delete"></a>

## remote_delete

Usuwa plik na serwerze zdalnym.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `server` | tekst | tak | nazwa serwera zdalnego projektu |
| `remote_path` | tekst | tak | plik względem folderu serwera |

**Zwraca:** projekt, serwer, folder na serwerze (`remote_dir`), folder lokalny (`local_dir`) oraz `deleted: true`.

**Błędy:** `unknown_server`, gdy projekt nie ma serwera o tej nazwie (serwera innego projektu nie można użyć); serwer czekający na potwierdzenie przez użytkownika; `unknown_host_key` z odciskiem, który potwierdzi tylko użytkownik w oknie; niedostępny serwer, odrzucone logowanie, nieważny certyfikat FTPS; ścieżka poza folderem serwera lub projektu; niewystarczające uprawnienia na serwerze. Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** tylko na serwerze z uprawnieniem `read_write`; transfer wykonuje aplikacja poza Linuxem, bezpośrednio z sieci komputera; zasady dozwolonych adresów Linuxa go nie dotyczą, zakres wyznacza tylko ustawiony serwer. Hasła ani klucza agent nigdy nie dostaje.

<a id="propose-remote-server"></a>

## propose_remote_server

Proponuje serwer zdalny projektu bez hasła. Użytkownik w oknie uzupełnia hasło lub klucz i potwierdza serwer; do tego czasu nie można go użyć.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `name` | tekst | tak | nazwa serwera w projekcie |
| `protocol` | tekst | tak | `sftp` lub `ftps` |
| `host` | tekst | tak | domena lub adres |
| `port` | liczba | nie | domyślnie 22 (SFTP), 21 (FTPS) |
| `username` | tekst | tak | użytkownik na serwerze |
| `auth` | tekst | nie | `password` (domyślnie) lub `key` (tylko SFTP) |
| `remote_dir` | tekst | tak | bezwzględny folder na serwerze, poza który agent nie wyjdzie |
| `permission` | tekst | nie | `read` lub `read_write` (domyślnie; wysyłanie, nadpisywanie i usuwanie) |

**Zwraca:** `{"status": "pending"}` z radą, by poprosić użytkownika o potwierdzenie.

**Błędy:** nieprawidłowe dane (względny folder, klucz przy FTPS, pusta nazwa). Poza tym wspólne błędy dotyczące projektu.

**Ograniczenia:** ponowne zaproponowanie serwera o tej samej nazwie zmienia go i wymaga nowego potwierdzenia.

<a id="list-templates"></a>

## list_templates

Wypisuje szablony projektów, które użytkownik dodał w oknie.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| – | | | |

**Zwraca:** `templates` z `template_id`, nazwą, ostatnią wersją, źródłem (`file` lub `url`; nigdy sam link), rozmiarem w bajtach i czasem dodania.

**Błędy:** brak szczególnych.

**Ograniczenia:** szablon dodaje tylko użytkownik w oknie; agent nie może go dodać.

<a id="check-template-update"></a>

## check_template_update

Sprawdza, czy szablon projektu ma nowszą wersję. Przy szablonie z linku aplikacja pobiera listę wersji, przy szablonie z pliku porównuje przyjęte wersje.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** stan (`status`):

| Stan | Znaczenie i następny krok |
|---|---|
| `up_to_date` | projekt ma najnowszą wersję |
| `awaiting_user` | nowa wersja czeka na potwierdzenie użytkownika w oknie; agent nie dostaje jeszcze treści zmian, poczekać na użytkownika |
| `migration_pending` | użytkownik potwierdził, wersja czeka na wdrożenie; kontynuować `get_template_update` |
| `invalid_link` | link szablonu już nie obowiązuje; projekt się nie zmienia, nowy link wklei użytkownik |
| `unavailable` | źródło szablonu teraz nie odpowiada; spróbować później |
| `no_template` | projekt nie powstał z szablonu |
| `template_removed` | użytkownik usunął szablon z listy; kolejnych wersji nie będzie |

**Błędy:** wspólne błędy dotyczące projektu.

**Ograniczenia:** sprawdzenie przebiega też samo przy każdym udostępnieniu projektu. Linku szablonu agent nigdy nie dostaje.

<a id="get-template-update"></a>

## get_template_update

Zwraca wersję szablonu czekającą na wdrożenie. Działa tylko po potwierdzeniu przez użytkownika (stan `migration_pending`).

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |

**Zwraca:** szablon, wdrożoną wersję, wersję na kolejce, jej instrukcje (`boxmybot-migration.md`) i pliki zmienione między poprzednią a tą wersją, każdy z jednym rodzajem:

| Rodzaj | Co z nim zrobić |
|---|---|
| `added` | nowy w szablonie; utworzyć |
| `removed` | usunięty z szablonu; usunąć, chyba że instrukcje lub użytkownik chcą inaczej |
| `unchanged_by_user` | użytkownik nie zmienił go od poprzedniej wersji; zastąpić nową treścią |
| `changed_by_user` | użytkownik go zmienił lub brakuje go; scalić tak, aby jego zmiany nie przepadły, a w razie wątpliwości zapytać użytkownika |
| `protected` | plik chroniony (na przykład `.vscode`); aplikacja zapisze go sama po `complete_template_version`, tylko jeśli użytkownik go potwierdził |

**Błędy:** wspólne błędy dotyczące projektu; nic do wdrożenia, dopóki użytkownik nie potwierdzi.

**Ograniczenia:** wersje wdraża się po kolei, zawsze najniższą oczekującą.

<a id="read-template-file"></a>

## read_template_file

Czyta plik zapisanej wersji szablonu, na przykład w celu scalenia z plikiem użytkownika.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `version` | tekst | tak | wersja szablonu, także poprzednia (wdrożona) |
| `path` | tekst | tak | ścieżka pliku w szablonie |

**Zwraca:** treść pliku według tych samych zasad co `read_file`.

**Błędy:** wspólne błędy dotyczące projektu; nieznana wersja lub ścieżka.

**Ograniczenia:** tylko zapisane wersje szablonu projektu; plików opisu szablonu ani plików spoza szablonu nie zwraca.

<a id="complete-template-version"></a>

## complete_template_version

Zgłasza, że wersja na kolejce jest wdrożona.

| Parametr | Typ | Wymagany | Znaczenie |
|---|---|---|---|
| `token` | tekst | tak | token projektu z `request_project` |
| `version` | tekst | tak | wersja na kolejce |

**Zwraca:** nową wdrożoną wersję i to, co zostało. Aplikacja zapisze potwierdzone pliki chronione tej wersji; plik zmieniony przez użytkownika pozostaje bez zmian, a użytkownik zobaczy różnicę w szczegółach projektu.

**Błędy:** wspólne błędy dotyczące projektu; zgłosić można tylko wersję na kolejce; błąd podaje, która to jest.

**Ograniczenia:** po ostatniej wersji szablon projektu jest aktualny. Rozpoczęte wdrażanie przetrwa ponowne uruchomienie aplikacji i odebranie udostępnienia.

<a id="get-template-prompt"></a>

## get_template_prompt (usunięte)

To narzędzie już nie istnieje. Szablon to tylko zip z plikami projektu; instrukcje
dla agenta są zwykle w pliku `AGENTS.md` projektu z szablonu.

<a id="typical-tasks"></a>

## Typowe zadania

Przykłady pochodzą z rzeczywistego działania aplikacji z projektem `web`.
Przy wywołaniu jest nazwa narzędzia i parametry, pod nim odpowiedź.

<a id="task-environment"></a>

### Sprawdzenie środowiska

Osobnego narzędzia do tego jeszcze nie ma, agent pyta poleceniem.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.13.5
uv 0.14.0
git version 2.47.3
```

Przy pierwszym poleceniu odpowiedź przychodzi dopiero po starcie Linuxa, zwykle po 10 do 25 sekundach.

<a id="task-edit-file"></a>

### Odczyt i edycja pliku

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Gdy fragmentu nie ma w pliku, nic się nie zmienia, a agent dostaje błąd:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Skrypt w Pythonie

W projekcie jest tabela `ceny.csv`. Agent zapisuje skrypt i go uruchamia:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Pakiet dla Pythona pobiera się bez pytania, adresy PyPI są na liście domyślnej:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Prośba o dostęp do internetu

Polecenie, które potrzebuje niedozwolonego adresu, kończy się błędem,
a odpowiedź `run_command` ma `blocked_connections` z domeną, portem,
protokołem i przyczyną. Agent wywołuje wtedy `request_domain` z uzasadnieniem.
W oknie aplikacji u góry pojawia się prośba z przyciskami Zezwól i Odmów oraz
przychodzi powiadomienie systemowe. Po zezwoleniu agent ponawia polecenie.

<a id="task-web-server"></a>

### Serwer WWW w tle

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

Jak wygląda strona, agent sprawdza narzędziem `take_screenshot`, a błędy na
niej narzędziem `get_page_status`. Za pierwszym razem aplikacja zaproponuje
instalację dodatku Przeglądarka.

<a id="task-save-version"></a>

### Zapisanie wersji

```text
init_git {"token": "bmb_…"}

created
```

Imię i e-mail autora agent podaje bezpośrednio w poleceniu, w przeciwnym razie
autorem będzie `BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Bez włączonej kopii wersja jest zapisana tylko w folderze projektu; z kopią agent wysyła ją poleceniem `git push`.
