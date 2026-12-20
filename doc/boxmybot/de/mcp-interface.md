# MCP-Schnittstelle

Vollständige Beschreibung dessen, was die App dem Agenten über MCP anbietet. Die Werkzeuge nutzt der Agent
selbst, Sie sagen ihm nur, was Sie tun möchten. Die Beschreibung hilft Kursleitenden und allen, die
verstehen wollen, was der Agent tut.

Die App bietet nur **Werkzeuge** (tools). Die zwei weiteren Angebotsarten, die MCP kennt,
hat sie nicht: keine **resources** (Ressourcen) und keine **prompts** (vorbereitete Anweisungen). Beim
Verbinden sendet sie dem Agenten zusätzlich Arbeitsregeln, die dieses Dokument zusammenfassen.

<a id="common-rules"></a>

## Gemeinsame Regeln

**Projektanfrage und Token.** Der Agent arbeitet nur in Projekten, die ihm
im App-Fenster erlaubt wurden. Zu Beginn des Chats bittet er mit dem Werkzeug
`request_project` um ein Projekt und erhält nach der Erlaubnis einen **Token** (Text, der mit `bmb_` beginnt).
Jeder Aufruf außer `list_projects` und `request_project` hat den Pflichtparameter
`token`; ein Token gilt nur für sein Projekt. Der Agent merkt sich den Token für jedes
Projekt getrennt, die App merkt sich zwischen Aufrufen kein gewähltes Projekt.
Ein Token verfällt, wenn die Erlaubnis im Fenster entfernt wird oder wenn
7 Tage nichts damit geschieht. Dann liefert ein Aufruf `project_access_required`, und der Agent
fragt erneut.

**Arbeit angehalten.** Die Antwort `user_stopped` bedeutet, dass in der App
alle Arbeit angehalten wurde. Der Agent wiederholt den Aufruf nicht und wartet.

**Pfade.** Die Dateiwerkzeuge arbeiten nur im Projektordner. Pfade werden
von dort aus geschrieben, z. B. `obrazky/logo.png`. Denselben Ort bezeichnet auch
`~/project/obrazky/logo.png`. `read_file` liest zusätzlich temporäre Dateien
aus `~/tmp/`. Alles andere endet mit einem Fehler.

**Orte in Linux.** Befehle sehen mehr Orte als die Dateiwerkzeuge:

| Ort | Wofür | Dauerhaft |
|---|---|---|
| `~/project` | Projektordner, dieselben Dateien wie unter Windows | ja, gehört Ihnen |
| `~` (Home des Projekts) | Werkzeuge und Python-Umgebung, vereinbarter Ort ist `~/venv` | übersteht Neustarts, kann aber verschwinden |
| `~/tmp` | temporäre Dateien, vollständige Befehlsausgaben in `~/tmp/output/`; liegt im Linux-Speicher, höchstens 1 GB pro Projekt | nein, verschwindet beim Ausschalten von Linux |

Hat die App das Home des Projekts leer neu angelegt (z. B. nach dem Löschen),
trägt die Antwort `home_recreated: true` mit Hinweis. Der Agent soll die Umgebung
(`~/venv`, Pakete) neu installieren. Das Kennzeichen verschwindet nach dem ersten erfolgreichen
`run_command`.

**Schreibgeschützte Dateien.** Manche Dateien im Projekt liest der Agent, ändert sie aber
nicht, weil Programme am Computer danach selbst Befehle ausführen:
`.claude`, `.mcp.json`, `.codex`, `.agents`, `.vscode`, `.idea`,
`.devcontainer` und in Git `hooks`, `config`, `config.worktree` und `commondir`.
Dasselbe gilt für Befehle in Linux. Ändern können nur Sie sie, außerhalb der App.

**Antwortlänge.** Eine Textantwort hat höchstens 20 000 Zeichen. Längere kürzt die App,
fügt `"truncated": true` hinzu und sagt in `how_to_continue`, wie der Rest zu holen ist.

**Zeit.** Ein Befehl darf höchstens 200 Sekunden dauern, ohne Angabe 120. Längere Arbeit gehört
in den Hintergrund.

**Linux-Start.** Linux startet erst mit dem ersten Befehl. Ein Aufruf wartet auf den Start
höchstens 30 Sekunden und wird dann gleich ausgeführt. Dauert der Start länger (typisch beim ersten Mal nach der
Installation, wenn der Virenschutz Dateien prüft), erhält der Agent eine Antwort, die
**kein Fehler** ist, und wiederholt den Aufruf sofort:

```json
{"status": "linux_starting", "message": "Linux is still starting, this is not an error. Call the same tool again right away and keep retrying for at least 2 minutes."}
```

Der Aufruf wurde dabei nicht ausgeführt; ein wiederholter wartet erneut bis zu 30 Sekunden. So antworten die Werkzeuge für Befehle und das Lesen
aus `~/tmp`. Die Werkzeuge für Projektdateien brauchen Linux nicht und antworten sofort.

**Bestätigung durch Sie.** Die App fragt Sie in dieser Version nichts. Fragen kann
der Agent selbst, ob er ein Werkzeug nutzen darf.

**Gleichzeitigkeit.** Mehrere Agenten können zugleich arbeiten. Zwei Änderungen derselben Datei führt die App
nacheinander aus.

**Form der Antwort.** Eine Antwort besteht aus einem oder mehreren Texten. Die Beispiele unten zeigen sie
untereinander. Ein Fehler ist eine Antwort mit dem Kennzeichen `isError` und englischer Erklärung.

<a id="common-errors"></a>

## Gemeinsame Fehler

| Fehler | Ursache und nächster Schritt |
|---|---|
| `project_access_required: …` | Token fehlt, ist fremd, entfernt oder abgelaufen; erneut mit `request_project` fragen |
| `the folder of project … was not found …` | Ordner eines erlaubten Projekts ist verschwunden; im Fenster mit einem anderen Ordner verbinden |
| `the folder for projects is not chosen yet …` | im App-Fenster ist noch kein Ordner gewählt; im Fenster wählen |
| `the projects folder is not available: …` | Ordner für Projekte verschwunden oder nicht zugänglich; im Fenster beheben |
| `the project folder cannot be opened: …` | Projektordner nicht zugänglich; Berechtigungen prüfen |
| `project folder not found: …` | Projektordner verschwunden; zurücklegen |
| `"…" is outside the project folder …`, `the path leads outside the project folder` | Pfad führt aus dem Projekt; Pfad ab dem Projektordner verwenden |
| `invalid name "…": …` | Name, den Windows nicht erlaubt, z. B. mit Doppelpunkt; anderen wählen |
| `"…" already exists and differs only in letter case …` | gleicher Name mit anderer Groß-/Kleinschreibung existiert; diesen verwenden |
| `"…" is protected: …` | schreibgeschützte Datei (siehe oben); nur im Fenster bzw. außerhalb der App änderbar |
| `too many links in the path` | Verknüpfungen im Ordner führen im Kreis; echten Pfad verwenden |
| `the file is used by another program` | Datei ist in einem anderen Programm offen; schließen und wiederholen |
| `failed to deserialize parameters: …` | Pflichtparameter fehlt oder unbekannter Parameter zu viel; Aufruf korrigieren |
| `Linux cannot run: …` | Linux startete nicht, die Meldung nennt den Grund; der nächste Aufruf versucht es erneut |
| `Linux ended unexpectedly …` | Linux ist abgestürzt; Aufruf wiederholen, das startet es neu |
| `too many projects run commands at once …` | Befehle laufen in zu vielen Projekten (höchstens 30); einige stoppen |
| `BoxMyBot läuft nicht …` | App starten |
| `Verbindung zu BoxMyBot unterbrochen …` | Aufruf kann ausgeführt worden sein; zuerst Ergebnis prüfen |
| `Werkzeug fehlgeschlagen wegen eines Fehlers in der App.` | Fehler der App; an NašeApka melden |

Existiert eine Datei nicht oder fehlt der Zugriff, erhält der Agent eine Systemmeldung,
z. B. `No such file or directory (os error 2)`. Unter Windows lautet sie anders.

<a id="list-projects"></a>

## list_projects

Listet die Namen aller Projekte auf und bei jedem, ob der Agent dafür eine Erlaubnis hat.

Parameter: keine.

**Liefert:** `{"projects": [{"access": true, "name": "web"}, …]}`. Gibt es kein
Projekt, einen Satz mit dem Rat, um ein neues zu bitten.

**Fehler:** gemeinsame Fehler zum Ordner für Projekte.

**Einschränkungen:** Ein Projekt ist nur ein Ordner direkt im Ordner für Projekte. Dateien
und Verknüpfungen auf andere Ordner werden nicht aufgelistet. Ohne Erlaubnis erfährt der Agent über Projekte
nichts außer den Namen.

<a id="request-project"></a>

## request_project

Bittet um Zugriff auf ein Projekt, mit `create: true` um das Anlegen eines neuen.
Die Anfrage erscheint im App-Fenster mit der Begründung des Agenten, dort wird Erlauben
oder Ablehnen gewählt. Der Aufruf wartet höchstens 60 s auf die Entscheidung.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `name` | Text | ja | Projektname |
| `create` | ja/nein | nein | `true` legt ein neues Projekt an; Standard `false` |
| `template` | Text | nein | `id` einer Vorlage aus `list_templates` für das neue Projekt (nur mit `create: true`) |
| `reason` | Text | nein | warum der Agent das Projekt braucht, für den Menschen; höchstens 500 Zeichen |

**Liefert:** `{"status": "granted", "project": "web", "token": "bmb_…", …}` nach
Erlaubnis; `{"status": "denied", …}` nach Ablehnung; `{"status": "pending",
"request_id": 1, …}`, wenn noch nicht entschieden ist. Dann bittet der Agent,
ins Fenster zu schauen, und ruft das Werkzeug erneut mit denselben
Parametern auf; damit knüpft er an dieselbe Anfrage an.

**Fehler:** `unknown project "…"; …see list_projects` — Projekt existiert nicht.
`project "…" already exists; …` — mit `create: true` für einen bestehenden Namen.
`invalid name "…": …` — Windows erlaubt den Namen nicht. `unknown template "…"` —
Vorlage ist nicht hinzugefügt; `template needs create: true`.

**Einschränkungen:** Der Ordner eines neuen Projekts entsteht erst nach der Erlaubnis. Ein Projekt aus einer Vorlage
erhält Dateien und Lizenz der Vorlage, Git und einen ersten gespeicherten Stand; Einstellungen aus der
Vorlage gelten erst nach Bestätigung im Fenster (`get_environment` zeigt
`settings_pending`). Nach einer Ablehnung
lehnt die App weitere Anfragen desselben Agenten zum selben Projekt 10 Minuten lang ohne
Rückfrage ab. Groß-/Kleinschreibung im Namen spielt keine Rolle.

<a id="list-directory"></a>

## list_directory

Listet den Inhalt eines Ordners auf.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `path` | Text | nein | Ordner; ohne Angabe der Projektordner |

**Liefert:** Zeilen mit Art (`file` Datei, `dir` Ordner, `link` Verknüpfung),
Größe in Bytes, Zeit der letzten Änderung (UTC) und Name, durch Tabulator getrennt.
Danach die Zahl der Einträge `{"total": …}`.

**Fehler:** gemeinsame; ein nicht existierender Ordner liefert eine Systemmeldung.

**Einschränkungen:** listet keine Inhalte von Unterordnern. Ab 20 000 Zeichen wird die Liste gekürzt,
und der Agent soll `find_files` nutzen.

<a id="read-file"></a>

## read_file

Liest eine Datei, einen Teil ihrer Zeilen oder nur ihr Ende.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `path` | Text | ja | Datei im Projekt oder `~/tmp/…` |
| `start_line` | Zahl | nein | erste Zeile, gezählt ab 1 |
| `end_line` | Zahl | nein | letzte Zeile einschließlich |
| `tail_lines` | Zahl | nein | nur so viele letzte Zeilen; nicht kombinierbar mit `start_line` oder `end_line` |

**Liefert:** den Text und danach die Nummer der ersten gelieferten Zeile und die Zeilenzahl der Datei,
z. B. `{"first_line": 1, "total_lines": 5}`. PNG- und JPEG-Bilder bis 5 MB liefert es
als Bild. Bei anderen Dateien nur Art und Größe, z. B.
`binary file, 1024 bytes`.

**Fehler:** `tail_lines cannot be combined …`, `start_line starts at 1`,
`end_line must not be before start_line` — Zeilennummern korrigieren. Sonst gemeinsame.

**Einschränkungen:** Text muss UTF-8 sein, andere Dateien gelten als binär.
Längerer Text wird zeilenweise gekürzt. Aus `~/tmp` werden höchstens die ersten 20 MB
einer Datei gelesen.

<a id="write-file"></a>

## write_file

Erstellt eine Datei oder ersetzt ihren ganzen Inhalt. Fehlende Ordner legt es an.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `path` | Text | ja | Datei im Projekt |
| `content` | Text | ja | ganzer neuer Inhalt |

**Liefert:** `Written … bytes.`

**Fehler:** gemeinsame, vor allem geschützte Datei, ungültiger Name und Datei, die
ein anderes Programm geöffnet hat.

**Einschränkungen:** Der bisherige Inhalt wird überschrieben, die App sichert ihn nicht. Es schreibt nur Text
und nur ins Projekt, nicht nach `~/tmp`. Die Datei wird auf einmal ausgetauscht, bleibt also nicht
halb geschrieben.

<a id="edit-file"></a>

## edit_file

Ersetzt in einer Datei einen Textabschnitt durch einen anderen.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `path` | Text | ja | Datei im Projekt |
| `old_text` | Text | ja | genauer Text, der genau einmal in der Datei vorkommt |
| `new_text` | Text | ja | Ersatztext |

**Liefert:** `Edited.`

**Fehler:** `old_text was not found …` — Abschnitt nicht in der Datei, Datei erneut
lesen. `old_text occurs … times …` — Abschnitt kommt mehrfach vor, umgebenden
Text ergänzen. `old_text must not be empty` und `the file is not UTF-8 text`. Bei jedem
Fehler bleibt die Datei unverändert.

**Einschränkungen:** nur Textdateien in UTF-8. Windows-Zeilenenden bleiben
erhalten.

<a id="search-text"></a>

## search_text

Findet Text in Projektdateien.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `pattern` | Text | ja | gesuchter Text |
| `regex` | ja/nein | nein | `true`: `pattern` ist ein regulärer Ausdruck; Standard `false` |
| `path` | Text | nein | nur in dieser Datei oder diesem Ordner suchen |
| `glob` | Text | nein | nur in Dateien nach Maske suchen, z. B. `*.html` |

**Liefert:** Zeilen der Form `soubor:řádek:text` und die Trefferzahl `{"total": …}`.

**Fehler:** `invalid regular expression: …`, `invalid file pattern: …` — Eingabe
korrigieren. Sonst gemeinsame.

**Einschränkungen:** unterscheidet Groß-/Kleinschreibung. Lässt den Ordner `.git`, Binärdateien,
nicht lesbare Dateien und Verknüpfungen aus. Von langen Zeilen liefert es die ersten
500 Zeichen.

<a id="find-files"></a>

## find_files

Findet Dateien nach einer Pfadmaske.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `pattern` | Text | ja | Maske; `*.html` sucht nur direkt im Ordner, `**/*.html` auch in Unterordnern |
| `path` | Text | nein | nur in diesem Ordner suchen |

**Liefert:** Pfade ab dem Projektordner, jeden in eigener Zeile, und die Trefferzahl
`{"total": …}`.

**Fehler:** `invalid file pattern: …` — Maske korrigieren. Sonst gemeinsame.

**Einschränkungen:** sucht Dateien, keine Ordner. Folgt keinen Verknüpfungen.

<a id="run-command"></a>

## run_command

Führt einen Befehl in Linux im Ordner `~/project` aus und wartet auf sein Ende.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `command` | Text | ja | Befehl für bash |
| `timeout_seconds` | Zahl | nein | längste Laufzeit in Sekunden, 1 bis 200; Standard 120 |

**Liefert:** Rückgabecode und Laufzeit, z. B.
`{"duration_seconds": 0.9, "exit_code": 0}`, und getrennt die normale Ausgabe (`stdout`)
und die Fehlerausgabe (`stderr`), sofern nicht leer. Ein Rückgabecode ungleich 0
bedeutet, dass sich das gestartete Programm beschwert, nicht die App. Läuft die Zeit ab, hat die Antwort
`"timed_out": true` und die bisherige Ausgabe. Hat die App während des Befehls
eine Verbindung blockiert, hat die Antwort `blocked_connections` mit denselben Angaben wie
`list_blocked_connections` und einen Rat, wie um die Adresse zu bitten ist. Hat Linux den
Befehl wegen Speichermangels beendet, hat die Antwort `"out_of_memory": true` und den Rat,
Linux in den Einstellungen mehr Speicher zu geben.

Geheimnisse des Projekts erhält der Befehl als Umgebungsvariablen (z. B.
`$API_KEY`); jedes Vorkommen ihres Werts in der Ausgabe ist durch `***` ersetzt. Dasselbe
gilt für `start_background_command` und die in `~/tmp/output/` gespeicherte Ausgabe.

**Fehler:** `timeout_seconds must be 1 to 200 …`; `cannot read secrets of the
project: …`, wenn die Anmeldeinformationsverwaltung nicht lesbar ist; sonst gemeinsame Fehler zu Projekt
und Linux.

**Einschränkungen:**

- Internet nur zu erlaubten Adressen (Standard: Pakete für Python und Alpine),
- ohne Administratorrechte und ohne Möglichkeit, während des Laufs etwas abzufragen,
- nach Ablauf der Zeit endet der Befehl mit allem, was er gestartet hat,
- von langer Ausgabe kommen Anfang und Ende; die ganze, höchstens 10 MB, liegt in einer Datei
  in `~/tmp/output/`, den Pfad nennt die Antwort,
- der Befehl kann Projektdateien ändern und löschen.

<a id="start-background-command"></a>

## start_background_command

Startet einen Befehl, der weiterläuft, während der Agent anderes tut.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `command` | Text | ja | Befehl für bash |

**Liefert:** die Kennung des Befehls, z. B. `{"command_id": "c1"}`.

**Fehler:** gemeinsame Fehler zu Projekt und Linux. Ein Fehler des Befehls selbst zeigt sich
erst in seiner Ausgabe.

**Einschränkungen:** läuft, bis er endet, der Agent ihn stoppt oder Linux ausgeht,
z. B. durch Beenden der App. Ohne Internet. Eine so gestartete Website sehen Sie in Ihrem
Browser erst nach `publish_server`.

<a id="read-background-output"></a>

## read_background_output

Liest die Ausgabe eines Hintergrundbefehls und sagt, ob er noch läuft.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `command_id` | Text | ja | Kennung aus `start_background_command` |
| `offset` | Zahl | nein | ab wo lesen: `next_offset` der letzten Antwort; Standard 0, also von Anfang |

**Liefert:** Status (`running` läuft, `ended` beendet), `next_offset` zum Weiterlesen,
nach dem Ende `exit_code` (`null`, wenn der Befehl beendet wurde) und die Ausgabe. Normale
und Fehlerausgabe sind zusammengeführt.

**Fehler:** `unknown command_id "…" …` — Kennung gehört nicht zu diesem Projekt oder
ist schon vergessen. `no background command runs: Linux is turned off …` — Linux wurde
inzwischen ausgeschaltet, Befehl neu starten.

**Einschränkungen:** Die App hält die letzten 5 MB Ausgabe; fehlt ein älterer Teil, hat die Antwort
`"older_part_lost": true`. Pro Projekt merkt sie sich höchstens 20 beendete
Befehle, nach dem Ausschalten von Linux keinen.

<a id="stop-background-command"></a>

## stop_background_command

Stoppt einen Hintergrundbefehl und alles, was er gestartet hat.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `command_id` | Text | ja | Kennung aus `start_background_command` |

**Liefert:** `Stopped.`, auch wenn der Befehl schon vorher endete.

**Fehler:** wie bei `read_background_output`.

**Einschränkungen:** stoppt nur Befehle desselben Projekts.

<a id="request-domain"></a>

## request_domain

Bittet um Erlaubnis einer Adresse für das Projekt. Erlauben kann sie nur ein Mensch
im App-Fenster.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `domain` | Text | ja | Domain, z. B. `registry.npmjs.org`; `*.example.com` nur bei `https` und `http` |
| `protocol` | Text | ja | `https`, `http`, `ssh` (auch SFTP), `ftps` oder `tcp` für andere Verbindungen |
| `port` | Zahl | nein | Port; Standard 443 für `https`, 80 `http`, 22 `ssh`, 21 `ftps`; bei `tcp` Pflicht |
| `reason` | Text | ja | warum das Projekt sie braucht, höchstens 500 Zeichen; erscheint als Text des Agenten |

**Liefert:** `{"status": "allowed"}`, `{"status": "denied"}` oder nach 45
Sekunden ohne Entscheidung `{"status": "pending"}` mit dem Rat, erneut mit
denselben Angaben aufzurufen. Eine bereits erlaubte Adresse liefert sofort `allowed`, ohne Rückfrage.

**Fehler:** ungültige Domain, Sternchen bei anderem Protokoll als `https` und `http`,
`tcp` ohne Port, fehlende oder zu lange Begründung; sonst Fehler zum Projekt.

**Einschränkungen:** Das Fenster zeigt Projekt, Adresse, Protokoll, Port und Begründung des Agenten.
Gehört die Adresse zu einer Gruppe (GitHub, npm), bietet es auch die ganze Gruppe an. Die Erlaubnis
gilt für das Projekt dauerhaft, bis Sie sie entfernen. Ein Neustart der App verwirft eine wartende
Anfrage. Adressen im lokalen Netz lassen sich so nicht erlauben.

<a id="list-blocked-connections"></a>

## list_blocked_connections

Listet Verbindungen des Projekts auf, die die App in den letzten 24 Stunden blockiert hat.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** die Liste `blocked_connections` mit Domain (oder Adresse), Port,
erkanntem Protokoll (`unknown`, wenn nicht erkennbar), Grund, dessen
Erklärung, Anzahl und Zeit des letzten Versuchs. Gründe: `not_allowed` (Domain
nicht erlaubt), `protocol_not_allowed` (nur für anderes Protokoll oder anderen
Port erlaubt), `local_network`, `this_computer` und `address_without_name`. Bei den letzten
drei hilft keine Anfrage.

**Fehler:** gemeinsame Fehler zum Projekt.

**Einschränkungen:** Eine blockierte Verbindung fragt nie nach; um Erlaubnis muss der Agent
selbst mit `request_domain` bitten.

<a id="publish-server"></a>

## publish_server

Gibt einen Server, der im Projekt in Linux läuft, auf diesem Computer frei. Liefert
die Adresse, die Sie im Browser öffnen, oder der Agent öffnet sie im eingebauten
Browser seiner App.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `port` | Zahl | ja | Port, auf dem der Server in Linux lauscht |

**Liefert:** Adresse und Portnummer auf diesem Computer, z. B.
`{"port": 6020, "url": "http://localhost:6020/"}`. Ist die feste Nummer des Projekts
gerade von einem anderen Programm belegt, ist die Adresse vorübergehend und die Antwort hat
`"temporary": true` mit Erklärung.

**Fehler:** `nothing listens on port … in the project …` — auf dem Port lauscht
nichts, der Server muss zuerst gestartet werden. Sonst gemeinsame Fehler.

**Einschränkungen:** Die Adresse ist nur von diesem Computer erreichbar, nicht von anderen Geräten
im Netz. Jedes Projekt hat eine feste Nummer ab 6020, gleich auch nach Neustart
und Update der App; ein weiterer gleichzeitiger Server des Projekts erhält die nächste Nummer.
Die Freigabe endet, wenn der Server nicht mehr lauscht oder Linux ausgeht; dann
gibt der Agent ihn erneut frei, und die Adresse bleibt gleich. Die App öffnet nie selbst
einen Browser.

<a id="take-screenshot"></a>

## take_screenshot

Öffnet eine Seite des Projektservers in einem Browser ohne Fenster und speichert ein PNG-Bild in
`~/tmp/screenshots/`.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `port` | Zahl | ja | Port des Projektservers in Linux |
| `path` | Text | nein | Pfad der Seite, Standard `/` |
| `device` | Text | nein | `desktop` (1280 × 800, Standard) oder `mobile` (390 × 844, Dichte 3, Touch, mobiler Browser) |
| `width` | Zahl | nein | Seitenbreite in CSS-Pixeln, 320–3840; überschreibt `device` |
| `height` | Zahl | nein | Seitenhöhe in CSS-Pixeln, 240–2160; überschreibt `device` |
| `full_page` | ja/nein | nein | ganze Seitenlänge, höchstens 16 000 px |

**Liefert:** Pfad zum Bild, Breite und Höhe in Pixeln. Das Bild sieht sich der Agent
mit `read_file` an. Lud die Seite nach 30 s noch, hat die Antwort
`still_loading`. Längere Seiten werden beschnitten, mit Angabe `cut_at_px`. Blockierte Verbindungen
stehen in `blocked_connections`.

**Fehler:** unzulässige Werte für `device`, `width`, `height` und `path`; gemeinsame
Fehler zu Projekt und Linux. Läuft kein Server, hat die Antwort `navigation_error`.

**Einschränkungen:** Die Seite erreicht nur Server dieses Projekts (Adresse
`localhost`) und für das Projekt erlaubte Domains; anderes Projekt, anderer Port des Computers,
lokale Dateien und Downloads gehen nicht. Für jeden Aufruf startet ein neuer Browser
mit leerem Profil und endet nach dem Ergebnis. Gleichzeitige Aufrufe warten aufeinander.

<a id="get-page-status"></a>

## get_page_status

Öffnet eine Seite des Projektservers in einem Browser ohne Fenster und beschreibt, was darauf
geschah. Macht kein Bild.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `port` | Zahl | ja | Port des Projektservers in Linux |
| `path` | Text | nein | Pfad der Seite, Standard `/` |
| `device` | Text | nein | `desktop` (Standard) oder `mobile` |
| `width` | Zahl | nein | Seitenbreite; überschreibt `device` |
| `height` | Zahl | nein | Seitenhöhe; überschreibt `device` |

**Liefert:** HTTP-Status, Titel, Fehler und Warnungen der Konsole, unbehandelte Ausnahmen
und abgelehnte Promises mit Quelle und Zeile, fehlgeschlagene Anfragen
(`failed_requests`) und blockierte Verbindungen (`blocked_connections`).

**Fehler:** wie bei `take_screenshot`.

**Einschränkungen:** wie bei `take_screenshot`.

<a id="init-git"></a>

## init_git

Legt im Projekt Git an, damit sich Versionen von Dateien speichern lassen.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** `created` oder `already_exists`, wenn das Projekt schon Git hat. Dann ändert sich
nichts.

**Fehler:** gemeinsame.

**Einschränkungen:** speichert keine Version und sendet nichts, die Version speichert der Agent mit
`git commit`. Legt den Branch `main` und die Datei `.gitignore` an, falls sie fehlt. Diese
lässt Passwörter, Schlüssel, geladene Pakete und temporäre Dateien aus Versionen heraus. Der Befehl
`git init` im Projekt schlägt fehl, daher gibt es dieses Werkzeug.

<a id="enable-backup"></a>

## enable_backup

Schaltet die Sicherung des Projekts in ein neues privates Repository auf dem GitHub der Nutzenden ein.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** `enabled` oder `already_enabled`, wenn die Sicherung schon läuft. Dann ändert sich
nichts. Hat das Projekt ein eigenes Git oder wurde die Sicherung im Fenster ausgeschaltet, wird
im Fenster entschieden: Das Werkzeug wartet höchstens 45 s und liefert `enabled`, `denied` oder
`pending` mit dem Rat, später erneut aufzurufen (die Anfrage im Fenster bleibt).

**Fehler:** GitHub ist nicht verbunden (Verbindung im Fenster Sicherung auf
GitHub); Fehler von GitHub. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** braucht Linux. Hat das Projekt kein Git, legt es Git mit Branch `main`
und Standard-`.gitignore` an, speichert den ersten Stand und sendet ihn. Jeder weitere `git push`
des Projekts geht in die Sicherung; Umschreiben der Historie, Löschen von Branches und Ändern von Tags werden
abgelehnt. Der GitHub-Token ist nie in Linux.

<a id="get-environment"></a>

## get_environment

Beschreibt die Umgebung des Projekts. Wartet nicht auf den Linux-Start.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** Pfade (`paths`: Projekt, Home, `~/tmp`) und was davon dauerhaft ist;
Python-Version (`python`) oder `not_known_yet`, wenn Linux nicht läuft; erlaubte
Domains (`allowed_domains`: Standard, Ausnahmen des Projekts, Gruppen); Namen der Geheimnisse
(`secret_names`, nie Werte); nachinstallierte Pakete
(`installed_packages`); vorinstallierte Werkzeuge des Images mit Version und Beschreibung
(`tools`); laufende Hintergrundbefehle; freigegebene Server;
Sicherungsstatus; `home_recreated`, wenn das Home leer neu angelegt wurde.

**Fehler:** gemeinsame Fehler zum Projekt.

**Einschränkungen:** Der Sicherungsstatus (`backup`) nennt, ob sie an ist, das Repository,
das Remote-Repository in Git, die Zeit des letzten Sendens und ob sie im Fenster ausgeschaltet wurde.

<a id="install-package"></a>

## install_package

Installiert ein Systempaket von Alpine Linux (z. B. `ffmpeg`)
aus dem offiziellen Repository. Das Paket ist für alle Projekte gemeinsam.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `name` | Text | ja | Paketname: Kleinbuchstaben, Ziffern und `+ _ . -` |

**Liefert:** `{"installed": "ffmpeg"}`; ein bereits installiertes Paket ist ebenfalls
ein Erfolg.

**Fehler:** Namen mit Option, Adresse oder anderen Zeichen lehnt es ab; `Linux refused
…`, wenn das Paket nicht existiert. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Nach einem Linux-Update werden nachinstallierte Pakete beim Start
im Hintergrund neu installiert; was misslingt, wird beim nächsten Start erneut versucht.

<a id="get-git-status"></a>

## get_git_status

Sagt, in welchem Zustand Änderungen und Versionen des Projekts sind.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** Ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** Ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** liest nur; braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="start-change"></a>

## start_change

Legt eine Änderung an (Branch `change/<datum>-<název>`) und wechselt hinein. Eine laufende Änderung wird vorher gespeichert und zurückgestellt, ungespeicherte Bearbeitungen des Hauptzweigs gehen in die neue Änderung über.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `name` | Text | ja | verständlicher Name der Änderung |

**Liefert:** `{"started": "change/…"}` und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** Ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="save-state"></a>

## save_state

Speichert den Stand der laufenden Änderung (alle Bearbeitungen) mit verständlicher Beschreibung.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `message` | Text | ja | was der Stand enthält |
| `change_name` | Text | nein | ist keine Änderung in Arbeit, wird sie zuerst angelegt |

**Liefert:** `{"saved": true}` oder `false` mit Grund, wenn nichts zu speichern war; und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** ohne laufende Änderung und ohne `change_name` ein Fehler mit dem Rat, eine Änderung anzulegen; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="show-diff"></a>

## show_diff

Zeigt Unterschiede zum Hauptzweig oder zu einem angegebenen gespeicherten Stand bzw. einer Version. Ungespeicherte Bearbeitungen stehen getrennt.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `against` | Text | nein | gespeicherter Stand (Commit), `main` oder `v<N>` |
| `include_content` | ja/nein | nein | auch Inhalt der Unterschiede, nicht nur Dateien |

**Liefert:** Dateilisten mit Zahl hinzugefügter und entfernter Zeilen (`saved_differences`, `unsaved_differences`, `new_unsaved_files`), optional `content`; und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** Ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** langer Inhalt wird nach der Antwortlänge gekürzt; Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="postpone-change"></a>

## postpone_change

Speichert die laufende Änderung und wechselt in den Hauptzweig.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** Ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** ohne laufende Änderung ein Fehler; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="resume-change"></a>

## resume_change

Speichert und stellt die laufende Änderung zurück und wechselt in die gewählte zurückgestellte.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `change` | Text | ja | Name oder Branch der Änderung aus `get_git_status` |

**Liefert:** Ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** unbekannte Änderung; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="accept-change"></a>

## accept_change

Speichert die laufende Änderung und nimmt sie in den Hauptzweig an (Zusammenführung mit der Nachricht `Accept change: <název>`).

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** Ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist. Bei Konflikt `accepted: false`, `conflict_files` und das Vorgehen; Hauptzweig und Änderung bleiben unverändert.

**Fehler:** ohne laufende Änderung ein Fehler; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="discard-change"></a>

## discard_change

Verwirft eine Änderung. Ihre gespeicherten Stände bleiben in der Historie im Branch `discarded/<název>`.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `change` | Text | ja | Name oder Branch der Änderung |

**Liefert:** `discarded` und `kept_in`; und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** unbekannte Änderung; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="restore-state"></a>

## restore_state

Setzt die Projektdateien auf einen gespeicherten Stand, den Hauptzweig oder eine Version zurück, als neuen gespeicherten Stand; die Historie wird nicht umgeschrieben, die Rückkehr lässt sich rückgängig machen.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `target` | Text | ja | gespeicherter Stand (Commit), `main` oder `v<N>` |

**Liefert:** `restored_to`, ggf. `protected_files_unchanged` mit Dateien, die sich nicht geändert haben, weil sie geschützt sind; und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** unbekanntes Ziel; ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** In `.gitignore` ausgelassene und geschützte Dateien ändern sich nicht; braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="create-version"></a>

## create_version

Erstellt eine Version: den Tag `v<N>` auf dem letzten Stand des Hauptzweigs. Der Agent ruft das nur auf Anweisung auf.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |

**Liefert:** `{"created": "v3"}` oder `false` mit Grund, wenn der letzte Stand schon eine Version ist; und ergebnis des Vorgangs und `project_git_status`: Hauptzweig, laufende Änderung (Name, Branch, Datum, Zahl gespeicherter Stände), zurückgestellte Änderungen, Zahl ungespeicherter Dateien und nicht gesendeter Stände, letzte Version, ob es im Hauptzweig angenommene Änderungen ohne Version gibt, und `next_steps` mit Empfehlung, was als Nächstes zu tun ist.

**Fehler:** Ein Projekt ohne Git wird mit dem Rat abgelehnt, `init_git` aufzurufen; eine laufende Zusammenführung oder ein abgekoppelter `HEAD` wird mit Beschreibung abgelehnt, wie sie abzuschließen sind. Sonst gemeinsame Fehler zu Projekt und Linux.

**Einschränkungen:** Braucht Linux; das Datum im Änderungsnamen folgt der Linux-Zeit (UTC). An GitHub wird nichts von selbst gesendet; bei eingeschalteter Sicherung sendet der Agent die Stände mit `git push`.

<a id="remote-list"></a>

## remote_list

Listet Dateien auf dem entfernten Server des Projekts auf.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `server` | Text | ja | Name des entfernten Servers des Projekts |
| `path` | Text | nein | Ordner relativ zum Serverordner; leer ist der Serverordner |
| `recursive` | ja/nein | nein | alle Dateien darunter mit Pfaden |

**Liefert:** Projekt, Server, Ordner auf dem Server (`remote_dir`) und lokalen Ordner (`local_dir`) und `entries` mit Name, Typ, Größe und Änderungszeit.

**Fehler:** `unknown_server`, wenn das Projekt keinen Server dieses Namens hat (Server anderer Projekte gehen nicht); Server, der auf Bestätigung wartet; `unknown_host_key` mit Fingerabdruck, den nur ein Mensch im Fenster bestätigt; Server nicht erreichbar, Anmeldung abgelehnt, ungültiges FTPS-Zertifikat; Pfad außerhalb des Server- oder Projektordners; unzureichende Rechte auf dem Server. Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** Die Übertragung führt die App außerhalb von Linux direkt über das Netz des Computers aus; die Regeln für erlaubte Adressen in Linux gelten dafür nicht, den Umfang bestimmt nur der eingerichtete Server. Passwort und Schlüssel erhält der Agent nie.

<a id="remote-download"></a>

## remote_download

Lädt eine Datei vom entfernten Server in den Projektordner.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `server` | Text | ja | Name des entfernten Servers des Projekts |
| `remote_path` | Text | ja | Datei relativ zum Serverordner |
| `local_path` | Text | ja | Datei im Projektordner |

**Liefert:** Projekt, Server, Ordner auf dem Server (`remote_dir`) und lokalen Ordner (`local_dir`), Zahl der Dateien und Bytes.

**Fehler:** `unknown_server`, wenn das Projekt keinen Server dieses Namens hat (Server anderer Projekte gehen nicht); Server, der auf Bestätigung wartet; `unknown_host_key` mit Fingerabdruck, den nur ein Mensch im Fenster bestätigt; Server nicht erreichbar, Anmeldung abgelehnt, ungültiges FTPS-Zertifikat; Pfad außerhalb des Server- oder Projektordners; unzureichende Rechte auf dem Server. Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** geschützte Projektdateien lassen sich nicht schreiben; die Übertragung führt die App außerhalb von Linux direkt über das Netz des Computers aus; die Regeln für erlaubte Adressen in Linux gelten dafür nicht, den Umfang bestimmt nur der eingerichtete Server. Passwort und Schlüssel erhält der Agent nie.

<a id="remote-upload"></a>

## remote_upload

Lädt eine Projektdatei auf den entfernten Server hoch; eine bestehende Datei wird überschrieben.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `server` | Text | ja | Name des entfernten Servers des Projekts |
| `local_path` | Text | ja | Datei im Projektordner |
| `remote_path` | Text | ja | Datei relativ zum Serverordner |

**Liefert:** Projekt, Server, Ordner auf dem Server (`remote_dir`) und lokalen Ordner (`local_dir`), Zahl der Dateien und Bytes.

**Fehler:** `unknown_server`, wenn das Projekt keinen Server dieses Namens hat (Server anderer Projekte gehen nicht); Server, der auf Bestätigung wartet; `unknown_host_key` mit Fingerabdruck, den nur ein Mensch im Fenster bestätigt; Server nicht erreichbar, Anmeldung abgelehnt, ungültiges FTPS-Zertifikat; Pfad außerhalb des Server- oder Projektordners; unzureichende Rechte auf dem Server. Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** nur bei einem Server mit Recht zum Lesen und Hochladen; die Datei wird unter temporärem Namen hochgeladen und erst vollständig umbenannt; die Übertragung führt die App außerhalb von Linux direkt über das Netz des Computers aus; die Regeln für erlaubte Adressen in Linux gelten dafür nicht, den Umfang bestimmt nur der eingerichtete Server. Passwort und Schlüssel erhält der Agent nie.

<a id="remote-sync"></a>

## remote_sync

Gleicht einen Ordner auf dem Server mit dem Projektordner ab: lädt nur geänderte Dateien hoch (nach Größe und Änderungszeit).

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `server` | Text | ja | Name des entfernten Servers des Projekts |
| `local_dir` | Text | nein | Projektordner; leer ist das ganze Projekt |
| `version` | Text | nein | Version `v<N>` statt `local_dir`; der Projektordner ändert sich nicht, braucht Linux |
| `remote_dir` | Text | nein | Ordner relativ zum Serverordner |
| `delete` | ja/nein | nein | Dateien löschen, die die App früher hochgeladen hat und die lokal nicht mehr existieren |
| `dry_run` | ja/nein | nein | nur sagen, was passieren würde |

**Liefert:** Projekt, Server, Ordner auf dem Server (`remote_dir`) und lokalen Ordner (`local_dir`) und `result`: hochgeladene, Zahl übersprungener, gelöschte, nicht gelöschte fremde Dateien, Fehler und Bytes.

**Fehler:** `unknown_server`, wenn das Projekt keinen Server dieses Namens hat (Server anderer Projekte gehen nicht); Server, der auf Bestätigung wartet; `unknown_host_key` mit Fingerabdruck, den nur ein Mensch im Fenster bestätigt; Server nicht erreichbar, Anmeldung abgelehnt, ungültiges FTPS-Zertifikat; Pfad außerhalb des Server- oder Projektordners; unzureichende Rechte auf dem Server. Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** Dateien, die nicht die App hochgeladen hat, löscht es nie; Löschen nur bei einem Server, für den es erlaubt wurde; ein abgebrochener Abgleich wird beim nächsten Aufruf beendet; `local_dir` und `version` zusammen sind ein Fehler; bei `version` entscheidet bei gleicher Dateigröße der Inhalt; die Übertragung führt die App außerhalb von Linux direkt über das Netz des Computers aus; die Regeln für erlaubte Adressen in Linux gelten dafür nicht, den Umfang bestimmt nur der eingerichtete Server. Passwort und Schlüssel erhält der Agent nie.

<a id="remote-delete"></a>

## remote_delete

Löscht eine Datei auf dem entfernten Server.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `server` | Text | ja | Name des entfernten Servers des Projekts |
| `remote_path` | Text | ja | Datei relativ zum Serverordner |

**Liefert:** Projekt, Server, Ordner auf dem Server (`remote_dir`) und lokalen Ordner (`local_dir`) und `deleted: true`.

**Fehler:** `unknown_server`, wenn das Projekt keinen Server dieses Namens hat (Server anderer Projekte gehen nicht); Server, der auf Bestätigung wartet; `unknown_host_key` mit Fingerabdruck, den nur ein Mensch im Fenster bestätigt; Server nicht erreichbar, Anmeldung abgelehnt, ungültiges FTPS-Zertifikat; Pfad außerhalb des Server- oder Projektordners; unzureichende Rechte auf dem Server. Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** nur bei einem Server, für den Löschen erlaubt wurde; die Übertragung führt die App außerhalb von Linux direkt über das Netz des Computers aus; die Regeln für erlaubte Adressen in Linux gelten dafür nicht, den Umfang bestimmt nur der eingerichtete Server. Passwort und Schlüssel erhält der Agent nie.

<a id="propose-remote-server"></a>

## propose_remote_server

Schlägt einen entfernten Server für das Projekt ohne Passwort vor. Im Fenster werden Passwort oder Schlüssel ergänzt und der Server bestätigt; bis dahin ist er nicht nutzbar.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | ja | Projekt-Token aus `request_project` |
| `name` | Text | ja | Name des Servers im Projekt |
| `protocol` | Text | ja | `sftp` oder `ftps` |
| `host` | Text | ja | Domain oder Adresse |
| `port` | Zahl | nein | Standard 22 (SFTP), 21 (FTPS) |
| `username` | Text | ja | Benutzer auf dem Server |
| `auth` | Text | nein | `password` (Standard) oder `key` (nur SFTP) |
| `remote_dir` | Text | ja | absoluter Ordner auf dem Server, aus dem der Agent nicht herauskommt |
| `permission` | Text | nein | `read`, `read_write` (Standard), `read_write_delete` |

**Liefert:** `{"status": "pending"}` mit dem Rat, um Bestätigung zu bitten.

**Fehler:** ungültige Angaben (relativer Ordner, Schlüssel bei FTPS, leerer Name). Sonst gemeinsame Fehler zum Projekt.

**Einschränkungen:** Ein erneuter Vorschlag eines Servers gleichen Namens ändert ihn und erfordert eine neue Bestätigung.

<a id="list-templates"></a>

## list_templates

Listet Projektvorlagen auf, die im Fenster hinzugefügt wurden.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| – | | | |

**Liefert:** `templates` mit `id`, Name, Beschreibung und Version.

**Fehler:** keine besonderen.

**Einschränkungen:** Vorlagen werden nur im Fenster hinzugefügt; der Agent kann sie weder hinzufügen
noch ihrer Lizenz zustimmen.

<a id="get-template-prompt"></a>

## get_template_prompt

Liefert den Start-Prompt einer Vorlage und Anweisungen für den Agenten: nach dem Token eines Projekts aus der
Vorlage oder nach der `id` der Vorlage.

| Parameter | Typ | Pflicht | Bedeutung |
|---|---|---|---|
| `token` | Text | nein | Token eines Projekts aus einer Vorlage |
| `template` | Text | nein | `id` einer hinzugefügten Vorlage |

**Liefert:** `template`, `prompt` und den Hinweis, dass der Prompt keine Rechte
hinzufügt.

**Fehler:** Projekt entstand nicht aus einer Vorlage; Vorlage nicht mehr hinzugefügt; es fehlen
`token` und `template`, oder beide sind angegeben.

**Einschränkungen:** Der Prompt rät nur.

<a id="typical-tasks"></a>

## Typische Aufgaben

Die Beispiele stammen aus einem echten Lauf der App mit dem Projekt `web`. Beim Aufruf stehen Name
des Werkzeugs und Parameter, darunter die Antwort.

<a id="task-environment"></a>

### Umgebung ermitteln

Ein eigenes Werkzeug dafür gibt es noch nicht, der Agent fragt per Befehl.

```text
list_projects {}

{"projects":[{"access":false,"name":"web"}]}
```

```text
request_project {"name": "web", "reason": "Upravím úvodní stránku webu."}

{"how_to_use":"pass this token as `token` in every call for this project; …","project":"web","status":"granted","token":"bmb_…"}
```

```text
run_command {"token": "bmb_…", "command": "python3 --version; uv --version; git --version"}

{"duration_seconds": 1.3, "exit_code": 0}
stdout:
Python 3.14.11
uv 0.13.10 (x86_64-alpine-linux-musl)
git version 2.56.1
```

Beim ersten Befehl kommt die Antwort erst nach dem Linux-Start, meist nach 10 bis 25 Sekunden.

<a id="task-edit-file"></a>

### Datei lesen und bearbeiten

```text
read_file {"token": "bmb_…", "path": "index.html"}

<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
{"first_line": 1, "total_lines": 5}
```

```text
edit_file {"token": "bmb_…", "path": "index.html",
           "old_text": "<h1>Vítejte</h1>", "new_text": "<h1>Vítejte v kavárně</h1>"}

Edited.
```

Ist der Abschnitt nicht in der Datei, ändert sich nichts, und der Agent erhält einen Fehler:

```text
old_text was not found, the file is unchanged; read the file and copy the exact text
```

<a id="task-python"></a>

### Python-Skript

Im Projekt liegt die Tabelle `ceny.csv`. Der Agent schreibt ein Skript und führt es aus:

```text
write_file {"token": "bmb_…", "path": "prumer.py",
            "content": "import csv\n\nwith open(\"ceny.csv\", encoding=\"utf-8\") as f:\n    ceny = [int(r[\"cena\"]) for r in csv.DictReader(f)]\nprint(\"Průměrná cena:\", sum(ceny) / len(ceny))\n"}

Written 163 bytes.
```

```text
run_command {"token": "bmb_…", "command": "python3 prumer.py"}

{"duration_seconds": 0.9, "exit_code": 0}
stdout:
Průměrná cena: 67.0
```

Ein Python-Paket wird ohne Rückfrage geladen, die PyPI-Adressen stehen in der Standardliste:

```text
run_command {"token": "bmb_…", "command": "uv venv ~/venv && uv pip install --python ~/venv requests"}
```

<a id="task-internet"></a>

### Internetzugriff anfragen

Ein Befehl, der eine nicht erlaubte Adresse braucht, endet mit einem Fehler, und die Antwort von
`run_command` hat `blocked_connections` mit Domain, Port, Protokoll und Grund.
Der Agent ruft dann `request_domain` mit Begründung auf. Im App-Fenster erscheint oben
eine Anfrage mit Erlauben und Ablehnen, dazu eine Systembenachrichtigung. Nach der
Erlaubnis wiederholt der Agent den Befehl.

<a id="task-web-server"></a>

### Webserver im Hintergrund

```text
start_background_command {"token": "bmb_…", "command": "python3 -u -m http.server 8000"}

{"command_id": "c1"}
```

```text
run_command {"token": "bmb_…", "command": "sleep 10; curl -s http://localhost:8000/"}

{"duration_seconds": 10.7, "exit_code": 0}
stdout:
<!doctype html>
<html lang="cs">
<title>Kavárna</title>
<h1>Vítejte</h1>
</html>
```

```text
read_background_output {"token": "bmb_…", "command_id": "c1"}

{"next_offset": 121, "status": "running"}
Serving HTTP on 0.0.0.0 port 8000 (http://0.0.0.0:8000/) ...
127.0.0.1 - - [11/Dec/2026 12:20:59] "GET / HTTP/1.1" 200 -
```

```text
stop_background_command {"token": "bmb_…", "command_id": "c1"}

Stopped.
```

Wie die Seite aussieht, ermittelt der Agent mit `take_screenshot`, Fehler darauf
mit `get_page_status`.

<a id="task-save-version"></a>

### Version speichern

```text
init_git {"token": "bmb_…"}

created
```

Name und E-Mail der Urheberschaft gibt der Agent direkt im Befehl an, sonst ist Autor
`BoxMyBot user`:

```text
run_command {"token": "bmb_…",
             "command": "git add -A && git -c user.name='Jana' -c user.email='jana@example.com' commit -q -m 'První verze webu' && git log --oneline"}

{"duration_seconds": 2.9, "exit_code": 0}
stdout:
a7ceae6 První verze webu
```

Ohne eingeschaltete Sicherung ist die Version nur im Projektordner gespeichert; mit Sicherung sendet der Agent sie mit `git push`.
