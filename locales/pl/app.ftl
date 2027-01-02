# Teksty aplikacji (SPEC.md §Překlady). Klucze są stałe, zmienia się tylko treść.

language-name = Polski

# Okno
close = Zamknij

# Folder na projekty
root-title = Folder na Twoje projekty
root-intro = Agent będzie pracować tylko z tym folderem. Każdy jego podfolder to jeden projekt.
root-chosen = Wybrany folder:
root-becomes-projects = Te podfoldery staną się projektami, a agent uzyska do nich dostęp:
root-use = Użyj tego folderu
root-choose = Wybierz inny folder
picker-opening = Otwieranie…
root-default = Użyj folderu domyślnego
root-change = Zmień
root-change-note = Dane projektów z dotychczasowego folderu zostaną zachowane. Po powrocie do niego znów będą obowiązywać.
root-cancel = Wstecz
root-retry = Spróbuj ponownie
root-open = Otwórz folder
root-open-failed = Nie można otworzyć folderu: { $reason }
root-label = Folder na projekty:
root-lost = Folder na projekty jest niedostępny, agent nie może teraz pracować z projektami.
root-overlaps-app = Nie można użyć tego folderu, bo są w nim też pliki BoxMyBot i agent mógłby zmienić ich ustawienia. Wybierz osobny folder tylko na projekty.
root-network = Nie można użyć folderu sieciowego, bo nie działa w nim kosz ani śledzenie zmian. Wybierz folder na tym komputerze.
root-not-folder = To nie jest folder. Wybierz folder na tym komputerze.
root-unavailable = Folder jest niedostępny ({ $reason }). Sprawdź, czy istnieje i czy masz do niego dostęp.

# Projekty
projects = Projekty
projects-empty = Nie ma tu jeszcze żadnego projektu. Projekt to podfolder tego folderu: utwórz go na komputerze albo poproś o to agenta.
projects-duplicate = { $path }: folder „{ $name }” występuje dwa razy (różni się tylko wielkością liter)

projects-not-full-path = { $path }: zamiast „{ $name }” musi być pełna ścieżka do folderu projektu
project-attach-changed = Foldery w międzyczasie się zmieniły. Wybierz folder ponownie.

# O aplikacji
about = O aplikacji
about-version = Wersja { $version }
about-author = Autor: NašeApka
about-news = Co nowego
about-no-news = Na razie brak zmian
change-new = Nowość
change-improvement = Ulepszenie
change-change = Zmiana
change-fix = Poprawka

# Ustawienia
settings = Ustawienia
settings-theme = Wygląd:
theme-system = Jak w systemie
theme-light = Jasny
theme-dark = Ciemny
settings-language = Język:
language-system = Jak w systemie
settings-update-check = Sprawdzaj aktualizacje
settings-repair = Napraw aplikację…
settings-autostart = Uruchamiaj po zalogowaniu
settings-uninstall = Odinstaluj BoxMyBot

# Odinstalowanie z okna (Linux i macOS)
uninstall-title = Odinstaluj { $app }
uninstall-text = Aplikacja zostanie zamknięta i usunięta z komputera. Zapisane dane logowania i sekrety są usuwane zawsze.
uninstall-commands-run = W tle działają polecenia agenta (na przykład serwer WWW). Odinstalowanie je zakończy.
uninstall-delete-data = Usuń też ustawienia i Linuxa ze wszystkim, co zapisały w nim projekty ({ $size })
uninstall-kept = Foldery projektów i kopie zapasowe na GitHubie pozostaną.
uninstall-agents = Połączenia w agentach usuń samodzielnie: w Claude rozszerzenie BoxMyBot, w Codexie sekcję [mcp_servers.boxmybot] w pliku config.toml.
uninstall-trash = Samo przeniesienie aplikacji do kosza nie usuwa danych ani danych logowania.
uninstall-confirm = Odinstaluj
technical-detail = Szczegóły techniczne
uninstall-left = BoxMyBot jest odinstalowany, ale coś zostało na komputerze. Foldery projektów są bez zmian.
uninstall-left-passwords = Nie udało się usunąć zapisanych haseł i sekretów, bo systemowy pęk kluczy nie działa lub jest zablokowany. Usuń je w aplikacji Hasła i klucze, ich nazwa zaczyna się od boxmybot/.
uninstall-left-passwords-macos = Nie udało się usunąć zapisanych haseł i sekretów, bo systemowy pęk kluczy jest niedostępny. Usuń je w aplikacji Pęk kluczy.
uninstall-left-other = Pozostało: { $item }
uninstall-failed = Odinstalowanie nie powiodło się: { $reason }
uninstall-ok = OK
uninstall-done = { $app } jest odinstalowany.
uninstall-data-kept = Ustawienia i dane pozostały; usuniesz je, instalując ponownie i odinstalowując z zaznaczoną opcją.
# Co jeszcze zostało po odinstalowaniu, własne zdanie aplikacji; puste = nic.
uninstall-done-note = Foldery projektów pozostały bez zmian. Połączenia usuń w samych agentach: w Claude rozszerzenie BoxMyBot, w Codexie sekcję [mcp_servers.boxmybot] w pliku config.toml.
misplaced = Tak nie można uruchomić BoxMyBot. Zainstaluj go poleceniem z instrukcji na stronie aplikacji i uruchom z folderu Aplikacje.
uninstall-not-installed = Aplikacja nie jest zainstalowana w zwykłym miejscu.

# Aktualizacje
update-available = Dostępna jest wersja { $version }
update-install = Aktualizuj
update-download = Pobierz
update-failed = Aktualizacja nie powiodła się: { $reason }
update-checksum-mismatch = suma kontrolna się nie zgadza (oczekiwano { $expected }, pobrano { $actual })
update-size-mismatch = rozmiar się nie zgadza (oczekiwano { $expected } B, pobrano { $actual } B)
update-bad-signature = podpis wydania nie zgadza się z kluczem NašeApka
update-wrong-app = opis wydania należy do innej aplikacji ({ $app })
update-bad-package = opis wydania zawiera nieprawidłowy pakiet { $name }
update-not-supported = w tym systemie aplikacja nie aktualizuje się sama
update-installer-failed = nie można uruchomić instalatora: { $reason }
update-repair-unavailable = tej wersji nie można już pobrać na ten komputer
repair-title = Naprawić { $app }?
repair-text = Aplikacja ponownie pobierze i zainstaluje swoją wersję. Ustawienia i dane zostaną zachowane.
repair-confirm = Napraw
repair-failed = Naprawa nie powiodła się: { $reason }
repair-needs-update = Naprawić można tylko najnowszą wersję. Zaktualizuj do wersji { $version }, co naprawi też aplikację.
update-replace-failed = nie można zainstalować nowej wersji, zostaje poprzednia: { $reason }

# Ikona i działanie w tle
tray-open = Otwórz
tray-quit = Zakończ

# Menu okna w macOS
menu-about = { $app } – informacje
menu-hide = Ukryj { $app }
menu-hide-others = Ukryj pozostałe
menu-show-all = Pokaż wszystko
menu-close-window = Zamknij okno
menu-quit = Zakończ { $app }
tray-error = { $app } – coś nie działa
tray-stopped = { $app } – praca wstrzymana
tray-stop-work = Wstrzymaj pracę
tray-resume = Kontynuuj
stop-work = Wstrzymaj pracę
resume-work = Kontynuuj
work-stopped = Praca jest wstrzymana. Agenci nie mogą nic robić, a Linux jest wyłączony, dopóki nie naciśniesz Kontynuuj.
work-stopped-nothing = Nic nie było uruchomione.
work-stopped-transfer = Przerwany transfer w projekcie { $project }: { $command } (przesłane pliki: { $files }, { $size }). Cel może być niekompletny.
work-stopped-push = Przerwane wysyłanie w projekcie { $project }: { $command } (wysłano { $size }). Kopia zapasowa może być niekompletna.
work-stopped-command = Przerwano w projekcie { $project }: { $command } (czas działania { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – czeka na Ciebie prośba
notice-still-running = Aplikacja działa dalej w obszarze powiadomień. Zakończysz ją z menu ikony.
notice-still-running-macos = Aplikacja działa dalej na pasku menu. Zakończysz ją z menu ikony.
notice-still-running-linux = Aplikacja działa dalej w tle. Zakończysz ją przyciskiem Zakończ w oknie lub z menu ikony, jeśli pulpit ją wyświetla.
window-quit = Zakończ
notice-window-failed = Nie udało się otworzyć okna.
notice-project-request = { $request }. Zezwól lub odmów w oknie BoxMyBot.
project-request-open = Agent { $client } prosi o dostęp do projektu { $project }
project-request-create = Agent { $client } prosi o utworzenie projektu { $project }
project-request-create-template = Agent { $client } prosi o utworzenie projektu { $project } z szablonu { $template }
grants = Dozwolone projekty
grants-empty = Żaden agent nie ma jeszcze dozwolonego projektu. Agent sam poprosi o projekt, a Ty zezwolisz tutaj w oknie.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , zezwolenia: { $count }
}, zezwolono { $granted }, ostatnio użyto { $used }, wygasa za { $days ->
    [one] { $days } dzień
    [few] { $days } dni
    [many] { $days } dni
   *[other] { $days } dnia
}
grant-revoke = Usuń
notice-domain-request = Agent w projekcie { $project } prosi o dostęp do adresu w internecie. Zezwól lub odmów w oknie BoxMyBot.
core-lost = Aplikacja w tle przestała działać.
core-lost-advice = Kliknij Uruchom ponownie; jeśli to się powtarza, uruchom ponownie komputer.
core-restart = Uruchom ponownie
core-connection-failed = Połączenie z aplikacją w tle nie powiodło się: { $reason }
core-not-responding = Działająca aplikacja nie odpowiada: { $reason }
previous-version-still-running = Poprzednia wersja aplikacji nie zakończyła się w ciągu minuty. Zakończ ją i uruchom aplikację ponownie.
core-still-running = Działająca aplikacja nie zakończyła się na czas.
core-pipe-failed = Nie można otworzyć połączenia dla okna: { $reason }
core-icon-failed = Nie można wyświetlić ikony aplikacji: { $reason }
window-already-open = Okno aplikacji jest już otwarte.
starting-title = BoxMyBot się uruchamia…
starting-step-check-data = Sprawdzanie danych aplikacji
starting-step-clean-up = Sprzątanie po przerwanej pracy
starting-step-services = Uruchamianie Linuksa i połączenia z agentem
starting-antivirus = Pierwsze uruchomienie po aktualizacji może potrwać kilka minut, ponieważ antywirus sprawdza nowe pliki. Nie musisz nic robić.
starting-slow = Uruchamianie trwa dłużej niż zwykle. Nie musisz nic robić.
starting-failed-title = Nie udało się uruchomić BoxMyBot
starting-failed-text = Aplikacja teraz nie działa i agent nie może się z nią połączyć. Zamknij okno i uruchom BoxMyBot ponownie.
starting-failed-detail = Szczegóły techniczne
window-failed = Nie udało się otworzyć okna: { $reason }
autostart-read-failed = Nie można sprawdzić uruchamiania po zalogowaniu: { $reason }
autostart-write-failed = Nie można zmienić uruchamiania po zalogowaniu: { $reason }
notifications-cleanup-failed = Nie udało się usunąć rejestracji nadawcy powiadomień: { $reason }

# Wiersz poleceń
cli-unknown-argument = Nieznany argument: { $argument }
cli-no-background = Na tej platformie aplikacja nie działa w tle.
cli-confirm-only = --confirm dotyczy tylko --quit
cli-cleanup-only = --delete-data należy tylko do --uninstall i --uninstall-cleanup, --report tylko do --uninstall-cleanup

# Pliki
lock-failed = Nie można użyć blokady { $path }: { $reason }
home-not-found = Nie udało się ustalić katalogu domowego użytkownika.
directory-failed = Nie udało się utworzyć katalogu { $path }: { $reason }
settings-invalid = Ustawienia aplikacji są uszkodzone, dlatego się nie uruchomiła. Napraw plik { $path } albo go usuń i wybierz ponownie folder na projekty. Szczegóły: { $reason }
settings-read-failed = Nie można odczytać ustawień { $path }: { $reason }
settings-write-failed = Nie można zapisać ustawień { $path }: { $reason }
quit-confirm-title = Zakończyć { $app }?

# Sekrety projektu
secret-invalid-name = Nazwa może zawierać tylko wielkie litery bez znaków diakrytycznych, cyfry i podkreślnik i nie może zaczynać się od cyfry.
secret-reserved-name = Tej nazwy aplikacja używa do ustawień środowiska. Wybierz inną.
secret-too-short = Wartość musi mieć co najmniej 4 znaki, krótszej nie da się bezpiecznie ukryć w wyniku.
secret-too-long = Wartość jest za długa. Mieści się najwyżej 2560 bajtów (litera ze znakiem diakrytycznym zajmuje dwa).
secret-invalid-value = Wartość zawiera niedozwolony znak.

# Lokalny serwer MCP i łącznik
mcp-failed = Nie można uruchomić serwera MCP: { $reason }
mcp-tool-failed = Narzędzie zawiodło z powodu błędu w aplikacji.
mcp-stop-timeout = rozpoczęte wywołania nie zakończyły się na czas
connector-not-running = { $app } nie działa. Uruchom aplikację i spróbuj ponownie.
connector-interrupted = Połączenie z { $app } zostało przerwane. Wywołanie mogło się wykonać, przed ponowieniem sprawdź wynik.
connector-unsupported = Łącznik { $connector } nie działa z tą wersją aplikacji ({ $app }). Przygotuj połączenie ponownie według instrukcji w oknie aplikacji.
connector-session-lost = Nowa wersja aplikacji nie kontynuuje poprzedniej sesji. Uruchom agenta ponownie.

# Połączeni agenci
agents = Agenci
agents-empty = Żaden agent jeszcze się nie połączył.
agent-seen = { $name }: ostatnie połączenie { $when }
ago-now = przed chwilą
ago-minutes = { $count } min temu
ago-hours = { $count } h temu
ago-days = { $count ->
    [1] 1 dzień temu
   *[other] { $count } dni temu
}

# Instrukcja łączenia agentów
agent-setup-open = Połącz agenta
agent-setup-choice = Połączenie z agentem
agent-setup-choice-text = Którego agenta chcesz połączyć? Możesz oba.
agent-setup-terminal = Instrukcja dotyczy aplikacji Claude Desktop (czat i karta Code) oraz ChatGPT/Codex. Nie obejmuje Claude Code w terminalu.
agent-setup-title = Połączenie: { $agent }
agent-setup-next = Dalej
agent-setup-back = Wstecz
agent-setup-skip = Pomiń
agent-setup-done = Gotowe
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Praca agenta z Twoimi projektami przez BoxMyBot: pliki, polecenia w oddzielnym Linuxie i przeglądarka.
agent-setup-claude-extension = Zainstaluj rozszerzenie
agent-setup-claude-extension-text = Aplikacja zapisze rozszerzenie boxmybot.mcpb w Pobranych i je pokaże. Nie otwieraj pliku, zainstaluj go w Claude według kroków poniżej.
agent-setup-save-extension = Zapisz rozszerzenie
agent-setup-extension-saved = Zapisano: { $path }
agent-setup-install-settings = W Claude kliknij swoją nazwę w lewym dolnym rogu i wybierz Settings.
agent-setup-install-extensions = Wybierz Desktop app, potem Extensions i Advanced settings.
agent-setup-install-file = Kliknij Install extension, w Pobranych wybierz boxmybot.mcpb i kliknij Preview.
agent-setup-install-confirm = Kliknij Install i w kolejnym oknie potwierdź Install.
agent-setup-extension-not-shown = Rozszerzenie zapisano w { $path }, ale nie udało się go pokazać w folderze. ({ $reason })
agent-setup-codex-copy = Skopiuj blok ustawień
agent-setup-codex-copy-text = Blok zawiera tylko połączenie z BoxMyBot; pozostałe opcje w pliku zostaną bez zmian.
agent-setup-copy = Kopiuj
agent-setup-copied = Skopiowano
agent-setup-paste = Wklej tekst do pliku ustawień
agent-setup-paste-text = Otwórz plik (jeśli go brak, utwórz go), wklej blok na jego koniec i zapisz. Aplikacja sama do pliku nie zapisuje.
agent-setup-paste-notepad = Jeśli Notatnik zaproponuje utworzenie pliku, wybierz Tak.
agent-setup-open-file = Otwórz plik
agent-setup-file-missing = Plik { $path } jeszcze nie istnieje. Najpierw uruchom agenta albo utwórz plik w edytorze tekstu i wklej do niego skopiowany tekst.
agent-setup-restart = Uruchom agenta ponownie
agent-setup-restart-text = Całkowicie zamknij { $agent }, także z ikony obok zegara, i uruchom ponownie. Potem poproś: „Wypisz moje projekty w BoxMyBot.”
agent-setup-waiting = Oczekiwanie na połączenie
agent-setup-late = { $agent } jeszcze się nie połączył. Sprawdź, czy wszystkie kroki są wykonane, a potem całkowicie zamknij agenta i uruchom go ponownie.
agent-setup-again = Spróbuj ponownie
agent-setup-connected = Połączono: { $agent }, ostatnio { $when }
agent-setup-other = Połączył się { $agent } ({ $when }). Aplikacja nie zna tego agenta.
agent-setup-know = Warto wiedzieć
agent-setup-know-project = Na początku czatu agent poprosi o projekt. Prośbę zatwierdzisz lub odrzucisz w oknie BoxMyBot, a zezwolenie możesz w każdej chwili usunąć.
agent-setup-know-tools = Agent może pytać, czy może użyć narzędzi BoxMyBot. Zezwól na nie.
agent-setup-know-outside = BoxMyBot pilnuje tylko tego, co agent robi przez niego. Co agentowi wolno poza tym, ustawia się bezpośrednio w agencie.
agent-setup-know-liability = BoxMyBot nie odpowiada za skutki tego, na co samodzielnie zezwolisz agentowi.
agent-setup-remove-claude = Połączenie usuniesz w Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Połączenie usuniesz, kasując sekcję [mcp_servers.boxmybot] z pliku ustawień.
instructions-title = Tekst do instrukcji projektu w Claude lub ChatGPT (opcjonalnie)
instructions-text = W tym projekcie pracuj przez BoxMyBot, projekt { $project }.

request-title = Agent prosi o dostęp do adresu w internecie
request-project = Projekt: { $project }
request-address = { $domain } · { $protocol } · port { $port }
request-reason = Uzasadnienie agenta:
request-wildcard = Gwiazdka zezwala na wszystkie adresy kończące się na .{ $base }, ale nie na samo { $base }.
request-risk-data = Na dozwolony adres agent może wysłać dane z projektu.
request-risk-ssh = Zezwolenie na przesyłanie plików przez SSH pozwala też uruchamiać polecenia na tym serwerze, jeśli serwer na to pozwala.
request-risk-tcp = Przy innym połączeniu TCP aplikacja nie rozpozna, co jest przez nie przesyłane.
request-risk-uploads = Na te adresy każdy może wgrywać treści; agent może stąd pobrać wszystko, co ktoś tam wgrał.
request-set = Adres należy do zestawu { $set }: { $hosts }
request-allow = Zezwól
request-deny = Odmów
request-allow-set = Zezwól na cały zestaw { $set }
detail-back = Wróć do projektów
detail-file-invalid = Plik projects.yaml zawiera błąd, obowiązuje jego ostatnia poprawna wersja: { $reason }
detail-published = Udostępnione adresy
detail-published-none = Agent nie udostępnił jeszcze żadnej strony.
detail-open-risk = Stronę utworzył agent; dozwolone adresy nie dotyczą jej w Twojej przeglądarce.
detail-open = Otwórz
detail-unpublish = Wyłącz
detail-port-occupied = Stały port { $port } jest zajęty przez inny program. Strona jest tymczasowo pod innym adresem.
detail-exceptions = Dozwolone adresy poza listą domyślną
detail-exceptions-none = Na razie brak dozwolonych adresów.
detail-from-agent = zaproponował agent
detail-remove = Usuń
detail-domain-hint = na przykład example.com
detail-add = Dodaj
detail-domain-address = Wpisz tylko domenę: { $domain }
detail-domain-ip = Nie można zezwolić na adres liczbowy, wpisz nazwę, na przykład example.com.
detail-domain-invalid = Nieprawidłowa domena. Wpisz nazwę jak example.com lub *.example.com.
detail-wildcard-protocol = Gwiazdki można użyć tylko z protokołami https i http.
detail-port-invalid = Port musi być liczbą od 1 do 65535; dla protokołu tcp jest wymagany.
detail-sets = Zestawy adresów
detail-set-newer = Nowa wersja zestawu. Dojdzie: { $added }. Ubędzie: { $removed }.
detail-set-accept = Przyjmij nową wersję
detail-blocked = Zablokowane połączenia (zaznacz, aby zezwolić)
detail-blocked-none = Na razie brak zablokowanych połączeń.
detail-blocked-allow = Zezwól
detail-default-list = Lista domyślna (dotyczy wszystkich projektów)
detail-open-file = Otwórz plik konfiguracyjny
reason-not-allowed = domena nie jest dozwolona
reason-protocol-not-allowed = domena jest dozwolona tylko dla innego protokołu lub portu
reason-local-network = prowadzi do sieci lokalnej; zezwolić można tylko, wpisując dokładną nazwę
reason-this-computer = adres tego komputera nie jest nigdy dostępny
reason-address-without-name = połączenie z adresem bez nazwy
detail-init-git = Włącz git
detail-no-git = Pliki tego projektu nie są chronione. Tego, co agent nadpisze lub usunie, nie da się cofnąć w BoxMyBot. Umieszczaj w projekcie kopie, nie jedyne oryginały, i włącz zapisywanie wersji.
detail-secrets = Sekrety
detail-secrets-warning = Agent może uzyskać te sekrety, bo otrzymują je jego polecenia. Zapisuj tylko dane o ograniczonych uprawnieniach, które łatwo unieważnić.
detail-secrets-empty = Projekt nie ma jeszcze żadnego sekretu.
detail-secrets-hint = Polecenia projektu otrzymają sekret jako zmienną środowiskową o tej samej nazwie. Po zapisaniu wartość nie jest już wyświetlana, można ją tylko zastąpić lub usunąć. Zmiana dotyczy nowo uruchomionych poleceń.
secret-name = Nazwa
secret-value = Wartość
secret-save = Zapisz sekret
secret-replace = Zastąp
secret-delete = Usuń
secrets-unavailable = Systemowy magazyn haseł jest niedostępny, nie można zapisać sekretów ani przekazać ich poleceniom.
secrets-unavailable-linux = Systemowy magazyn haseł jest niedostępny, nie można zapisać sekretów ani przekazać ich poleceniom. Odblokuj pęk kluczy w aplikacji Hasła i klucze albo wyloguj się i zaloguj ponownie. Potem otwórz ten projekt jeszcze raz.
secrets-read-failed = Nie udało się wczytać sekretów z magazynu haseł: { $reason }
detail-grants = Zezwolenia agentów
detail-grants-empty = Żaden agent nie ma zezwolenia na ten projekt.
antivirus-blocked = Linux się nie uruchomił: system zablokował część BoxMyBot ({ $component }). Najpewniej zrobił to antywirus.
installation-incomplete = Linux się nie uruchomił: w instalacji BoxMyBot brakuje { $component }. Instalacja jest niekompletna, zainstaluj BoxMyBot ponownie.
antivirus-copy = Kopiuj tekst dla AI
antivirus-copied = Tekst jest w schowku. Wklej go do Claude lub innego asystenta AI.
antivirus-unknown = system nie zgłasza żadnego
antivirus-sha-unknown = nie udało się ustalić, znajdziesz go w opisie wydania
antivirus-ai-text =
    Pomóż mi, proszę, z aplikacją BoxMyBot od NašeApka. System nie uruchomił jednej jej części, najpewniej zablokował ją antywirus.

    Część: { $component }
    Co zgłasza system: { $reason }
    Antywirus: { $antivirus }
    Folder aplikacji: { $folder }
    Wersja aplikacji: { $version }
    Wydanie na GitHubie: { $release }
    Opublikowany skrót SHA-256 pliku: { $sha }

    Opisz mi krok po kroku:
    1. Jak sprawdzić, że plik na dysku ma dokładnie ten opublikowany skrót SHA-256 (jeśli pliku brakuje, jak go przywrócić przez ponowną instalację).
    2. Dopiero gdy skrót się zgadza: jak w moim antywirusie zezwolić tylko na folder aplikacji BoxMyBot, nic więcej.
    3. Jak zgłosić producentowi antywirusa fałszywy alarm.
    Nie chcę wyłączać antywirusa, proszę nie wyłączać go nawet tymczasowo.
missing-title = Nie znaleziono folderu projektu
missing-text = Folder projektu { $project } zniknął. BoxMyBot niczego nie usunął i zakończył pracę agentów nad projektem.
missing-path = Pierwotne położenie: { $path }
missing-attach = Połącz z „{ $folder }”
missing-attach-other = Wybierz inny folder…
missing-no-free = W folderze głównym nie ma folderu bez własnych danych.
missing-deleted = Folder został usunięty – usuń dane
missing-still-gone = Folderu nadal nie ma w pierwotnym miejscu. Przywróć go tam albo wybierz inną opcję.
missing-will-return = Folder wróci na miejsce
missing-cancel-hint = Anuluj = decyzja później, ostrzeżenie pojawi się ponownie.
missing-delete-confirm = Na pewno trwale usunąć dane projektu { $project }? Usunięte zostaną ustawienia i zezwolenia w BoxMyBot oraz katalog domowy i użytkownik projektu w Linuxie. Kopia zapasowa na GitHubie zostanie.
missing-delete-yes = Tak, usuń dane
missing-delete-back = Wstecz
missing-row = { $project } – nie znaleziono folderu
missing-delete-data = Usuń dane
linux-disk-size = Dysk Linuxa zajmuje na komputerze { $size }.
detail-home-size = Miejsce w Linuxie: katalog domowy projektu zajmuje { $size } (stan z { $when }).

# Diagnostyka
diag-title = Sprawdzenie, czy wszystko działa
diag-open = Sprawdź, czy wszystko działa
diag-progress = Krok { $step } z { $count }
diag-waiting = czeka
diag-again = Uruchom ponownie
diag-running = trwa…
diag-ok = w porządku
diag-done-ok = Wszystko działa.
diag-done-ok-not-installed = Wszystko działa. Dodatki, które nie są zainstalowane, nie zostały sprawdzone; przy kroku jest napisane dlaczego.
diag-done-partial = Wszystko istotne działa, { $count ->
    [one] nie udało się sprawdzić 1 kroku
    [few] nie udało się sprawdzić { $count } kroków
    [many] nie udało się sprawdzić { $count } kroków
   *[other] nie udało się sprawdzić { $count } kroku
}. Przyczyna jest przy kroku; uruchom sprawdzenie ponownie.
diag-done-failed = Niektóre kroki nie przeszły. Przy każdym jest opisane, co zrobić.
diag-copy-ai = Kopiuj tekst dla AI
diag-open-page = Otwórz stronę testową
diag-skipped = pominięto, bo nie przeszedł krok „{ $step }”
diag-step-linux = Linux
diag-step-files = Pliki
diag-step-command = Polecenie
diag-step-web = Serwer WWW
diag-step-internet = Internet
diag-step-allowed = Dozwolona domena
diag-step-denied = Niedozwolona domena
diag-step-browser = Zwykła przeglądarka
diag-step-agent = Agent
diag-advice-linux = Linux w BoxMyBot się nie uruchomił. Uruchom ponownie komputer i sprawdzenie; jeśli to się powtarza, skopiuj tekst dla AI.
diag-advice-files = Linux nie widzi poprawnie plików. Uruchom sprawdzenie ponownie; jeśli to się powtarza, skopiuj tekst dla AI.
diag-advice-command = Polecenie w Linuxie nie zwróciło oczekiwanego wyniku. Uruchom sprawdzenie ponownie; jeśli to się powtarza, skopiuj tekst dla AI.
diag-advice-web = Serwera WWW w Linuxie nie da się otworzyć na tym komputerze. Sprawdź, czy inny program nie blokuje adresów lokalnych, i uruchom sprawdzenie ponownie.
diag-advice-built-in-browser = Serwer WWW działa, ale wbudowana przeglądarka BoxMyBot się nie uruchomiła lub nie wyświetliła strony, więc agent nie zobaczy, jak wyglądają strony. Użyj Kopiuj tekst dla AI i poproś o radę.
diag-advice-internet = Komputer nie jest połączony z internetem. Sprawdź Wi-Fi lub kabel i uruchom sprawdzenie ponownie.
diag-advice-allowed = Internet działa, ale aplikacja zablokowała połączenie z Linuxa. Skopiuj tekst dla AI i wyślij go do pomocy technicznej.
diag-advice-denied = Aplikacja przepuściła połączenie z niedozwolonym adresem. Wstrzymaj pracę agentów i skontaktuj się z pomocą techniczną.
diag-advice-browser = Strona testowa nie odezwała się z przeglądarki. Kliknij Otwórz stronę testową i poczekaj, aż się wczyta.
diag-browser-waiting = Kliknij Otwórz stronę testową; oczekiwanie na przeglądarkę.
diag-browser-not-clicked = niesprawdzone: nikt nie kliknął Otwórz stronę testową lub strona nie odezwała się w ciągu 30 s
diag-advice-agent = jeszcze niepołączony – połącz Claude lub Codex z BoxMyBot i uruchom sprawdzenie ponownie
diag-work-stopped = Praca jest wstrzymana, sprawdzenie uruchomisz po naciśnięciu Kontynuuj.
diag-test-url = Otwórz w przeglądarce stronę testową (czas oczekiwania 60 s): { $url }

# Serwery zdalne
remote-empty = Projekt nie ma żadnego serwera zdalnego. Agent może zaproponować serwer albo dodaj go samodzielnie.
remote-add = Dodaj serwer
remote-edit = Edytuj
remote-delete = Usuń
remote-test = Sprawdź połączenie
remote-testing = Sprawdzanie połączenia…
remote-test-ok = Połączenie działa.
remote-waiting = czeka na potwierdzenie
remote-confirmed = potwierdzony
remote-no-secret = brak hasła lub klucza
remote-name = Nazwa
remote-protocol = Protokół
remote-host = Serwer
remote-port = Port
remote-user = Użytkownik
remote-auth = Logowanie
remote-auth-password = Hasło
remote-auth-key = Klucz
remote-password = Hasło
remote-password-keep = Hasło jest zapisane; wypełnij tylko przy zmianie.
remote-dir = Folder na serwerze
remote-permission = Agentowi wolno
remote-perm-read = tylko czytać
remote-perm-write = czytać, wysyłać i usuwać
remote-write-warning = Zapis oznacza, że agent może na serwerze wysyłać, nadpisywać i usuwać pliki. Synchronizacja folderu usuwa na serwerze także pliki, których nie ma w projekcie, niezależnie od tego, kto je utworzył.
remote-host-keys = Wklej odciski serwera ręcznie (SHA256:… lub wiersze known_hosts)
remote-host-keys-later = BoxMyBot pokaże odcisk serwera do potwierdzenia przy pierwszym połączeniu.
remote-dir-hint = Agent nie wyjdzie poza ten folder.
remote-error-name = Wpisz nazwę, najwyżej 60 znaków.
remote-error-host = Wpisz adres serwera, np. ftp.example.cz, bez ścieżki i spacji.
remote-error-user = Wpisz użytkownika.
remote-error-dir = Wpisz pełną ścieżkę zaczynającą się od ukośnika, np. /www, bez „..”.
remote-error-host-keys = Odciski mają niewłaściwą postać. Każdy wiersz ma być SHA256:… lub wierszem known_hosts.
remote-new-key = Utwórz klucz
remote-public-key = Klucz publiczny umieść na serwerze (w ~/.ssh/authorized_keys):
remote-copy = Kopiuj
remote-save = Zapisz i potwierdź
remote-cancel = Anuluj
remote-trust = Potwierdź odcisk { $fingerprint }
remote-advice-unreachable = Serwer jest niedostępny. Sprawdź adres i port.
remote-advice-host-key = Serwer przedstawił się nieznanym odciskiem. Sprawdź odcisk u dostawcy serwera i potwierdź go.
remote-advice-host-key-changed = Odcisk serwera się zmienił! Sprawdź u dostawcy, czy zmiana jest w porządku, i dopiero wtedy go potwierdź.
remote-advice-certificate = Serwer nie ma ważnego certyfikatu dla tego adresu. Przez nieszyfrowane połączenie aplikacja nie przesyła danych.
remote-advice-login = Logowanie nie powiodło się. Sprawdź nazwę i hasło, a przy kluczu umieść klucz publiczny na serwerze.
remote-advice-missing-dir = Folder na serwerze nie istnieje. Sprawdź ścieżkę.
remote-advice-permission = Brak uprawnień do folderu. Sprawdź uprawnienia u dostawcy.
remote-advice-other = Połączenie nie powiodło się. Przyczyna jest podana pod wskazówką.

# Szablony
templates-title = Szablony projektów
templates-empty = Nie dodano jeszcze żadnego szablonu. Szablon to plik zip od autora kursu lub kolegi.
templates-add = Dodaj szablon…
templates-drop-hint = Plik szablonu możesz też przeciągnąć do okna.
templates-remove = Usuń
templates-new-project = Nowy projekt z szablonu
templates-new-name = Nazwa folderu
templates-choose = Wybierz szablon
templates-create = Utwórz projekt
templates-refused = Nie można dodać szablonu. { $reason }
template-new-version-refused = Nie można przesłać nowej wersji: { $reason }
template-bad-zip = Plik nie jest prawidłowym archiwum zip lub jest uszkodzony. Pobierz go ponownie.
template-too-big = Szablon jest większy niż 50 MB.
template-outside = Szablon zawiera plik spoza swojego folderu ({ $name }). Takiego szablonu nie można bezpiecznie dodać, poproś autora o poprawkę.
template-link = Szablon zawiera odnośnik do innego pliku ({ $name }), odnośniki w szablonie są niedozwolone.
template-file-too-big = Plik { $name } w szablonie jest większy niż 100 MB.
template-unpacked-too-big = Szablon po rozpakowaniu ma ponad 1 GB.
template-git = Szablon zawiera folder .git, który nie należy do szablonu. Poproś autora o poprawkę.
template-gone = Szablon { $template } nie jest już dodany, dlatego nie można utworzyć z niego projektu.
templates-protected = Te pliki mogą same uruchamiać polecenia na komputerze. Zaznacz tylko te, którym ufasz; pozostałe nie zostaną utworzone w projekcie:
templates-add-confirm = Dodaj szablon

# Usuwanie i przywracanie
delete-project = Usuń projekt
delete-project-title = Usunąć projekt { $name }?
delete-project-text = Folder projektu trafi do systemowego kosza, skąd można go przywrócić (przywrócony folder to nowy projekt).
    Trwale zostaną usunięte: katalog domowy w Linuxie, sekrety, dozwolone adresy i zablokowane połączenia, serwery zdalne z hasłami i kluczami, ustawienia i porty.
    Repozytorium na GitHubie zostanie.
delete-project-confirm = Usuń projekt
delete-project-trash-failed = Nie można przenieść folderu do kosza, nic nie zostało usunięte: { $reason }
delete-project-done = Projekt jest usunięty, folder jest w koszu.
delete-project-unpushed = Ostatnie zmiany projektu nie mają jeszcze kopii na GitHubie. Po usunięciu zostaną tylko w folderze w koszu.
delete-project-maybe-unpushed = Ostatnie zmiany projektu mogą jeszcze nie mieć kopii na GitHubie. Po usunięciu zostaną tylko w folderze w koszu.
reset-env = Odnów środowisko
reset-env-title = Odnowić środowisko projektu { $name }?
reset-env-text = Zostanie usunięty katalog domowy projektu w Linuxie: środowisko Pythona, zainstalowane narzędzia projektu i pliki tymczasowe. Działające polecenia i udostępnione serwery projektu zostaną zakończone. Folder projektu na komputerze pozostanie bez zmian.
reset-env-confirm = Odnów środowisko
reset-env-done = Środowisko projektu jest odnowione; agent przygotuje je ponownie przy następnej pracy.
cancel = Anuluj
diag-test-page = BoxMyBot: strona testowa działa, możesz zamknąć okno.

# Ekran powitalny
welcome-title = Witaj w BoxMyBot
welcome-text = BoxMyBot daje agentowi AI dostęp tylko do folderu z projektami, a jego polecenia uruchamia w oddzielnym Linuksie. Agent może więc pracować samodzielnie i nie dostanie się do innych plików ani do reszty komputera.
welcome-license = Kontynuując, akceptujesz licencję aplikacji. Aplikacja jest udostępniana w stanie „takim, jaki jest”, bez gwarancji.
welcome-license-show = Pokaż licencję
welcome-license-title = Licencja
welcome-license-failed = Nie można wyświetlić licencji, bo jej pliku brakuje w instalacji lub nie da się go odczytać. Bez niego aplikacja jest niekompletna. Zainstaluj BoxMyBot ponownie.
welcome-continue = Kontynuuj
# Stan pracy nad projektem
activity-idle = Agent nie pracuje
activity-working = Pracuje { $client }
activity-last = { $client } ostatnio { $ago }
activity-linux-running = Linux działa
activity-linux-starting = Linux się uruchamia
activity-linux-unused = Linux działa, ten projekt jeszcze go nie używa
activity-linux-work-stopped = Linux jest wyłączony, praca jest wstrzymana
activity-linux-stopped = Linux jest wyłączony, uruchomi się przy kolejnym żądaniu agenta
activity-background = Polecenia w tle: { $count }
activity-connected = Połączeni agenci: { $count }

# Linux w oknie
tray-stop-linux = Wyłącz Linuxa
settings-memory = Pamięć dla Linuxa
settings-memory-mb = { $mb } MB
settings-memory-hint = Więcej pamięci pomoże wymagającym poleceniom. Zadziała po następnym uruchomieniu Linuxa. Dostępna jest najwyżej połowa pamięci komputera.
linux-title = Linux
linux-stop = Wyłącz Linuxa
linux-stop-title = Wyłączyć Linuxa?
linux-stop-text = W tle działają polecenia agenta (na przykład serwer WWW). Wyłączenie Linuxa je zakończy, a udostępnione adresy przestaną działać. Kolejne żądanie agenta znów uruchomi Linuxa.
linux-stop-confirm = Wyłącz Linuxa
quit-title = Zakończyć BoxMyBot?
quit-text = W tle działają polecenia agenta (na przykład serwer WWW). Zakończenie BoxMyBot je zatrzyma, a udostępnione adresy przestaną działać.
quit-confirm = Zakończ
secret-saving = Zapisywanie…
secret-save-failed = Nie udało się zapisać ani usunąć sekretu { $name }. { $reason } Kod błędu: { $code }
secret-deleting = Usuwanie…
secret-delete-title = Usunąć sekret?
secret-delete-text = Usunąć sekret { $name }? Wartości nie będzie można przywrócić, aplikacja nie ma jej nigdzie indziej.

## Kopia zapasowa na GitHubie (features/github/backup.md)
github-open = Kopia na GitHubie
github-title = Kopia na GitHubie
github-intro = Projekty można kopiować do prywatnych repozytoriów na GitHubie, wraz ze wszystkimi zapisanymi stanami i wersjami. Najpierw połącz swoje konto GitHub. Logowanie odbywa się w przeglądarce; BoxMyBot nie zobaczy hasła do GitHuba.
github-no-account = Nie masz jeszcze konta na GitHubie?
github-signup = Załóż konto za darmo
github-connect = Połącz GitHub
github-starting = Przygotowywanie logowania…
github-code-intro = Na stronie GitHuba wpisz ten kod i potwierdź dostęp dla BoxMyBot:
github-copy-open = Skopiuj kod i otwórz GitHub
github-copied = Kod jest w schowku, wklej go na stronie.
github-waiting = Oczekiwanie na potwierdzenie na GitHubie…
github-denied = Dostęp na GitHubie nie został przyznany. Możesz spróbować ponownie.
github-expired = Kod wygasł przed potwierdzeniem dostępu. Spróbuj ponownie.
github-try-again = Spróbuj ponownie
github-connected = Połączone konto GitHub: { $login }
github-connected-hint = Kopię zapasową włączysz w szczegółach projektu.
github-disconnect = Odłącz GitHub
github-disconnect-confirm = Po odłączeniu projekty przestaną być wysyłane na GitHub. Projekty ani repozytoria na GitHubie nie zostaną usunięte.
github-back = Wstecz
github-disconnected = GitHub jest odłączony. Dostęp możesz też cofnąć bezpośrednio na GitHubie:
github-revoke = Otwórz uprawnienia aplikacji na GitHubie

# Kopia zapasowa projektu na GitHubie (github/R3, github/R5, github/R9, github/R10)
backup-title = Kopia na GitHubie
backup-last = Ostatnia kopia: { $when }
backup-never = Kopia jest włączona, jeszcze nic nie zostało wysłane.
backup-repository = Repozytorium: { $repository }
backup-turn-on = Włącz kopię
backup-turn-off = Wyłącz kopię
backup-off = Kopia jest wyłączona. Agent sam jej ponownie nie włączy. Repozytorium: { $repository }
backup-connect-first = Kopię włączysz po połączeniu GitHuba w oknie Kopia na GitHubie.
backup-not-connected = GitHub nie jest połączony, zmiany nie są wysyłane. Połącz go w oknie Kopia na GitHubie.
backup-unpushed = Ostatnie zmiany mogą jeszcze nie mieć kopii. Poproś agenta, aby je zapisał i wysłał.
backup-copy-message = Kopiuj wiadomość dla agenta
backup-agent-message = W projekcie „{ $name }” zapisz, proszę, aktualny stan i wyślij go do kopii na GitHubie.
backup-confirm-title = Włączyć kopię projektu { $name }?
backup-confirm-text = Projekt ma już własny git. Na GitHub zostanie wysłana cała dotychczasowa historia, także z plikami, które już usunięto z projektu. Istniejące połączenia ani gałęzie się nie zmienią.
backup-reading = Sprawdzanie repozytoriów projektu na GitHubie…
backup-where = Gdzie zapisać kopię:
backup-new-repository = W nowym prywatnym repozytorium
backup-new-only = Kopia trafi do nowego prywatnego repozytorium.
backup-failed = Nie udało się włączyć ani wyłączyć kopii: { $reason }
backup-request-title = Agent prosi o kopię projektu
backup-request-text = Agent chce włączyć kopię projektu { $project } na GitHubie. Projekt ma własny git, dlatego decyzja należy do Ciebie.
backup-request-open = Otwórz i zdecyduj
notice-backup-request = Agent prosi o kopię projektu { $project } na GitHubie.
withheld-intro = Tych plików z GitHuba aplikacja nie zapisała do folderu. Programy na komputerze mogą na ich podstawie same uruchamiać polecenia. Dodaj je tylko, jeśli je rozumiesz.
withheld-show = Pokaż
withheld-title = Plik { $path } z GitHuba
withheld-warning = Programy na komputerze (edytor, agent) mogą na podstawie tego pliku same uruchamiać polecenia. Dodaj go tylko, jeśli rozumiesz treść i się z nią zgadzasz.
withheld-add = Dodaj plik do projektu
withheld-read-failed = Nie udało się wczytać pliku: { $reason }
withheld-binary = Plik binarny, { $size } bajtów. Nie można wyświetlić treści.
withheld-failed = Nie udało się dodać pliku: { $reason }
download-open = Pobierz projekty z GitHuba
download-title = Pobierz projekty z GitHuba
download-intro = Wybierz repozytoria. Każde zostanie pobrane do nowego folderu w głównym folderze projektów, z całą historią i włączoną kopią. Istniejące foldery się nie zmienią.
download-reading = Wczytywanie repozytoriów z GitHuba…
download-read-failed = Nie udało się wczytać repozytoriów: { $reason }
download-search = Szukaj:
download-none = Na koncie nie ma żadnych repozytoriów.
download-start = Pobierz wybrane ({ $count })
download-progress = Pobieranie projektów
download-waiting = { $repository }: czeka
download-running = { $repository }: pobieranie…
download-done = { $repository }: pobrano
download-exists = { $repository }: pominięto, folder o tej nazwie już istnieje
download-failed = { $repository }: nie powiodło się ({ $reason })
github-token-missing = GitHub nie jest połączony. Połącz go ponownie w oknie Kopia na GitHubie.
backup-missing = Projekt nie ma włączonej kopii.

# Kopia ustawień (backup/R1, backup/R6, backup/R7)
settings-backup-title = Kopia ustawień
settings-backup-connect = Kopię ustawień włączysz po połączeniu GitHuba w oknie Kopia na GitHubie.
settings-backup-working = Praca z GitHubem…
settings-backup-off = Kopia ustawień jest wyłączona.
settings-backup-what = Aplikacja utworzy prywatne repozytorium na Twoim GitHubie i zapisze w nim listę projektów, wyjątki sieci i serwery zdalne. Hasła i sekrety są kopiowane tylko zaszyfrowane kodem odzyskiwania, gdy go utworzysz.
settings-backup-turn-on = Włącz kopię
settings-backup-not-now = Nie teraz
settings-backup-on = Kopia ustawień jest włączona.
settings-backup-failed = Nie udało się zaktualizować kopii ustawień. Aplikacja sama spróbuje ponownie.
settings-backup-unreachable = GitHub jest niedostępny. Sprawdź połączenie z internetem i spróbuj ponownie.
settings-backup-action-failed = Nie udało się dokończyć czynności. Spróbuj ponownie.
settings-backup-gone = Brakuje repozytorium z kopią na GitHubie. Aplikacja nie utworzy go ponownie bez Ciebie; wyłącz kopię i włącz ją ponownie.
settings-backup-retry = Spróbuj ponownie
settings-backup-turn-off = Wyłącz kopię ustawień
settings-backup-off-text = Kopia zostanie wyłączona. Repozytorium na GitHubie zostanie wraz z historią; usunąć je możesz na GitHubie w jego ustawieniach (Settings → Danger zone).
# Przywracanie z kopii (backup/R5)
settings-backup-offer = GitHub jest połączony. Tworzyć kopię ustawień?
settings-backup-consent = Zgadzam się na kopię ustawień
restore-title = Przywróć z kopii
restore-start = Przywróć z kopii
restore-done = Przywracanie z kopii zakończone.
restore-templates = Przywrócone szablony: { $count }
restore-downloads = Pobieranie projektów z kopią: { $count }. Postęp widać wyżej.
restore-missing = Te projekty nie mają kopii, a ich folderu nie ma na komputerze, dlatego nie zostały przywrócone:
restore-without-code = Bez kodu odzyskiwania hasła i sekrety nie zostały przywrócone. Wpisz je ponownie w szczegółach projektu:
restore-secret = { $name } (projekt { $project })
restore-offers-hint = Dozwolone adresy i serwery zdalne z kopii obowiązują po potwierdzeniu w szczegółach projektu.
restore-close = Gotowe
restore-offer-title = Zezwolenia z kopii
restore-offer-text = Kopia zawiera dozwolone adresy i serwery zdalne tego projektu. Obowiązują po potwierdzeniu.
restore-offer-domains = Dozwolone adresy
restore-offer-set = zestaw { $set }
restore-offer-servers = Serwery zdalne
restore-offer-all = Potwierdź wszystko naraz
restore-offer-picked = Potwierdź wybrane

# Zmiany i wersje w szczegółach (github/R14, github/R15, github/R16)
changes-title = Zmiany i wersje
changes-no-git = Zmiany i wersje są zapisywane tylko w projekcie z gitem.
changes-init-git = Włącz wersje
changes-unknown = Stan zmian pojawi się, gdy będzie działać Linux. Dla samego wyświetlenia Linux nie jest uruchamiany.
changes-stale = Ostatni znany stan ({ $when }); Linux teraz nie działa.
changes-error = Operacja nie powiodła się: { $reason }
changes-unusual = Git jest w nietypowym stanie: { $reason }
changes-current = Rozpoczęta zmiana
changes-current-line = { $name } · utworzona { $date } · zapisane stany: { $states }
changes-none = Brak rozpoczętej zmiany.
changes-accept = Przyjmij
changes-postpone = Odłóż
changes-discard = Odrzuć
changes-conflict = Nie można przyjąć zmiany z powodu konfliktu. Główna gałąź się nie zmieniła. Konflikt jest w plikach:
changes-conflict-message = W projekcie „{ $name }” nie można przyjąć zmiany „{ $change }” z powodu konfliktu. Rozwiąż, proszę, konflikt, zapisz stan i przyjmij zmianę ponownie.
changes-postponed = Odłożone zmiany
changes-postponed-line = { $name } · odłożona, utworzona { $date }
changes-resume = Kontynuuj
changes-versions = Wersje
changes-no-versions = Na razie brak wersji.
changes-version-line = Wersja { $number } · { $date }
changes-unversioned = W głównej gałęzi są przyjęte zmiany bez wersji.
changes-create-version = Utwórz wersję
changes-files = Pliki projektu
changes-restore = Przywróć wcześniejszy stan
changes-restore-hint = Przywraca pliki do zapisanego stanu rozpoczętej zmiany, do przyjętej zmiany lub do wersji. Obecny stan jest najpierw zapisywany, więc nic nie zginie.
changes-kind-saved = zapisany stan
changes-kind-accepted = przyjęta zmiana
changes-kind-version = wersja
changes-discard-title = Odrzucić zmianę?
changes-discard-text = Zmiana zniknie z listy. Jej zapisane stany zostaną w historii gita, więc da się je odnaleźć.
changes-restore-title = Przywrócić pliki do wcześniejszego stanu?
changes-restore-text = Obecny stan zostanie najpierw zapisany. Pliki z .gitignore i pliki chronione się nie zmienią.
changes-confirm = Kontynuuj
backup-unpushed-sure = Ostatnie zmiany nie mają jeszcze kopii. Poproś agenta, aby je zapisał i wysłał.

# Kod odzyskiwania (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – kod odzyskiwania kopii
code-page-why = Tym kodem przywrócisz hasła i sekrety z kopii na nowym komputerze. Bez kodu nie da się ich przywrócić; NašeApka go nie zna i nie może wysłać ponownie.
code-page-how-title = Jak przywrócić
code-page-how = Na nowym komputerze zainstaluj BoxMyBot, połącz GitHub w oknie Kopia na GitHubie i wybierz Przywróć z kopii. Gdy aplikacja poprosi o kod, przepisz go, wklej lub wczytaj obraz z tym kodem QR.
code-page-keep = Przechowuj kod poza tym komputerem, na przykład wydrukowany w domu. Kto zdobędzie kod i dostęp do Twojego GitHuba, odczyta hasła z kopii.
code-mail-body = Kod odzyskiwania kopii BoxMyBot: { $code }
    Tym kodem przywrócisz hasła z kopii na nowym komputerze: w BoxMyBot połącz GitHub, wybierz Przywróć z kopii i wpisz kod. Bez kodu nie da się przywrócić haseł.
restore-code = Wpisz kod odzyskiwania (przepisz go, wklej z e-maila lub wczytaj obraz z QR):
restore-code-picture = Wczytaj obraz z QR
restore-code-picture-failed = Nie udało się znaleźć kodu odzyskiwania na obrazie. Spróbuj ostrzejszego zdjęcia albo przepisz kod.
restore-without-code-button = Kontynuuj bez kodu
restore-secrets-done = Przywrócone hasła i sekrety: { $count }
code-typo-group = W kodzie jest literówka, najpewniej w grupie { $group }.
code-bad-character = Znak „{ $character }” nie może występować w kodzie odzyskiwania.
code-typo = Kod ma inną długość lub zawiera kilka literówek. Sprawdź, proszę, cały kod.
code-not-this = Kod jest wpisany poprawnie, ale nie należy do tej kopii. Może jest nowszy kod?
code-none = Kopia nie ma jeszcze kodu odzyskiwania.

# Kopia haseł (backup/R2, backup/R3, backup/R4)
passwords-title = Kopia haseł
passwords-off = Hasła i sekrety nie są jeszcze kopiowane. Kopię haseł włączysz kodem odzyskiwania.
passwords-warning = Kto zdobędzie kod odzyskiwania i dostęp do Twojego GitHuba, odczyta hasła z kopii. Zalecamy włączenie weryfikacji dwuetapowej na GitHubie i w poczcie e-mail.
passwords-create = Utwórz kod odzyskiwania
passwords-existing = Kopia ma już kod odzyskiwania z innego komputera. Wpisz go, nowy nie zostanie utworzony:
passwords-code-intro = Kod odzyskiwania do przywracania haseł. Zachowaj go, możesz użyć obu sposobów:
passwords-print = Drukuj stronę
passwords-mail = Otwórz w poczcie
passwords-copy = Kopiuj treść wiadomości
passwords-save = Zapisz stronę z kodem jako plik
passwords-no-sending = Aplikacja sama nie wysyła e-maili. Wyślij wiadomość z programu pocztowego.
passwords-saved = Strona z kodem jest zapisana: { $path }
passwords-type-back = Wpisz kod z e-maila lub z papieru:
passwords-confirm = Potwierdź
passwords-wrong = Kod się nie zgadza. Sprawdź, czy nie ma pomyłki w którymś znaku. Kopia haseł nie jest jeszcze włączona.
passwords-on = Hasła i sekrety są kopiowane zaszyfrowane kodem odzyskiwania.
passwords-replace = Zastąp utracony kod
passwords-leak = Kod wyciekł
passwords-code-new = Kod się zgadza. Kopia haseł jest włączona z nowym kodem; stary kod nie otworzy nowych kopii.
passwords-code-first = Kod się zgadza. Kopia haseł jest włączona.
passwords-leaked = Starsze kopie zostają w historii repozytorium. Dlatego zmień te hasła:
vault-keyring = Systemowy pęk kluczy jest zablokowany, nie działa albo brakuje domyślnego pęku kluczy, dlatego hasła nie da się zapisać ani odczytać. Odblokuj go w aplikacji Hasła i klucze albo utwórz tam nowy pęk kluczy i ustaw go jako domyślny; potem spróbuj ponownie.
vault-unreadable = Nie można odczytać zapisanych haseł i sekretów (brak klucza w Pęku kluczy lub plik jest uszkodzony). W Ustawieniach możesz je usunąć i wpisać ponownie.
vault-delete = Usuń zapisane hasła i sekrety
linux-slow = Linux działa w wolniejszym trybie programowym, bo aplikacja nie ma dostępu do wirtualizacji procesora (/dev/kvm). Polecenia agenta działają tak samo, tylko dłużej.
linux-slow-understood = Rozumiem

# Dzienniki aktywności
logs-title = Dzienniki
logs-text = Dzienniki zostają na tym komputerze. Nie są nigdzie wysyłane, a stare są usuwane automatycznie.
logs-preview = Przejrzyj zawartość
logs-preview-title = Zawartość dzienników
logs-contains = Dzienniki nie zawierają haseł, treści plików ani wyników poleceń. Zawierają czasy, nazwy uruchomionych programów, adresy serwerów zdalnych i domeny.
logs-save = Zapisz do pliku
logs-saved = Plik jest zapisany. Możesz przekazać go pomocy technicznej lub swojej AI.
logs-disk-full = Na dysku brakuje miejsca. Zwolnij miejsce i spróbuj ponownie.
logs-save-failed = Nie można zapisać pliku. Wybierz inne miejsce i spróbuj ponownie. ({ $reason })
logs-read-failed = Nie można odczytać dzienników. Spróbuj ponownie. ({ $reason })
logs-file-type = Dzienniki BoxMyBot (*.jsonl)
logs-try-again = Spróbuj ponownie

# Niedziałające części aplikacji
problem-core-crashed = BoxMyBot ostatnio nieoczekiwanie się zakończył. Rozpoczęte polecenia agenta zostały przerwane, teraz znów działa. Jeśli to się powtarza, uruchom diagnostykę.
problem-window-crashed = Okno BoxMyBot nieoczekiwanie się zamknęło. Agent mógł pracować dalej. Jeśli to się powtarza, uruchom diagnostykę.
problem-linux-crashed = Linux nieoczekiwanie się zakończył, a polecenia agenta zostały przerwane. Uruchomi się ponownie przy kolejnym żądaniu agenta. Jeśli to się powtarza, uruchom diagnostykę.
problem-linux-not-responding = Linux nie odpowiada od dwóch minut, polecenia agenta najpewniej stoją. Poczekaj chwilę albo wyłącz Linuxa; uruchomi się ponownie przy kolejnym żądaniu agenta.
problem-browser-crashed = Wbudowana przeglądarka nieoczekiwanie się zamknęła, więc agent nie dostał zrzutu strony. Może spróbować ponownie. Jeśli to się powtarza, uruchom diagnostykę.
problem-browser-out-of-memory = Linux zamknął wbudowaną przeglądarkę z powodu braku pamięci. Przeglądarka potrzebuje co najmniej 1024 MB pamięci dla Linuksa; zwiększ ją w Ustawieniach (Linux uruchomi się ponownie).
problem-open-settings = Otwórz Ustawienia
problem-repeated = W BoxMyBot powtarza się ten sam błąd i jakaś część najpewniej nie działa. Diagnostyka pokaże, co zrobić.
repaired-system-disk = Część systemowa Linuksa była uszkodzona, więc utworzyłem ją od nowa. Twoje projekty i katalogi domowe pozostały bez zmian. Dodatki instalują się ponownie; pakiety, o które prosił agent, agent poprosi ponownie.
repaired-system-swap = Wymiana części systemowej Linuksa została przerwana. Utworzyłem ją od nowa; projekty i katalogi domowe pozostały bez zmian, a dodatki instalują się ponownie.
repaired-addon-install = Instalacja dodatku została przerwana. Cofnąłem niedokończone zmiany; dodatek możesz zainstalować ponownie.
repaired-addon-uninstall = Odinstalowanie dodatku zostało przerwane. Cofnąłem niedokończone zmiany; dodatek pozostał zainstalowany.
repaired-install-package = Instalacja pakietu dla agenta została przerwana. Cofnąłem niedokończone zmiany; agent może poprosić o pakiet ponownie.
repaired-app-install = Instalacja BoxMyBot została przerwana. Program pozostał w pełnej wersji i działa dalej.
problem-system-repair-failed = Część systemowa Linuksa jest uszkodzona i ponowne utworzenie nie pomogło. Uruchom diagnostykę i spróbuj Napraw.
problem-diagnostics = Uruchom diagnostykę

# Add-ons (features/app/addons.md)
addon-browser-name = Przeglądarka
addon-browser-description = Chromium w Linuksie, w którym agent robi zrzut strony projektu i znajduje jej błędy. Zajmuje około 750 MB.
addon-request = Agent { $client } w projekcie { $project } potrzebuje dodatku { $addon }
notice-addon-request = { $request }. Zainstaluj lub odrzuć w oknie BoxMyBot.
addon-install = Zainstaluj
addon-deny = Odrzuć
addon-uninstall = Odinstaluj
addon-retry = Spróbuj ponownie
addon-install-again = Zainstaluj ponownie
addon-interrupted-turned-off = Instalację przerwało wyłączenie Linuksa.
addon-interrupted-restarted = Instalację przerwał restart Linuksa.
addon-interrupted-stopped-work = Instalację przerwało zatrzymanie pracy.
addon-interrupted-app-ended = Instalację przerwało zamknięcie aplikacji.
addon-interrupted-crashed = Instalację przerwało nieoczekiwane zakończenie Linuksa.
addon-stop-interrupts = Trwa instalacja dodatku { $addon }. Wyłączenie ją przerwie, a dodatek pozostanie niezainstalowany.
addon-installing-wait = Pracuję nad tym. Chwilę poczekaj, agent poczeka, aż dodatek będzie gotowy.
addon-done = Gotowe
addon-stopped = Praca jest zatrzymana; dodatki można zmieniać po Kontynuuj.
addon-state-not-installed = niezainstalowany
addon-state-installing = instaluje się
addon-state-uninstalling = odinstalowuje się
addon-state-installed = zainstalowany
addon-state-installed-size = zainstalowany, zajmuje { $size }
addon-state-failed = nie powiodło się
addon-state-waiting = czeka na zakończenie instalacji { $addon }
addon-uninstall-failed = Odinstalowanie się nie powiodło: { $reason }
addon-uninstall-failed-disk-full = Na dysku brakuje miejsca.
addon-uninstall-failed-other = System pakietów odmówił odinstalowania.
addon-failed-no-internet = Instalacja się nie powiodła: komputer nie jest połączony z internetem. Spróbuj ponownie po połączeniu.
addon-failed-repository-error = Instalacja się nie powiodła: repozytorium Debiana nie wydało pakietów. Spróbuj później.
addon-failed-disk-full = Instalacja się nie powiodła: na dysku brakuje miejsca. Zwolnij miejsce i spróbuj ponownie.
addon-failed-check-failed = Dodatek się zainstalował, ale nie działał, więc został usunięty. Spróbuj ponownie.
settings-addons = Dodatki
diag-browser-not-installed = pominięto – dodatek Przeglądarka nie jest zainstalowany; zainstaluj go w Ustawieniach tylko wtedy, gdy go potrzebujesz
diag-addon-installing = Dodatek { $addon } właśnie się instaluje; po zakończeniu uruchom sprawdzenie ponownie.

# Speed of Linux in Windows (features/sandbox/linux.md)
acceleration-fast = Linux działa z szybką wirtualizacją.
acceleration-slow = Linux działa w wolnym trybie programowym.
acceleration-slow-off = Linux będzie działał w wolnym trybie programowym.
acceleration-fast-off = Linux będzie działał z szybką wirtualizacją.
acceleration-enable = Przyspiesz
acceleration-offer = Linux może działać znacznie szybciej z funkcją Windows Hypervisor Platform. Windows zapyta o prawa administratora, a po włączeniu trzeba będzie uruchomić komputer ponownie; restart zaplanujesz sam.
acceleration-enabling = Włączam przyspieszenie; potwierdź pytanie Windows o prawa administratora.
acceleration-restart = Przyspieszenie zacznie działać po ponownym uruchomieniu Windows. Do tego czasu Linux działa w trybie wolnym.
acceleration-firmware-off = Wirtualizacja jest wyłączona w ustawieniach BIOS/UEFI komputera. Włącz ją tam; bez niej Linux działa wolniej.
acceleration-failed = Nie udało się włączyć przyspieszenia ({ $reason }). Linux dalej działa w trybie wolnym.
acceleration-refused = Windows nie otrzymał zgody administratora, przyspieszenie nie zostało włączone. Linux będzie działał w trybie wolnym; można je włączyć później w Ustawieniach.
acceleration-unusable = Windows Hypervisor Platform jest włączona, ale Linux nie mógł jej użyć, ponieważ się z nią nie uruchomił. Dlatego działa w trybie wolnym.
acceleration-on = Windows Hypervisor Platform jest włączona.
settings-acceleration = Przyspieszenie Linuksa
acceleration-turn-on = Włącz
acceleration-not-now = Nie teraz
acceleration-later = Można to włączyć także później w Ustawieniach.
details = Szczegóły
template-empty = Szablon jest pusty, nie zawiera żadnego pliku.
templates-content = Zawartość szablonu: plików { $files }, łącznie { $size }. Tak pojawi się w nowym projekcie:
templates-more = … i kolejne pozycje: { $count }
agent-setup-codex-done = Już ustawione.
agent-setup-codex-show = Pokaż ustawienia
agent-setup-codex-differs = Plik { $path } zawiera połączenie z BoxMyBot, ale różni się w: { $keys }. Zastąp tę tabelę poprawionym blokiem poniżej.
agent-setup-codex-current = Teraz w pliku:
agent-setup-codex-invalid = Plik { $path } nie jest poprawnym ustawieniem, błąd jest w wierszu { $line }. Popraw go, a potem wklej do niego blok.
agent-setup-codex-unreadable = Pliku { $path } nie da się przeczytać ({ $reason }). Gdy da się go otworzyć, wklej do niego blok.
agent-setup-paste-replace = Otwórz plik, zastąp tabelę [mcp_servers.boxmybot] skopiowanym blokiem i zapisz. Aplikacja sama do pliku nie zapisuje.
detail-home-size-none = Miejsce w Linuxie: rozmiar katalogu domowego projektu jeszcze nie zmierzony.
remote-row = Serwery zdalne ({ $count })
remote-row-waiting = Agent zaproponował serwer, czeka na Twoje potwierdzenie
remote-request = Agent zaproponował w projekcie { $project } serwer zdalny { $server }; czeka na Twoje potwierdzenie.
remote-request-show = Pokaż

# Záloha nastavení ve vrstvách (backup/R7)
settings-backup-backed-up = Zapisano w kopii { $when }.
settings-backup-pending = Czeka na wysłanie.
settings-backup-code-changed = Na innym komputerze powstał nowy kod odzyskiwania. Hasła i profile przeglądarki z tego komputera nie trafią do kopii, dopóki nie wpiszesz nowego kodu poniżej. Pozostałe ustawienia nadal się synchronizują.
settings-backup-computers = Komputery zapisujące do kopii:
settings-backup-computer = { $name }, ostatnio { $when }
settings-backup-this-computer = (ten komputer)
backup-notice = Pozycja { $item } została zmieniona na komputerze { $computer }. Twoja wartość { $value } została zastąpiona.
backup-notice-secret = Pozycja { $item } została zmieniona na komputerze { $computer }. Twoja wartość została zastąpiona.
backup-notice-ok = Rozumiem
backup-item-update-check = Sprawdzanie nowych wersji
backup-item-theme = Wygląd
backup-item-language = Język
backup-item-vm-memory-mb = Pamięć dla Linuksa
backup-item-template = szablon { $name }
backup-item-profile = profil przeglądarki { $name }
backup-item-secret = sekret { $name } (projekt { $project })
backup-item-password = hasło serwera { $name } (projekt { $project })
backup-item-domain = dozwolony adres { $name } (projekt { $project })
backup-item-set = zestaw adresów { $name } (projekt { $project })
backup-item-server = serwer zdalny { $name } (projekt { $project })
backup-value-deleted = (usunięto)
backup-value-default = (domyślnie)
backup-value-present = (ustawiono)
passwords-leaked-profiles = Te profile przeglądarki były w kopii. Wyloguj się w nich z usług (w przeglądarce profilu albo kończąc wszystkie sesje w usłudze):
restore-found = Na GitHubie jest kopia ustawień. Ten komputer przejmie z niej wspólne ustawienia aplikacji.
restore-projects = Wybierz projekty do pobrania na ten komputer:
restore-projects-later = Niewybrane projekty zostają w kopii; pobierzesz je później przyciskiem Pobierz projekt z kopii na liście projektów.
restore-project-backup = { $name } (kopia na GitHubie { $repository })
restore-project-no-backup = { $name } (bez kopii na GitHubie, podłączy się tylko istniejący folder o tej samej nazwie)
later-download = Pobierz projekt z kopii
later-none = Wszystkie projekty z kopii są już na tym komputerze.
later-start = Pobierz wybrane

# Zamknięcie projektu (projects/R19)
close-project = Zamknij projekt
close-project-running = Zamykanie projektu…
close-project-done = Projekt jest zamknięty. Agent zachowuje dostęp i przy następnym żądaniu znów użyje projektu.
close-project-done-no-agent = Projekt jest zamknięty. Żaden agent nie ma teraz do niego uprawnienia.
close-project-no-commands = Nie działało żadne polecenie.
close-project-commands = Zakończone polecenia ({ $count }): { $list }
close-project-published = Udostępnione serwery na portach { $ports } zostały zakończone.
close-project-browser = Przeglądarka projektu została zamknięta.
close-project-profile-saved = Profil przeglądarki „{ $name }” jest zapisany w kopii zapasowej i odłączony.
close-project-profile-detached = Profil przeglądarki „{ $name }” jest odłączony, ale nie został zapisany w kopii zapasowej.
close-project-git = Niezapisane pliki: { $unsaved }, stany niewysłane na GitHub: { $unpushed }.
close-project-git-no-backup = Niezapisane pliki: { $unsaved }. Kopia zapasowa na GitHubie nie jest włączona.
close-project-no-git = Projekt nie ma gita.
close-project-git-unknown = Nie udało się ustalić stanu gita.
close-project-not-saved = BoxMyBot nie zapisuje ani nie wysyła tych zmian.
close-project-failed = Nie udało się zamknąć projektu: { $reason }

## Profile przeglądarki (browser/R10–R13)
profiles-title = Profile przeglądarki
profiles-empty = Nie ma jeszcze żadnego profilu. Profil przechowuje logowania do usług dla przeglądarki projektu.
profiles-col-name = Profil
profiles-col-mode = Tryb dla agenta
profiles-col-project = Podłączony do projektu
profiles-col-backup = Kopia zapasowa
profiles-not-attached = niepodłączony
profiles-local-only = Profile są tylko na tym komputerze. Po utracie komputera zalogowania w nich nie zostaną odtworzone.
profiles-backup-link = Zarządzanie kopią zapasową na GitHubie
profiles-selected = Wybrany profil: { $name }
profiles-new = Nowy profil
profiles-rename = Zmień nazwę
profiles-rename-save = Zapisz nazwę
profiles-delete = Usuń
profiles-name = Nazwa profilu
profiles-create = Utwórz
profile-mode = Tryb dla agenta
profile-mode-view-only = Tylko przeglądanie
profile-mode-full-control = Pełna kontrola
profile-mode-view-only-text = Tylko przeglądanie: agent może otwierać adresy i robić zrzuty. Sama strona może coś wysłać już podczas wczytywania.
profile-mode-full-control-text = Pełna kontrola: agent może też klikać i wypełniać formularze.
profile-backup-local-only = tylko tutaj
profile-backup-done = w kopii
profile-backup-done-at = w kopii { $when }
profile-backup-pending = czeka na wysłanie
profile-backup-too-large = za duży do kopii ({ $size })
profile-restored-notice = Profil { $name } został odtworzony z kopii zapasowej. Usługi mogły w międzyczasie unieważnić logowania. Jeśli tak, zaloguj się w profilu ponownie.
profile-name-length = Nazwa profilu musi mieć od 1 do { $max } znaków.
profile-name-taken = Profil o nazwie { $name } już istnieje.
profile-delete-attached = Profilu { $name } nie można usunąć, jest podłączony do projektu { $project }. Odłącz go w szczegółach projektu albo zamknij projekt.
profile-attached-elsewhere = Profil { $name } jest podłączony do projektu { $project }. Nie można go podłączyć tutaj. Odłącz go w projekcie { $project } albo zamknij tam projekt.
profile-project-has-one = Do projektu jest już podłączony profil { $name }. Najpierw go odłącz.
profile-attach = Podłącz
profile-detach = Odłącz
detail-browser = Przeglądarka projektu
detail-profile-choose = Profil przeglądarki:
detail-profile-none = Wybierz profil
detail-profile-name = Profil: { $name }
detail-profile-mode = Tryb dla agenta: { $mode }
detail-profile-attached = Podłączony do tego projektu.
detail-profile-without = Projekt bez profilu używa przeglądarki bez zapisanych danych.
detail-profile-make-in-settings = Profil utworzysz w Ustawieniach, w sekcji Profile przeglądarki.
detail-browser-open = Otwórz przeglądarkę
detail-browser-opens = Otworzy się w karcie zwykłej przeglądarki.
detail-browser-addon-install = Zainstaluj dodatek Przeglądarka
detail-browser-addon-installing = Dodatek Przeglądarka się instaluje…
delete-project-profile-stays = Podłączony profil przeglądarki { $name } zostanie w Ustawieniach i zostanie odłączony.
delete-project-profile = Usuń też profil przeglądarki { $name }
browser-window-title = Przeglądarka projektu { $project }
browser-window-profile = Profil: { $name }
browser-window-no-profile = bez profilu, dane nie są zapisywane
browser-window-agent-not-using = Agent nie używa przeglądarki
browser-window-starting = Linux się uruchamia…
browser-window-preparing = Przygotowuję przeglądarkę… Trwa instalacja dodatku Przeglądarka; okno otworzy się po jej zakończeniu.
browser-window-failed = Nie udało się uruchomić przeglądarki:
browser-window-closed = Przeglądarka jest zamknięta. Otwórz ją ponownie w szczegółach projektu.
close-project-git-last-known = Ostatni znany stan z { $when } (pliki mogły się od tego czasu zmienić):
close-project-git-not-known = Stan gita nieustalony. Zostanie ustalony przy następnej pracy w projekcie.

# Data in an older format (features/app/distribution.md §Aktualizace)
format-outdated-title = Dane aplikacji pochodzą ze starszej wersji
format-outdated-text = Ta wersja BoxMyBot nie odczytuje danych zapisanych przez starszą lub inną wersję (pierwszy z nich: { $path }), dlatego nie uruchamia się na nich.
format-outdated-safe = Zacznij od nowa przenosi dane aplikacji do folderu backup-<czas> obok nich i aplikacja zaczyna od zera. Nic nie zostanie usunięte, a foldery projektów pozostaną bez zmian.
format-start-over = Zacznij od nowa
format-close = Zamknij
format-start-over-failed = Nie udało się przenieść danych, nic się nie zmieniło: { $reason }
format-start-over-kept = Uruchomiony BoxMyBot nadal działa, dane nie zostały przeniesione.

browser-memory-low = Przeglądarka potrzebuje co najmniej 1024 MB pamięci dla Linuksa. Przy mniejszej Linux ją zamknie.
browser-memory-raise = Zwiększ pamięć Linuksa do 1024 MB
browser-memory-raise-confirm = Linux uruchomi się ponownie, a uruchomione polecenia projektów zostaną zakończone. Pamięć można później zmienić w Ustawieniach.
browser-memory-raise-commands = Zakończą się polecenia w tle w tych projektach:
browser-memory-raise-continue = Zwiększ i uruchom ponownie
browser-window-ended = Przeglądarka w Linuksie została zamknięta. Otwórz ją ponownie w szczegółach projektu.
diag-advice-browser-memory = Linux zamknął wbudowaną przeglądarkę BoxMyBot z powodu braku pamięci. Zwiększ pamięć Linuksa w Ustawieniach (co najmniej 1024 MB) i uruchom sprawdzenie ponownie.
diag-advice-addon-failed = Instalacja dodatku Przeglądarka nie powiodła się, więc nie próbowano zrzutu strony. Zainstaluj dodatek ponownie w Ustawieniach › Dodatki (Spróbuj ponownie).

notice-template-request = Projekt { $project } może otrzymać nową wersję szablonu { $template }. Zdecyduj w oknie BoxMyBot.
backup-item-template-link = Odnośnik szablonu { $name }
backup-item-project-template = Szablon projektu { $project }
template-link-invalid = Szablonu nie można zaktualizować: odnośnik już nie działa, na przykład po wypisaniu się z kursu. Projekt pozostał bez zmian.
template-source-unavailable = Źródło szablonu teraz nie odpowiada. Aplikacja spróbuje ponownie przy następnym sprawdzeniu.
template-version-bad = Wersja { $version } ze źródła jest wadliwa: { $reason }.
template-link-not-https = Odnośnik musi zaczynać się od https:// i zawierać adres serwera.
template-sha-mismatch = zip nie zgadza się z sumą kontrolną sha256 z listy wersji.
template-record-mismatch = boxmybot-template.yaml w zipie ma inne id lub version niż lista wersji.
template-no-git = Projekt nie ma gita, więc nowej wersji szablonu nie można wprowadzić. Włącz gita i potwierdź ponownie.
template-status-removed = Szablon został usunięty z listy, projekt nie dostanie kolejnych wersji.
template-saved-state = Przed wprowadzeniem szablonu { $name } { $version }
template-save-failed = Nie udało się zapisać stanu projektu, wprowadzanie się nie rozpoczęło: { $reason }
template-already-added = Szablon { $name } już jest na liście.
template-other = Plik jest innym szablonem.
template-link-other = Odnośnik należy do innego szablonu. Wklej odnośnik do szablonu { $name }.
template-not-newer = Wersja { $new } nie jest nowsza niż { $old }.
template-manifest-bad = Plik boxmybot-template.yaml w szablonie nie jest poprawnym YAML w UTF-8. Poproś autora o poprawkę.
template-manifest-id = W boxmybot-template.yaml brakuje poprawnego id w postaci UUID. Poproś autora o poprawkę.
template-manifest-name = W boxmybot-template.yaml brakuje name albo ma ponad 60 znaków. Poproś autora o poprawkę.
template-manifest-version = W boxmybot-template.yaml brakuje poprawnej version (na przykład "1.0" w cudzysłowie). Poproś autora o poprawkę.
template-manifest-key = W boxmybot-template.yaml brakuje poprawnego public_key (klucza publicznego autora ssh-ed25519). Poproś autora o poprawkę.
template-signature-unsigned-warning = UWAGA: wersja nie ma podpisu autora. Może nie pochodzić od autora szablonu.
template-signature-other-key-warning = UWAGA: wersja jest podpisana innym kluczem niż dotąd. Może nie pochodzić od autora szablonu.
template-signature-author = podpisana przez autora
template-signature-unsigned = bez podpisu
template-signature-other-key = podpisana innym kluczem
template-signature-result = Podpis wersji { $version }: { $result }
template-signature-version-warning = Wersja { $version }: { $warning }
template-signature-accept-anyway = Mimo to przyjmij
template-signature-needs-user = Wersja nie ma podpisu autora; przyjmie ją tylko Mimo to przyjmij.
template-no-manifest = W katalogu głównym zipa brakuje boxmybot-template.yaml z identyfikatorem, nazwą i wersją szablonu. Poproś autora o poprawkę.
templates-origin-file = z pliku
templates-origin-link = z odnośnika { $host }
templates-version = wersja { $version }
templates-about = { $origin }, { $size }, dodany { $date }
templates-new-version = Wgraj nową wersję…
templates-new-version-confirm = Wgraj nową wersję
templates-link-missing = Szablon nie ma zapisanego odnośnika. Wklej go ponownie.
templates-paste-link = Wklej nowy odnośnik
templates-save-link = Zapisz odnośnik
templates-link-label = Szablon z odnośnika:
templates-link-reading = Wczytuję odnośnik…
templates-link-add = Dodaj z odnośnika…
template-request-title = Nowa wersja szablonu { $template } dla projektu { $project }
template-request-versions = Projekt ma wersję { $applied }, nowa to { $newest } ({ $origin }). Do wprowadzenia: { $missing }.
template-request-changes = Pokaż zmiany
template-request-version = Wersja { $version }
template-request-no-instructions = Bez instrukcji przejścia.
template-request-added = Dodane pliki: { $files }
template-request-changed = Zmienione pliki: { $files }
template-request-removed = Usunięte pliki: { $files }
template-request-protected = Te pliki mogą same uruchamiać polecenia na komputerze: { $files }
template-request-protected-confirm = Ufam im, przejmij je z szablonu
template-request-confirm = Potwierdź
templates-preview-about = Wersja { $version } { $origin }
templates-updates = Nowa wersja szablonu { $name }, dotąd { $version }.
template-detail-title = Szablon
template-detail-applied = { $name }, wprowadzona wersja { $version }
template-detail-check = Sprawdź nową wersję
template-detail-migrating = Wprowadzanie w toku: wprowadzono { $done } z { $total }, pozostałe wersje: { $versions }. Stan projektu sprzed wprowadzania jest zapisany i można do niego wrócić.
template-detail-waiting = Nowa wersja czeka na potwierdzenie.
template-detail-up-to-date = Szablon jest aktualny.
template-detail-kept = Plik { $path } został zmieniony, dlatego aplikacja nie przejęła jego nowej wersji { $version }.
template-detail-compare = Porównaj
template-compare-about = − obecny plik, + wersja { $version } z szablonu
template-first-state = Projekt z szablonu { $name } { $version }
missing-row-downloading = { $project } – pobieranie z kopii zapasowej
changes-linux-restarted = Linux w międzyczasie uruchomił się ponownie. Spróbuj jeszcze raz.
diag-repair = Napraw
repair-app = Napraw aplikację…
report-problem = Zgłoś problem
report-text = Wiadomość do wsparcia wyślij ze swojego programu pocztowego; BoxMyBot sam niczego nie wysyła. Wiadomość nie zawiera haseł ani zawartości plików.
report-attach = Dołącz plik dziennika
report-mail = Otwórz e-mail
report-copy = Kopiuj tekst
report-no-mail = Nie można otworzyć programu pocztowego. Skopiuj tekst i wyślij go na podpora@naseapka.cz; plik dziennika zapiszesz przyciskiem Zapisz do pliku.
report-attach-sentence = Dołącz proszę plik { $file }, który BoxMyBot zapisał w { $folder }.
project-broken = Polecenia projektu nie dają się uruchomić: brakuje interpretera albo środowisko Pythona jest uszkodzone.
repair-project-title = Naprawić środowisko projektu { $name }?
repair-project-text = Katalog domowy projektu zostanie usunięty (zainstalowane biblioteki, pamięci podręczne, historia poleceń). Pliki w folderze projektu zostaną.
