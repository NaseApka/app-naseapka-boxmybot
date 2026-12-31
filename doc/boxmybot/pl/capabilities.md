# Co aplikacja potrafi, a czego nie

<a id="what-it-does"></a>

## Co robi

- Przy pierwszym uruchomieniu proponuje wybór folderu na projekty i z góry
  pokazuje, które podfoldery staną się projektami. Folder można później zmienić.
- W oknie wyświetla projekty i agentów, którzy się połączyli, z czasem ostatniego
  połączenia.
- Agent pracuje tylko w projektach, na które zezwolisz. O projekt (także
  o utworzenie nowego) prosi sam, a Ty w oknie zezwalasz lub odmawiasz. Zezwolenia
  widać w oknie i można je w każdej chwili usunąć; po 7 dniach bez pracy wygasają same.
- W dozwolonym projekcie pozwala agentowi czytać, zapisywać, edytować i wyszukiwać pliki.
- Przyciskiem **Wstrzymaj pracę** w oknie lub w menu ikony natychmiast kończysz
  wszystko, co robią agenci, i wyłączasz Linuxa. Agenci nic potem nie uruchomią,
  dopóki nie naciśniesz **Kontynuuj**.
- Uruchamia polecenia agenta w oddzielnym Linuxie (Debian). Jest w nim Python, uv (zarządzanie
  środowiskami Pythona), git, curl, ripgrep, jq, xmlstarlet, ImageMagick (konwersja,
  zmniejszanie i obracanie obrazów, w tym HEIC, JPEG, PNG i WebP), exiftool i zwykłe
  narzędzia linuksowe. Kolejny program z Debiana agent może doinstalować.
- Na żądanie uruchamia polecenie w tle, na przykład serwer WWW, i pozwala czytać
  jego wyjście oraz je zatrzymać.
- Tworzy w projekcie git, aby można było zapisywać wersje. Zmiany i wersje pokazują
  też szczegóły projektu.
- Otwiera stronę serwera projektu w przeglądarce bez okna, robi zrzut dla
  komputera lub telefonu i wykrywa błędy na stronie. Przeglądarka (Chromium)
  nie jest częścią instalacji: to dodatek **Przeglądarka**, który aplikacja
  zainstaluje, gdy agent pierwszy raz go potrzebuje, a Ty na to zezwolisz.
- Tworzy kopie projektów w prywatnych repozytoriach na Twoim GitHubie, pobiera je na
  innym komputerze i tworzy też kopię ustawień aplikacji.
- Gdy folder projektu zniknie (po zmianie nazwy, przeniesieniu lub usunięciu),
  w ciągu minuty pokazuje ostrzeżenie. Folder o zmienionej nazwie od razu proponuje:
  dane, katalog domowy w Linuxie i zezwolenia agentów przechodzą do niego. Można
  wybrać inny folder albo potwierdzić usunięcie folderu, a aplikacja usunie też
  dane projektu.
- Pokazuje, ile miejsca na komputerze zajmuje dysk Linuxa, a w szczegółach projektu
  jego katalog domowy. Miejsce zwolnione w Linuxie oddaje komputerowi najpóźniej
  po jego wyłączeniu.
- W szczegółach projektu można zapisać sekret (hasło, klucz do usługi). Polecenia
  projektu otrzymują go jako zmienną środowiskową o tej samej nazwie, a w wyniku
  widocznym dla agenta jego wartość jest zastąpiona przez `***`. Wartość jest tylko
  w Menedżerze poświadczeń Windows, nie w plikach aplikacji ani w folderze projektu.
- Pracuje z plikami na serwerze zdalnym projektu (SFTP lub FTPS z szyfrowaniem):
  wyświetla je, pobiera, wgrywa i synchronizuje folder. Serwer ustawia się
  w szczegółach projektu (agent może go zaproponować bez hasła), wybiera się, co
  agentowi wolno, i potwierdza odcisk serwera. Plików, których na serwer nie wgrała
  aplikacja, synchronizacja nigdy nie usuwa.
- W szczegółach projektu po potwierdzeniu odnawia środowisko (usuwa katalog domowy
  w Linuxie) lub usuwa projekt: folder trafia do kosza, dane projektu w aplikacji
  są usuwane.
- Szablony projektów: dodajesz plik zip i tworzysz z niego projekt w oknie lub na prośbę agenta. Projekt dostaje zawartość zipu i git; szablon o tej samej nazwie zastępuje dotychczasowy.
- Agent zapisuje rozpoczętą pracę jako zmiany, przyjmuje je, wraca do wcześniejszego
  stanu i na Twoje polecenie wydaje wersje, wszystko tylko na tym komputerze.
- Przy pierwszym uruchomieniu pokazuje powitanie i informację o licencji;
  dopóki nie naciśniesz **Kontynuuj**, żaden agent się nie połączy.
- Przyciskiem „Sprawdź, czy wszystko działa” (lub `--test` z wiersza poleceń)
  sprawdza Linuxa, pliki, polecenia, serwer WWW, internet, dozwolone
  i niedozwolone adresy, zwykłą przeglądarkę i połączenie agenta. Przy błędzie mówi,
  co zrobić, i proponuje tekst dla AI bez nazw, sekretów i treści plików.
- Działa dalej jako ikona obok zegara, nawet po zamknięciu okna.

<a id="guarantees"></a>

## Na czym można polegać

- **Agent dostanie się przez aplikację tylko do projektów, na które zezwolisz.** Bez
  zezwolenia pozna tylko ich nazwy. Ścieżka poza folder projektu kończy się błędem,
  nawet jeśli prowadzi przez odnośnik do innego folderu.
- **Polecenia działają osobno.** Linux nie ma karty sieciowej, a z plików komputera
  widzi tylko te, które poda mu aplikacja: foldery dozwolonych projektów, w których
  agent właśnie pracuje.
  Jeśli nie da się zapewnić oddzielenia, Linux się nie uruchomi. Dodatek
  Przeglądarka też działa tylko w Linuxie, w sieci projektu i jako osobny
  użytkownik, nigdy bezpośrednio na komputerze.
- **Polecenia docierają tylko do dozwolonych adresów.** Bez pytania tylko do pakietów
  dla Pythona i dla Debiana. Każdy kolejny adres zatwierdzasz Ty, i to dla jednego
  projektu: domenę, protokół (na przykład `https` lub `ssh`) i port. Agent może
  o niego poprosić; zezwolić może tylko człowiek w oknie aplikacji. Do sieci lokalnej
  i do tego komputera polecenia się nie dostaną, chyba że adres w sieci lokalnej
  wpiszesz sam dokładną nazwą.
- **Agent nie zmieni plików, na podstawie których programy na komputerze same
  uruchamiają polecenia.** Chodzi o ustawienia agentów i edytorów oraz część
  ustawień gita. Czytać je może. Przegląd jest w [interfejsie MCP](mcp-interface.md).
- **Agent nie zdobędzie sekretu przez aplikację,** ale jego polecenia go otrzymują,
  więc agent może celowo wypisać go inaczej (na przykład do pliku).
  Zapisuj tylko dane o ograniczonych uprawnieniach, które łatwo unieważnić.
- **Aplikacja nie zapisuje do ustawień Claude ani Codexa.**
- **Połączyć się mogą tylko programy uruchomione na tym komputerze na Twoim
  koncie.** Z internetu, z sieci lokalnej ani z innego konta połączyć się nie da.

<a id="not-working-yet"></a>

## Co jeszcze nie działa

Te części są w planach, ale w tej wersji **jeszcze nie działają**:

- wersja dla Ubuntu: jest przygotowana, ale jeszcze niesprawdzona na prawdziwym komputerze.

<a id="not-guaranteed"></a>

## Czego nie robi i nie gwarantuje

- **Nie pilnuje agenta poza sobą.** Claude i Codex potrafią czytać pliki i uruchamiać
  polecenia także własną drogą. Co im wolno, ustawia się bezpośrednio w agencie.
  To samo dotyczy innych rozszerzeń i serwerów MCP dodanych agentowi.
- **Nie pilnuje, co agent zapisze w projekcie.** Wewnątrz projektu może pliki zmieniać
  i usuwać, a aplikacja nie robi ich kopii. Ważne foldery kopiuj albo używaj gita.
- **Nie odpowiada za pliki uruchamiane lub otwierane samodzielnie.** Program utworzony
  przez agenta lub pobrany skądinąd działa po uruchomieniu w Windows już bez ochrony.
- **Nie sprawdza poprawności pracy agenta.** Wynik zawsze przejrzyj.
- Nie działa na Makach z procesorem Intel i nie jest to planowane.
- Pakiety dla Windows, Maca ani Linuxa nie są podpisane cyfrowo, system nie pokaże
  przy nich zweryfikowanego wydawcy.

<a id="responsibility"></a>

### Kto za co odpowiada

Aplikacja pilnuje granic opisanych wyżej, jeśli jest używana zgodnie z instrukcją.
Za skutki własnych decyzji odpowiadasz Ty: na przykład gdy pozwolisz agentowi pracować
poza aplikacją, dodasz mu inne rozszerzenia, pracujesz z cudzym kodem lub uruchomisz
to, co agent utworzył.
