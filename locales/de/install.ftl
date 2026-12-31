# Texte der Installationsskripte, des Installers und des Deinstallers für Windows
# (SPEC.md §Installationssprache). Nur einzeilige Meldungen mit Variablen { $name }.

## Installationsskripte (install.sh, install.ps1)
install-failed = Installation von { $app } fehlgeschlagen: { $reason }
install-failed-at = Installation von { $app } fehlgeschlagen: { $reason } (Schritt { $step }, Code { $code })
install-failed-unexpected = Installation von { $app } fehlgeschlagen (Schritt { $step }, Code unexpected)
install-unknown-switch = unbekannter Schalter { $switch }
install-unknown-argument = unbekanntes Argument { $argument }
install-cancelled = abgebrochen
install-linux-processor = Prozessor { $processor }, für Linux gibt es nur eine Version für x86-64
install-mac-intel = Mac mit Intel-Prozessor, { $app } braucht Apple Silicon
install-macos-old = braucht macOS { $required } oder neuer (hier ist { $found })
install-unsupported-system = System { $system } wird nicht unterstützt; für Windows gibt es install.ps1
install-windows-processor = Prozessor { $processor } wird nicht unterstützt
install-unmet-linux = { $required } oder neuer (hier ist { $found })
install-unverified-linux = Hinweis: { $app } ist unter Linux nur auf { $verified } getestet (hier ist { $found }). Die Installation geht weiter.
install-unmet-windows = Windows-Build { $required } oder neuer (hier ist { $found })
install-unmet-memory = mindestens { $required } MB Arbeitsspeicher (hier sind { $found } MB)
install-unmet-cpus = mindestens { $required } logische Prozessoren (hier sind { $found })
install-unmet-title = Dieser Computer erfüllt nicht, was { $app } braucht:
install-unmet-risk = Das Programm funktioniert eventuell nicht richtig.
install-ask-terminal = Trotzdem installieren? [j/N]
# „Ja“-Antworten, durch Leerzeichen getrennt, kleingeschrieben; y und yes gelten immer.
install-yes-answers = j ja
install-unmet-no-terminal = ohne Terminal ist keine Rückfrage möglich; trotzdem installieren Sie mit dem Schalter { $switch }
install-missing-tool = das Programm { $tool } fehlt
install-missing-download-tool = weder curl noch wget ist vorhanden
install-download-failed = { $address } lässt sich nicht herunterladen
install-bad-signature = die Signatur der Release-Beschreibung passt nicht zum Schlüssel von NašeApka
install-wrong-app = die Release-Beschreibung gehört zu einer anderen App
install-no-package = Release { $version } hat kein Paket { $package }
install-bad-path = ungültiger Paketpfad { $path }
install-downloading = { $app } { $version } wird heruntergeladen…
install-bad-size = die Paketgröße passt nicht zur Release-Beschreibung
install-bad-checksum = die Prüfsumme des Pakets passt nicht zur Release-Beschreibung
install-app-running = das laufende { $app } wurde nicht beendet; beenden Sie es und versuchen Sie es erneut
install-unpack-failed = das Paket lässt sich nicht entpacken
install-attach-failed = das Disk-Image lässt sich nicht öffnen
install-copy-failed = die App lässt sich nicht kopieren
install-program-missing = im Paket fehlt { $app }
install-replace-failed = die neue Version lässt sich nicht nach { $path } schreiben
install-register-failed = die App lässt sich nicht zur Liste der Anwendungen hinzufügen
install-done-linux = Fertig: { $app } { $version } ist in der Liste der Anwendungen.
install-done-macos = Fertig: { $app } { $version } ist im Ordner „Programme“ in Ihrem Benutzerordner.
install-record-failed = Der Fehlerbericht konnte nicht gespeichert werden.
install-no-installer = Release { $version } hat keinen Installer für { $processor }
install-installer-exit = der Installer endete mit Code { $number }
install-done-windows = Fertig: { $app } { $version } ist im Startmenü.

## Installer für Windows (windows.nsi)
installer-report-contact = Senden Sie an { $contact }: Schritt { $step }, Code { $code }.
installer-report = Für den Support: Schritt { $step }, Code { $code }.
installer-retry-report-contact = Hilft das nicht, senden Sie an { $contact }: Schritt { $step }, Code { $code }.
installer-not-finished = Die Installation wurde nicht abgeschlossen
installer-arm-only = Diese Version ist nur für Computer mit ARM-Prozessor. Laden Sie die Version x86_64 herunter.
installer-needs-64bit = Das Programm braucht einen 64-Bit-Computer.
installer-unmet-arm = x86-64-Prozessor (dieser Computer hat ARM, das Programm läuft langsamer oder gar nicht)
installer-ask = Trotzdem installieren?
installer-kept-previous = Ihre bisherige Version von { $app } bleibt erhalten.
installer-files-locked = Die Dateien von { $app } werden von einem anderen Programm verwendet, etwa einem Virenscanner. Schließen Sie andere Programme und versuchen Sie es erneut.
installer-unpacking = Dateien werden entpackt, das kann einige Minuten dauern…
installer-write-failed = Die Dateien konnten nicht geschrieben werden. Der vorherige Zustand bleibt.

## Deinstaller für Windows (windows.nsi)
uninstaller-data-title = Benutzerdaten
uninstaller-data-subtitle = Daten und Einstellungen bleiben normalerweise erhalten.
uninstaller-delete-data = Auch meine Daten und Einstellungen löschen ({ $size })
uninstaller-size-unknown = Größe konnte nicht ermittelt werden
uninstaller-size-small = weniger als 1 kB
uninstaller-size-kb = { $whole } kB
uninstaller-size-mb = { $whole },{ $tenths } MB
uninstaller-size-gb = { $whole },{ $tenths } GB
uninstaller-cancelled = Deinstallation abgebrochen, { $app } läuft weiter.
uninstaller-not-started = nicht gestartet
uninstaller-exit-code = Code { $number }
uninstaller-cleanup-failed = Das Aufräumen vor der Deinstallation ist fehlgeschlagen: { $reason }
uninstaller-continue = Mit der Deinstallation fortfahren? Manches vom Programm kann auf dem Computer bleiben.
uninstaller-files-left = Einige Dateien werden noch von einem laufenden Programm verwendet und sind geblieben in:
uninstaller-data-left = Einige Daten konnten nicht gelöscht werden. Sie sind geblieben in:

## Deinstaller von BoxMyBot (App-Seiten in windows.nsi)
uninstaller-data-note = Löscht die Einstellungen und Linux samt allem, was Projekte dort gespeichert haben. Die Projektordner mit Ihren Dateien bleiben.
uninstaller-done-title = { $app } ist deinstalliert
uninstaller-done-subtitle = Die Projektordner sind unverändert geblieben.
uninstaller-done-agents = Die Verbindungen zu Agenten entfernen Sie selbst:
uninstaller-done-claude = Claude: Settings, Desktop app, Extensions, { $app }, Uninstall.
uninstaller-done-codex = Codex: Löschen Sie in der Datei { $file } den Abschnitt [mcp_servers.boxmybot].
uninstaller-done-guide = Die Anleitung steht auch im Handbuch zum Herunterladen.
uninstaller-finish = Fertig stellen
