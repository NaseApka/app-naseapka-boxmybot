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
  der Sicherung, einem entfernten Server und Einstellungen aus einer Vorlage. Jede erlauben oder
  lehnen Sie ab.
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
  für KI an. Dasselbe startet der Befehl `boxmybot --test`.
- **Sicherung auf GitHub**: GitHub-Konto verbinden, Projekte von GitHub laden
  (**Projekte von GitHub laden**) und trennen.
- **Einstellungen** und **Über die App** (Version und Neuigkeiten).

<a id="project-detail"></a>

## Projektdetail

- **Erlaubte Adressen**: welche Internetadressen das Projekt zusätzlich zur
  Standardliste nutzen darf. Sie fügen Adressen hinzu oder entfernen sie; **Adressgruppen** (z. B. GitHub
  oder npm) fügen Sie mit einem Klick hinzu. Im Modus Fortgeschritten sehen Sie
  auch Protokoll, Port und die Liste blockierter Verbindungen, die Sie per Häkchen
  erlauben können.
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
- **Umgebung zurücksetzen** (löscht das Home des Projekts in Linux, Projektdateien
  bleiben) und **Projekt löschen**.

<a id="settings"></a>

## Einstellungen

- **Design** (hell, dunkel, wie System) und **Fenstermodus**: Einsteiger
  blendet technische Details aus, Fortgeschritten zeigt sie.
- **Nach Anmeldung starten**: ab Installation an, damit sich der Agent
  jederzeit verbinden kann.
- **Nach Updates suchen.** Automatische Installation neuer Versionen: **Funktioniert
  noch nicht**; eine neue Version installieren Sie mit dem Befehl aus der
  [Anleitung](installation.md).
- **Arbeitsspeicher für Linux**: höchstens die Hälfte des Computerspeichers, wirkt ab dem nächsten
  Linux-Start.
- **Sicherung der Einstellungen** und **Sicherung der Passwörter**: Einstellungen, Projekte und Passwörter auf
  GitHub ([Sicherung der Einstellungen und Passwörter](settings-backup.md)).
- **Protokolle**: was die App getan hat; **Inhalt ansehen** und **In Datei speichern**
  für den Support oder Ihre KI. Passwörter und Dateiinhalte stehen nicht darin
  ([Installation und Deinstallation](installation.md)).
- Unter Linux **BoxMyBot deinstallieren**.

<a id="tray"></a>

## Symbol im Infobereich

Die App läuft auch bei geschlossenem Fenster im Hintergrund. Das Symbol zeigt den Status (alles in Ordnung,
etwas funktioniert nicht, Arbeit angehalten, eine Anfrage wartet auf Sie) und die Zahl verbundener
Agenten. Menü: **Öffnen**, **Arbeit anhalten** / **Fortsetzen**, **Linux
ausschalten**, **Beenden**. Eine neue Anfrage, ein Fehler oder eine neue Version kommt als
Systembenachrichtigung.

<a id="first-start"></a>

## Startbildschirm und eigenes Konto

Beim ersten Start fragt die App, ob Sie sie in diesem Benutzerkonto
oder in einem eigenen nutzen wollen. Mit dem Fortfahren stimmen Sie der Lizenz zu
(**Lizenz anzeigen**). **Ich will ein eigenes Konto** bereitet einen Text für eine KI vor,
die Sie durch das Anlegen des Kontos führt ([Eigenes
Benutzerkonto](separate-account.md)).
