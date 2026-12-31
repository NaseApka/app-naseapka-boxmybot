# Przegląd funkcji

Wszystko, co jest w BoxMyBot, w jednym miejscu: co funkcja potrafi, do czego służy
i jak jej używać. Szczegóły są w podlinkowanych instrukcjach.

<a id="basics"></a>

## Podstawy: projekty, agent i Linux

- **Folder na projekty.** Przy pierwszym uruchomieniu wybierasz jeden folder, domyślnie
  `BoxMyBot` w Twoim folderze domowym. Każdy jego podfolder to **projekt**.
  Agent pracuje tylko z plikami projektu, na który zezwolisz. Folder można zmienić
  przyciskiem **Zmień** w oknie głównym, otworzyć przyciskiem **Otwórz folder**.
- **Połączenie z agentem.** Claude lub ChatGPT/Codex łączy się z aplikacją przez
  interfejs MCP. Przycisk **Połącz agenta** w oknie głównym pokazuje instrukcję
  ([Połączenie z Claude i Codexem](connecting-agents.md)). Lista **Agenci**
  pokazuje, kto się połączył i kiedy ostatnio.
- **Zezwolenie na projekt.** Gdy agent pierwszy raz chce pracować z projektem, u góry
  okna pojawia się prośba z przyciskami **Zezwól** i **Odmów**. Dozwolone
  projekty są na liście **Dozwolone projekty**; przyciskiem **Usuń** odbierasz
  agentowi dostęp. Agent potrafi też utworzyć projekt, zawsze po Twoim zezwoleniu.
- **Oddzielny Linux.** Polecenia agenta działają w małym Linuxie wewnątrz aplikacji,
  nie w Twoim systemie. Uruchamia się sam z pierwszym poleceniem i po czasie
  bezczynności się wyłącza. Stan widać przy każdym projekcie; przycisk **Wyłącz Linuxa**
  wyłącza go od razu. Okno pokazuje, ile miejsca zajmuje dysk Linuxa.
- **Co agent potrafi przez aplikację:** czytać i edytować pliki projektu, wyszukiwać
  w nich, uruchamiać polecenia i programy w tle, instalować programy w
  Linuxie, uruchomić serwer WWW i zrobić zrzut strony, zapisywać zmiany
  i wersje, przesyłać pliki na serwery zdalne. Pełny opis jest w [Interfejsie
  MCP](mcp-interface.md), czego aplikacja nie gwarantuje — w [Co aplikacja potrafi,
  a czego nie](capabilities.md).

<a id="main-window"></a>

## Okno główne

- **Wstrzymaj pracę** (czerwony przycisk u góry, także w menu ikony): natychmiast
  kończy wszystkie polecenia, transfery i wysyłanie na GitHub i wyłącza Linuxa. Agentowi
  potem nic nie wolno, dopóki nie naciśniesz **Kontynuuj**; dotyczy to też restartu
  aplikacji. Okno wypisuje, co zostało przerwane. Sprawdzenia „wszystko działa” przy
  wstrzymanej pracy uruchomić się nie da.
- **Prośby agenta** u góry okna: o projekt, o adres w internecie, o włączenie
  kopii, i o serwer zdalny. Każdą zatwierdzasz lub
  odrzucasz. Prośba o dodatek (na przykład **Przeglądarka**) ma przyciski
  **Zainstaluj** i **Odrzuć**, a po instalacji pokazuje postęp; odrzuconego
  dodatku aplikacja więcej nie proponuje, można go zainstalować w Ustawieniach.
- **Błędy ze wskazówką**: gdy coś przestaje działać (Linux nieoczekiwanie się kończy lub
  nie odpowiada, powtarza się ten sam błąd), okno to zgłasza i proponuje sprawdzenie.
- **Projekty**: przy każdym widać, czy agent pracuje lub kiedy pracował ostatnio, stan
  Linuxa, działające polecenia w tle i ostrzeżenie o niewysłanej kopii.
  Kliknięcie nazwy otwiera szczegóły projektu. Brakujący folder jest oznaczony
  na czerwono z przyciskami **Wybierz inny folder…** i **Usuń dane**.
- **Szablony projektów**: **Dodaj szablon…** (lub przeciągnięcie zipu do okna),
  **Nowy projekt z szablonu**, usunięcie szablonu
  ([Szablony projektów](project-templates.md)).
- **Sprawdź, czy wszystko działa**: krok po kroku sprawdza Linuxa, pliki,
  polecenie, serwer WWW, internet, dozwolony i niedozwolony adres, Twoją
  przeglądarkę i połączenie z agentem. Przy błędzie radzi, co zrobić, i proponuje
  **Kopiuj** tekst dla AI. To samo można uruchomić poleceniem `boxmybot --test`.
  Gdy dodatek Przeglądarka nie jest zainstalowany, jego sprawdzenie jest pomijane.
- **Tryb Linuxa** przy rozmiarze dysku Linuxa: „Linux działa z szybką
  wirtualizacją.” albo „Linux działa w wolnym trybie programowym.”. W Windows
  przy trybie wolnym jest przycisk **Przyspiesz**: włącza funkcję Windows
  Hypervisor Platform (Windows zapyta o uprawnienia administratora).
  Przyspieszenie zacznie działać po ponownym uruchomieniu Windows, które
  zaplanujesz sam; aplikacja nie uruchamia komputera ponownie. Jeśli
  wirtualizacja jest wyłączona w ustawieniach BIOS/UEFI komputera, aplikacja
  to powie.
- **Kopia na GitHubie**: połączenie konta GitHub, pobranie projektów z GitHuba
  (**Pobierz projekty z GitHuba**) i odłączenie.
- **Ustawienia** i **O aplikacji** (wersja i co nowego).

<a id="project-detail"></a>

## Szczegóły projektu

- **Dozwolone adresy**: do których adresów w internecie projekt ma dostęp poza
  listą domyślną. Adres dodajesz lub usuwasz; **zestawy adresów** (np. GitHub
  lub npm) dodajesz jednym kliknięciem. Po rozwinięciu **Szczegóły** widać też protokół, port i listę zablokowanych połączeń, na które można zezwolić zaznaczeniem.
- **Zmiany i wersje**: agent pracuje w nazwanych zmianach i zapisuje stany.
  Zmianę można **Przyjmij**, **Odłóż** lub **Odrzuć**, pliki **Przywróć
  wcześniejszy stan**, **Utwórz wersję**. Projekt bez gita ma ostrzeżenie
  i przycisk **Włącz git**.
- **Kopia**: włączanie i wyłączanie kopii projektu w prywatnym repozytorium na
  GitHubie, czas ostatniej kopii i pliki, które nie są kopiowane.
- **Serwery zdalne**: dodanie serwera (SFTP lub FTPS), potwierdzenie serwera
  zaproponowanego przez agenta, **Sprawdź połączenie**. Hasła zostają na komputerze,
  agent ich nie widzi.
- **Udostępnione adresy**: strony, które agent uruchomił w Linuxie i udostępnił w
  Twojej przeglądarce, z przyciskami **Otwórz** i **Wyłącz**.
- **Sekrety**: hasła i klucze, które polecenia agenta otrzymują jako zmienne
  środowiskowe. Agent może je uzyskać, dlatego zapisuj tylko dane o ograniczonych
  uprawnieniach.
- **Miejsce w Linuxie**: ile zajmuje katalog domowy projektu w Linuxie.
- **Zezwolenia agentów**: kto ma dostęp do projektu, z przyciskiem **Usuń**.
- **Tekst do instrukcji projektu**: opcjonalny tekst dla Claude lub Codexa
  z przyciskiem Kopiuj; agent wie wtedy sam, że ma pracować przez BoxMyBot.
- **Zamknij projekt**: kończy polecenia, przeglądarkę i połączenie projektu
  z Linuxem i pokazuje, co zostało zakończone i które zmiany są niezapisane
  lub niewysłane. Agent zachowuje dostęp do projektu.
- **Odnów środowisko** (usuwa katalog domowy projektu w Linuxie, pliki projektu
  zostają) i **Usuń projekt**.
- **Przeglądarka projektu**: podłączenie profilu przeglądarki z Ustawień
  (**Podłącz** i **Odłącz**) oraz **Otwórz przeglądarkę**: przeglądarka
  projektu w karcie zwykłej przeglądarki. Możesz się w niej zalogować do
  usług; agent pracuje potem z tym zalogowaniem zgodnie z trybem profilu.

<a id="settings"></a>

## Ustawienia

- **Wygląd** (jasny, ciemny, jak w systemie). Okno ma jeden tryb; szczegóły techniczne są w danej sekcji po rozwinięciu **Szczegóły**.
- **Uruchamiaj po zalogowaniu**: włączone od instalacji, aby agent mógł się
  połączyć w każdej chwili.
- **Sprawdzaj aktualizacje.** Automatyczna instalacja nowej wersji: **Jeszcze
  nie działa**; nową wersję zainstalujesz poleceniem z
  [instrukcji](installation.md).
- **Dodatki**: lista dodatków (na razie **Przeglądarka**) z opisem, stanem
  i miejscem zajmowanym przez zainstalowany dodatek oraz przyciskami
  **Zainstaluj** i **Odinstaluj**.
- **Przyspieszenie Linuksa** (tylko Windows): stan funkcji Windows Hypervisor
  Platform i przycisk **Przyspiesz**, gdy nie jest włączona.
- **Pamięć dla Linuxa**: najwyżej połowa pamięci komputera, działa po następnym
  uruchomieniu Linuxa.
- **Kopia ustawień** i **Kopia haseł**: ustawienia, projekty i hasła na
  GitHubie ([Kopia ustawień i haseł](settings-backup.md)).
- **Dzienniki**: co robiła aplikacja; **Przejrzyj zawartość** i **Zapisz do pliku**
  dla pomocy technicznej lub swojej AI. Nie ma w nich haseł ani treści plików
  ([Instalacja i odinstalowanie](installation.md)).
- Na Linuxie **Odinstaluj BoxMyBot**.
- **Profile przeglądarki**: profile z zapisanymi zalogowaniami, ich tryb dla
  agenta (**Tylko przeglądanie** albo **Pełna kontrola**), projekt, do którego
  są podłączone, i stan kopii. Profile są kopiowane tylko przy włączonej kopii
  haseł; inaczej są tylko na tym komputerze.

<a id="tray"></a>

## Ikona w obszarze powiadomień

Aplikacja działa w tle także przy zamkniętym oknie. Ikona pokazuje stan (wszystko
w porządku, coś nie działa, praca wstrzymana, czeka na Ciebie prośba) i liczbę
połączonych agentów. Menu: **Otwórz**, **Wstrzymaj pracę** / **Kontynuuj**, **Wyłącz
Linuxa**, **Zakończ**. Nowa prośba, błąd lub nowa wersja przychodzi jako
powiadomienie systemowe.

<a id="first-start"></a>

## Ekran powitalny

Przy pierwszym uruchomieniu aplikacja pokazuje powitanie i informację
o licencji. Licencję przeczytasz przyciskiem **Pokaż licencję**; przyciskiem
**Kontynuuj** ją akceptujesz, a aplikacja przechodzi do wyboru folderu na
projekty.
