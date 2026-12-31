# Installation und Deinstallation

Die App wird mit einem einzigen Befehl installiert. Er prüft zuerst, ob der Computer
die Anforderungen erfüllt, und lädt die App erst dann herunter. Administratorrechte sind nicht nötig.
Die Befehle funktionieren erst nach der ersten Veröffentlichung der App.

<a id="install"></a>

## Installation nach System

- [Windows](#install-windows)
- [Mac](#install-macos)
- [Linux](#install-linux)

Wenn die Installation misslingt: [was tun](#install-failed).

<a id="install-failed"></a>

## Wenn die Installation fehlschlägt

Die Meldung am Ende nennt Schritt und Code, z. B. „krok download-package, kód
download-failed“. Eine bisherige Version der App, falls vorhanden, bleibt. Prüfen Sie die
Internetverbindung und führen Sie den Befehl erneut aus. Hilft das nicht, notieren Sie Schritt und Code,
ergänzen Sie Ihr System und senden Sie beides an podpora@naseapka.cz.

<a id="install-windows"></a>

## Windows

<a id="windows-requirements"></a>

### Was ein Windows-Computer braucht

| Anforderung | So prüfen Sie es |
|---|---|
| Windows 11 oder Windows 10 ab Build 17763 | drücken Sie Windows + R, tippen Sie `winver` und bestätigen Sie |
| Prozessor von Intel oder AMD, nicht ARM | Einstellungen → System → Info, Zeile **Systemtyp**: dort muss „x64“ stehen |
| mindestens 4 Prozessorkerne | Task-Manager → Leistung → CPU, Zeile **Kerne** |
| mindestens 8 GB Arbeitsspeicher | Einstellungen → System → Info, Zeile **Installierter RAM** |

Administratorrechte sind nicht nötig.

<a id="windows-steps"></a>

### Vorgehen unter Windows

1. Öffnen Sie PowerShell: Drücken Sie die Windows-Taste, tippen Sie `powershell`
   und bestätigen Sie.
2. Fügen Sie diesen Befehl ein und bestätigen Sie ihn:

```powershell
irm https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.ps1 | iex
```

3. Erfüllt der Computer eine Anforderung nicht, nennt der Befehl sie und fragt,
   ob fortgefahren werden soll. Auf schwächeren Computern läuft die App eventuell nicht richtig.
4. Windows zeigt eventuell das blaue Fenster **Der Computer wurde durch Windows geschützt**,
   weil das Programm nicht digital signiert ist. Klicken Sie auf **Weitere Informationen**
   und dann auf **Trotzdem ausführen**.
5. Die App öffnet sich nach der Installation selbst. Später finden Sie sie im Startmenü als
   **BoxMyBot**.

Dieselbe Installation leistet auch die Datei `boxmybot-0.3.3-x86_64-windows-setup.exe`
aus der Veröffentlichung der App.

<a id="first-start"></a>

### Erster Start

1. Der Startbildschirm begrüßt Sie. Mit **Lizenz anzeigen** lesen Sie die Lizenz, mit
   **Weiter** stimmen Sie ihr zu.
2. Wählen Sie den Ordner für Projekte:

   - Die App schlägt den Ordner `BoxMyBot` in Ihrem Benutzerordner vor. Behalten Sie ihn oder
     wählen Sie mit **Anderen Ordner wählen** einen anderen.
   - Prüfen Sie die Liste der Unterordner. Auf alle erhält der Agent Zugriff, auch das Recht,
     Dateien zu ändern und zu löschen. Wählen Sie daher keinen Ordner mit privaten Dokumenten.
   - Bestätigen Sie mit **Diesen Ordner verwenden**.

Der Ordner darf nicht auf einem Netzlaufwerk liegen, und der ganze Benutzerordner geht nicht,
weil die App darin eigene Einstellungen hat.

Schließen des Fensters beendet die App nicht. Sie läuft als Symbol neben der Uhr weiter (manchmal versteckt
unter dem Pfeil), beenden Sie sie mit **Beenden** im Menü des Symbols. Nach der Anmeldung bei
Windows startet sie selbst, abschalten lässt sich das in den **Einstellungen**.

<a id="antivirus"></a>

### Wenn der Virenschutz Installation oder Start blockiert

Schalten Sie den Virenschutz nicht aus. Erlauben Sie darin nur BoxMyBot. Das Vorgehen erklärt Ihnen ein Agent,
dem Sie diesen Text senden und den Namen Ihres Virenschutzes ergänzen:

> Ich habe das Programm BoxMyBot der Firma NašeApka im Ordner
> `%LOCALAPPDATA%\Programs\boxmybot` installiert. Mein Virenschutz (Namen ergänzen)
> blockiert es. Erkläre mir Schritt für Schritt, wie ich darin nur dieses Programm erlaube.
> Den Virenschutz will ich nicht ausschalten.

<a id="windows-update"></a>

### Neue Version unter Windows

Die App weist im Fenster auf eine neue Version hin. Die Installation starten Sie dort oder erneut
mit dem Installationsbefehl. Deinstallieren Sie die alte Version nicht vorher. Befehle, die
der Agent gerade ausführte, werden abgebrochen. Einstellungen, Projekte und die Homes
der Projekte in Linux bleiben. Bringt die neue Version ein neues Linux mit, verschwinden
Programme, die der Agent nachinstalliert hat, und er fragt erneut danach; installierte
Add-ons installiert die App beim ersten Linux-Start von selbst neu.

<a id="windows-uninstall"></a>

### Deinstallation unter Windows

1. Öffnen Sie Windows-Einstellungen → Apps → Installierte Apps (unter
   Windows 10 **Apps & Features**), suchen Sie BoxMyBot und wählen Sie
   **Deinstallieren**.
2. Das Deinstallationsprogramm bietet **Auch meine Daten und Einstellungen löschen** an und zeigt,
   wie viel Platz sie belegen. Ohne Häkchen bleiben sie für die nächste Installation.
3. Entfernen Sie die Verbindung im Agenten selbst, siehe
   [Verbindung entfernen](connecting-agents.md#disconnect). Das Vorgehen zeigt auch die letzte
   Seite des Deinstallationsprogramms.

| Was | Ohne Häkchen | Mit Häkchen |
|---|---|---|
| Programm und Start nach Anmeldung | wird gelöscht | wird gelöscht |
| gespeicherte Passwörter und Protokolle | wird gelöscht | wird gelöscht |
| Einstellungen, Linux und Homes der Projekte | bleibt | wird gelöscht |
| Ordner mit Ihren Projekten | bleibt | bleibt |
| im Agenten eingerichtete Verbindung | bleibt | bleibt |

<a id="logs"></a>

### Protokolle

Die App führt auf dem Computer Protokolle darüber, was sie getan hat und was misslang. Sie sendet sie
nirgends hin und löscht alte. Sie enthalten Zeiten, Namen gestarteter Programme, Adressen
entfernter Server und Domains. Passwörter, Dateiinhalte und Befehlsausgaben stehen nicht darin.

Wenn Sie Hilfe brauchen, öffnen Sie in der App **Einstellungen → Protokolle**. Mit
**Inhalt ansehen** sehen Sie, was in den Protokollen steht, und mit **In Datei
speichern** speichern Sie sie für den Support oder Ihre KI. Die Deinstallation löscht die Protokolle immer.

<a id="install-linux"></a>

## Linux

Die App wird nur auf **Ubuntu 26.04 LTS** mit x86-64-Prozessor geprüft und getestet.
Auf anderen Distributionen und Linux-Versionen kann sie laufen, aber ohne Gewähr.
Wollen Sie sie auf einem anderen System betreiben oder bei der Prüfung helfen, schreiben Sie
uns an podpora@naseapka.cz.

<a id="linux-requirements"></a>

### Was ein Linux-Computer braucht

| Anforderung | So prüfen Sie es |
|---|---|
| Ubuntu 26.04 LTS (anderswo nur mit Hinweis, siehe oben) | im Terminal der Befehl `cat /etc/os-release` |
| Prozessor x86-64 | Befehl `uname -m`, muss `x86_64` ausgeben |
| mindestens 4 logische Prozessoren | Befehl `nproc` |
| mindestens 8 GB Arbeitsspeicher | Befehl `free -h`, Zeile **Mem**, Spalte **total** |

Administratorrechte sind nicht nötig.

<a id="linux-steps"></a>

### Vorgehen unter Linux

1. Öffnen Sie ein Terminal (Tasten Strg + Alt + T).
2. Fügen Sie diesen Befehl ein und bestätigen Sie ihn:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

3. Auf einem anderen System als Ubuntu 26.04 LTS weist der Befehl nur darauf hin, dass die App
   dort nicht geprüft ist, und installiert weiter.
4. Die App wird in `~/.local/lib/boxmybot/` installiert, erscheint in der Liste der
   Anwendungen als **BoxMyBot** und startet.
   Der [erste Start](#first-start) ist derselbe wie unter Windows.

<a id="linux-update-and-uninstall"></a>

### Neue Version und Deinstallation unter Linux

Eine neue Version installieren Sie mit demselben Befehl. Deinstallieren lässt sich mit
**BoxMyBot deinstallieren** in den Einstellungen der App. Das löscht Programm, gespeicherte Passwörter,
Protokolle, den Eintrag in der Anwendungsliste und den Start nach Anmeldung. Zum
Schluss bestätigt ein Fenster, dass es fertig ist, und nennt, was übrig blieb; lässt sich etwas nicht
löschen, listet es das auf.

<a id="install-macos"></a>

## Mac

Die Mac-Version erscheint ab der ersten Version mit `.dmg`-Paket. Die Installation per Befehl
auf einem frisch eingerichteten Mac wurde noch nicht getestet.

<a id="macos-requirements"></a>

### Was ein Mac braucht

Apple-Prozessor (M1 oder neuer), macOS 15 oder neuer, 8 GB Arbeitsspeicher und 4 Prozessorkerne.
Prozessor, Speicher und Systemversion zeigt das Apple-Menü oben links
→ **Über diesen Mac**. Auf einem Mac mit Intel-Prozessor oder älterem macOS startet das System
die App nicht und zeigt eine eigene Meldung.

<a id="macos-steps"></a>

### Vorgehen auf dem Mac

1. Terminal öffnen (Launchpad → Andere → Terminal) und diesen Befehl einfügen:

```sh
curl -fsSL https://github.com/NaseApka/app-naseapka-boxmybot/releases/latest/download/install.sh | sh
```

2. Der Befehl prüft Prozessor, macOS-Version, Speicher und Verfügbarkeit der Virtualisierung, installiert
   die App ohne Administratorpasswort in `~/Applications` und startet sie.
3. Die App läuft als Symbol in der Menüleiste. Ein Klick auf das Symbol öffnet das Menü,
   das Fenster öffnet der Eintrag **Öffnen**. Beim ersten Start bittet die App
   um die Erlaubnis für Mitteilungen.
4. Direkt aus der geladenen `.dmg` oder von anderswo als aus dem Ordner
   Programme startet macOS die App nicht; die App zeigt eine Meldung mit der Aufforderung, sie
   per Befehl zu installieren.
5. Eine neue Version installiert die App selbst über eine Schaltfläche in den Einstellungen, oder Sie führen
   den Installationsbefehl erneut aus. Daten und Verbindungen bleiben.
6. Deinstallieren mit **BoxMyBot deinstallieren** in den Einstellungen der App. Nur
   in den Papierkorb verschieben ließe Daten und gespeicherte Zugangsdaten auf dem Computer.
