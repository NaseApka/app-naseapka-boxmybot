# Einschränkungen und bekannte Probleme

Funktionen, die es in dieser Version noch nicht gibt, nennt die
[Übersicht, was noch nicht funktioniert](capabilities.md#not-working-yet). Hier steht,
womit Sie bei dem rechnen müssen, was funktioniert.

<a id="security"></a>

## Sicherheit

- **Die App unterscheidet keine Programme unter Ihrem Konto.** Über sie erreicht
  jedes Programm die Projekte, das Sie am Computer unter Ihrem Konto starten. Programmen,
  denen Sie nicht vertrauen, verwehren Sie das, indem Sie sie nicht starten.
- **Erlaubte Projekte trennt in Linux nur das Linux-Benutzerkonto.**
  Nutzte ein Befehl einen Linux-Fehler und erhielte Administratorrechte, sähe er alle
  erlaubten Projekte und die Homes aller Projekte in Linux, auch nicht erlaubter. Projekte, die
  Sie dem Agenten nicht erlaubt haben, bekommt Linux nicht. An nichts anderes am Computer käme er.
- **Die App schützt Projektdateien nicht vor Änderungen.** Was der Agent überschreibt oder löscht,
  lässt sich in BoxMyBot nicht zurückholen, außer es ist in der Git-Historie. Legen Sie
  Kopien ins Projekt, keine einzigen Originale, und speichern Sie Arbeit in Versionen.

<a id="computer-and-installation"></a>

## Computer und Installation

- **Windows 10 nur mit erweiterten Sicherheitsupdates (ESU)
  und längstens bis 12. 10. 2027.** Ohne sie erhält Windows 10 keine
  Sicherheitskorrekturen.
- **Die Pakete für Windows, Mac und Linux sind nicht digital signiert.** Das System
  zeigt keinen verifizierten Herausgeber und kann bei der Installation warnen oder die App
  blockieren, unter Windows 11 vor allem Smart App Control. Das Vorgehen steht in der [Installation](installation.md#install-windows).
- **Das Installationsprogramm erkennt keinen Zweikernprozessor mit vier Threads.** So ein Computer
  erfüllt die Anforderungen nicht, aber es erscheint keine Warnung. Prüfen Sie die Kernzahl selbst.
- **Macs mit Intel-Prozessor und Systeme älter als macOS 15 werden nicht unterstützt.**
  Das System lehnt die App dort mit eigener Meldung ab.
- **Auf dem Mac sieht die App nicht, wenn der Start nach Anmeldung in den Systemeinstellungen verboten ist.**
  Der Schalter in den Einstellungen der App zeigt dann an, obwohl die App nach der
  Anmeldung nicht startet.
- **Auf dem Mac erkennt die App nicht, wenn die neue Version nach einem Update abstürzt.** Sie stellt
  die vorige Version nur wieder her, wenn Austausch oder Start sofort fehlschlagen. Stürzt
  die neue Version erst nach dem Start ab, installieren Sie die App neu mit dem Befehl aus der Anleitung.
- Verbieten Sie den Start der App im Task-Manager, zeigt das App-Fenster das nicht an.
- Der Ordner für Projekte darf nicht auf einem Netzlaufwerk liegen.

<a id="speed"></a>

## Geschwindigkeit

- **Befehle sind langsamer als direkt am Computer**, weil Linux
  in einem Software-Emulator läuft.
- **Das Schreiben vieler kleiner Dateien ins Projekt ist langsam**, Dutzende Millisekunden pro
  Datei. Der Agent soll heruntergeladene Pakete und Hilfsdateien im Home des
  Projekts halten, wo das nicht gilt.
- **Der erste Linux-Start nach der Installation kann länger dauern**, wenn der Virenschutz
  neue Dateien prüft.
- Linux schaltet sich nach 30 Minuten ohne Arbeit aus, der nächste Befehl wartet kurz auf den
  Start. Befehle im Hintergrund verhindern das Ausschalten.

<a id="agent-work"></a>

## Arbeit des Agenten

- **Befehle haben Internet nur zu erlaubten Adressen.** Ohne Nachfrage nur Pakete für
  Python (PyPI) und Alpine Linux. GitHub und npm müssen Sie erlauben. Eine Verbindung zu einer
  nicht erlaubten Adresse beendet die App sofort, und der Agent erfährt es samt Grund.
- **Adressen erlauben Sie im Projektdetail** (Klick auf das Projekt im Fenster), durch Bestätigen
  einer Anfrage des Agenten oder per Eintrag in `projects.yaml`. Protokoll, Port
  und blockierte Verbindungen zeigt nur der Fenstermodus Fortgeschritten (Einstellungen).
- **Eine Website aus Linux ist nur auf diesem Computer sichtbar.** Der Agent gibt sie unter
  `http://localhost:<číslo>/` frei; vom Telefon oder anderen Computern im Netz öffnet sie sich nicht.
  Die Freigabe endet, wenn Linux oder der Server ausgeht, der Agent gibt sie dann
  erneut unter derselben Adresse frei.
- **Im Projektordner lassen sich keine Verknüpfungen auf Dateien anlegen** (Symlinks). Der Agent
  nutzt eine Kopie. Eine bestehende Verknüpfung, die aus dem Projekt führt, lehnt die App ab.
- **Zwei Dateien, die sich nur in Groß-/Kleinschreibung unterscheiden, sind nicht möglich**, z. B.
  `Obrazek.png` und `obrazek.png`.
- **Der Befehl `git init` im Projekt schlägt fehl**, ebenso das Klonen eines fremden Repositorys
  hinein. Git legt ein Werkzeug der App an.
- **Autor gespeicherter Versionen ist `BoxMyBot user`,** bis der Agent beim Befehl Name
  und E-Mail angibt. Dauerhaft im Projekt einstellen lassen sie sich nicht.
- **Programme, die Dateiänderungen überwachen, bemerken eventuell keine neue, gelöschte oder
  umbenannte Datei**, wenn die Änderung unter Windows entstand. Der Agent soll sie dann
  neu starten. Geänderten Dateiinhalt bemerken sie binnen einer Sekunde.
- **Nach dem Ausschalten von Linux sind Befehle im Hintergrund und ihre Ausgabe vergessen.**
- Die längste Wartezeit auf einen Befehl ist 200 Sekunden. Längere Arbeit gehört in den Hintergrund.
- Einen umbenannten oder verschobenen Ordner erkennt die App binnen einer Minute als fehlend
  und bietet an, ihn mit dem neuen Ordner zu verbinden. Wer ablehnt, erhält aus dem umbenannten
  Ordner ein neues Projekt mit leerem Home.
- Dateien in `~/tmp` verschwinden beim Ausschalten von Linux, auch vollständige Befehlsausgaben.

