# Sicherung der Einstellungen und Passwörter

Die Sicherung der Einstellungen speichert die Einstellungen der App, die Projektliste und ihre Erlaubnisse in einem
**privaten Repository auf Ihrem GitHub**. Passwörter und Geheimnisse werden dort
nur verschlüsselt mit dem Wiederherstellungscode gespeichert. Auf einem neuen Computer stellen Sie die App dann
mit allem wieder her, was Sie darin eingerichtet haben.

Das ist etwas anderes als die Projektsicherung: Die Dateien jedes Projekts werden in
dessen eigenem Repository gesichert (Fenster **Sicherung auf GitHub**).

<a id="what"></a>

## Was gesichert wird und was nicht

| Wird gesichert | Wird nicht gesichert |
|---|---|
| Einstellungen der App (Darstellung, Sprache, Speicher für Linux, Suche nach neuen Versionen) | Projektdateien (die haben eine eigene Sicherung) |
| Projekte: Ordnername und Verknüpfung mit ihrer Sicherung | Zugang zu GitHub (nach der Wiederherstellung neu verbinden) |
| erlaubte Adressen und Adressgruppen im Internet | Verbindungen der Agenten, Claude und Codex |
| entfernte Server, ohne Passwörter | nichts aus dem Linux der Projekte |
| hinzugefügte Projektvorlagen (letzte Version), bei Projekten ihre Vorlage und übernommene Version | |
| Namen der Geheimnisse der Projekte | |
| für jeden Computer: sein Name, sein Ordner für Projekte und welche Projekte darauf sind | |
| **nur mit Wiederherstellungscode:** Passwörter und Schlüssel entfernter Server, Werte der Geheimnisse, Links von Vorlagen und Browserprofile, verschlüsselt | |

Die App legt das Repository selbst an und verwaltet es; der Agent hat keinen Zugriff darauf.
Unter den Repositorys, die sich als Projekt herunterladen lassen, erscheint es nicht. Nach jeder
Änderung wird die Sicherung innerhalb von 30 Sekunden aktualisiert. Die Einstellungen zeigen
„Gesichert“ mit der Zeit, „Wartet auf das Senden“ oder einen Fehler. Schlägt das Senden fehl
(z. B. ohne Internet), versucht es die App selbst nach 1, 5 und dann alle 30 Minuten erneut
und bei jeder weiteren Änderung.

<a id="turn-on"></a>

## Einschalten

1. Verbinden Sie GitHub im Fenster **Sicherung auf GitHub**.
2. Die App bietet einmal die Sicherung der Einstellungen an. Haken Sie **Ich stimme der Sicherung
   der Einstellungen zu** an und wählen Sie **Sicherung einschalten**. Das Angebot können Sie mit
   **Jetzt nicht** aufschieben und die Sicherung später in **Einstellungen → Sicherung der Einstellungen** einschalten.

Damit wird alles außer Passwörtern und Geheimnissen gesichert. Dafür brauchen Sie den Wiederherstellungscode.

<a id="code"></a>

## Wiederherstellungscode

> **Achtung:** Wer den Wiederherstellungscode **und** Zugang zu Ihrem GitHub hat, kann
> die gesicherten Passwörter lesen. Schalten Sie daher Zwei-Faktor-Authentifizierung bei GitHub und bei Ihrer
> E-Mail ein.

1. Wählen Sie in **Einstellungen → Sicherung der Passwörter** **Wiederherstellungscode erstellen**. Der Code hat
   25 Zeichen in fünf Gruppen, z. B. `7K3QD-…`.
2. Bewahren Sie ihn auf einem oder beiden Wegen auf:
   - **Seite drucken**: Die App speichert in Downloads eine Seite mit dem Code
     und QR-Code und öffnet sie im Browser zum Drucken;
   - **In E-Mail öffnen**: bereitet eine E-Mail mit dem Code vor, die Sie an sich selbst senden
     (oder **Nachrichtentext kopieren**, **Seite mit Code als Datei speichern**).
     Die App sendet selbst nichts.
3. Geben Sie den Code wieder ins Fenster ein (vom Papier abtippen oder aus der E-Mail einfügen)
   und wählen Sie **Bestätigen**. Erst dann werden Passwörter gesichert.

Der Code entsteht nur auf Ihrem Computer. NašeApka kennt ihn nicht und kann ihn nicht erneut senden.
Bewahren Sie ihn nicht auf dem gesicherten Computer auf, z. B. ausgedruckt
zu Hause. Die App hat kein Hauptpasswort; der Code ist der einzige Schlüssel zu den gesicherten Passwörtern.

Beim Abtippen spielen Groß-/Kleinschreibung, Leerzeichen und Bindestriche keine Rolle.
Einen Tippfehler in einem Zeichen oder zwei vertauschte Nachbarzeichen erkennt die App und nennt die
Gruppe.

<a id="lost-or-leaked"></a>

## Verlorener oder bekannt gewordener Code

In **Einstellungen → Sicherung der Passwörter**:

- **Verlorenen Code ersetzen**: Es entsteht ein neuer Code, den Sie wie den ersten aufbewahren und
  bestätigen. Weitere Sicherungen sind nur noch mit dem neuen Code verschlüsselt.
- **Code ist bekannt geworden**: Zusätzlich listet das Fenster alle Passwörter und Geheimnisse auf, die
  in irgendeiner früheren Sicherung waren, und alle Browserprofile, die je darin waren. Ändern Sie
  die Passwörter und melden Sie sich in den Profilen von den Diensten ab: Ältere Sicherungen bleiben
  in der Historie des Repositorys, und der alte Code öffnet sie.

Die App verschlüsselt Passwörter und Profile in der Sicherung sofort mit dem neuen Code. Ihre anderen
Computer hören dann auf, Passwörter und Profile zu sichern, und fragen in den Einstellungen nach dem
neuen Code; die übrigen Einstellungen synchronisieren sie weiter.

<a id="restore"></a>

## Wiederherstellung auf einem neuen Computer

1. Installieren Sie BoxMyBot, wählen Sie den Ordner für Projekte und verbinden Sie GitHub im Fenster
   **Sicherung auf GitHub**.
2. Die App bietet **Aus Sicherung wiederherstellen** mit der Liste der Projekte aus der Sicherung an.
   Haken Sie an, welche auf diesen Computer heruntergeladen werden; zuerst sind alle angehakt.
3. Geben Sie den Wiederherstellungscode ein: abtippen, einfügen oder **Bild mit QR-Code
   laden** wählen und ein Foto der gedruckten Seite auswählen. Ohne Code wählen Sie **Ohne Code
   weiter**.

Was passiert:

- Die gemeinsamen Einstellungen der App und die Projektvorlagen werden übernommen. Der Ordner für
  Projekte bleibt der, den Sie gewählt haben; Einstellungen anderer Computer werden nicht übernommen.
- Angehakte Projekte mit Sicherung auf GitHub werden heruntergeladen. Ein bestehender Ordner wird
  nicht überschrieben. Projekte ohne Sicherung werden nur mit einem gleichnamigen Ordner verbunden,
  der schon auf dem Computer ist; die übrigen listet das Fenster auf.
- Nicht angehakte Projekte bleiben in der Sicherung. Sie laden sie später mit **Projekt aus der
  Sicherung herunterladen** in der Projektliste herunter.
- Erlaubte Adressen und entfernte Server wiederhergestellter Projekte **gelten erst, wenn Sie sie
  bestätigen**, im Projektdetail (alle auf einmal oder ausgewählte).
- Mit Code werden Passwörter, Geheimnisse und Browserprofile wiederhergestellt (mit keinem Projekt
  verbunden; Dienste verlangen eventuell eine neue Anmeldung). **Ohne Code** (oder mit falschem Code)
  listet das Fenster die Passwörter und Geheimnisse auf, die Sie im Projektdetail neu eingeben, und
  Profile werden nicht wiederhergestellt.

Der wiederhergestellte Computer kommt danach als weiterer Computer zur Sicherung hinzu (siehe unten).

<a id="more"></a>

## Mehrere Computer

Die Sicherung hat drei Teile:

- **Einstellungen des Computers**: Name des Computers, sein Ordner für Projekte, welche Projekte auf
  ihm heruntergeladen sind und mit welchen Projekten Browserprofile verbunden sind. Nur dieser
  Computer schreibt sie; die anderen zeigen daraus nur Name und Zeit;
- **gemeinsame Einstellungen der App**: Einstellungen der App, Vorlagen und Browserprofile;
- **gemeinsame Einstellungen der Projekte**: erlaubte Adressen und Gruppen, entfernte Server, Namen
  und Werte der Geheimnisse, die Verknüpfung mit der Sicherung des Projekts und die Vorlage des Projekts mit der übernommenen Version. Ein auf einem anderen Computer heruntergeladenes Projekt bekommt so Angebote weiterer Versionen der Vorlage. Eine laufende Umstellung auf eine neue Version gehört nur zu dem Computer, auf dem sie begonnen hat.

Die gemeinsamen Einstellungen sind auf allen Ihren Computern gleich. Die App liest sie beim Start,
dann jede Minute und vor jedem Schreiben und führt sie Eintrag für Eintrag zusammen: Fügen Sie auf
einem Computer eine Adresse und auf einem anderen eine Vorlage hinzu, bleibt beides. Ändert sich
derselbe Eintrag auf zwei Computern, gilt die neuere Änderung, und der andere Computer zeigt einen
Hinweis, zum Beispiel: „Der Eintrag Darstellung wurde auf dem Computer Notebook geändert. Ihr Wert
(dunkel) wurde überschrieben.“ Bei Passwörtern und Geheimnissen wird der Wert nicht gezeigt. Ein
gelöschter Eintrag kehrt mit einem älteren Stand eines anderen Computers nicht zurück.

Eine Vorlage aus einem Link wird ohne Wiederherstellungscode nur mit ihrer ZIP-Datei wiederhergestellt; das Fenster fordert dann auf, den Link erneut einzufügen.

Erlaubte Adressen und Server, die von einem anderen Computer kommen, gelten sofort. Die
Synchronisierung lädt nie Projekte herunter, löscht keine und ändert den Ordner für Projekte nicht.
Ein Projekt, das nicht auf diesem Computer ist, bleibt in der Sicherung zum Herunterladen.

Schalten Sie die Sicherung auf einem weiteren Computer ein und gibt es schon eine Sicherung, nutzt
die App sie und führt die Einstellungen des Computers damit zusammen; bei Einträgen, die schon in
der Sicherung sind, gilt die Sicherung. Für die Sicherung der Passwörter verlangt die App den
**bestehenden** Wiederherstellungscode und erstellt keinen neuen. In **Einstellungen → Sicherung der
Einstellungen** sehen Sie alle Computer, die in die Sicherung sichern, und wann zuletzt.

<a id="turn-off"></a>

## Ausschalten und Repository löschen

Wählen Sie in **Einstellungen → Sicherung der Einstellungen** **Sicherung ausschalten**. Die App hört auf
zu sichern und vergisst den Schlüssel zu den Passwörtern. Das Repository auf GitHub bleibt samt Historie,
in der die Passwörter weiterhin verschlüsselt sind.

Das Repository löschen Sie auf GitHub: Öffnen Sie das Repository `boxmybot-settings` (ggf.
mit Nummer), **Settings**, unten **Danger zone → Delete this repository**.

Das Trennen von GitHub pausiert die Sicherung.
