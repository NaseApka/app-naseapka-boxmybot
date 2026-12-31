# Projektvorlagen

Eine Projektvorlage ist ein vorbereiteter Arbeitsbeginn: Dateien und Ordner, die in einem neuen Projekt erscheinen. Aus einer Vorlage lassen sich beliebig viele Projekte anlegen. Eine Vorlage hat Versionen. Ein Projekt merkt sich, aus welcher Vorlage und Version es entstanden ist. Erscheint eine neuere Version, bietet die App sie dem Projekt an, und der Agent stellt das Projekt nach Zustimmung des Benutzers darauf um.

Eine Vorlage fügen Sie nur im Fenster der App hinzu, entweder aus einer Datei (ZIP-Datei auswählen oder hineinziehen) oder aus einem Link (Adresse einfügen). Der Agent kann weder eine Vorlage hinzufügen noch ihre neue Version hochladen. Vor dem Hinzufügen zeigt das Fenster Namen, Version, Herkunft (Datei oder Server des Links) und Inhalt der Vorlage als Baum aus Ordnern und Dateien mit Größen.

<a id="zip"></a>

## Was die ZIP-Datei enthält

Eine Vorlage ist eine `.zip`-Datei mit den Dateien und Ordnern des Projekts. Ihr Inhalt erscheint im neuen Projekt in derselben Struktur wie in der ZIP-Datei. Ausgenommen sind die zwei Dateien mit der Beschreibung der Vorlage, `boxmybot-template.yaml` und `boxmybot-migration.md`. Die App liest sie, kopiert sie aber nicht ins Projekt.

Für die ZIP-Datei legen Sie die Projektdateien in einen Ordner und packen seinen **Inhalt** (nicht den Ordner selbst). Beide Beschreibungsdateien müssen im Stamm der ZIP-Datei liegen.

<a id="manifest"></a>

## Beschreibung der Vorlage: Kennung, Name und Version

Im Stamm der ZIP-Datei muss die Datei `boxmybot-template.yaml` in UTF-8 liegen:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** ist die Kennung der Vorlage als UUID (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, hexadezimale Ziffern). Erzeugen Sie sie einmal zufällig und ändern Sie sie zwischen Versionen nicht; daran erkennt die App, dass es dieselbe Vorlage ist. Erzeugen können Sie sie zum Beispiel mit dem Befehl `uuidgen` (macOS, Linux), in PowerShell mit `[guid]::NewGuid()` oder in Python mit `python3 -c "import uuid; print(uuid.uuid4())"`. Groß- und Kleinschreibung spielt keine Rolle.
- **`name`** ist der Name der Vorlage, 1 bis 60 Zeichen, so wie ihn die Benutzer sehen. Auf den Namen der ZIP-Datei kommt es nicht mehr an. Zwei verschiedene Vorlagen dürfen denselben Namen haben; das Fenster zeigt bei Vorlagen Namen und Version.
- **`version`** ist die Versionsnummer: 1 bis 4 nicht negative ganze Zahlen, durch Punkte getrennt (`2`, `2.3`, `2.3.1`). Versionen werden Teil für Teil numerisch verglichen, ein fehlender Teil ist 0; `2.3` ist also dasselbe wie `2.3.0`, und `2.10` ist neuer als `2.9`. Setzen Sie die Nummer in Anführungszeichen, damit YAML sie nicht als Dezimalzahl liest. Ohne Anführungszeichen lehnt die App eine solche Version ab; eine ganze Zahl (`version: 2`) nimmt sie an.
- **`public_key`** ist der öffentliche Schlüssel des Autors im OpenSSH-Format, nur vom Typ Ed25519 (die Zeile `ssh-ed25519 AAAA…` aus der `.pub`-Datei; ein Kommentar am Ende stört nicht). Daran erkennt die App, dass weitere Versionen von Ihnen stammen (siehe Signatur der Version).

<a id="migration"></a>

## Anweisungen zur Umstellung auf eine neue Version

Legen Sie jeder Version außer der ersten die Datei `boxmybot-migration.md` (UTF-8) in den Stamm der ZIP-Datei. Sie enthält Anweisungen für den Agenten, wie er ein Projekt von der **vorherigen** Version auf **diese** Version umstellt. Die ZIP-Datei jeder Version enthält nur die Anweisungen zu ihrer eigenen Version. Überspringt ein Projekt mehrere Versionen, erhält der Agent die Anweisungen aller fehlenden Versionen nacheinander, beginnend mit der niedrigsten.

Schreiben Sie konkret, was sich geändert hat und was der Agent tun soll, zum Beispiel:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

Die Liste der hinzugefügten, geänderten und entfernten Dateien müssen die Anweisungen nicht wiederholen. Die App gibt sie dem Agenten und dem Benutzer selbst.

<a id="signature"></a>

## Signatur der Version

Jede Version außer der ersten muss mit Ihrem privaten Schlüssel signiert sein. Beim Hinzufügen der Vorlage merkt sich die App den `public_key` aus der Version, mit der sie die Vorlage hinzugefügt hat, und prüft jede weitere Version dagegen. So erkennt sie, dass eine Version von Ihnen stammt, auch wenn der Benutzer sie über einen Link oder als Datei von jemand anderem bekommt.

**Den Schlüssel erzeugen Sie einmal** mit dem Befehl (macOS, Linux und Windows mit OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

Es entstehen der private Schlüssel `boxmybot-autor` und der öffentliche Schlüssel `boxmybot-autor.pub`. Fügen Sie den Inhalt der `.pub`-Datei in `public_key` in `boxmybot-template.yaml` ein. Geben Sie den privaten Schlüssel niemandem und legen Sie ihn weder in die Vorlage noch in ein Repository.

**Eine Version signieren Sie** mit dem beigefügten Skript (unten). Legen Sie die Dateien der Version in einen Ordner, einschließlich `boxmybot-template.yaml` und gegebenenfalls `boxmybot-migration.md`, und führen Sie aus:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

Das Skript berechnet einen Fingerabdruck des Inhalts, signiert ihn mit dem Programm `ssh-keygen` und erstellt die ZIP-Datei samt der Signatur `boxmybot-signature.sig`. Es braucht nur Python 3 und OpenSSH. Die Signatur deckt alle Dateien der ZIP-Datei ab; ändern Sie nach dem Signieren also nichts mehr, sonst wird die Signatur ungültig.

**Schlüsselwechsel.** Wollen Sie den Schlüssel wechseln, erzeugen Sie einen neuen, fügen Sie seine `.pub` in `public_key` der nächsten Version ein und signieren Sie diese Version noch mit dem **bisherigen** Schlüssel. Die App nimmt sie ohne Warnung an und prüft von da an mit dem neuen Schlüssel.

**Was der Benutzer sieht.** Eine mit Ihrem Schlüssel signierte Version nimmt die App ohne Warnung an. Eine Version ohne Signatur (die Signatur fehlt, ist nicht lesbar oder jemand hat nach dem Signieren eine Datei geändert) oder mit einem anderen Schlüssel signiert nimmt sie erst an, wenn der Benutzer sie nach der roten Warnung „ACHTUNG: Die Version hat keine Signatur des Autors. Sie stammt möglicherweise nicht vom Autor der Vorlage.“ oder „ACHTUNG: Die Version ist mit einem anderen Schlüssel signiert als bisher. Sie stammt möglicherweise nicht vom Autor der Vorlage.“ ausdrücklich mit der Schaltfläche Trotzdem annehmen annimmt. Der Agent kann weder Signaturen noch die Annahme beeinflussen.

**Wenn der Schlüssel abhandenkommt**, kann jeder eine Version herausgeben, die die App als echt annimmt. Schützen Sie den Schlüssel deshalb. Kommt er abhanden, geben Sie die Vorlage mit einer neuen `id` und einem neuen Schlüssel neu heraus und sagen Sie den Benutzern, dass sie die neue Vorlage hinzufügen sollen.

<a id="sign-script"></a>

### Skript zum Signieren

Speichern Sie es als `sign_template.py`:

```python
#!/usr/bin/env python3
"""Signs a version of a BoxMyBot template and builds its zip.

Usage: python3 sign_template.py <template folder> <private key> <output zip>
"""
import hashlib
import os
import subprocess
import sys
import tempfile
import unicodedata
import zipfile

SIGNATURE = "boxmybot-signature.sig"


def files(folder):
    found = {}
    for root, dirs, names in os.walk(folder):
        dirs[:] = [d for d in dirs if d != ".git"]
        for name in names:
            full = os.path.join(root, name)
            path = os.path.relpath(full, folder).replace(os.sep, "/")
            path = unicodedata.normalize("NFC", path)
            if path != SIGNATURE:
                found[path] = full
    return dict(sorted(found.items(), key=lambda item: item[0].encode("utf-8")))


def digest(found):
    lines = ["boxmybot-template-content-v1\n"]
    for path, full in found.items():
        with open(full, "rb") as f:
            lines.append(f"{hashlib.sha256(f.read()).hexdigest()}  {path}\n")
    return "".join(lines).encode("utf-8")


def main():
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    folder, key, output = sys.argv[1:]
    found = files(folder)
    with tempfile.TemporaryDirectory() as tmp:
        content = os.path.join(tmp, "content")
        with open(content, "wb") as f:
            f.write(digest(found))
        subprocess.run(["ssh-keygen", "-Y", "sign", "-f", key,
                        "-n", "boxmybot-template", content], check=True)
        with open(content + ".sig", "rb") as f:
            signature = f.read()
    with zipfile.ZipFile(output, "w", zipfile.ZIP_DEFLATED) as z:
        for path, full in found.items():
            z.write(full, path)
        z.writestr(SIGNATURE, signature)
    print(f"Done: {output}, {len(found)} files, signed")


if __name__ == "__main__":
    main()
```

<a id="new-version"></a>

## Neue Version

**Vorlage aus einer Datei.** Wählen Sie in der Liste der Vorlagen bei der Vorlage Neue Version hochladen und die ZIP-Datei, oder ziehen Sie die ZIP-Datei auf die Liste der Vorlagen. Die App nimmt die neue Version nur an, wenn die ZIP-Datei dieselbe `id` und eine höhere `version` als die zuletzt angenommene Version hat. Sonst lehnt sie sie mit Begründung ab („Die Datei ist eine andere Vorlage“, „Version 1.0 ist nicht neuer als 1.1“), und die Vorlage bleibt unverändert. Die Prüfungen des Inhalts gelten wie beim Hinzufügen.

**Vorlage aus einem Link.** Eine neue Version laden Sie nirgends hoch. Es genügt, sie auf dem Server zu veröffentlichen (siehe unten); die App findet sie bei der nächsten Prüfung selbst.

**Was der Benutzer sieht.** Die App prüft auf eine neue Version, wenn ein Projekt aus der Vorlage für einen Agenten erlaubt wird, wenn der Benutzer in den Projektdetails Auf neue Version prüfen wählt und wenn der Agent fragt. Ist die neueste Version höher als die Version des Projekts, erscheint oben im Hauptfenster eine Anfrage. Sie enthält das Projekt, die Vorlage, die Herkunft, die Version des Projekts, die neue Version, die Anweisungen aller fehlenden Versionen und die Liste der geänderten Dateien. Der Benutzer bestätigt oder lehnt sie ab. Ablehnen ändert nichts, und die Anfrage erscheint bei der nächsten Prüfung erneut.

**Umstellung des Projekts.** Nach der Bestätigung speichert die App den aktuellen Stand des Projekts, damit man zu ihm zurückkehren kann, und der Agent stellt das Projekt schrittweise um, Version für Version. Bei jeder Datei erfährt er, ob der Benutzer sie seit der vorherigen Version geändert hat. Eine unveränderte Datei ersetzt er durch die neue Version, eine geänderte führt er so zusammen, dass die Änderungen des Benutzers nicht verloren gehen; ist er sich nicht sicher, fragt er nach. Ein Projekt ohne Git beginnt die Umstellung nicht, und die App bietet an, Git einzuschalten. Eine laufende Umstellung übersteht einen Neustart der App.

Früher aus der Vorlage angelegte Projekte ändern sich nie ohne Bestätigung des Benutzers.

<a id="link"></a>

## Veröffentlichung über einen Link

Statt als Datei können Sie die Vorlage auf Ihrem eigenen Server veröffentlichen, zum Beispiel für die Teilnehmer eines Kurses. Der Benutzer fügt einen `https://`-Link in die App ein, und die App lädt neue Versionen selbst davon herunter. Der Link darf ein Token enthalten, etwa `https://kurs.example.de/vorlagen/web?token=…`. Die App behandelt ihn wie ein Passwort: Sie zeigt ihn nicht an (im Fenster ist nur der Server des Links zu sehen), schreibt ihn nicht in die Protokolle und gibt ihn weder an den Agenten noch an Linux weiter. Der Link muss HTTPS mit gültigem Zertifikat verwenden und darf nur wieder auf `https://` umleiten.

**Liste der Versionen.** Auf eine `GET`-Anfrage an den Link liefert der Server JSON (`Content-Type: application/json`, höchstens 1 MB):

```json
{
  "boxmybot_template_source": 1,
  "id": "b5c29f0e-a192-4e75-a416-8d7685c06619",
  "versions": [
    { "version": "1.0", "url": "1.0.zip", "sha256": "<64 šestnáctkových číslic>" },
    { "version": "1.1", "url": "https://kurz.example.cz/sablony/web/1.1.zip?token=…", "sha256": "<64 šestnáctkových číslic>" }
  ]
}
```

- `boxmybot_template_source` ist die Version dieser Schnittstelle, vorerst immer `1`.
- `id` ist die Kennung der Vorlage aus `boxmybot-template.yaml`.
- `versions` enthält alle Versionen, die sich herunterladen lassen. Die neueste ist die mit der höchsten `version`; die Reihenfolge in der Liste spielt keine Rolle.
- `url` ist die Adresse der ZIP-Datei der Version, entweder absolut mit `https://` oder relativ zum Link. Sie darf ein eigenes Token tragen.
- `sha256` ist die Prüfsumme der ZIP-Datei (zum Beispiel `sha256sum 1.1.zip`, in PowerShell `Get-FileHash 1.1.zip`).

**Herunterladen einer Version.** Die App lädt die ZIP-Datei mit einer `GET`-Anfrage an ihre `url` herunter und prüft, dass sie `sha256` entspricht und ihre `boxmybot-template.yaml` dieselbe `id` und `version` wie der Eintrag in der Liste hat. Eine fehlerhafte Version lehnt sie mit Begründung ab. Auf jede Antwort wartet sie höchstens 30 Sekunden.

**Ältere Versionen nicht löschen.** Ein Projekt, das mehrere Versionen übersprungen hat, muss alle fehlenden herunterladen, denn jede trägt ihre eigenen Anweisungen.

<a id="invalid-link"></a>

## Ungültiger Link

Soll ein Benutzer die Vorlage verlieren, etwa nach der Abmeldung von einem Kurs, beantworten Sie die Anfrage nach der Liste der Versionen und nach der ZIP-Datei mit dem HTTP-Status **401, 403, 404 oder 410**. Die App sagt dem Benutzer dann: „Die Vorlage kann nicht aktualisiert werden: Der Link ist nicht mehr gültig, zum Beispiel nach der Abmeldung von einem Kurs. Das Projekt ist unverändert geblieben.“ und bietet an, einen neuen Link einzufügen.

Jeder andere Fehler, also ein anderer HTTP-Status, ungültiges JSON, eine Zeitüberschreitung oder ein nicht erreichbares Netzwerk, bedeutet, dass die Quelle gerade nicht antwortet. Die App versucht es bei der nächsten Prüfung erneut und ändert das Projekt nicht.

Bereits umgestellte Projekte und eine laufende Umstellung mit schon heruntergeladenen Versionen verdirbt ein ungültiger Link nicht.

Weitere Meldungen bei einer Vorlage aus einem Link:

- **Der Link gehört zu einer anderen Vorlage**: die Versionsliste hat eine andere `id` als die Vorlage. Die App verhält sich wie bei einem ungültigen Link und bittet um den Link zur richtigen Vorlage.
- **Die Vorlage hat keinen gespeicherten Link**: die Vorlage wurde aus einer Sicherung ohne Wiederherstellungscode wiederhergestellt. Die App sucht keine neuen Versionen, bis der Link erneut eingefügt wird.
- **Eine Version aus der Quelle ist fehlerhaft**: das Zip passt nicht zu seinem `sha256`, hat eine andere `id` oder `version` oder ist ungültig. Die App nennt den Grund, ändert das Projekt nicht und versucht es bei der nächsten Prüfung erneut.

<a id="prompt"></a>

## Empfohlene Dateien

Die App verlangt und liest sie nicht, in eine Vorlage passen aber:

| Datei | Wofür |
|---|---|
| `AGENTS.md` | Anweisungen für den Agenten: wie mit dem Projekt zu arbeiten ist, was zu starten ist, worauf zu achten ist; Agenten finden und lesen sie im Projekt selbst |
| `LICENSE` | die Bedingungen, unter denen die Vorlage verwendet werden darf; die App prüft ihre Einhaltung nicht |

<a id="settings"></a>

## Projekteinstellungen

Erlaubte Adressen, entfernte Server und Geheimnisse legt eine Vorlage nicht fest. Braucht das Projekt Internetzugang, schreiben Sie in `AGENTS.md`, dass der Agent ihn anfragen soll. Der Benutzer sieht die Anfrage im Fenster und entscheidet.

<a id="refused"></a>

## Was die App ablehnt

Die App nimmt die Vorlage oder ihre Version nicht an und sagt warum, wenn:

- die ZIP-Datei beschädigt oder größer als 50 MB ist;
- im Stamm der ZIP-Datei `boxmybot-template.yaml` fehlt oder darin eine gültige `id`, `name`, `version` oder `public_key` fehlt;
- die ZIP-Datei außer den Beschreibungsdateien nichts enthält;
- ein Pfad in der ZIP-Datei aus ihr hinausführt (enthält `..` oder beginnt mit `/`);
- die ZIP-Datei einen Link (Symlink) enthält;
- eine Datei entpackt über 100 MB groß ist oder alle zusammen über 1 GB;
- die ZIP-Datei einen Ordner `.git` enthält;
- eine weitere Version keine gültige Signatur Ihres Schlüssels hat und der Benutzer sie nach der Warnung nicht annimmt (siehe Signatur der Version);
- eine Version aus einem Link nicht ihrer `sha256` entspricht oder eine andere `id` oder `version` als der Eintrag in der Liste der Versionen hat.

Dateien, die auf dem Computer selbst Befehle ausführen können (zum Beispiel Editor-Einstellungen im Ordner `.vscode`), zählt das Fenster vor dem Hinzufügen und vor der Umstellung auf eine neue Version auf. Nicht bestätigte werden im Projekt nicht angelegt. Eine Datei, die der Benutzer geändert hat, überschreibt die App bei der Umstellung nicht. In den Projektdetails sagt sie, dass sie deren neue Version nicht übernommen hat, und die Schaltfläche Vergleichen zeigt den Unterschied.

<a id="example"></a>

## Beispiel

Eine kleine Vorlage für eine einfache Website in Python, Version 1.0. Die ZIP-Datei enthält:

```
boxmybot-template.yaml
AGENTS.md
LICENSE
app.py
requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

`AGENTS.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
Odpovídej česky.
```

`app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`requirements.txt`:

```
flask
```

`LICENSE`: ein beliebiger Lizenztext, zum Beispiel die MIT-Lizenz.

Version 1.1 derselben Vorlage hat in `boxmybot-template.yaml` nur eine andere Nummer (`version: "1.1"`) und zusätzlich die Datei `boxmybot-migration.md` mit Anweisungen, wie ein Projekt von Version 1.0 umgestellt wird (Beispiel oben im Abschnitt Anweisungen zur Umstellung auf eine neue Version und ist mit dem Skript `sign_template.py` signiert.
