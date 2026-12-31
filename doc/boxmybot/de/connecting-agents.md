# Verbindung mit Claude und Codex

Die Anleitung steckt direkt in der App: Drücken Sie im Hauptfenster **Agent verbinden**. Beim
ersten Start öffnet sie sich von selbst, gleich nach der Wahl des Ordners für Projekte.

BoxMyBot überwacht nur, was der Agent darüber tut. Was er sonst darf, stellen Sie
direkt im Agenten ein.

<a id="project-access"></a>

## Projekt erlauben

Zu Beginn des Chats bittet der Agent um das Projekt, an dem Sie arbeiten wollen, oder
um das Anlegen eines neuen. Im Fenster von BoxMyBot erscheint die Anfrage mit seiner Begründung,
und Sie erlauben oder lehnen ab. Erlaubnisse finden Sie im Fenster im Bereich
**Erlaubte Projekte** und können sie jederzeit entfernen.

Der Agent fragt eventuell auch nach Erlaubnis für die Werkzeuge von BoxMyBot; erlauben Sie diese.

<a id="claude"></a>

## Claude

Gilt für die App Claude Desktop, für Chat und Tab Code. Claude Code
im Terminal deckt die Anleitung nicht ab.

1. Drücken Sie **Agent verbinden**, wählen Sie Claude und fahren Sie fort.
2. Drücken Sie **Erweiterung speichern**. Die App speichert in Downloads
   `boxmybot.mcpb` und zeigt die Datei an. Öffnen Sie sie nicht, installieren Sie sie in Claude:
   Klicken Sie unten links auf Ihren Namen, dann **Settings**, **Desktop app**,
   **Extensions**, **Advanced settings**, **Install extension**, wählen Sie die Datei,
   klicken Sie auf **Preview**, **Install** und bestätigen Sie erneut mit **Install**.
3. Beenden Sie Claude vollständig und starten Sie es neu.

Eine auf einem System vorbereitete Erweiterung funktioniert auf einem anderen nicht.

<a id="codex"></a>

## ChatGPT/Codex

1. Drücken Sie **Agent verbinden**, wählen Sie ChatGPT/Codex und fahren Sie fort.
2. Drücken Sie **Kopieren** und dann **Datei öffnen**. Fügen Sie den kopierten
   Block am Ende der Datei ein und speichern Sie; fehlt die Datei, bietet der
   Editor an, sie anzulegen, wählen Sie **Ja**. Der Block enthält nur die
   Verbindung mit BoxMyBot, Ihre übrigen Optionen bleiben. Die App schreibt nicht
   selbst in die Datei.
3. Beenden Sie Codex vollständig und starten Sie es neu.

Die Einstellungsdatei ist `%USERPROFILE%\.codex\config.toml`, auf Mac und Linux
`~/.codex/config.toml`.

Die App liest die Datei nur. Ist die Verbindung darin schon richtig, sagt das
Fenster **Bereits eingerichtet**. Weicht sie ab, zeigt das Fenster nur die Tabelle
`[mcp_servers.boxmybot]` mit markierten Unterschieden und einen korrigierten Block
zum Ersetzen. Ist die Datei ungültig, zeigt das Fenster die Zeile mit dem Fehler.

<a id="tool-approval"></a>

## Werkzeuge erlauben

Der Agent fragt eventuell, ob er ein Werkzeug von BoxMyBot nutzen darf. Das ist in Ordnung,
erlauben Sie die Werkzeuge von BoxMyBot.

<a id="project-instructions"></a>

## Text für die Projektanweisungen (optional)

Im Projektdetail im Fenster von BoxMyBot steht ein kurzer Text „Arbeite in diesem Projekt über
BoxMyBot, Projekt …“ mit der Schaltfläche **Kopieren**. Fügen Sie ihn in die Anweisungen
des Projekts in Claude oder ChatGPT ein, erinnert er den Agenten im neuen Chat daran, selbst um das Projekt
zu bitten und über die App zu arbeiten. Der Text rät nur, erzwingt nichts und ersetzt die Erlaubnis
des Projekts nicht. Die App funktioniert auch ohne ihn.

<a id="check-connection"></a>

## Verbindung prüfen

Das Fenster mit der Anleitung zeigt selbst **Verbunden**, sobald sich der Agent meldet. Testen
können Sie es auch so:

1. BoxMyBot muss laufen, sein Symbol ist neben der Uhr.
2. Bitten Sie den Agenten: „Liste meine Projekte in BoxMyBot auf.“
3. Er antwortet mit einer Liste Ihrer Projekte. Im App-Fenster erscheint im Bereich **Agenten**
   sein Name und die Zeit der letzten Verbindung.

Der erste Befehl dauert länger, weil die App erst Linux startet, meist 10 bis 25
Sekunden. Beim ersten Mal nach der Installation kann es über eine halbe Minute dauern, weil der Virenschutz
neue Dateien prüft; der Agent erhält dann die Meldung, dass Linux noch startet,
und wiederholt den Befehl. Das ist kein Fehler.

<a id="troubleshooting"></a>

## Wenn sich der Agent nicht verbindet

| Was Sie sehen | Was tun |
|---|---|
| Agent meldet „BoxMyBot läuft nicht“ | starten Sie BoxMyBot aus dem Startmenü und versuchen Sie es erneut |
| Agent weiß nichts von BoxMyBot | beenden Sie den Agenten vollständig, auch über das Symbol neben der Uhr, und starten Sie ihn neu; prüfen Sie dann die Verbindung in seinen Einstellungen |
| „Verbindung zu BoxMyBot unterbrochen“ | der letzte Schritt kann ausgeführt worden sein; lassen Sie den Agenten zuerst das Ergebnis prüfen |
| „Konnektor … ist für diese App-Version … unbrauchbar“ | richten Sie die Verbindung für die neue App-Version neu ein |
| „Die neue App-Version setzt die alte Sitzung nicht fort“ | starten Sie den Agenten neu |
| Agent sieht kein Projekt | prüfen Sie im App-Fenster den Ordner für Projekte; ein Projekt ist sein direkter Unterordner |

<a id="disconnect"></a>

## Verbindung entfernen

- **Claude:** Öffnen Sie in den Einstellungen der App die Erweiterungen und entfernen Sie BoxMyBot.
- **Codex:** Löschen Sie in `config.toml` den Abschnitt `mcp_servers`, der zu
  BoxMyBot gehört.
