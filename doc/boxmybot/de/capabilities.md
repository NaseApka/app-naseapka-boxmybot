# Was die App kann und was nicht

<a id="what-it-does"></a>

## Was sie tut

- Beim ersten Start bietet sie die Wahl des Ordners für Projekte an und zeigt vorab, welche
  Unterordner zu Projekten werden. Der Ordner lässt sich später ändern.
- Im Fenster listet sie Projekte und verbundene Agenten auf, samt Zeit der letzten
  Verbindung.
- Der Agent arbeitet nur in Projekten, die Sie ihm erlauben. Um ein Projekt (auch um das Anlegen
  eines neuen) bittet er selbst, und Sie erlauben oder lehnen die Anfrage im Fenster ab. Erlaubnisse
  sehen Sie im Fenster und können sie jederzeit entfernen; nach 7 Tagen ohne Arbeit laufen sie von selbst ab.
- In einem erlaubten Projekt darf der Agent Dateien lesen, schreiben, bearbeiten und durchsuchen.
- Mit **Arbeit anhalten** im Fenster oder im Menü des Symbols beenden Sie sofort
  alles, was Agenten tun, und schalten Linux aus. Agenten starten dann nichts, bis
  Sie **Fortsetzen** drücken.
- Sie führt Befehle des Agenten in einem getrennten Linux (Debian) aus. Darin sind Python, uv (Verwaltung
  von Python-Umgebungen), git, curl, ripgrep, jq, xmlstarlet, ImageMagick (Umwandeln,
  Verkleinern und Drehen von Bildern inkl. HEIC, JPEG, PNG und WebP), exiftool und übliche
  Linux-Werkzeuge. Weitere Programme aus Debian kann der Agent nachinstallieren.
- Auf Wunsch startet sie einen Befehl im Hintergrund, z. B. einen Webserver, und erlaubt, seine
  Ausgabe zu lesen und ihn zu stoppen.
- Sie legt im Projekt Git an, damit sich Versionen speichern lassen. Änderungen und Versionen zeigt
  auch das Projektdetail.
- Sie öffnet die Seite des Projektservers in einem Browser ohne Fenster, macht ein
  Bildschirmfoto für Computer oder Handy und ermittelt Fehler auf der Seite. Der Browser
  (Chromium) gehört nicht zur Installation: Er ist das Add-on **Browser**, das die App
  installiert, sobald der Agent es zum ersten Mal braucht und Sie es erlauben.
- Sie sichert Projekte in private Repositorys auf Ihrem GitHub, lädt sie auf einem
  anderen Computer herunter und sichert auch die Einstellungen der App.
- Verschwindet ein Projektordner (umbenannt, verschoben oder gelöscht), öffnet sie binnen
  einer Minute eine Warnung. Einen umbenannten Ordner bietet sie direkt an: Daten, Home
  in Linux und Erlaubnisse der Agenten gehen auf ihn über. Sie können einen anderen Ordner wählen oder
  bestätigen, dass Sie den Ordner gelöscht haben, und die App löscht auch die Projektdaten.
- Sie zeigt, wie viel Platz die Linux-Festplatte auf dem Computer belegt und im Projektdetail dessen
  Home. In Linux freigegebenen Platz gibt sie dem Computer spätestens nach dem Ausschalten zurück.
- Im Projektdetail speichern Sie ein Geheimnis (Passwort, Schlüssel für einen Dienst). Befehle
  des Projekts erhalten es als Umgebungsvariable gleichen Namens, in der Ausgabe,
  die der Agent sieht, ist der Wert durch `***` ersetzt. Der Wert liegt nur in der
  Windows-Anmeldeinformationsverwaltung, nicht in Dateien der App oder im Projektordner.
- Sie arbeitet mit Dateien auf einem entfernten Server des Projekts (SFTP oder FTPS mit
  Verschlüsselung): listet, lädt herunter, lädt hoch und gleicht Ordner ab. Den Server richten Sie
  im Projektdetail ein (der Agent kann ihn ohne Passwort vorschlagen), wählen, was der Agent
  darf, und bestätigen den Fingerabdruck des Servers. Dateien, die nicht die App hochgeladen hat,
  löscht der Abgleich nie.
- Im Projektdetail setzt sie nach Bestätigung die Umgebung zurück (löscht das Home in Linux)
  oder löscht das Projekt: Der Ordner kommt in den Papierkorb, die Projektdaten in der App werden gelöscht.
- Projektvorlagen: Sie fügen eine Zip-Datei hinzu und legen daraus ein Projekt an, im Fenster oder auf Anfrage des Agenten. Das Projekt erhält den Inhalt der Zip-Datei und Git; eine Vorlage mit demselben Namen ersetzt die bisherige.
- Der Agent speichert laufende Arbeit als Änderungen, nimmt sie an, kehrt zu früheren
  Ständen zurück und erstellt auf Ihre Anweisung Versionen, alles nur auf diesem Computer.
- Beim ersten Start zeigt sie eine Begrüßung und einen Hinweis zur Lizenz; bis Sie
  **Weiter** drücken, verbindet sich kein Agent.
- Mit „Prüfen, ob alles funktioniert“ (oder `--test` in der Befehlszeile)
  prüft sie Linux, Dateien, Befehle, Webserver, Internet, erlaubte
  und nicht erlaubte Adressen, den normalen Browser und die Verbindung des Agenten. Bei Fehlern sagt sie, was
  zu tun ist, und bietet einen Text für KI ohne Namen, Geheimnisse und Dateiinhalte an.
- Sie läuft als Symbol neben der Uhr weiter, auch wenn Sie das Fenster schließen.

<a id="guarantees"></a>

## Worauf Sie sich verlassen können

- **Der Agent erreicht über die App nur Projekte, die Sie ihm erlauben.** Ohne
  Erlaubnis erfährt er nur ihre Namen. Ein Pfad außerhalb des Projektordners endet mit einem Fehler,
  auch wenn er über eine Verknüpfung auf einen anderen Ordner führt.
- **Befehle laufen getrennt.** Linux hat keine Netzwerkkarte und sieht von den Dateien des Computers
  nur die, die die App ihm gibt: Ordner erlaubter Projekte, in denen der Agent
  gerade arbeitet.
  Lässt sich die Trennung nicht sicherstellen, startet Linux nicht. Auch das Add-on Browser
  läuft nur in Linux, im Netz des Projekts und unter einem eigenen Benutzer, nie direkt auf
  dem Computer.
- **Befehle erreichen nur erlaubte Adressen.** Ohne Nachfrage nur Pakete für
  Python und für Debian. Jede weitere Adresse erlauben Sie, und zwar für ein
  Projekt: Domain, Protokoll (z. B. `https` oder `ssh`) und Port. Der Agent kann darum
  bitten; erlauben kann sie nur ein Mensch im App-Fenster. Ins lokale Netz
  und auf diesen Computer kommen Befehle nicht, außer Sie geben eine Adresse im lokalen Netz
  selbst mit genauem Namen ein.
- **Der Agent ändert keine Dateien, nach denen Programme am Computer selbst Befehle
  ausführen.** Das sind Einstellungen von Agenten und Editoren und ein Teil der Git-Einstellungen. Lesen
  darf er sie. Die Übersicht steht in der [MCP-Schnittstelle](mcp-interface.md).
- **Geheimnisse erhält der Agent nicht über die App,** aber seine Befehle bekommen sie,
  daher kann der Agent sie absichtlich anders ausgeben (z. B. in eine Datei).
  Speichern Sie nur Daten mit begrenzten Rechten, die sich leicht widerrufen lassen.
- **Die App schreibt nicht in die Einstellungen von Claude oder Codex.**
- **Verbinden dürfen sich nur Programme, die Sie auf diesem Computer unter
  Ihrem Konto gestartet haben.** Aus dem Internet, dem lokalen Netz oder einem anderen Konto geht es nicht.

<a id="not-working-yet"></a>

## Was noch nicht funktioniert

Diese Teile sind geplant, in dieser Version **funktionieren sie aber noch nicht**:

- Version für Ubuntu: vorbereitet, aber auf einem echten Computer noch nicht getestet.

<a id="not-guaranteed"></a>

## Was sie nicht tut und nicht garantiert

- **Sie überwacht den Agenten nicht außerhalb von sich.** Claude und Codex können Dateien lesen und
  Befehle auch auf eigenem Weg ausführen. Was sie dürfen, stellen Sie direkt im Agenten ein.
  Dasselbe gilt für weitere Erweiterungen und MCP-Server, die Sie dem Agenten hinzufügen.
- **Sie überwacht nicht, was der Agent ins Projekt schreibt.** Im Projekt darf er Dateien ändern
  und löschen, und die App sichert sie nicht. Sichern Sie wichtige Ordner oder nutzen Sie Git.
- **Sie haftet nicht für Dateien, die Sie selbst starten oder öffnen.** Ein vom Agenten
  erstelltes oder anderswo geladenes Programm läuft nach dem Start unter Windows ohne Schutz.
- **Sie prüft nicht, ob die Arbeit des Agenten stimmt.** Sehen Sie das Ergebnis immer durch.
- Sie funktioniert nicht auf Macs mit Intel-Prozessor, und das ist nicht geplant.
- Die Pakete für Windows, Mac und Linux sind nicht digital signiert, das System zeigt
  keinen verifizierten Herausgeber.

<a id="responsibility"></a>

### Wer wofür verantwortlich ist

Die App wahrt die oben beschriebenen Grenzen, wenn Sie sie nach Anleitung nutzen. Für die Folgen
eigener Entscheidungen sind Sie verantwortlich: etwa wenn Sie dem Agenten Arbeit
außerhalb der App erlauben, ihm weitere Erweiterungen geben, mit fremdem Code arbeiten oder starten, was
der Agent erstellt hat.
