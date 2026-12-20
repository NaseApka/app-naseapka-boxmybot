# Projektvorlagen

Eine Projektvorlage ist ein vorbereiteter Arbeitsbeginn: Projektdateien, eventuell
eine Lizenz, Projekteinstellungen und Startanweisungen für den Agenten. Aus einer Vorlage lassen sich
beliebig viele Projekte anlegen. Ein angelegtes Projekt ist von der Vorlage unabhängig,
spätere Änderungen der Vorlage betreffen es nicht.

Eine Vorlage fügen Sie nur im App-Fenster hinzu (Datei wählen oder hineinziehen). Der Agent kann sie
nicht hinzufügen und auch ihrer Lizenz nicht zustimmen. Vor dem Hinzufügen zeigt das Fenster
Name, Beschreibung, Urheberschaft, Version, Startanweisungen und Lizenz.

<a id="zip"></a>

## Inhalt des Zips

Eine Vorlage ist eine einzelne `.zip`-Datei. In ihrer Wurzel liegen:

| Eintrag | Pflicht | Inhalt |
|---|---|---|
| `boxmybot-template.yaml` | ja | Beschreibung der Vorlage (siehe unten) |
| `files/` | ja | Dateien, die ins neue Projekt kopiert werden |
| Lizenzdatei, z. B. `LICENSE` | nein | Lizenztext; liegt außerhalb von `files/` |
| Datei mit Startanweisungen, z. B. `PROMPT.md` | nein | Text für den Agenten in Markdown |

<a id="manifest"></a>

## Beschreibung der Vorlage

Die Datei `boxmybot-template.yaml` ist im YAML-Format:

| Feld | Pflicht | Inhalt |
|---|---|---|
| `id` | ja | feste Kennung aus Kleinbuchstaben ohne Umlaute, Ziffern und Bindestrichen, z. B. `web-firmy`; daran erkennt die App weitere Versionen derselben Vorlage |
| `name` | ja | Name, den die Nutzenden sehen |
| `description` | ja | kurze Beschreibung |
| `author` | ja | Urheberschaft |
| `version` | ja | Version in der Form `1.0.0` |
| `license` | nein | Pfad zur Lizenzdatei im Zip, z. B. `LICENSE` |
| `prompt` | nein | Pfad zur Datei mit Startanweisungen, z. B. `PROMPT.md` |
| `settings` | nein | Projekteinstellungen (siehe unten) |

**Lizenz.** Hat die Vorlage eine Lizenz, muss ihr vor dem Hinzufügen per Häkchen
„Ich stimme der Lizenz zu“ zugestimmt werden. Die App speichert Text und Datum der Zustimmung.
Im neuen Projekt liegt die Lizenz als Datei `TEMPLATE-LICENSE`.

**Version.** Eine Vorlage mit gleicher `id` und höherer Version ersetzt in der Liste die ältere.
Eine niedrigere oder gleiche Version lehnt die App ab. Ändert sich der Lizenztext, ist
eine neue Zustimmung nötig. Früher angelegte Projekte ändern sich nicht.

<a id="settings"></a>

## Projekteinstellungen

Das Feld `settings` kann enthalten:

| Eintrag | Inhalt |
|---|---|
| `network` | Adressen, die das Projekt im Internet erreichen darf, z. B. `pypi.org`, oder Namen vorbereiteter Adressgruppen, z. B. `npm` |
| `remote_servers` | entfernte Server: `name`, `protocol` (`sftp` oder `ftps`), `host`, `port` (optional), `username`, `auth` (`password` oder `key`), `remote_dir`, `permission` (`read`, `read_write` oder `read_write_delete`) |
| `packages` | Programme für das Linux des Projekts, Paketnamen von Alpine Linux |
| `secrets` | Namen von Geheimnissen mit Beschreibung (`name`, `description`), die ergänzt werden sollen; der Wert steht nicht in der Vorlage |
| `agent_notes` | Anweisungen für den Agenten, werden an die Startanweisungen angehängt |

Die Einstellungen gelten nicht von selbst. Nach dem Anlegen des Projekts zeigt das Fenster sie Punkt für Punkt,
und Sie bestätigen sie mit **Einstellungen übernehmen**; einzelne Punkte lassen sich
abwählen. Das gilt auch, wenn der Agent das Projekt angelegt hat. Das Projekt ist
auch vor der Bestätigung nutzbar.

<a id="prompt"></a>

## Startanweisungen für den Agenten

Startanweisungen sagen dem Agenten, wie er mit dem Projekt arbeiten soll. Der Agent ruft sie
zu Beginn der Arbeit ab; die App teilt ihm bei einem Projekt aus einer Vorlage mit, dass es sie gibt. Die Anweisungen
geben ihm keine zusätzlichen Rechte.

<a id="refused"></a>

## Was die App ablehnt

Die App fügt die Vorlage nicht hinzu und nennt den Grund, wenn:

- das Zip beschädigt oder größer als 50 MB ist;
- die Beschreibung `boxmybot-template.yaml` fehlt, nicht lesbar ist oder ein
  Pflichtfeld fehlt;
- ein Pfad im Zip aus ihm herausführt (enthält `..` oder beginnt mit `/`);
- das Zip eine Verknüpfung (Symlink) enthält;
- eine Datei entpackt über 100 MB oder alle zusammen über 1 GB haben;
- in `files/` ein Ordner `.git` liegt;
- die Einstellungen ein Passwort oder einen Geheimniswert enthalten; erlaubt sind nur Namen.

Dateien, die die App schützt (z. B. Git-Einstellungen), listet das Fenster vor dem Hinzufügen
auf. Nicht bestätigte werden nicht ins Projekt kopiert.

<a id="example"></a>

## Beispiel

Eine kleine Vorlage für eine einfache Website in Python. Das Zip `web-v-pythonu.zip` enthält:

```
boxmybot-template.yaml
LICENSE
PROMPT.md
files/app.py
files/requirements.txt
```

`boxmybot-template.yaml`:

```yaml
id: web-v-pythonu
name: Jednoduchý web v Pythonu
description: Webová stránka s Flaskem, kterou agent spustí a ukáže.
author: Jana Nováková
version: 1.0.0
license: LICENSE
prompt: PROMPT.md
settings:
  network:
    - pypi.org
    - files.pythonhosted.org
  packages:
    - py3-pip
  secrets:
    - name: CONTACT_EMAIL
      description: E-mail, na který mají chodit zprávy z formuláře
  agent_notes: Odpovídej česky a změny ukazuj snímkem stránky.
```

`PROMPT.md`:

```markdown
Projekt je jednoduchý web ve Flasku. Nejdřív nainstaluj závislosti
z requirements.txt, spusť app.py na pozadí a pošli snímek stránky.
```

`files/app.py`:

```python
from flask import Flask

app = Flask(__name__)


@app.route("/")
def home():
    return "<h1>Ahoj z BoxMyBot</h1>"


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
```

`files/requirements.txt`:

```
flask
```

`LICENSE`: beliebiger Lizenztext, z. B. die MIT-Lizenz.

Das Zip erstellen Sie, indem Sie alle Einträge in einen Ordner legen und den **Inhalt**
des Ordners packen (nicht den Ordner selbst), damit `boxmybot-template.yaml` in der Wurzel des Zips liegt.
