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
window-failed = Nie udało się otworzyć okna: { $reason }
autostart-read-failed = Nie można sprawdzić uruchamiania po zalogowaniu: { $reason }
autostart-write-failed = Nie można zmienić uruchamiania po zalogowaniu: { $reason }
notifications-cleanup-failed = Nie udało się usunąć rejestracji nadawcy powiadomień: { $reason }

# Wiersz poleceń
cli-unknown-argument = Nieznany argument: { $argument }
cli-no-background = Na tej platformie aplikacja nie działa w tle.
cli-cleanup-only = --delete-data należy tylko do --uninstall i --uninstall-cleanup, --report tylko do --uninstall-cleanup

# Pliki
lock-failed = Nie można użyć blokady { $path }: { $reason }
home-not-found = Nie udało się ustalić katalogu domowego użytkownika.
directory-failed = Nie udało się utworzyć katalogu { $path }: { $reason }
settings-invalid = Ustawienia aplikacji są uszkodzone, dlatego się nie uruchomiła. Napraw plik { $path } albo go usuń i wybierz ponownie folder na projekty. Szczegóły: { $reason }
settings-read-failed = Nie można odczytać ustawień { $path }: { $reason }
settings-write-failed = Nie można zapisać ustawień { $path }: { $reason }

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
agent-setup-codex-copy = Skopiuj połączenie
agent-setup-codex-copy-text = Twoje dotychczasowe ustawienia w tekście zostają, dochodzi tylko połączenie z BoxMyBot.
agent-setup-only-ours = Nie można odczytać pliku { $path }, dlatego jest tu tylko część dla BoxMyBot. ({ $reason })
agent-setup-copy = Kopiuj
agent-setup-copied = Skopiowano
agent-setup-paste = Wklej tekst do pliku ustawień
agent-setup-paste-text = Otwórz plik, zaznacz całą zawartość ({ $keys }), wklej w jej miejsce skopiowany tekst i zapisz. Aplikacja sama nie zapisuje do pliku.
agent-setup-paste-part = Otwórz plik i dopisz do niego skopiowaną część. Reszty pliku nie usuwaj.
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
settings-ui-mode = Tryb okna:
ui-mode-beginner = początkujący
ui-mode-advanced = zaawansowany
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
linux-disk-size = Dysk Linuxa zajmuje na komputerze { $size } (stan z { $when }).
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
diag-done-partial = Wszystko istotne działa, { $count ->
    [one] nie udało się sprawdzić 1 kroku
    [few] nie udało się sprawdzić { $count } kroków
    [many] nie udało się sprawdzić { $count } kroków
   *[other] nie udało się sprawdzić { $count } kroku
}. Przyczyna jest przy kroku; uruchom sprawdzenie ponownie.
diag-done-failed = Niektóre kroki nie przeszły. Przy każdym jest opisane, co zrobić.
diag-copy-ai = Kopiuj tekst dla AI
diag-open-page = Otwórz stronę testową
diag-skipped = pominięto, bo nie przeszedł krok { $step }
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
remote-title = Serwery zdalne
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
remote-perm-write = czytać i wgrywać
remote-perm-delete = czytać, wgrywać i usuwać
remote-write-warning = Wgranie nadpisze plik o tej samej nazwie na serwerze.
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
templates-prompt = Prompt startowy
templates-new-project = Nowy projekt z szablonu
templates-new-name = Nazwa folderu
templates-choose = Wybierz szablon
templates-create = Utwórz projekt
templates-refused = Nie można dodać szablonu. { $reason }
template-bad-zip = Plik nie jest prawidłowym archiwum zip lub jest uszkodzony. Pobierz go ponownie.
template-too-big = Szablon jest większy niż 50 MB.
template-not-template = Plik nie jest szablonem BoxMyBot: brakuje w nim opisu szablonu boxmybot-template.yaml.
template-outside = Szablon zawiera plik spoza swojego folderu ({ $name }). Takiego szablonu nie można bezpiecznie dodać, poproś autora o poprawkę.
template-link = Szablon zawiera odnośnik do innego pliku ({ $name }), odnośniki w szablonie są niedozwolone.
template-file-too-big = Plik { $name } w szablonie jest większy niż 100 MB.
template-unpacked-too-big = Szablon po rozpakowaniu ma ponad 1 GB.
template-git = Szablon zawiera folder .git, który nie należy do szablonu. Poproś autora o poprawkę.
template-missing-file = W szablonie brakuje pliku { $name }, do którego odwołuje się jego opis. Poproś autora o poprawkę.
template-not-utf8 = Plik { $name } w szablonie nie jest tekstem w kodowaniu UTF-8.
template-secret-value = Szablon może zawierać tylko nazwy sekretów, nie hasła ani ich wartości. Poproś autora szablonu o poprawkę.
template-bad-manifest = Opis szablonu (boxmybot-template.yaml) jest błędny, poproś autora o poprawkę. Szczegóły: { $detail }
template-bad-id = Oznaczenie szablonu (id) może zawierać tylko małe litery a-z, cyfry i łącznik.
template-older = Masz dodaną wersję { $added }, wersja { $version } nie jest nowsza i nie można jej dodać.
template-gone = Szablon { $template } nie jest już dodany, dlatego nie można utworzyć z niego projektu.
template-agree-first = Najpierw potwierdź zgodę na licencję.
templates-about = Autor { $author }, wersja { $version }
templates-has-settings = Szablon zawiera ustawienia projektu; zobaczysz je i potwierdzisz przy tworzeniu projektu.
templates-protected = Te pliki mogą same uruchamiać polecenia na komputerze. Zaznacz tylko te, którym ufasz; pozostałe nie zostaną utworzone w projekcie:
templates-license = Licencja szablonu
templates-agree = Akceptuję licencję
templates-add-confirm = Dodaj szablon
templates-settings = Ustawienia z szablonu
templates-settings-hint = Szablon proponuje te ustawienia projektu. Obowiązują po potwierdzeniu; odznacz pozycje, których nie chcesz.
templates-item-network = Zezwól na adres lub zestaw { $item }
templates-item-server = Serwer zdalny { $item } (hasło uzupełnisz w sekcji Serwery zdalne)
templates-item-package = Doinstaluj do Linuxa { $item }
templates-item-secret = Uzupełnij sekret { $item }
templates-item-notes = Instrukcje dla agenta: { $item }
templates-apply = Zastosuj ustawienia
template-settings-waiting = Czeka na potwierdzenie ustawień z szablonu
template-settings-request = Projekt { $project } czeka na potwierdzenie ustawień z szablonu
template-settings-show = Pokaż
templates-skip = Nie stosuj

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
template-first-state = Projekt z szablonu { $name } { $version }

# Ekran powitalny
welcome-title = Witaj w BoxMyBot
welcome-text = BoxMyBot daje agentowi dostęp tylko do folderu z projektami, a polecenia uruchamia w oddzielnym Linuxie. Aby jak najlepiej oddzielić swoje dane od agenta, można używać BoxMyBot na osobnym koncie komputera: agent nie zobaczy wtedy nic z Twojego zwykłego konta, nawet gdyby w aplikacji był błąd. Na tym koncie jest wygodniej, na osobnym bezpieczniej.
welcome-this-account = Zgadzam się, kontynuuj na tym koncie
welcome-separate = Chcę osobne konto
welcome-license = Kontynuując, akceptujesz licencję aplikacji. Aplikacja jest udostępniana w stanie „takim, jaki jest”, bez gwarancji.
welcome-license-show = Pokaż licencję
welcome-license-title = Licencja
welcome-license-failed = Nie można wyświetlić licencji, bo jej pliku brakuje w instalacji lub nie da się go odczytać. Bez niego aplikacja jest niekompletna. Zainstaluj BoxMyBot ponownie.
welcome-continue = Kontynuuj
welcome-separate-text = Skopiuj ten tekst do Claude lub innego asystenta AI. Przeprowadzi Cię przez utworzenie konta i instalację w nim BoxMyBot. Potem usuń BoxMyBot z tego konta.
welcome-copy = Kopiuj
welcome-uninstall = Usuń BoxMyBot z tego konta
welcome-back = Wstecz
welcome-in-powershell = w PowerShellu
welcome-in-terminal = w terminalu
welcome-ai-text = Pomóż mi, proszę, krok po kroku w systemie { $system }:
    1. utworzyć nowe konto komputera bez uprawnień administratora, przeznaczone tylko do pracy z agentem AI,
    2. przełączyć się na nie,
    3. { $where } zainstalować BoxMyBot tym poleceniem:
    { $command }
    Wyjaśniaj prosto, nie znam się na technice.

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
settings-backup-updated = Ostatnia aktualizacja: { $when }
settings-backup-failed = Nie udało się zaktualizować kopii ustawień. Aplikacja sama spróbuje ponownie.
settings-backup-gone = Brakuje repozytorium z kopią na GitHubie. Aplikacja nie utworzy go ponownie bez Ciebie; wyłącz kopię i włącz ją ponownie.
settings-backup-retry = Spróbuj ponownie
settings-backup-into = Kopiuj do
settings-backup-add = Utwórz kolejną kopię
settings-backup-name = Nazwa kopii:
settings-backup-name-hint = Kopia zostanie utworzona w tym repozytorium obok innych kopii. Nazwa musi być unikalna, najwyżej 60 znaków.
settings-backup-name-invalid = Nazwa kopii musi mieć od 1 do 60 znaków i nie może być taka sama jak innej kopii.
settings-backup-create = Utwórz
settings-backup-choose = Na GitHubie jest kilka kopii. Wybierz, do której ten komputer będzie zapisywać:
settings-backup-continue = Kontynuuj
settings-backup-last-from = ostatnia kopia { $when }, z komputera { $computer }
settings-backup-empty = na razie pusta
settings-backup-other = Do kopii { $name } zapisywał już inny komputer. Kopie będą się nadpisywać. Obowiązuje stan komputera, który zapisywał ostatni.
settings-backup-turn-off = Wyłącz kopię
settings-backup-off-text = Kopia zostanie wyłączona. Repozytorium na GitHubie zostanie wraz z historią; usunąć je możesz na GitHubie w jego ustawieniach (Settings → Danger zone).
settings-backup-main = Kopia główna

# Przywracanie z kopii (backup/R5)
settings-backup-offer = GitHub jest połączony. Tworzyć kopię ustawień?
settings-backup-consent = Zgadzam się na kopię ustawień
restore-title = Przywróć z kopii
restore-one = Na GitHubie jest kopia { $name } ({ $when }).
restore-choose = Na GitHubie jest kilka kopii. Wybierz, z której przywrócić:
restore-start = Przywróć z kopii
restore-done = Przywracanie z kopii zakończone.
restore-templates = Przywrócone szablony: { $count }
restore-downloads = Pobieranie projektów z kopią: { $count }. Postęp widać wyżej.
restore-missing = Te projekty nie mają kopii, a ich folderu nie ma na komputerze, dlatego nie zostały przywrócone:
restore-without-code = Bez kodu odzyskiwania hasła i sekrety nie zostały przywrócone. Wpisz je ponownie w szczegółach projektu:
restore-secret = { $name } (projekt { $project })
restore-offers-hint = Dozwolone adresy i serwery zdalne z kopii obowiązują po potwierdzeniu w szczegółach projektu.
restore-close = Gotowe
restore-root-title = Folder projektów z kopii
restore-root-text = Kopia używała folderu projektów { $folder }. Użyć go także na tym komputerze?
restore-root-use = Użyj tego folderu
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
passwords-leaked = Starsze kopie zostają w historii repozytorium. Dlatego zmień te hasła:
passwords-others = Hasła w kopiach { $backups } są zaszyfrowane starym kodem, dopóki z ich komputerów nie zostanie wykonana nowa kopia z nowym kodem.
vault-keyring = Systemowy pęk kluczy nie działa lub jest zablokowany, dlatego nie można zapisać ani odczytać haseł. Odblokuj go w aplikacji Hasła i klucze albo wyloguj się i zaloguj ponownie, i spróbuj jeszcze raz. ({ $reason })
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
problem-repeated = W BoxMyBot powtarza się ten sam błąd i jakaś część najpewniej nie działa. Diagnostyka pokaże, co zrobić.
problem-diagnostics = Uruchom diagnostykę
