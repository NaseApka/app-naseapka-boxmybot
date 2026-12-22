# Texte der App (SPEC.md §Překlady). Die Schlüssel sind stabil, nur der Wortlaut ändert sich.

language-name = Deutsch

# Fenster
close = Schließen

# Ordner für Projekte
root-title = Ordner für Ihre Projekte
root-intro = Der Agent arbeitet nur mit diesem Ordner. Jeder Unterordner ist ein Projekt.
root-chosen = Gewählter Ordner:
root-becomes-projects = Diese Unterordner werden zu Projekten, der Agent erhält Zugriff darauf:
root-use = Diesen Ordner verwenden
root-choose = Anderen Ordner wählen
picker-opening = Wird geöffnet…
root-default = Standardordner verwenden
root-change = Ändern
root-change-note = Die Projektdaten des bisherigen Ordners bleiben gespeichert. Bei Rückkehr gelten sie wieder.
root-cancel = Zurück
root-retry = Erneut versuchen
root-open = Ordner öffnen
root-open-failed = Ordner lässt sich nicht öffnen: { $reason }
root-label = Ordner für Projekte:
root-lost = Der Projektordner ist nicht erreichbar, der Agent kann gerade nicht mit Projekten arbeiten.
root-overlaps-app = Dieser Ordner enthält auch Dateien von BoxMyBot, der Agent könnte deren Einstellungen ändern. Wählen Sie einen eigenen Ordner nur für Projekte.
root-network = Ein Netzwerkordner geht nicht, weil dort Papierkorb und Änderungsüberwachung fehlen. Wählen Sie einen Ordner auf diesem Computer.
root-not-folder = Das ist kein Ordner. Wählen Sie einen Ordner auf diesem Computer.
root-unavailable = Ordner nicht erreichbar ({ $reason }). Prüfen Sie, ob er existiert und Sie Zugriff haben.

# Projekte
projects = Projekte
projects-empty = Noch kein Projekt. Ein Projekt ist ein Unterordner dieses Ordners: Legen Sie ihn am Computer an oder bitten Sie den Agenten darum.
projects-duplicate = { $path }: Ordner „{ $name }“ ist doppelt angegeben (nur Groß-/Kleinschreibung unterscheidet sich)

projects-not-full-path = { $path }: Statt „{ $name }“ muss der vollständige Pfad zum Projektordner stehen
project-attach-changed = Die Ordner haben sich inzwischen geändert. Wählen Sie den Ordner erneut.

# Über die App
about = Über die App
about-version = Version { $version }
about-author = Erstellt von NašeApka
about-news = Neuigkeiten
about-no-news = Noch keine Änderungen
change-new = Neu
change-improvement = Verbesserung
change-change = Änderung
change-fix = Korrektur

# Einstellungen
settings = Einstellungen
settings-theme = Design:
theme-system = Wie System
theme-light = Hell
theme-dark = Dunkel
settings-language = Sprache:
language-system = Wie System
settings-update-check = Nach Updates suchen
settings-autostart = Nach Anmeldung starten
settings-uninstall = BoxMyBot deinstallieren

# Deinstallation aus dem Fenster (Linux und macOS)
uninstall-title = { $app } deinstallieren
uninstall-text = Die App wird beendet und vom Computer entfernt. Gespeicherte Zugangsdaten und Geheimnisse werden immer gelöscht.
uninstall-commands-run = Im Hintergrund laufen Befehle des Agenten (z. B. ein Webserver). Die Deinstallation beendet sie.
uninstall-delete-data = Auch Einstellungen und Linux löschen, samt allem, was Projekte dort gespeichert haben ({ $size })
uninstall-kept = Projektordner und Sicherungen auf GitHub bleiben erhalten.
uninstall-agents = Entfernen Sie die Verbindung in den Agenten selbst: in Claude die Erweiterung BoxMyBot, in Codex den Abschnitt [mcp_servers.boxmybot] in config.toml.
uninstall-trash = Die App nur in den Papierkorb zu legen, löscht weder Daten noch Zugangsdaten.
uninstall-confirm = Deinstallieren
technical-detail = Technisches Detail
uninstall-left = BoxMyBot ist deinstalliert, aber etwas ist auf dem Computer geblieben. Projektordner sind unverändert.
uninstall-left-passwords = Gespeicherte Passwörter und Geheimnisse ließen sich nicht löschen, weil der Schlüsselbund nicht läuft oder gesperrt ist. Löschen Sie sie in der App Passwörter und Schlüssel, ihr Name beginnt mit boxmybot/.
uninstall-left-passwords-macos = Gespeicherte Passwörter und Geheimnisse ließen sich nicht löschen, weil der Schlüsselbund nicht erreichbar ist. Löschen Sie sie in der App Schlüsselbundverwaltung.
uninstall-left-other = Übrig: { $item }
uninstall-failed = Deinstallation fehlgeschlagen: { $reason }
uninstall-ok = OK
uninstall-done = { $app } ist deinstalliert.
uninstall-data-kept = Einstellungen und Daten sind geblieben. Sie löschen sie durch Neuinstallation und Deinstallation mit Häkchen.
# Was nach der Deinstallation sonst noch übrig ist, eigener Satz der App; leer = nichts.
uninstall-done-note = Projektordner sind unverändert. Entfernen Sie die Verbindung in den Agenten: in Claude die Erweiterung BoxMyBot, in Codex den Abschnitt [mcp_servers.boxmybot] in config.toml.
misplaced = So lässt sich BoxMyBot nicht starten. Installieren Sie es mit dem Befehl aus der Anleitung auf der App-Seite und starten Sie es aus dem Ordner Programme.
uninstall-not-installed = Die App ist nicht am üblichen Ort installiert.

# Updates
update-available = Version { $version } ist verfügbar
update-install = Aktualisieren
update-download = Herunterladen
update-failed = Update fehlgeschlagen: { $reason }
update-checksum-mismatch = Prüfsumme stimmt nicht (erwartet { $expected }, geladen { $actual })
update-size-mismatch = Größe stimmt nicht (erwartet { $expected } B, geladen { $actual } B)
update-bad-signature = Signatur der Version passt nicht zum Schlüssel von NašeApka
update-wrong-app = Versionsbeschreibung gehört zu einer anderen App ({ $app })
update-bad-package = Versionsbeschreibung enthält ungültiges Paket { $name }
update-not-supported = auf diesem System aktualisiert sich die App nicht selbst
update-installer-failed = Installationsprogramm startet nicht: { $reason }
update-replace-failed = neue Version lässt sich nicht installieren, die alte bleibt: { $reason }

# Symbol und Hintergrundbetrieb
tray-open = Öffnen
tray-quit = Beenden

# Fenstermenü unter macOS
menu-about = Über { $app }
menu-hide = { $app } ausblenden
menu-hide-others = Andere ausblenden
menu-show-all = Alle einblenden
menu-close-window = Fenster schließen
menu-quit = { $app } beenden
tray-error = { $app } – etwas funktioniert nicht
tray-stopped = { $app } – Arbeit angehalten
tray-stop-work = Arbeit anhalten
tray-resume = Fortsetzen
stop-work = Arbeit anhalten
resume-work = Fortsetzen
work-stopped = Die Arbeit ist angehalten. Agenten können nichts tun und Linux ist aus, bis Sie Fortsetzen drücken.
work-stopped-nothing = Es lief gerade nichts.
work-stopped-transfer = Übertragung im Projekt { $project } abgebrochen: { $command } (übertragene Dateien: { $files }, { $size }). Das Ziel kann unvollständig sein.
work-stopped-push = Hochladen im Projekt { $project } abgebrochen: { $command } ({ $size } gesendet). Die Sicherung kann unvollständig sein.
work-stopped-command = Abgebrochen im Projekt { $project }: { $command } (lief { $time })
ran-seconds = { $count } s
ran-minutes = { $count } min
tray-attention = { $app } – eine Anfrage wartet auf Sie
notice-still-running = Die App läuft im Infobereich weiter. Beenden Sie sie über das Menü des Symbols.
notice-still-running-macos = Die App läuft in der Menüleiste weiter. Beenden Sie sie über das Menü des Symbols.
notice-still-running-linux = Die App läuft im Hintergrund weiter. Beenden Sie sie mit Beenden im Fenster oder über das Menü des Symbols, falls angezeigt.
window-quit = Beenden
notice-window-failed = Das Fenster ließ sich nicht öffnen.
notice-project-request = { $request }. Erlauben oder ablehnen im Fenster von BoxMyBot.
project-request-open = Agent { $client } möchte auf das Projekt „{ $project }“ zugreifen
project-request-create = Agent { $client } möchte das Projekt „{ $project }“ anlegen
project-request-create-template = Agent { $client } möchte das Projekt „{ $project }“ aus der Vorlage „{ $template }“ anlegen
grants = Erlaubte Projekte
grants-empty = Noch kein Agent hat ein erlaubtes Projekt. Der Agent fragt selbst danach, Sie erlauben es hier im Fenster.
grant-line = { $project } – { $client }{ $count ->
    [1] { "" }
   *[other] , { $count } Erlaubnisse
}, erlaubt { $granted }, zuletzt genutzt { $used }, läuft ab in { $days ->
    [one] { $days } Tag
   *[other] { $days } Tagen
}
grant-revoke = Entfernen
notice-domain-request = Der Agent im Projekt { $project } bittet um Zugriff auf eine Internetadresse. Erlauben oder ablehnen im Fenster von BoxMyBot.
core-lost = Die App im Hintergrund läuft nicht mehr.
core-lost-advice = Klicken Sie auf Neu starten; passiert es wieder, starten Sie den Computer neu.
core-restart = Neu starten
core-connection-failed = Verbindung zur App im Hintergrund fehlgeschlagen: { $reason }
core-not-responding = Laufende App antwortet nicht: { $reason }
previous-version-still-running = Die vorige Version der App wurde nicht binnen einer Minute beendet. Beenden Sie sie und starten Sie die App neu.
core-still-running = Die laufende App wurde nicht rechtzeitig beendet.
core-pipe-failed = Verbindung für das Fenster lässt sich nicht öffnen: { $reason }
core-icon-failed = App-Symbol lässt sich nicht anzeigen: { $reason }
window-already-open = Das App-Fenster ist bereits geöffnet.
window-failed = Das Fenster ließ sich nicht öffnen: { $reason }
autostart-read-failed = Start nach Anmeldung lässt sich nicht ermitteln: { $reason }
autostart-write-failed = Start nach Anmeldung lässt sich nicht ändern: { $reason }
notifications-cleanup-failed = Registrierung des Benachrichtigungsabsenders ließ sich nicht löschen: { $reason }

# Befehlszeile
cli-unknown-argument = Unbekanntes Argument: { $argument }
cli-no-background = Hintergrundbetrieb gibt es für diese App auf dieser Plattform nicht.
cli-cleanup-only = --delete-data gehört nur zu --uninstall und --uninstall-cleanup, --report nur zu --uninstall-cleanup

# Dateien
lock-failed = Sperre { $path } nicht nutzbar: { $reason }
home-not-found = Das Benutzerverzeichnis ließ sich nicht ermitteln.
directory-failed = Verzeichnis { $path } ließ sich nicht anlegen: { $reason }
settings-invalid = Die App-Einstellungen sind beschädigt, daher startete sie nicht. Reparieren Sie { $path } oder löschen Sie die Datei und wählen Sie den Projektordner neu. Details: { $reason }
settings-read-failed = Einstellungen { $path } nicht lesbar: { $reason }
settings-write-failed = Einstellungen { $path } nicht speicherbar: { $reason }

# Geheimnisse des Projekts
secret-invalid-name = Der Name darf nur Großbuchstaben ohne Umlaute, Ziffern und Unterstriche enthalten und nicht mit einer Ziffer beginnen.
secret-reserved-name = Diesen Namen nutzt die App für die Umgebung. Wählen Sie einen anderen.
secret-too-short = Der Wert braucht mindestens 4 Zeichen, kürzere lassen sich in der Ausgabe nicht sicher verbergen.
secret-too-long = Der Wert ist zu lang. Erlaubt sind höchstens 2 560 Bytes (Umlaute zählen doppelt).
secret-invalid-value = Der Wert enthält ein unzulässiges Zeichen.

# Lokaler MCP-Server und Konnektor
mcp-failed = MCP-Server startet nicht: { $reason }
mcp-tool-failed = Werkzeug fehlgeschlagen wegen eines Fehlers in der App.
mcp-stop-timeout = laufende Aufrufe endeten nicht rechtzeitig
connector-not-running = { $app } läuft nicht. Starten Sie die App und versuchen Sie es erneut.
connector-interrupted = Verbindung zu { $app } unterbrochen. Der Aufruf kann ausgeführt worden sein, prüfen Sie vor einer Wiederholung das Ergebnis.
connector-unsupported = Konnektor { $connector } ist für diese App-Version ({ $app }) unbrauchbar. Richten Sie die Verbindung neu nach der Anleitung im App-Fenster ein.
connector-session-lost = Die neue App-Version setzt die alte Sitzung nicht fort. Starten Sie den Agenten neu.

# Verbundene Agenten
agents = Agenten
agents-empty = Noch hat sich kein Agent verbunden.
agent-seen = { $name }: zuletzt verbunden { $when }
ago-now = gerade eben
ago-minutes = vor { $count } min
ago-hours = vor { $count } h
ago-days = { $count ->
    [1] vor 1 Tag
   *[other] vor { $count } Tagen
}

# Anleitung zum Verbinden der Agenten
agent-setup-open = Agent verbinden
agent-setup-choice = Verbindung mit Agent
agent-setup-choice-text = Welchen Agenten möchten Sie verbinden? Beide sind möglich.
agent-setup-terminal = Die Anleitung gilt für die App Claude Desktop (Chat und Tab Code) und für ChatGPT/Codex. Nicht für Claude Code im Terminal.
agent-setup-title = Verbindung: { $agent }
agent-setup-next = Weiter
agent-setup-back = Zurück
agent-setup-skip = Überspringen
agent-setup-done = Fertig
agent-setup-step = { $number }. { $text }
agent-setup-author = NašeApka
agent-setup-extension = Arbeit des Agenten mit Ihren Projekten über BoxMyBot: Dateien, Befehle im getrennten Linux und Browser.
agent-setup-claude-extension = Erweiterung installieren
agent-setup-claude-extension-text = Die App speichert die Erweiterung boxmybot.mcpb in Downloads und zeigt sie an. Öffnen Sie die Datei nicht, installieren Sie sie in Claude wie unten beschrieben.
agent-setup-save-extension = Erweiterung speichern
agent-setup-extension-saved = Gespeichert: { $path }
agent-setup-install-settings = Klicken Sie in Claude unten links auf Ihren Namen und wählen Sie Settings.
agent-setup-install-extensions = Wählen Sie Desktop app, dann Extensions und Advanced settings.
agent-setup-install-file = Klicken Sie auf Install extension, wählen Sie in Downloads boxmybot.mcpb und klicken Sie auf Preview.
agent-setup-install-confirm = Klicken Sie auf Install und bestätigen Sie im nächsten Fenster mit Install.
agent-setup-extension-not-shown = Die Erweiterung liegt in { $path }, ließ sich aber nicht im Ordner anzeigen. ({ $reason })
agent-setup-codex-copy = Verbindung kopieren
agent-setup-codex-copy-text = Ihre bisherigen Einstellungen im Text bleiben, nur die Verbindung zu BoxMyBot kommt hinzu.
agent-setup-only-ours = Datei { $path } nicht lesbar, daher steht hier nur der Teil für BoxMyBot. ({ $reason })
agent-setup-copy = Kopieren
agent-setup-copied = Kopiert
agent-setup-paste = Text in die Einstellungsdatei einfügen
agent-setup-paste-text = Öffnen Sie die Datei, markieren Sie alles ({ $keys }), ersetzen Sie es durch den kopierten Text und speichern Sie. Die App schreibt nicht selbst in die Datei.
agent-setup-paste-part = Öffnen Sie die Datei und ergänzen Sie den kopierten Teil. Den Rest nicht löschen.
agent-setup-paste-notepad = Bietet der Editor an, die Datei zu erstellen, wählen Sie Ja.
agent-setup-open-file = Datei öffnen
agent-setup-file-missing = Datei { $path } gibt es noch nicht. Starten Sie zuerst den Agenten oder legen Sie die Datei im Texteditor an und fügen Sie den Text ein.
agent-setup-restart = Agent neu starten
agent-setup-restart-text = Beenden Sie { $agent } vollständig, auch über das Symbol neben der Uhr, und starten Sie ihn neu. Bitten Sie ihn dann: „Liste meine Projekte in BoxMyBot auf.“
agent-setup-waiting = Warte auf Verbindung
agent-setup-late = { $agent } hat sich noch nicht verbunden. Prüfen Sie alle Schritte, beenden Sie den Agenten vollständig und starten Sie ihn neu.
agent-setup-again = Erneut versuchen
agent-setup-connected = Verbunden: { $agent }, zuletzt { $when }
agent-setup-other = Verbunden hat sich { $agent } ({ $when }). Diesen Agenten kennt die App nicht.
agent-setup-know = Gut zu wissen
agent-setup-know-project = Zu Beginn des Chats bittet der Agent um ein Projekt. Sie erlauben oder lehnen im Fenster von BoxMyBot ab und können die Erlaubnis jederzeit entfernen.
agent-setup-know-tools = Der Agent fragt eventuell, ob er Werkzeuge von BoxMyBot nutzen darf. Erlauben Sie diese.
agent-setup-know-outside = BoxMyBot überwacht nur, was der Agent darüber tut. Was er sonst darf, stellen Sie direkt im Agenten ein.
agent-setup-know-liability = Für Folgen dessen, was Sie dem Agenten selbst erlauben, haftet BoxMyBot nicht.
agent-setup-remove-claude = Verbindung entfernen in Claude: Settings, Desktop app, Extensions, BoxMyBot, Uninstall.
agent-setup-remove-codex = Verbindung entfernen: Abschnitt [mcp_servers.boxmybot] aus der Einstellungsdatei löschen.
instructions-title = Text für die Projektanweisungen in Claude oder ChatGPT (optional)
instructions-text = Arbeite in diesem Projekt über BoxMyBot, Projekt { $project }.

request-title = Agent bittet um Zugriff auf eine Internetadresse
request-project = Projekt: { $project }
request-address = { $domain } · { $protocol } · Port { $port }
request-reason = Begründung des Agenten:
request-wildcard = Das Sternchen erlaubt alle Adressen auf .{ $base }, aber nicht { $base } selbst.
request-risk-data = An eine erlaubte Adresse kann der Agent Projektdaten senden.
request-risk-ssh = Dateiübertragung per SSH erlaubt auch Befehle auf dem Server, sofern der Server sie zulässt.
request-risk-tcp = Bei anderen TCP-Verbindungen erkennt die App nicht, was übertragen wird.
request-risk-uploads = Auf diese Adressen kann jeder Inhalte hochladen; der Agent kann von dort alles laden, was jemand hochgeladen hat.
request-set = Die Adresse gehört zur Gruppe { $set }: { $hosts }
request-allow = Erlauben
request-deny = Ablehnen
request-allow-set = Ganze Gruppe { $set } erlauben
settings-ui-mode = Fenstermodus:
ui-mode-beginner = Einsteiger
ui-mode-advanced = Fortgeschritten
detail-back = Zurück zu Projekten
detail-file-invalid = projects.yaml hat einen Fehler, es gilt die letzte korrekte Version: { $reason }
detail-published = Freigegebene Adressen
detail-published-none = Der Agent hat noch keine Website freigegeben.
detail-open-risk = Die Seite stammt vom Agenten; erlaubte Adressen gelten nicht für sie in Ihrem Browser.
detail-open = Öffnen
detail-unpublish = Abschalten
detail-port-occupied = Fester Port { $port } ist von einem anderen Programm belegt. Die Website ist vorübergehend unter anderer Adresse.
detail-exceptions = Erlaubte Adressen über die Standardliste hinaus
detail-exceptions-none = Noch keine erlaubten Adressen.
detail-from-agent = vom Agenten vorgeschlagen
detail-remove = Entfernen
detail-domain-hint = z. B. example.com
detail-add = Hinzufügen
detail-domain-address = Nur die Domain eingeben: { $domain }
detail-domain-ip = Numerische Adressen gehen nicht, geben Sie einen Namen ein, z. B. example.com.
detail-domain-invalid = Ungültige Domain. Geben Sie z. B. example.com oder *.example.com ein.
detail-wildcard-protocol = Das Sternchen geht nur bei https und http.
detail-port-invalid = Port muss eine Zahl von 1 bis 65535 sein; bei tcp ist er Pflicht.
detail-sets = Adressgruppen
detail-set-newer = Neue Version der Gruppe. Hinzu: { $added }. Weg: { $removed }.
detail-set-accept = Neue Version annehmen
detail-blocked = Blockierte Verbindungen (Häkchen erlaubt)
detail-blocked-none = Noch keine blockierten Verbindungen.
detail-blocked-allow = Erlauben
detail-default-list = Standardliste (gilt für alle Projekte)
detail-open-file = Konfigurationsdatei öffnen
reason-not-allowed = Domain ist nicht erlaubt
reason-protocol-not-allowed = Domain ist nur für ein anderes Protokoll oder einen anderen Port erlaubt
reason-local-network = führt ins lokale Netz; nur mit genauem Namen erlaubbar
reason-this-computer = Adresse dieses Computers ist nie erreichbar
reason-address-without-name = Verbindung zu einer Adresse ohne Namen
detail-init-git = Git einschalten
detail-no-git = Die Dateien dieses Projekts sind nicht geschützt. Was der Agent überschreibt oder löscht, lässt sich in BoxMyBot nicht zurückholen. Legen Sie nur Kopien ins Projekt, keine Originale, die es nirgends sonst gibt, und schalten Sie Versionen ein.
detail-secrets = Geheimnisse
detail-secrets-warning = Der Agent kann diese Geheimnisse erfahren, da seine Befehle sie erhalten. Speichern Sie nur Daten mit begrenzten Rechten, die sich leicht widerrufen lassen.
detail-secrets-empty = Das Projekt hat noch keine Geheimnisse.
detail-secrets-hint = Befehle des Projekts erhalten das Geheimnis als Umgebungsvariable gleichen Namens. Nach dem Speichern wird der Wert nicht mehr angezeigt, nur ersetzt oder gelöscht. Gilt für neu gestartete Befehle.
secret-name = Name
secret-value = Wert
secret-save = Geheimnis speichern
secret-replace = Ersetzen
secret-delete = Löschen
secrets-unavailable = Der Passwortspeicher des Systems ist nicht erreichbar, Geheimnisse lassen sich weder speichern noch an Befehle geben.
secrets-unavailable-linux = Der Passwortspeicher des Systems ist nicht erreichbar, Geheimnisse lassen sich weder speichern noch an Befehle geben. Entsperren Sie den Schlüsselbund in der App Passwörter und Schlüssel oder melden Sie sich ab und wieder an. Öffnen Sie dann dieses Projekt erneut.
secrets-read-failed = Geheimnisse ließen sich nicht aus dem Passwortspeicher laden: { $reason }
detail-grants = Erlaubnisse der Agenten
detail-grants-empty = Kein Agent hat dieses Projekt erlaubt.
antivirus-blocked = Linux startete nicht: Das System blockierte einen Teil von BoxMyBot ({ $component }). Vermutlich durch den Virenschutz.
installation-incomplete = Linux startete nicht: In der Installation von BoxMyBot fehlt { $component }. Installieren Sie BoxMyBot neu.
antivirus-copy = Text für KI kopieren
antivirus-copied = Der Text ist in der Zwischenablage. Fügen Sie ihn in Claude oder einen anderen KI-Assistenten ein.
antivirus-unknown = das System meldet keinen
antivirus-sha-unknown = nicht ermittelbar, steht in der Versionsbeschreibung
antivirus-ai-text =
    Bitte hilf mir mit der App BoxMyBot von NašeApka. Das System hat einen Teil davon nicht gestartet, vermutlich hat ihn der Virenschutz blockiert.

    Teil: { $component }
    Meldung des Systems: { $reason }
    Virenschutz: { $antivirus }
    App-Ordner: { $folder }
    App-Version: { $version }
    Version auf GitHub: { $release }
    Veröffentlichter SHA-256-Fingerabdruck der Datei: { $sha }

    Beschreibe mir Schritt für Schritt:
    1. Wie prüfe ich, dass die Datei auf der Festplatte genau diesen veröffentlichten SHA-256-Fingerabdruck hat (und falls sie fehlt, wie stelle ich sie durch Neuinstallation wieder her).
    2. Erst wenn der Fingerabdruck stimmt: Wie erlaube ich in meinem Virenschutz nur den App-Ordner von BoxMyBot, sonst nichts.
    3. Wie melde ich dem Hersteller des Virenschutzes einen Fehlalarm.
    Ich will den Virenschutz nicht ausschalten, bitte auch nicht vorübergehend.
missing-title = Projektordner nicht gefunden
missing-text = Der Ordner von Projekt { $project } ist verschwunden. BoxMyBot hat nichts gelöscht und die Arbeit der Agenten daran beendet.
missing-path = Ursprünglicher Ort: { $path }
missing-attach = Mit „{ $folder }“ verbinden
missing-attach-other = Anderen Ordner wählen…
missing-no-free = Im Hauptordner gibt es keinen Ordner ohne eigene Daten.
missing-deleted = Ich habe den Ordner gelöscht – Daten löschen
missing-still-gone = Am ursprünglichen Ort ist weiterhin kein Ordner. Legen Sie ihn zurück oder wählen Sie etwas anderes.
missing-will-return = Ich lege den Ordner zurück
missing-cancel-hint = Abbrechen = später entscheiden, die Warnung erscheint wieder.
missing-delete-confirm = Daten von Projekt { $project } wirklich endgültig löschen? Gelöscht werden Einstellungen und Erlaubnisse in BoxMyBot sowie Home und Benutzer des Projekts in Linux. Die Sicherung auf GitHub bleibt.
missing-delete-yes = Ja, Daten löschen
missing-delete-back = Zurück
missing-row = { $project } – Ordner nicht gefunden
missing-delete-data = Daten löschen
linux-disk-size = Die Linux-Festplatte belegt { $size } auf dem Computer (ermittelt { $when }).
detail-home-size = Platz in Linux: Das Home-Verzeichnis des Projekts belegt { $size } (ermittelt { $when }).

# Diagnose
diag-title = Prüfen, ob alles funktioniert
diag-open = Prüfen, ob alles funktioniert
diag-progress = Schritt { $step } von { $count }
diag-waiting = wartet
diag-again = Erneut starten
diag-running = läuft…
diag-ok = in Ordnung
diag-done-ok = Alles funktioniert.
diag-done-partial = Alles Wesentliche funktioniert, { $count ->
    [one] 1 Schritt ließ sich nicht prüfen
   *[other] { $count } Schritte ließen sich nicht prüfen
}. Der Grund steht beim Schritt; starten Sie die Prüfung erneut.
diag-done-failed = Einige Schritte sind fehlgeschlagen. Bei jedem steht, was zu tun ist.
diag-copy-ai = Text für KI kopieren
diag-open-page = Testseite öffnen
diag-skipped = übersprungen, da Schritt { $step } fehlschlug
diag-step-linux = Linux
diag-step-files = Dateien
diag-step-command = Befehl
diag-step-web = Webserver
diag-step-internet = Internet
diag-step-allowed = Erlaubte Domain
diag-step-denied = Nicht erlaubte Domain
diag-step-browser = Normaler Browser
diag-step-agent = Agent
diag-advice-linux = Linux in BoxMyBot ist nicht gestartet. Starten Sie den Computer neu und prüfen Sie erneut; passiert es wieder, kopieren Sie den Text für KI.
diag-advice-files = Linux sieht die Dateien nicht richtig. Prüfen Sie erneut; passiert es wieder, kopieren Sie den Text für KI.
diag-advice-command = Ein Befehl in Linux lieferte nicht das erwartete Ergebnis. Prüfen Sie erneut; passiert es wieder, kopieren Sie den Text für KI.
diag-advice-web = Der Webserver in Linux lässt sich auf diesem Computer nicht öffnen. Prüfen Sie, ob ein anderes Programm lokale Adressen blockiert, und prüfen Sie erneut.
diag-advice-built-in-browser = Der Webserver läuft, aber der eingebaute Browser von BoxMyBot startete nicht oder zeigte die Seite nicht an, der Agent sieht also nicht, wie Seiten aussehen. Nutzen Sie Text für KI kopieren und lassen Sie sich helfen.
diag-advice-internet = Der Computer ist nicht mit dem Internet verbunden. Prüfen Sie WLAN oder Kabel und prüfen Sie erneut.
diag-advice-allowed = Das Internet geht, aber die App hat die Verbindung aus Linux blockiert. Kopieren Sie den Text für KI und senden Sie ihn an den Support.
diag-advice-denied = Die App hat eine Verbindung zu einer nicht erlaubten Adresse durchgelassen. Halten Sie die Arbeit der Agenten an und kontaktieren Sie den Support.
diag-advice-browser = Die Testseite hat sich aus dem Browser nicht gemeldet. Klicken Sie auf Testseite öffnen und lassen Sie sie laden.
diag-browser-waiting = Klicken Sie auf Testseite öffnen; es wird auf den Browser gewartet.
diag-browser-not-clicked = nicht geprüft: Niemand klickte auf Testseite öffnen oder die Seite meldete sich nicht binnen 30 s
diag-advice-agent = noch nicht verbunden – verbinden Sie Claude oder Codex mit BoxMyBot und prüfen Sie erneut
diag-work-stopped = Die Arbeit ist angehalten. Die Prüfung können Sie nach Fortsetzen starten.
diag-test-url = Öffnen Sie die Testseite im Browser (Wartezeit 60 s): { $url }

# Entfernte Server
remote-title = Entfernte Server
remote-empty = Das Projekt hat keinen entfernten Server. Der Agent kann einen vorschlagen, oder Sie fügen ihn selbst hinzu.
remote-add = Server hinzufügen
remote-edit = Bearbeiten
remote-delete = Löschen
remote-test = Verbindung testen
remote-testing = Verbindung wird getestet…
remote-test-ok = Die Verbindung funktioniert.
remote-waiting = wartet auf Bestätigung
remote-confirmed = bestätigt
remote-no-secret = Passwort oder Schlüssel fehlt
remote-name = Name
remote-protocol = Protokoll
remote-host = Server
remote-port = Port
remote-user = Benutzer
remote-auth = Anmeldung
remote-auth-password = Passwort
remote-auth-key = Schlüssel
remote-password = Passwort
remote-password-keep = Passwort ist gespeichert; nur bei Änderung ausfüllen.
remote-dir = Ordner auf dem Server
remote-permission = Der Agent darf
remote-perm-read = nur lesen
remote-perm-write = lesen und hochladen
remote-perm-delete = lesen, hochladen und löschen
remote-write-warning = Hochladen überschreibt gleichnamige Dateien auf dem Server.
remote-host-keys = Fingerabdrücke des Servers manuell eingeben (SHA256:… oder known_hosts-Zeilen)
remote-host-keys-later = Den Fingerabdruck zeigt BoxMyBot Ihnen bei der ersten Verbindung zur Bestätigung.
remote-dir-hint = Der Agent kommt nicht aus diesem Ordner heraus.
remote-error-name = Geben Sie einen Namen ein, höchstens 60 Zeichen.
remote-error-host = Geben Sie die Serveradresse ein, z. B. ftp.example.cz, ohne Pfad und Leerzeichen.
remote-error-user = Geben Sie den Benutzer ein.
remote-error-dir = Geben Sie den vollständigen Pfad mit Schrägstrich am Anfang ein, z. B. /www, ohne „..“.
remote-error-host-keys = Die Fingerabdrücke haben das falsche Format. Jede Zeile muss SHA256:… oder eine known_hosts-Zeile sein.
remote-new-key = Schlüssel erstellen
remote-public-key = Öffentlichen Schlüssel auf dem Server eintragen (in ~/.ssh/authorized_keys):
remote-copy = Kopieren
remote-save = Speichern und bestätigen
remote-cancel = Abbrechen
remote-trust = Fingerabdruck { $fingerprint } bestätigen
remote-advice-unreachable = Server nicht erreichbar. Prüfen Sie Adresse und Port.
remote-advice-host-key = Der Server meldet einen unbekannten Fingerabdruck. Prüfen Sie ihn beim Serveranbieter und bestätigen Sie ihn.
remote-advice-host-key-changed = Der Fingerabdruck des Servers hat sich geändert! Klären Sie mit dem Anbieter, ob das in Ordnung ist, und bestätigen Sie erst dann.
remote-advice-certificate = Der Server hat kein gültiges Zertifikat für diese Adresse. Unverschlüsselt überträgt die App nichts.
remote-advice-login = Anmeldung fehlgeschlagen. Prüfen Sie Name und Passwort, beim Schlüssel tragen Sie den öffentlichen Schlüssel auf dem Server ein.
remote-advice-missing-dir = Der Ordner auf dem Server existiert nicht. Prüfen Sie den Pfad.
remote-advice-permission = Für den Ordner fehlt die Berechtigung. Klären Sie die Rechte mit dem Anbieter.
remote-advice-other = Verbindung fehlgeschlagen. Der Grund steht unter dem Hinweis.

# Vorlagen
templates-title = Projektvorlagen
templates-empty = Noch keine Vorlage hinzugefügt. Eine Vorlage ist eine Zip-Datei von Kursleitung oder Kollegium.
templates-add = Vorlage hinzufügen…
templates-drop-hint = Sie können die Vorlagendatei auch ins Fenster ziehen.
templates-remove = Entfernen
templates-prompt = Start-Prompt
templates-new-project = Neues Projekt aus Vorlage
templates-new-name = Ordnername
templates-choose = Vorlage wählen
templates-create = Projekt anlegen
templates-refused = Die Vorlage lässt sich nicht hinzufügen. { $reason }
template-bad-zip = Die Datei ist kein gültiges Zip oder beschädigt. Laden Sie sie erneut herunter.
template-too-big = Die Vorlage ist größer als 50 MB.
template-not-template = Die Datei ist keine Vorlage für BoxMyBot: Die Beschreibung boxmybot-template.yaml fehlt.
template-outside = Die Vorlage enthält eine Datei außerhalb ihres Ordners ({ $name }). Sie lässt sich nicht sicher hinzufügen, bitten Sie die Person, von der die Vorlage stammt, sie zu korrigieren.
template-link = Die Vorlage enthält einen Verweis auf eine andere Datei ({ $name }), Verweise sind in Vorlagen nicht erlaubt.
template-file-too-big = Datei { $name } in der Vorlage ist größer als 100 MB.
template-unpacked-too-big = Die Vorlage ist entpackt größer als 1 GB.
template-git = Die Vorlage enthält einen Ordner .git, der nicht hineingehört. Bitten Sie die Person, von der die Vorlage stammt, sie zu korrigieren.
template-missing-file = In der Vorlage fehlt die Datei { $name }, auf die ihre Beschreibung verweist. Bitten Sie die Person, von der die Vorlage stammt, sie zu korrigieren.
template-not-utf8 = Datei { $name } in der Vorlage ist kein Text in UTF-8.
template-secret-value = Eine Vorlage darf nur Namen von Geheimnissen enthalten, keine Passwörter oder Werte. Bitten Sie die Person, von der die Vorlage stammt, sie zu korrigieren.
template-bad-manifest = Die Beschreibung der Vorlage (boxmybot-template.yaml) ist fehlerhaft, bitten Sie die Person, von der die Vorlage stammt, sie zu korrigieren. Details: { $detail }
template-bad-id = Die Kennung der Vorlage (id) darf nur Kleinbuchstaben a-z, Ziffern und Bindestriche enthalten.
template-older = Sie haben Version { $added }, Version { $version } ist nicht neuer und lässt sich nicht hinzufügen.
template-gone = Vorlage { $template } ist nicht mehr vorhanden, daher lässt sich das Projekt nicht anlegen.
template-agree-first = Bestätigen Sie zuerst die Lizenz.
templates-about = Von { $author }, Version { $version }
templates-has-settings = Die Vorlage enthält Projekteinstellungen; Sie sehen und bestätigen sie beim Anlegen des Projekts.
templates-protected = Diese Dateien können am Computer selbst Befehle ausführen. Haken Sie nur an, denen Sie vertrauen; die übrigen werden nicht angelegt:
templates-license = Lizenz der Vorlage
templates-agree = Ich stimme der Lizenz zu
templates-add-confirm = Vorlage hinzufügen
templates-settings = Einstellungen aus der Vorlage
templates-settings-hint = Die Vorlage schlägt diese Projekteinstellungen vor. Sie gelten nach Ihrer Bestätigung; entfernen Sie Häkchen bei Unerwünschtem.
templates-item-network = Adresse oder Gruppe { $item } erlauben
templates-item-server = Entfernter Server { $item } (Passwort ergänzen Sie unter Entfernte Server)
templates-item-package = In Linux nachinstallieren: { $item }
templates-item-secret = Geheimnis { $item } ergänzen
templates-item-notes = Anweisungen für den Agenten: { $item }
templates-apply = Einstellungen übernehmen
template-settings-waiting = Wartet auf Bestätigung der Vorlageneinstellungen
template-settings-request = Projekt { $project } wartet auf Bestätigung der Vorlageneinstellungen
template-settings-show = Anzeigen
templates-skip = Nicht übernehmen

# Löschen und Wiederherstellen
delete-project = Projekt löschen
delete-project-title = Projekt { $name } löschen?
delete-project-text = Der Projektordner kommt in den Papierkorb, dort können Sie ihn wiederherstellen (als neues Projekt).
    Endgültig gelöscht werden: Home in Linux, Geheimnisse, erlaubte Adressen und blockierte Verbindungen, entfernte Server mit Passwörtern und Schlüsseln, Einstellungen und Ports.
    Das Repository auf GitHub bleibt.
delete-project-confirm = Projekt löschen
delete-project-trash-failed = Ordner lässt sich nicht in den Papierkorb verschieben, nichts wurde gelöscht: { $reason }
delete-project-done = Projekt gelöscht, der Ordner ist im Papierkorb.
delete-project-unpushed = Die letzten Änderungen sind noch nicht auf GitHub gesichert. Nach dem Löschen sind sie nur im Ordner im Papierkorb.
delete-project-maybe-unpushed = Die letzten Änderungen sind eventuell noch nicht auf GitHub gesichert. Nach dem Löschen sind sie nur im Ordner im Papierkorb.
reset-env = Umgebung zurücksetzen
reset-env-title = Umgebung von Projekt { $name } zurücksetzen?
reset-env-text = Das Home-Verzeichnis des Projekts in Linux wird gelöscht: Python-Umgebung, installierte Werkzeuge und temporäre Dateien. Laufende Befehle und freigegebene Server des Projekts werden beendet. Der Projektordner am Computer bleibt unverändert.
reset-env-confirm = Umgebung zurücksetzen
reset-env-done = Die Umgebung ist zurückgesetzt; der Agent richtet sie bei der nächsten Arbeit neu ein.
cancel = Abbrechen
diag-test-page = BoxMyBot: Die Testseite funktioniert, Sie können das Fenster schließen.
template-first-state = Projekt aus Vorlage { $name } { $version }

# Startbildschirm
welcome-title = Willkommen bei BoxMyBot
welcome-text = BoxMyBot gibt dem Agenten nur Zugriff auf den Projektordner und führt Befehle in einem getrennten Linux aus. Wer die eigenen Daten bestmöglich vom Agenten trennen will, nutzt BoxMyBot in einem eigenen Benutzerkonto: Dann sieht der Agent nichts aus Ihrem normalen Konto, selbst bei einem Fehler in der App. Dieses Konto ist bequemer, ein eigenes sicherer.
welcome-this-account = Einverstanden, in diesem Konto weiter
welcome-separate = Ich will ein eigenes Konto
welcome-license = Mit dem Fortfahren stimmen Sie der Lizenz zu. Die App wird ohne Gewähr bereitgestellt, wie sie ist.
welcome-license-show = Lizenz anzeigen
welcome-license-title = Lizenz
welcome-license-failed = Die Lizenz lässt sich nicht anzeigen, weil ihre Datei fehlt oder nicht lesbar ist. Die App ist ohne sie unvollständig. Installieren Sie BoxMyBot neu.
welcome-continue = Weiter
welcome-separate-text = Kopieren Sie diesen Text in Claude oder einen anderen KI-Assistenten. Er führt Sie durch das Anlegen des Kontos und die Installation von BoxMyBot darin. Entfernen Sie BoxMyBot danach aus diesem Konto.
welcome-copy = Kopieren
welcome-uninstall = BoxMyBot aus diesem Konto entfernen
welcome-back = Zurück
welcome-in-powershell = in PowerShell
welcome-in-terminal = im Terminal
welcome-ai-text = Bitte hilf mir Schritt für Schritt unter { $system }:
    1. ein neues Benutzerkonto ohne Administratorrechte anzulegen, nur für die Arbeit mit einem KI-Agenten,
    2. zu diesem Konto zu wechseln,
    3. dort { $where } BoxMyBot mit diesem Befehl zu installieren:
    { $command }
    Erkläre es einfach, ich bin keine Fachperson.

# Arbeitsstatus des Projekts
activity-idle = Agent arbeitet nicht
activity-working = Es arbeitet { $client }
activity-last = { $client } zuletzt { $ago }
activity-linux-running = Linux läuft
activity-linux-starting = Linux startet
activity-linux-unused = Linux läuft, dieses Projekt nutzt es noch nicht
activity-linux-work-stopped = Linux ist aus, die Arbeit ist angehalten
activity-linux-stopped = Linux ist aus, startet mit der nächsten Anfrage des Agenten
activity-background = Befehle im Hintergrund: { $count }
activity-connected = Verbundene Agenten: { $count }

# Linux im Fenster
tray-stop-linux = Linux ausschalten
settings-memory = Arbeitsspeicher für Linux
settings-memory-mb = { $mb } MB
settings-memory-hint = Mehr Speicher hilft bei aufwendigen Befehlen. Wirkt ab dem nächsten Linux-Start. Angeboten wird höchstens die Hälfte des Computerspeichers.
linux-title = Linux
linux-stop = Linux ausschalten
linux-stop-title = Linux ausschalten?
linux-stop-text = Im Hintergrund laufen Befehle des Agenten (z. B. ein Webserver). Beim Ausschalten enden sie und freigegebene Adressen funktionieren nicht mehr. Die nächste Anfrage des Agenten startet Linux wieder.
linux-stop-confirm = Linux ausschalten
quit-title = BoxMyBot beenden?
quit-text = Im Hintergrund laufen Befehle des Agenten (z. B. ein Webserver). Beim Beenden von BoxMyBot enden sie und freigegebene Adressen funktionieren nicht mehr.
quit-confirm = Beenden
secret-saving = Wird gespeichert…
secret-save-failed = Das Geheimnis { $name } ließ sich nicht speichern oder löschen. { $reason } Fehlercode: { $code }
secret-deleting = Wird gelöscht…
secret-delete-title = Geheimnis löschen?
secret-delete-text = Geheimnis { $name } löschen? Der Wert ist nicht wiederherstellbar, die App hat ihn nirgends sonst.

## Sicherung auf GitHub (features/github/backup.md)
github-open = Sicherung auf GitHub
github-title = Sicherung auf GitHub
github-intro = Sie können Projekte in privaten Repositorys auf GitHub sichern, mit allen gespeicherten Ständen und Versionen. Verbinden Sie zuerst Ihr GitHub-Konto. Die Anmeldung erfolgt im Browser; Ihr GitHub-Passwort sieht BoxMyBot nicht.
github-no-account = Noch kein Konto auf GitHub?
github-signup = Kostenloses Konto anlegen
github-connect = GitHub verbinden
github-starting = Anmeldung wird vorbereitet…
github-code-intro = Geben Sie auf der GitHub-Seite diesen Code ein und bestätigen Sie den Zugriff für BoxMyBot:
github-copy-open = Code kopieren und GitHub öffnen
github-copied = Der Code ist in der Zwischenablage, fügen Sie ihn auf der Seite ein.
github-waiting = Warte auf Bestätigung auf GitHub…
github-denied = Der Zugriff auf GitHub wurde nicht erlaubt. Sie können es erneut versuchen.
github-expired = Der Code ist abgelaufen, bevor Sie bestätigt haben. Versuchen Sie es erneut.
github-try-again = Erneut versuchen
github-connected = Verbundenes GitHub-Konto: { $login }
github-connected-hint = Die Sicherung schalten Sie im Projektdetail ein.
github-disconnect = GitHub trennen
github-disconnect-confirm = Nach dem Trennen werden Projekte nicht mehr an GitHub gesendet. Projekte und Repositorys auf GitHub werden nicht gelöscht.
github-back = Zurück
github-disconnected = GitHub ist getrennt. Den Zugriff können Sie auch direkt auf GitHub widerrufen:
github-revoke = App-Berechtigungen auf GitHub öffnen

# Projektsicherung auf GitHub (github/R3, github/R5, github/R9, github/R10)
backup-title = Sicherung auf GitHub
backup-last = Letzte Sicherung: { $when }
backup-never = Die Sicherung ist an, bisher wurde nichts gesendet.
backup-repository = Repository: { $repository }
backup-turn-on = Sicherung einschalten
backup-turn-off = Sicherung ausschalten
backup-off = Die Sicherung ist aus. Der Agent schaltet sie nicht selbst wieder ein. Repository: { $repository }
backup-connect-first = Die Sicherung lässt sich einschalten, sobald Sie GitHub im Fenster „Sicherung auf GitHub“ verbinden.
backup-not-connected = GitHub ist nicht verbunden, Änderungen werden nicht gesendet. Verbinden Sie es im Fenster Sicherung auf GitHub.
backup-unpushed = Die letzten Änderungen sind eventuell noch nicht gesichert. Bitten Sie den Agenten, sie zu speichern und zu senden.
backup-copy-message = Nachricht für den Agenten kopieren
backup-agent-message = Speichere bitte im Projekt „{ $name }“ den aktuellen Stand und sende ihn in die Sicherung auf GitHub.
backup-confirm-title = Sicherung von Projekt { $name } einschalten?
backup-confirm-text = Das Projekt hat bereits ein eigenes Git. Auf GitHub geht die ganze bisherige Historie, auch bereits gelöschte Dateien. Bestehende Verknüpfungen und Branches bleiben unverändert.
backup-reading = Repositorys des Projekts auf GitHub werden ermittelt…
backup-where = Wohin sichern:
backup-new-repository = In ein neues privates Repository
backup-new-only = Die Sicherung geht in ein neues privates Repository.
backup-failed = Die Sicherung ließ sich nicht ein- oder ausschalten: { $reason }
backup-request-title = Agent bittet um Projektsicherung
backup-request-text = Der Agent will die Sicherung von Projekt { $project } auf GitHub einschalten. Das Projekt hat ein eigenes Git, daher entscheiden Sie.
backup-request-open = Öffnen und entscheiden
notice-backup-request = Agent bittet um Sicherung von Projekt { $project } auf GitHub.
withheld-intro = Diese Dateien von GitHub hat die App nicht in den Ordner geschrieben. Programme am Computer können danach selbst Befehle ausführen. Fügen Sie sie nur hinzu, wenn Sie sie verstehen.
withheld-show = Anzeigen
withheld-title = Datei { $path } von GitHub
withheld-warning = Programme am Computer (Editor, Agent) können nach dieser Datei selbst Befehle ausführen. Fügen Sie sie nur hinzu, wenn Sie den Inhalt verstehen und einverstanden sind.
withheld-add = Datei zum Projekt hinzufügen
withheld-read-failed = Datei ließ sich nicht laden: { $reason }
withheld-binary = Binärdatei, { $size } Bytes. Inhalt nicht anzeigbar.
withheld-failed = Datei ließ sich nicht hinzufügen: { $reason }
download-open = Projekte von GitHub laden
download-title = Projekte von GitHub laden
download-intro = Wählen Sie Repositorys. Jedes wird in einen neuen Ordner im Projektordner geladen, mit ganzer Historie und eingeschalteter Sicherung. Bestehende Ordner bleiben unverändert.
download-reading = Repositorys werden von GitHub geladen…
download-read-failed = Repositorys ließen sich nicht laden: { $reason }
download-search = Suchen:
download-none = Das Konto hat keine Repositorys.
download-start = Auswahl laden ({ $count })
download-progress = Projekte werden geladen
download-waiting = { $repository }: wartet
download-running = { $repository }: wird geladen…
download-done = { $repository }: geladen
download-exists = { $repository }: übersprungen, ein Ordner dieses Namens existiert
download-failed = { $repository }: fehlgeschlagen ({ $reason })
github-token-missing = GitHub ist nicht verbunden. Verbinden Sie es erneut im Fenster Sicherung auf GitHub.
backup-missing = Das Projekt hat keine Sicherung eingeschaltet.

# Sicherung der Einstellungen (backup/R1, backup/R6, backup/R7)
settings-backup-title = Sicherung der Einstellungen
settings-backup-connect = Die Sicherung der Einstellungen lässt sich einschalten, sobald Sie GitHub im Fenster „Sicherung auf GitHub“ verbinden.
settings-backup-working = Arbeite mit GitHub…
settings-backup-off = Die Sicherung der Einstellungen ist aus.
settings-backup-what = Die App legt ein privates Repository auf Ihrem GitHub an und speichert darin Projektliste, Netzwerkausnahmen und entfernte Server. Passwörter und Geheimnisse werden nur verschlüsselt mit dem Wiederherstellungscode gesichert, sobald Sie ihn erstellen.
settings-backup-turn-on = Sicherung einschalten
settings-backup-not-now = Jetzt nicht
settings-backup-on = Die Sicherung der Einstellungen ist an.
settings-backup-updated = Zuletzt aktualisiert: { $when }
settings-backup-failed = Die Sicherung der Einstellungen ließ sich nicht aktualisieren. Die App versucht es selbst erneut.
settings-backup-gone = Das Repository mit der Sicherung fehlt auf GitHub. Ohne Sie legt die App es nicht neu an; schalten Sie die Sicherung aus und wieder ein.
settings-backup-retry = Erneut versuchen
settings-backup-into = Sichern in
settings-backup-add = Weitere Sicherung anlegen
settings-backup-name = Name der Sicherung:
settings-backup-name-hint = Die Sicherung entsteht in diesem Repository neben den anderen. Der Name muss eindeutig sein, höchstens 60 Zeichen.
settings-backup-name-invalid = Der Name muss 1 bis 60 Zeichen haben und darf keiner anderen Sicherung gleichen.
settings-backup-create = Anlegen
settings-backup-choose = Auf GitHub gibt es mehrere Sicherungen. Wählen Sie, wohin dieser Computer sichert:
settings-backup-continue = Weiter
settings-backup-last-from = letzte Sicherung { $when }, vom Computer { $computer }
settings-backup-empty = noch leer
settings-backup-other = In die Sicherung { $name } hat schon ein anderer Computer gesichert. Die Sicherungen überschreiben sich. Es gilt der Stand des zuletzt sichernden Computers.
settings-backup-turn-off = Sicherung ausschalten
settings-backup-off-text = Die Sicherung wird ausgeschaltet. Das Repository auf GitHub bleibt samt Historie; löschen können Sie es auf GitHub in seinen Einstellungen (Settings → Danger zone).
settings-backup-main = Hauptsicherung

# Wiederherstellung aus der Sicherung (backup/R5)
settings-backup-offer = Sie haben GitHub verbunden. Einstellungen sichern?
settings-backup-consent = Ich stimme der Sicherung der Einstellungen zu
restore-title = Aus Sicherung wiederherstellen
restore-one = Auf GitHub gibt es die Sicherung { $name } ({ $when }).
restore-choose = Auf GitHub gibt es mehrere Sicherungen. Wählen Sie, woraus wiederhergestellt wird:
restore-start = Aus Sicherung wiederherstellen
restore-done = Die Wiederherstellung ist abgeschlossen.
restore-templates = Wiederhergestellte Vorlagen: { $count }
restore-downloads = Projekte mit Sicherung werden geladen: { $count }. Den Fortschritt sehen Sie oben.
restore-missing = Diese Projekte haben keine Sicherung und ihr Ordner fehlt am Computer, daher wurden sie nicht wiederhergestellt:
restore-without-code = Passwörter und Geheimnisse wurden ohne Wiederherstellungscode nicht wiederhergestellt. Geben Sie sie im Projektdetail neu ein:
restore-secret = { $name } (Projekt { $project })
restore-offers-hint = Erlaubte Adressen und entfernte Server aus der Sicherung gelten, sobald Sie sie im Projektdetail bestätigen.
restore-close = Fertig
restore-root-title = Projektordner aus der Sicherung
restore-root-text = Die Sicherung nutzte den Projektordner { $folder }. Ihn auch auf diesem Computer verwenden?
restore-root-use = Diesen Ordner verwenden
restore-offer-title = Erlaubnisse aus der Sicherung
restore-offer-text = Die Sicherung enthält erlaubte Adressen und entfernte Server dieses Projekts. Sie gelten, sobald Sie sie bestätigen.
restore-offer-domains = Erlaubte Adressen
restore-offer-set = Gruppe { $set }
restore-offer-servers = Entfernte Server
restore-offer-all = Alles auf einmal bestätigen
restore-offer-picked = Auswahl bestätigen

# Änderungen und Versionen im Detail (github/R14, github/R15, github/R16)
changes-title = Änderungen und Versionen
changes-no-git = Änderungen und Versionen gibt es nur bei Projekten mit Git.
changes-init-git = Versionen einschalten
changes-unknown = Der Stand der Änderungen erscheint, wenn Linux läuft. Für die Anzeige wird Linux nicht gestartet.
changes-stale = Letzter bekannter Stand ({ $when }); Linux läuft gerade nicht.
changes-error = Vorgang fehlgeschlagen: { $reason }
changes-unusual = Git ist in einem ungewöhnlichen Zustand: { $reason }
changes-current = Laufende Änderung
changes-current-line = { $name } · angelegt { $date } · gespeicherte Stände: { $states }
changes-none = Keine Änderung in Arbeit.
changes-accept = Annehmen
changes-postpone = Zurückstellen
changes-discard = Verwerfen
changes-conflict = Die Änderung lässt sich wegen eines Konflikts nicht annehmen. Der Hauptzweig ist unverändert. Konflikt in den Dateien:
changes-conflict-message = Im Projekt „{ $name }“ lässt sich die Änderung „{ $change }“ wegen eines Konflikts nicht annehmen. Löse bitte den Konflikt, speichere den Stand und nimm die Änderung erneut an.
changes-postponed = Zurückgestellte Änderungen
changes-postponed-line = { $name } · zurückgestellt, angelegt { $date }
changes-resume = Fortsetzen
changes-versions = Versionen
changes-no-versions = Noch keine Version.
changes-version-line = Version { $number } · { $date }
changes-unversioned = Im Hauptzweig gibt es angenommene Änderungen ohne Version.
changes-create-version = Version erstellen
changes-files = Projektdateien
changes-restore = Früheren Stand herstellen
changes-restore-hint = Setzt die Dateien auf einen gespeicherten Stand der laufenden Änderung, eine angenommene Änderung oder eine Version zurück. Der aktuelle Stand wird vorher gespeichert, nichts geht verloren.
changes-kind-saved = gespeicherter Stand
changes-kind-accepted = angenommene Änderung
changes-kind-version = Version
changes-discard-title = Änderung verwerfen?
changes-discard-text = Die Änderung verschwindet aus der Liste. Ihre gespeicherten Stände bleiben in der Git-Historie und sind auffindbar.
changes-restore-title = Dateien auf früheren Stand zurücksetzen?
changes-restore-text = Der aktuelle Stand wird vorher gespeichert. Dateien in .gitignore und geschützte Dateien bleiben unverändert.
changes-confirm = Weiter
backup-unpushed-sure = Die letzten Änderungen sind noch nicht gesichert. Bitten Sie den Agenten, sie zu speichern und zu senden.

# Wiederherstellungscode (backup/R3, backup/R4, backup/R5)
code-page-title = BoxMyBot – Wiederherstellungscode der Sicherung
code-page-why = Mit diesem Code stellen Sie gesicherte Passwörter und Geheimnisse auf einem neuen Computer wieder her. Ohne Code geht das nicht; NašeApka kennt ihn nicht und kann ihn nicht erneut senden.
code-page-how-title = So stellen Sie wieder her
code-page-how = Installieren Sie BoxMyBot auf dem neuen Computer, verbinden Sie GitHub im Fenster Sicherung auf GitHub und wählen Sie Aus Sicherung wiederherstellen. Wenn die App nach dem Code fragt, tippen Sie ihn ab, fügen ihn ein oder laden ein Bild mit diesem QR-Code.
code-page-keep = Bewahren Sie den Code nicht auf diesem Computer auf, z. B. ausgedruckt zu Hause. Wer Code und Zugang zu Ihrem GitHub hat, kann die gesicherten Passwörter lesen.
code-mail-body = Wiederherstellungscode der Sicherung von BoxMyBot: { $code }
    Mit diesem Code stellen Sie gesicherte Passwörter auf einem neuen Computer wieder her: In BoxMyBot GitHub verbinden, Aus Sicherung wiederherstellen wählen und den Code eingeben. Ohne Code geht es nicht.
restore-code = Geben Sie den Wiederherstellungscode ein (abtippen, aus der E-Mail einfügen oder Bild mit QR-Code laden):
restore-code-picture = Bild mit QR-Code laden
restore-code-picture-failed = Im Bild wurde kein Wiederherstellungscode gefunden. Versuchen Sie ein schärferes Bild oder tippen Sie den Code ab.
restore-without-code-button = Ohne Code weiter
restore-secrets-done = Wiederhergestellte Passwörter und Geheimnisse: { $count }
code-typo-group = Im Code ist ein Tippfehler, vermutlich in Gruppe { $group }.
code-bad-character = Das Zeichen „{ $character }“ kann im Wiederherstellungscode nicht vorkommen.
code-typo = Der Code hat eine andere Länge oder mehrere Tippfehler. Bitte prüfen Sie ihn ganz.
code-not-this = Der Code ist korrekt geschrieben, gehört aber nicht zu dieser Sicherung. Haben Sie einen neueren Code?
code-none = Die Sicherung hat noch keinen Wiederherstellungscode.

# Sicherung der Passwörter (backup/R2, backup/R3, backup/R4)
passwords-title = Sicherung der Passwörter
passwords-off = Passwörter und Geheimnisse werden noch nicht gesichert. Die Sicherung der Passwörter schalten Sie mit einem Wiederherstellungscode ein.
passwords-warning = Wer Wiederherstellungscode und Zugang zu Ihrem GitHub hat, kann die gesicherten Passwörter lesen. Wir empfehlen Zwei-Faktor-Authentifizierung bei GitHub und E-Mail.
passwords-create = Wiederherstellungscode erstellen
passwords-existing = Die Sicherung hat schon einen Wiederherstellungscode von einem anderen Computer. Geben Sie ihn ein, es wird kein neuer erstellt:
passwords-code-intro = Wiederherstellungscode für Passwörter. Bewahren Sie ihn auf, beide Wege sind möglich:
passwords-print = Seite drucken
passwords-mail = In E-Mail öffnen
passwords-copy = Nachrichtentext kopieren
passwords-save = Seite mit Code als Datei speichern
passwords-no-sending = Die App sendet keine E-Mails selbst. Senden Sie die Nachricht aus Ihrem E-Mail-Programm.
passwords-saved = Die Seite mit dem Code ist gespeichert: { $path }
passwords-type-back = Geben Sie den Code aus der E-Mail oder vom Papier ein:
passwords-confirm = Bestätigen
passwords-wrong = Der Code stimmt nicht. Prüfen Sie, ob Sie sich vertippt haben. Die Sicherung der Passwörter ist noch nicht an.
passwords-on = Passwörter und Geheimnisse werden verschlüsselt mit dem Wiederherstellungscode gesichert.
passwords-replace = Verlorenen Code ersetzen
passwords-leak = Code ist bekannt geworden
passwords-code-new = Der Code stimmt. Die Sicherung der Passwörter ist mit neuem Code an; der alte öffnet neue Sicherungen nicht.
passwords-leaked = Ältere Sicherungen bleiben in der Historie des Repositorys. Ändern Sie daher diese Passwörter:
passwords-others = Passwörter in den Sicherungen { $backups } sind mit dem alten Code verschlüsselt, bis deren Computer mit dem neuen Code erneut sichern.
vault-keyring = Der Schlüsselbund läuft nicht oder ist gesperrt, Passwörter lassen sich weder speichern noch lesen. Entsperren Sie ihn in der App Passwörter und Schlüssel oder melden Sie sich ab und wieder an und versuchen Sie es erneut. ({ $reason })
vault-unreadable = Gespeicherte Passwörter und Geheimnisse sind nicht lesbar (Schlüssel im Schlüsselbund fehlt oder Datei beschädigt). In den Einstellungen können Sie sie löschen und neu eingeben.
vault-delete = Gespeicherte Passwörter und Geheimnisse löschen
linux-slow = Linux läuft im langsameren Softwaremodus, weil die App keinen Zugriff auf die Prozessorvirtualisierung (/dev/kvm) hat. Befehle des Agenten funktionieren gleich, dauern nur länger.
linux-slow-understood = Verstanden

# Aktivitätsprotokolle
logs-title = Protokolle
logs-text = Protokolle bleiben auf diesem Computer. Sie werden nirgends gesendet, alte werden selbst gelöscht.
logs-preview = Inhalt ansehen
logs-preview-title = Inhalt der Protokolle
logs-contains = Protokolle enthalten keine Passwörter, Dateiinhalte oder Befehlsausgaben. Sie enthalten Zeiten, Namen gestarteter Programme, Adressen entfernter Server und Domains.
logs-save = In Datei speichern
logs-saved = Die Datei ist gespeichert. Sie können sie dem Support oder Ihrer KI geben.
logs-disk-full = Nicht genug Speicherplatz. Geben Sie Platz frei und versuchen Sie es erneut.
logs-save-failed = Datei nicht speicherbar. Wählen Sie einen anderen Ort und versuchen Sie es erneut. ({ $reason })
logs-read-failed = Protokolle nicht lesbar. Versuchen Sie es erneut. ({ $reason })
logs-file-type = Protokolle von BoxMyBot (*.jsonl)
logs-try-again = Erneut versuchen

# Defekte Teile der App
problem-core-crashed = BoxMyBot wurde zuletzt unerwartet beendet. Laufende Befehle des Agenten brachen ab, jetzt läuft wieder alles. Passiert es wieder, starten Sie die Diagnose.
problem-window-crashed = Das Fenster von BoxMyBot wurde unerwartet beendet. Der Agent konnte weiterarbeiten. Passiert es wieder, starten Sie die Diagnose.
problem-linux-crashed = Linux wurde unerwartet beendet, Befehle des Agenten brachen ab. Es startet mit der nächsten Anfrage des Agenten neu. Passiert es wieder, starten Sie die Diagnose.
problem-linux-not-responding = Linux antwortet seit zwei Minuten nicht, Befehle des Agenten hängen vermutlich. Warten Sie kurz oder schalten Sie Linux aus; es startet mit der nächsten Anfrage des Agenten neu.
problem-browser-crashed = Der eingebaute Browser wurde unerwartet beendet, der Agent erhielt kein Bild der Seite. Er kann es erneut versuchen. Passiert es wieder, starten Sie die Diagnose.
problem-repeated = In BoxMyBot wiederholt sich derselbe Fehler, ein Teil funktioniert vermutlich nicht. Die Diagnose zeigt, was zu tun ist.
problem-diagnostics = Diagnose starten
