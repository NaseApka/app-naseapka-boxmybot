# Teksty skryptów instalacyjnych, instalatora i deinstalatora dla Windows
# (SPEC.md §Język instalacji). Tylko komunikaty jednowierszowe ze zmiennymi { $nazwa }.

## Skrypty instalacyjne (install.sh, install.ps1)
install-failed = Instalacja { $app } nie powiodła się: { $reason }
install-failed-at = Instalacja { $app } nie powiodła się: { $reason } (krok { $step }, kod { $code })
install-failed-unexpected = Instalacja { $app } nie powiodła się (krok { $step }, kod unexpected)
install-unknown-switch = nieznany przełącznik { $switch }
install-unknown-argument = nieznany argument { $argument }
install-cancelled = anulowano
install-linux-processor = procesor { $processor }, dla Linuxa jest tylko wersja na x86-64
install-mac-intel = Mac z procesorem Intel, { $app } wymaga Apple Silicon
install-macos-old = wymaga macOS { $required } lub nowszego (tu jest { $found })
install-unsupported-system = system { $system } nie jest obsługiwany; dla Windows jest install.ps1
install-windows-processor = procesor { $processor } nie jest obsługiwany
install-unmet-linux = { $required } lub nowszy (tu jest { $found })
install-unverified-linux = Uwaga: na Linuksie { $app } jest sprawdzona tylko na { $verified } (tu jest { $found }). Instalacja trwa dalej.
install-unmet-windows = Windows w kompilacji { $required } lub nowszej (tu jest { $found })
install-unmet-memory = co najmniej { $required } MB pamięci (tu jest { $found } MB)
install-unmet-cpus = co najmniej { $required } procesory logiczne (tu jest { $found })
install-unmet-title = Ten komputer nie spełnia wymagań { $app }:
install-unmet-risk = Program może nie działać poprawnie.
install-ask-terminal = Zainstalować mimo to? [t/N]
# Odpowiedzi „tak” oddzielone spacją, małymi literami; y i yes działają zawsze.
install-yes-answers = t tak
install-unmet-no-terminal = bez terminala nie można zapytać; aby mimo to zainstalować, użyj przełącznika { $switch }
install-missing-tool = brak programu { $tool }
install-missing-download-tool = brak zarówno curl, jak i wget
install-download-failed = nie można pobrać { $address }
install-bad-signature = podpis opisu wydania nie zgadza się z kluczem NašeApka
install-wrong-app = opis wydania należy do innej aplikacji
install-no-package = wydanie { $version } nie ma pakietu { $package }
install-bad-path = nieprawidłowa ścieżka pakietu { $path }
install-downloading = Pobieranie { $app } { $version }…
install-bad-size = rozmiar pakietu nie zgadza się z opisem wydania
install-bad-checksum = suma kontrolna pakietu nie zgadza się z opisem wydania
install-app-running = uruchomiona aplikacja { $app } nie zamknęła się; zamknij ją i spróbuj ponownie
install-unpack-failed = nie można rozpakować pakietu
install-attach-failed = nie można otworzyć obrazu dysku
install-copy-failed = nie można skopiować aplikacji
install-program-missing = w pakiecie brak { $app }
install-replace-failed = nie można zapisać nowej wersji w { $path }
install-register-failed = nie można dodać aplikacji do listy aplikacji
install-done-linux = Gotowe: { $app } { $version } jest na liście aplikacji.
install-done-macos = Gotowe: { $app } { $version } jest w folderze Aplikacje w Twoim katalogu domowym.
install-record-failed = Nie udało się zapisać informacji o błędzie.
install-no-installer = wydanie { $version } nie ma instalatora dla { $processor }
install-installer-exit = instalator zakończył się kodem { $number }
install-done-windows = Gotowe: { $app } { $version } jest w menu Start.

## Instalator dla Windows (windows.nsi)
installer-report-contact = Wyślij na { $contact }: krok { $step }, kod { $code }.
installer-report = Dla pomocy technicznej: krok { $step }, kod { $code }.
installer-retry-report-contact = Jeśli to nie pomoże, wyślij na { $contact }: krok { $step }, kod { $code }.
installer-not-finished = Instalacja nie została ukończona
installer-arm-only = Ta wersja jest tylko dla komputerów z procesorem ARM. Pobierz wersję x86_64.
installer-needs-64bit = Program wymaga komputera 64-bitowego.
installer-unmet-arm = procesor x86-64 (ten komputer ma ARM, program będzie działał wolniej albo wcale)
installer-ask = Zainstalować mimo to?
installer-kept-previous = Zostaje dotychczasowa wersja { $app }.
installer-files-locked = Pliki { $app } są używane przez inny program, np. antywirus. Zamknij inne programy i spróbuj ponownie.
installer-unpacking = Rozpakowywanie plików, może to potrwać kilka minut…
installer-write-failed = Nie udało się zapisać plików. Pozostaje poprzedni stan.

## Deinstalator dla Windows (windows.nsi)
uninstaller-data-title = Dane użytkownika
uninstaller-data-subtitle = Dane i ustawienia zwykle zostają.
uninstaller-delete-data = Usuń też moje dane i ustawienia ({ $size })
uninstaller-size-unknown = nie udało się ustalić rozmiaru
uninstaller-size-small = mniej niż 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Odinstalowanie anulowane, { $app } nadal działa.
uninstaller-not-started = nie uruchomiono
uninstaller-exit-code = kod { $number }
uninstaller-cleanup-failed = Porządki przed odinstalowaniem nie powiodły się: { $reason }
uninstaller-continue = Kontynuować odinstalowanie? Coś po programie może zostać na komputerze.
uninstaller-files-left = Niektóre pliki są jeszcze używane przez działający program i zostały w:
uninstaller-data-left = Nie udało się usunąć części danych. Zostały w:

## Deinstalator BoxMyBot (strony aplikacji w windows.nsi)
uninstaller-data-note = Usuwa ustawienia i Linuxa ze wszystkim, co zapisały w nim projekty. Foldery projektów z Twoimi plikami zostaną.
uninstaller-done-title = { $app } została odinstalowana
uninstaller-done-subtitle = Foldery projektów pozostały bez zmian.
uninstaller-done-agents = Połączenia z agentami usuń samodzielnie:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: w pliku { $file } usuń sekcję [mcp_servers.boxmybot].
uninstaller-done-guide = Instrukcja jest też w poradniku do pobrania.
uninstaller-finish = Zakończ
