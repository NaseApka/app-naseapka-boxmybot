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
  kopii, o serwer zdalny i o ustawienia z szablonu. Każdą zatwierdzasz lub
  odrzucasz.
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
- **Kopia na GitHubie**: połączenie konta GitHub, pobranie projektów z GitHuba
  (**Pobierz projekty z GitHuba**) i odłączenie.
- **Ustawienia** i **O aplikacji** (wersja i co nowego).

<a id="project-detail"></a>

## Szczegóły projektu

- **Dozwolone adresy**: do których adresów w internecie projekt ma dostęp poza
  listą domyślną. Adres dodajesz lub usuwasz; **zestawy adresów** (np. GitHub
  lub npm) dodajesz jednym kliknięciem. W trybie zaawansowanym widać
  też protokół, port i listę zablokowanych połączeń, na które można zezwolić
  zaznaczeniem.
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
- **Odnów środowisko** (usuwa katalog domowy projektu w Linuxie, pliki projektu
  zostają) i **Usuń projekt**.

<a id="settings"></a>

## Ustawienia

- **Wygląd** (jasny, ciemny, jak w systemie) i **Tryb okna**: początkujący
  ukrywa szczegóły techniczne, zaawansowany je pokazuje.
- **Uruchamiaj po zalogowaniu**: włączone od instalacji, aby agent mógł się
  połączyć w każdej chwili.
- **Sprawdzaj aktualizacje.** Automatyczna instalacja nowej wersji: **Jeszcze
  nie działa**; nową wersję zainstalujesz poleceniem z
  [instrukcji](installation.md).
- **Pamięć dla Linuxa**: najwyżej połowa pamięci komputera, działa po następnym
  uruchomieniu Linuxa.
- **Kopia ustawień** i **Kopia haseł**: ustawienia, projekty i hasła na
  GitHubie ([Kopia ustawień i haseł](settings-backup.md)).
- **Dzienniki**: co robiła aplikacja; **Przejrzyj zawartość** i **Zapisz do pliku**
  dla pomocy technicznej lub swojej AI. Nie ma w nich haseł ani treści plików
  ([Instalacja i odinstalowanie](installation.md)).
- Na Linuxie **Odinstaluj BoxMyBot**.

<a id="tray"></a>

## Ikona w obszarze powiadomień

Aplikacja działa w tle także przy zamkniętym oknie. Ikona pokazuje stan (wszystko
w porządku, coś nie działa, praca wstrzymana, czeka na Ciebie prośba) i liczbę
połączonych agentów. Menu: **Otwórz**, **Wstrzymaj pracę** / **Kontynuuj**, **Wyłącz
Linuxa**, **Zakończ**. Nowa prośba, błąd lub nowa wersja przychodzi jako
powiadomienie systemowe.

<a id="first-start"></a>

## Ekran powitalny i osobne konto

Przy pierwszym uruchomieniu aplikacja pyta, czy używać jej na tym koncie
komputera, czy na osobnym. Kontynuując, akceptujesz licencję
(**Pokaż licencję**). Wybór **Chcę osobne konto** przygotowuje tekst dla AI,
która przeprowadzi Cię przez utworzenie konta ([Osobne konto
komputera](separate-account.md)).
