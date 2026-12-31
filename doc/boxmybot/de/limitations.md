# Einschränkungen und bekannte Probleme

Funktionen, die es in dieser Version noch nicht gibt, nennt die
[Übersicht, was noch nicht funktioniert](capabilities.md#not-working-yet). Hier steht,
womit Sie bei dem rechnen müssen, was funktioniert.

<a id="security"></a>

## Sicherheit

- **Wer den privaten Schlüssel eines Vorlagenautors erlangt, kann eine Version
  herausgeben, die die App als echt annimmt.** Der Autor schützt den Schlüssel und gibt
  die Vorlage bei einem Abhandenkommen mit einer neuen Kennung neu heraus.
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
- Das Aussehen „Wie System“ wird beim Start der App übernommen. Wechseln
  Sie den hellen oder dunklen Modus des Systems während des Betriebs, ändert
  sich das Fenster erst nach einem Neustart der App.

<a id="speed"></a>

## Geschwindigkeit

- **Befehle sind langsamer als direkt am Computer**, weil sie in einem virtuellen
  Computer laufen.
- **Ohne schnelle Virtualisierung läuft Linux im langsamen Softwaremodus**, um ein Mehrfaches
  langsamer. Unter Windows beschleunigt es die Funktion Windows Hypervisor Platform
  (Schaltfläche **Beschleunigen**, gilt nach einem Neustart von Windows); ist die
  Virtualisierung in den BIOS/UEFI-Einstellungen ausgeschaltet, muss sie dort eingeschaltet
  werden. Unter Ubuntu ohne KVM bleibt Linux im langsamen Modus.
  Unter Windows 10 funktioniert die schnelle Virtualisierung in der Isolation der App nicht, Linux läuft dort immer im langsamen Modus.
- **Unter Windows ist das Lesen großer Dateien aus dem Projekt langsamer**: aus Linux etwa 9-mal langsamer als direkt unter Windows (rund 45 MB/s), das Schreiben etwa 1,5-mal langsamer. Die Umwandlung von Videos bremst das nicht, entscheidend ist der Prozessor; Vorgänge ohne Umwandlung über große Dateien (Kopieren, Schneiden) schon. `git status` über ein Projekt mit Tausenden Dateien dauert unter Windows einige Sekunden.
- **Das Schreiben vieler kleiner Dateien ins Projekt ist langsam**, Dutzende Millisekunden pro
  Datei. Der Agent soll heruntergeladene Pakete und Hilfsdateien im Home des
  Projekts halten, wo das nicht gilt.
- **Der erste Linux-Start nach der Installation kann länger dauern**, wenn der Virenschutz
  neue Dateien prüft.
- Linux schaltet sich nach 30 Minuten ohne Arbeit aus, der nächste Befehl wartet kurz auf den
  Start. Befehle im Hintergrund verhindern das Ausschalten.
- **In Linux läuft höchstens ein Browser gleichzeitig** (Bildschirmfoto,
  Fenster oder Browser des Agenten). Ein anderes Projekt wartet höchstens
  30 s darauf und bekommt dann die Antwort, es später erneut zu versuchen.

<a id="agent-work"></a>

## Arbeit des Agenten

- **Befehle haben Internet nur zu erlaubten Adressen.** Ohne Nachfrage nur Pakete für
  Python (PyPI) und für Debian. GitHub und npm müssen Sie erlauben. Eine Verbindung zu einer
  nicht erlaubten Adresse beendet die App sofort, und der Agent erfährt es samt Grund.
- **Adressen erlauben Sie im Projektdetail** (Klick auf das Projekt im Fenster), durch Bestätigen
  einer Anfrage des Agenten oder per Eintrag in `projects.yaml`. Protokoll, Port und blockierte Verbindungen stehen im Projektdetail nach dem Aufklappen von **Details**.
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
- **Programme, die der Agent nachinstalliert hat, verschwinden nach einem App-Update mit
  neuem Linux.** Einen Neustart von Linux überstehen sie; nach dem Update fragt der Agent
  erneut danach. Die Homes der Projekte bleiben.
- **Das Add-on Browser wird aus dem Internet geladen** und belegt etwa 750 MB. Ohne Internet
  lässt es sich nicht installieren.
- Die längste Wartezeit auf einen Befehl ist 200 Sekunden. Längere Arbeit gehört in den Hintergrund.
- Einen umbenannten oder verschobenen Ordner erkennt die App binnen einer Minute als fehlend
  und bietet an, ihn mit dem neuen Ordner zu verbinden. Wer ablehnt, erhält aus dem umbenannten
  Ordner ein neues Projekt mit leerem Home.
- Dateien in `~/tmp` verschwinden beim Ausschalten von Linux, auch vollständige Befehlsausgaben.

