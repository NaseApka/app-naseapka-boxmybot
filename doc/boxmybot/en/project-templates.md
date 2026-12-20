# Project templates

A project template is a ready-made start for work: the project files, and optionally
a license, project settings and starting instructions for the agent. You can create
any number of projects from one template. A created project is independent of the template;
a later change to the template doesn't affect it.

You add a template only in the app window (by choosing the file or dragging it in). The agent
can't add it and can't agree to its license either. Before adding, the window shows the
name, description, author, version, starting instructions and license.

<a id="zip"></a>

## What the zip contains

A template is one `.zip` file. At its root there is:

| Item | Required | Content |
|---|---|---|
| `boxmybot-template.yaml` | yes | template description (below) |
| `files/` | yes | files that are copied into the new project |
| license file, e.g. `LICENSE` | no | license text; lies outside `files/` |
| file with starting instructions, e.g. `PROMPT.md` | no | text for the agent in Markdown |

<a id="manifest"></a>

## Template description

The `boxmybot-template.yaml` file is in YAML format:

| Field | Required | Content |
|---|---|---|
| `id` | yes | a stable identifier made of lowercase letters without accents, digits and hyphens, e.g. `web-firmy`; the app uses it to recognize later versions of the same template |
| `name` | yes | the name the user sees |
| `description` | yes | short description |
| `author` | yes | author |
| `version` | yes | version in the form `1.0.0` |
| `license` | no | path to the license file in the zip, e.g. `LICENSE` |
| `prompt` | no | path to the file with starting instructions, e.g. `PROMPT.md` |
| `settings` | no | project settings (below) |

**License.** If the template has a license, the user must agree to it before adding it
by checking “I agree with the license”. The app saves the text and date of agreement.
In the new project the license is the `TEMPLATE-LICENSE` file.

**Version.** A template with the same `id` and a higher version replaces the older one in the list.
The app refuses a lower or equal version. If the license text changes, a new
agreement is needed. Projects created earlier don't change.

<a id="settings"></a>

## Project settings

The `settings` field may contain:

| Item | Content |
|---|---|
| `network` | addresses the project may reach on the internet, e.g. `pypi.org`, or names of prepared address sets, e.g. `npm` |
| `remote_servers` | remote servers: `name`, `protocol` (`sftp` or `ftps`), `host`, `port` (optional), `username`, `auth` (`password` or `key`), `remote_dir`, `permission` (`read`, `read_write` or `read_write_delete`) |
| `packages` | programs for the project's Linux, Alpine Linux package names |
| `secrets` | secret names with a description (`name`, `description`) that the user should fill in; the value isn't written in the template |
| `agent_notes` | instructions for the agent, added to the starting instructions |

The settings don't apply by themselves. After the project is created, the window shows them item by item
and the user confirms them with the **Apply settings** button; individual items can be
unchecked. This applies even when the agent created the project. The project can be used
before confirming too.

<a id="prompt"></a>

## Starting instructions for the agent

The starting instructions tell the agent how to work with the project. The agent requests them
at the start of work; for a project from a template, the app tells it they exist. The instructions
don't give it any extra permissions.

<a id="refused"></a>

## What the app refuses

The app doesn't add the template, and says why, when:

- the zip is damaged or larger than 50 MB;
- the `boxmybot-template.yaml` description is missing, can't be read or is missing
  a required field;
- some path in the zip leads outside it (contains `..` or starts with `/`);
- the zip contains a link (symlink);
- some file is over 100 MB when unpacked, or all of them together over 1 GB;
- there is a `.git` folder in `files/`;
- the settings contain a password or secret value; only names are given.

The window lists the files the app protects (for example git settings) before adding.
Unconfirmed ones aren't copied into the project.

<a id="example"></a>

## Example

A small template for a simple website in Python. The zip `web-v-pythonu.zip` contains:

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

`LICENSE`: any license text, for example the MIT license.

To make the zip, put all items into one folder and pack the **contents**
of the folder (not the folder itself), so that `boxmybot-template.yaml` is at the root of the zip.
