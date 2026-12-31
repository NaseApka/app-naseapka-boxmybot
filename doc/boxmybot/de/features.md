# Funktionsübersicht

Alles, was es in BoxMyBot gibt, an einem Ort: was eine Funktion kann, wozu sie dient
und wie man sie nutzt. Details stehen in den verlinkten Anleitungen.

<a id="basics"></a>

## Grundlagen: Projekte, Agent und Linux

- **Ordner für Projekte.** Beim ersten Start wählen Sie einen Ordner, standardmäßig
  `BoxMyBot` in Ihrem Benutzerordner. Jeder Unterordner ist ein **Projekt**.
  Der Agent arbeitet nur mit Dateien des Projekts, das Sie ihm erlauben. Den Ordner ändern Sie
  mit **Ändern** im Hauptfenster, öffnen mit **Ordner öffnen**.
- **Verbindung mit dem Agenten.** Claude oder ChatGPT/Codex verbinden sich über die
  MCP-Schnittstelle mit der App. **Agent verbinden** im Hauptfenster zeigt das Vorgehen
  ([Verbindung mit Claude und Codex](connecting-agents.md)). Die Liste **Agenten**
  zeigt, wer sich verbunden hat und wann zuletzt.
- **Projekt erlauben.** Will der Agent erstmals mit einem Projekt arbeiten, erscheint oben
  im Fenster eine Anfrage mit **Erlauben** und **Ablehnen**. Erlaubte
  Projekte stehen in der Liste **Erlaubte Projekte**; mit **Entfernen** nehmen Sie dem Agenten
  den Zugriff. Der Agent kann ein Projekt auch anlegen, immer nach Ihrer Erlaubnis.
- **Getrenntes Linux.** Befehle des Agenten laufen in einem kleinen Linux in der App, nicht in
  Ihrem System. Es startet beim ersten Befehl von selbst und schaltet sich nach einer Weile
  ohne Aktivität aus. Der Status steht bei jedem Projekt; **Linux ausschalten** schaltet es
  sofort aus. Das Fenster zeigt, wie viel Platz die Linux-Festplatte belegt.
- **Was der Agent über die App kann:** Projektdateien lesen und bearbeiten, darin
  suchen, Befehle und Programme im Hintergrund ausführen, Programme in
  Linux installieren, einen Webserver starten und ein Bild der Seite machen, Änderungen
  und Versionen speichern, Dateien auf entfernte Server übertragen. Die volle Beschreibung steht in der [MCP-
  Schnittstelle](mcp-interface.md), was die App nicht garantiert, in [Was die App kann und was
  nicht](capabilities.md).

<a id="main-window"></a>

## Hauptfenster

- **Arbeit anhalten** (rote Schaltfläche oben, auch im Menü des Symbols): beendet sofort
  alle Befehle, Übertragungen und das Senden an GitHub und schaltet Linux aus. Der Agent
  darf dann nichts, bis Sie **Fortsetzen** drücken; das gilt auch nach einem Neustart
  der App. Das Fenster listet auf, was abgebrochen wurde. Die Prüfung „alles funktioniert“ lässt sich bei
  angehaltener Arbeit nicht starten.
- **Anfragen des Agenten** oben im Fenster: nach einem Projekt, einer Internetadresse, dem Einschalten
  der Sicherung, und einem entfernten Server. Jede erlauben oder
  lehnen Sie ab. Eine Anfrage nach einem Add-on (z. B. **Browser**) hat die Schaltflächen
  **Installieren** und **Ablehnen** und zeigt nach der Installation den Fortschritt; ein
  abgelehntes Add-on bietet die App nicht wieder an, installieren lässt es sich in den
  Einstellungen.
- **Fehler mit Rat**: Wenn etwas nicht mehr funktioniert (Linux wird unerwartet beendet oder
  antwortet nicht, derselbe Fehler wiederholt sich), sagt das Fenster es und bietet eine Prüfung an.
- **Projekte**: Bei jedem sehen Sie, ob der Agent arbeitet oder wann zuletzt, den Linux-Status,
  laufende Befehle im Hintergrund und Hinweise auf nicht gesendete Sicherungen.
  Ein Klick auf den Namen öffnet das Projektdetail. Ein fehlender Ordner ist rot
  markiert, mit **Anderen Ordner wählen…** und **Daten löschen**.
- **Projektvorlagen**: **Vorlage hinzufügen…** (oder Zip ins Fenster ziehen),
  **Neues Projekt aus Vorlage**, Vorlage entfernen
  ([Projektvorlagen](project-templates.md)).
- **Prüfen, ob alles funktioniert**: testet Schritt für Schritt Linux, Dateien,
  Befehl, Webserver, Internet, erlaubte und nicht erlaubte Adresse, Ihren
  Browser und die Verbindung zum Agenten. Bei Fehlern berät es und bietet **Kopieren** eines Textes
  für KI an. Dasselbe startet der Befehl `boxmybot --test`. Ist das Add-on Browser nicht
  installiert, wird seine Prüfung übersprungen.
- **Linux-Modus** bei der Größe des Linux-Datenträgers: „Linux läuft mit schneller
  Virtualisierung.“ oder „Linux läuft im langsamen Softwaremodus.“ Unter Windows gibt es im
  langsamen Modus die Schaltfläche **Beschleunigen**: Sie schaltet die Funktion Windows
  Hypervisor Platform ein (Windows fragt nach Administratorrechten). Die Beschleunigung gilt
  nach einem Neustart von Windows, den Sie selbst planen; die App startet den Computer nicht
  neu. Ist die Virtualisierung in den BIOS/UEFI-Einstellungen ausgeschaltet, sagt die App das.
- **Sicherung auf GitHub**: GitHub-Konto verbinden, Projekte von GitHub laden
  (**Projekte von GitHub laden**) und trennen.
- **Einstellungen** und **Über die App** (Version und Neuigkeiten).

<a id="project-detail"></a>

## Projektdetail

- **Erlaubte Adressen**: welche Internetadressen das Projekt zusätzlich zur
  Standardliste nutzen darf. Sie fügen Adressen hinzu oder entfernen sie; **Adressgruppen** (z. B. GitHub
  oder npm) fügen Sie mit einem Klick hinzu. Nach dem Aufklappen von **Details** sehen Sie auch Protokoll, Port und die Liste blockierter Verbindungen, die Sie per Häkchen erlauben können.
- **Änderungen und Versionen**: Der Agent arbeitet in benannten Änderungen und speichert Stände.
  Eine Änderung **Annehmen**, **Zurückstellen** oder **Verwerfen**, Dateien auf **Früheren Stand
  herstellen**, **Version erstellen**. Ein Projekt ohne Git zeigt einen Hinweis
  und die Schaltfläche **Git einschalten**.
- **Sicherung**: Ein- und Ausschalten der Sicherung des Projekts in ein privates Repository auf
  GitHub, Zeit der letzten Sicherung und Dateien, die nicht gesichert werden.
- **Entfernte Server**: Server hinzufügen (SFTP oder FTPS), vom Agenten vorgeschlagenen Server
  bestätigen, **Verbindung testen**. Passwörter bleiben auf dem Computer,
  der Agent sieht sie nicht.
- **Freigegebene Adressen**: Websites, die der Agent in Linux gestartet und in
  Ihrem Browser freigegeben hat, mit **Öffnen** und **Abschalten**.
- **Geheimnisse**: Passwörter und Schlüssel, die Befehle des Agenten als Umgebungsvariablen
  erhalten. Der Agent kann sie erfahren, speichern Sie daher nur Daten mit begrenzten
  Rechten.
- **Platz in Linux**: wie viel das Home des Projekts in Linux belegt.
- **Erlaubnisse der Agenten**: wer Zugriff auf das Projekt hat, mit **Entfernen**.
- **Text für die Projektanweisungen**: optionaler Text für Claude oder Codex
  mit Kopieren; der Agent weiß dann selbst, dass er über BoxMyBot arbeiten soll.
- **Projekt schließen**: beendet die Befehle, den Browser und die Verbindung
  des Projekts mit Linux und zeigt, was beendet wurde und welche Änderungen
  nicht gespeichert oder nicht gesendet sind. Der Agent behält den Zugriff.
- **Umgebung zurücksetzen** (löscht das Home des Projekts in Linux, Projektdateien
  bleiben) und **Projekt löschen**.
- **Browser des Projekts**: Verbinden eines Browserprofils aus den
  Einstellungen (**Verbinden** und **Trennen**) und **Browser öffnen**: der
  Browser des Projekts in einem Tab Ihres gewohnten Browsers. Dort können Sie
  sich bei Diensten anmelden; der Agent arbeitet dann mit dieser Anmeldung
  nach dem Modus des Profils.

<a id="settings"></a>

## Einstellungen

- **Design** (hell, dunkel, wie System). Das Fenster hat nur einen Modus; technische Details stehen im jeweiligen Abschnitt nach dem Aufklappen von **Details**.
- **Nach Anmeldung starten**: ab Installation an, damit sich der Agent
  jederzeit verbinden kann.
- **Nach Updates suchen.** Automatische Installation neuer Versionen: **Funktioniert
  noch nicht**; eine neue Version installieren Sie mit dem Befehl aus der
  [Anleitung](installation.md).
- **Add-ons**: Liste der Add-ons (bisher **Browser**) mit Beschreibung, Status und dem Platz,
  den ein installiertes belegt, und den Schaltflächen **Installieren** und **Deinstallieren**.
- **Beschleunigung von Linux** (nur Windows): Status der Funktion Windows Hypervisor Platform
  und die Schaltfläche **Beschleunigen**, wenn sie nicht eingeschaltet ist.
- **Arbeitsspeicher für Linux**: höchstens die Hälfte des Computerspeichers, wirkt ab dem nächsten
  Linux-Start.
- **Sicherung der Einstellungen** und **Sicherung der Passwörter**: Einstellungen, Projekte und Passwörter auf
  GitHub ([Sicherung der Einstellungen und Passwörter](settings-backup.md)).
- **Protokolle**: was die App getan hat; **Inhalt ansehen** und **In Datei speichern**
  für den Support oder Ihre KI. Passwörter und Dateiinhalte stehen nicht darin
  ([Installation und Deinstallation](installation.md)).
- Unter Linux **BoxMyBot deinstallieren**.
- **Browserprofile**: Profile mit gespeicherten Anmeldungen, ihr Modus für
  den Agenten (**Nur ansehen** oder **Volle Steuerung**), das verbundene
  Projekt und der Stand der Sicherung. Profile werden nur bei eingeschalteter
  Sicherung der Passwörter gesichert; sonst gibt es sie nur auf diesem
  Computer.

<a id="tray"></a>

## Symbol im Infobereich

Die App läuft auch bei geschlossenem Fenster im Hintergrund. Das Symbol zeigt den Status (alles in Ordnung,
etwas funktioniert nicht, Arbeit angehalten, eine Anfrage wartet auf Sie) und die Zahl verbundener
Agenten. Menü: **Öffnen**, **Arbeit anhalten** / **Fortsetzen**, **Linux
ausschalten**, **Beenden**. Eine neue Anfrage, ein Fehler oder eine neue Version kommt als
Systembenachrichtigung.

<a id="first-start"></a>

## Startbildschirm

Beim ersten Start zeigt die App eine Begrüßung und einen Hinweis zur Lizenz. Die Lizenz lesen
Sie mit **Lizenz anzeigen**; mit **Weiter** stimmen Sie ihr zu, und die App fährt mit der Wahl
des Ordners für Projekte fort.
