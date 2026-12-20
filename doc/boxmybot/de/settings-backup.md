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
| Einstellungen der App und Ordner für Projekte | Projektdateien (die haben eine eigene Sicherung) |
| Projekte: Ordnername und Verknüpfung mit ihrer Sicherung | Zugang zu GitHub (nach der Wiederherstellung neu verbinden) |
| erlaubte Adressen und Adressgruppen im Internet | Verbindungen der Agenten, Claude und Codex |
| entfernte Server, ohne Passwörter | nichts aus dem Linux der Projekte |
| hinzugefügte Projektvorlagen und Zustimmungen zu ihren Lizenzen | |
| Namen der Geheimnisse der Projekte | |
| **nur mit Wiederherstellungscode:** Passwörter und Schlüssel entfernter Server und Werte der Geheimnisse, verschlüsselt | |

Die App legt das Repository selbst an und verwaltet es, der Agent hat keinen Zugriff. Unter den
Repositorys zum Laden als Projekt erscheint es nicht. Nach jeder Änderung wird die Sicherung
binnen 30 Sekunden aktualisiert. Misslingt das (z. B. ohne Internet), zeigen die Einstellungen
das mit der Zeit des letzten Erfolgs, und die App versucht es selbst erneut.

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
  in irgendeiner früheren Sicherung waren. Ändern Sie sie: Ältere Sicherungen bleiben in der Historie
  des Repositorys, und der alte Code öffnet sie.

Sicherungen anderer Computer (siehe unten) bleiben mit dem alten Code verschlüsselt, bis
von dort erneut gesichert wird; das Fenster listet sie auf. Ein anderer Computer hört nach der Codeänderung
auf, Passwörter zu sichern, und fragt nach dem neuen Code.

<a id="restore"></a>

## Wiederherstellung auf einem neuen Computer

1. Installieren Sie BoxMyBot und verbinden Sie GitHub im Fenster **Sicherung auf GitHub**.
2. Die App bietet **Aus Sicherung wiederherstellen** an. Gibt es mehrere Sicherungen, wählen Sie eine.
3. Geben Sie den Wiederherstellungscode ein: abtippen, einfügen oder **Bild mit QR-Code
   laden** wählen und ein Foto der gedruckten Seite auswählen. Ohne Code wählen Sie **Ohne Code
   weiter**.
4. Die App schlägt den Ordner für Projekte vor, den die Sicherung nutzte
   (**Diesen Ordner verwenden**), oder Sie wählen einen anderen.

Was passiert:

- Die Einstellungen der App werden übernommen.
- Projekte mit Sicherung auf GitHub werden geladen. Ein bestehender Ordner wird nicht überschrieben.
  Projekte ohne Sicherung werden nur wiederhergestellt, wenn ihr Ordner auf dem Computer existiert;
  die übrigen listet das Fenster auf.
- Erlaubte Adressen und entfernte Server **gelten erst, wenn Sie sie bestätigen**,
  im Projektdetail (alle auf einmal oder ausgewählte).
- Mit Code werden Passwörter und Geheimnisse wiederhergestellt. **Ohne Code** (oder mit falschem Code)
  listet das Fenster die Passwörter und Geheimnisse auf, die Sie im Projektdetail
  neu eingeben.
- Auch Projektvorlagen und Zustimmungen zu ihren Lizenzen werden wiederhergestellt.

Der wiederhergestellte Computer sichert danach in die Sicherung, aus der er wiederhergestellt wurde.

<a id="more"></a>

## Mehrere Sicherungen und Computer

Standard ist eine Sicherung **Hauptsicherung**, in die alle Ihre
Computer sichern. Es gilt immer der Stand des zuletzt sichernden Computers; ältere Stände
bleiben in der Historie des Repositorys.

Wollen Sie jeden Computer getrennt, wählen Sie in **Einstellungen → Sicherung der Einstellungen**
**Weitere Sicherung anlegen**, geben einen Namen ein (höchstens 60 Zeichen, anders als die übrigen)
und wählen **Anlegen**. Dieser Computer sichert dann dorthin. In der Liste **Sichern
in** können Sie den Computer auf eine andere Sicherung umstellen.

Wenn Sie die Sicherung auf einem weiteren Computer einschalten und es schon eine gibt, wird die App:

- bei einer Sicherung diese nutzen, bei mehreren nachfragen, welche;
- darauf hinweisen, dass schon ein anderer Computer in die Sicherung gesichert hat und Sicherungen sich
  überschreiben; erst nach Bestätigung einschalten;
- für die Passwortsicherung den **bestehenden** Wiederherstellungscode verlangen, keinen neuen erstellen.

<a id="turn-off"></a>

## Ausschalten und Repository löschen

Wählen Sie in **Einstellungen → Sicherung der Einstellungen** **Sicherung ausschalten**. Die App hört auf
zu sichern und vergisst den Schlüssel zu den Passwörtern. Das Repository auf GitHub bleibt samt Historie,
in der die Passwörter weiterhin verschlüsselt sind.

Das Repository löschen Sie auf GitHub: Öffnen Sie das Repository `boxmybot-settings` (ggf.
mit Nummer), **Settings**, unten **Danger zone → Delete this repository**.

Das Trennen von GitHub pausiert die Sicherung.
