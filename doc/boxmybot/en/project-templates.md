# Project templates

A project template is a ready-made start for work: files and folders that appear
in a new project. You can create any number of projects from one template.
A template has versions. A project remembers which template and version it came
from. When a newer version comes out, the app offers it for the project and,
once the user agrees, the agent moves the project to it.

You add a template only in the app window, either from a file (by choosing or
dragging in the zip) or from a link (by pasting the address). The agent can't
add a template or upload its new version. Before adding, the window shows the
name, the version, the origin (a file, or the server of the link) and the
content of the template as a tree of folders and files with their sizes.

<a id="zip"></a>

## What the zip contains

A template is one `.zip` file with the files and folders of the project. Its
content appears in a new project in the same structure as in the zip. The
exceptions are the two files describing the template, `boxmybot-template.yaml`
and `boxmybot-migration.md`. The app reads them but doesn't copy them into the
project.

To make the zip, put the project files into one folder and pack its
**content** (not the folder itself). Both description files must be in the
root of the zip.

<a id="manifest"></a>

## Template description: identifier, name and version

The root of the zip must contain the file `boxmybot-template.yaml` in UTF-8:

```yaml
id: b5c29f0e-a192-4e75-a416-8d7685c06619
name: Web v Pythonu
version: "1.0"
public_key: ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAA… autor@example.cz
```

- **`id`** is the identifier of the template in the form of a UUID
  (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, hexadecimal digits). Generate it
  randomly once and don't change it between versions; that's how the app
  knows it's the same template. You can generate it for example with the
  command `uuidgen` (macOS, Linux), in PowerShell with `[guid]::NewGuid()` or
  in Python with `python3 -c "import uuid; print(uuid.uuid4())"`. Letter case
  doesn't matter.
- **`name`** is the name of the template, 1 to 60 characters, as users will
  see it. The name of the zip file no longer matters. Two different templates
  may have the same name; the window shows both the name and the version.
- **`version`** is the version number: 1 to 4 non-negative whole numbers
  separated by dots (`2`, `2.3`, `2.3.1`). Versions are compared numerically
  part by part and a missing part is 0, so `2.3` is the same as `2.3.0` and
  `2.10` is newer than `2.9`. Put the number in quotes so that YAML doesn't
  read it as a decimal number. Without quotes the app refuses such a version;
  it accepts a whole number (`version: 2`).
- **`public_key`** is the author's public key in OpenSSH format, Ed25519 type
  only (the line `ssh-ed25519 AAAA…` from the `.pub` file; a comment at the end
  doesn't matter). That's how the app knows that later versions come from you
  (see Version signature).

<a id="migration"></a>

## Instructions for moving to a new version

For every version except the first, add the file `boxmybot-migration.md`
(UTF-8) to the root of the zip. It contains instructions for the agent on how
to move a project from the **previous** version to **this** one. The zip of
each version carries instructions only for its own version. When a project
skips several versions, the agent gets the instructions of all missing
versions one by one, from the lowest.

Write specifically what changed and what the agent should do, for example:

```markdown
Verze 1.1 přechází z Flasku na FastAPI.

- Přepiš routy z app.py do main.py ve stylu FastAPI.
- V requirements.txt nahraď flask za fastapi a uvicorn.
- Spouštěj aplikaci příkazem uvicorn main:app --host 0.0.0.0 --port 8000.
- Upravené soubory uživatele zachovej; když si nejsi jistý, zeptej se.
```

The instructions don't need to repeat the list of added, changed and removed
files. The app gives it to the agent and to the user itself.

<a id="signature"></a>

## Version signature

Every version except the first must be signed with your private key. When
adding a template, the app remembers the `public_key` from the version it
added the template with, and checks every later version against it. That's
how it knows a version comes from you, even when the user gets it through a
link or a file from someone else.

**You create the key once** with the command (macOS, Linux and Windows with
OpenSSH):

```
ssh-keygen -t ed25519 -f boxmybot-autor -C autor@example.cz
```

This creates the private key `boxmybot-autor` and the public key
`boxmybot-autor.pub`. Put the contents of the `.pub` file into `public_key` in
`boxmybot-template.yaml`. Don't give the private key to anyone and don't put
it into the template or a repository.

**You sign a version** with the attached script (below). Put the files of the
version into one folder, including `boxmybot-template.yaml` and, if any,
`boxmybot-migration.md`, and run:

```
python3 sign_template.py web-v-pythonu boxmybot-autor web-v-pythonu-1.1.zip
```

The script computes a fingerprint of the content, signs it with the
`ssh-keygen` program and builds the zip together with the signature
`boxmybot-signature.sig`. It needs only Python 3 and OpenSSH. The signature
covers all files of the zip, so don't change anything after signing,
otherwise the signature stops being valid.

**Changing the key.** If you want to change the key, create a new one, put its
`.pub` into `public_key` of the next version and sign that version still with
the **current** key. The app accepts it without a warning and from then on
checks with the new key.

**What the user sees.** The app accepts a version signed with your key without
a warning. A version without a signature (the signature is missing, can't be
read or someone changed a file after signing) or signed with a different key
is not accepted until the user explicitly accepts it with the Accept anyway
button after the red warning "WARNING: the version has no signature of the author. It may not come from the author of the template." or "WARNING: the version is signed with a different key than before. It may not come from the author of the template."
The agent can't influence signatures or acceptance.

**If the key leaks**, anyone can release a version that the app accepts as
genuine. So protect the key. If it leaks, release the template again with a
new `id` and a new key and tell users to add the new template.

<a id="sign-script"></a>

### Signing script

Save it as `sign_template.py`:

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

## New version

**Template from a file.** In the list of templates choose Upload new version
for the template and pick the zip, or drag the zip onto the list of templates.
The app accepts the new version only if the zip has the same `id` and a higher
`version` than the last accepted version. Otherwise it refuses it with the
reason ("The file is a different template", "Version 1.0 is not newer than
1.1") and the template stays unchanged. The content checks are the same as
when adding.

**Template from a link.** You don't upload a new version anywhere. Just
publish it on the server (see below) and the app finds it by itself at the
next check.

**What the user sees.** The app checks for a new version when a project from
the template is allowed for an agent, when the user chooses Check for new
version in the project detail, and when the agent asks. If the newest version
is higher than the version of the project, a request appears at the top of the
main window. It contains the project, the template, the origin, the version of
the project, the new version, the instructions of all missing versions and the
list of changed files. The user confirms or declines it. Declining changes
nothing and the request appears again at the next check.

**Moving the project.** After confirmation the app saves the current state of
the project so that you can go back to it, and the agent moves the project
step by step, version by version. For each file it learns whether the user
changed it since the previous version. It replaces an unchanged file with the
new version and merges a changed one so that the user's edits aren't lost;
if it isn't sure, it asks. A project without git doesn't start the move and
the app offers to turn git on. A move in progress survives a restart of the
app.

Projects created from the template earlier never change without the user's
confirmation.

<a id="link"></a>

## Publishing on a link

Instead of a file you can publish the template on your own server, for example
for the participants of a course. The user pastes an `https://` link into the
app and the app downloads new versions from it by itself. The link may contain
a token, such as `https://course.example.com/templates/web?token=…`. The app
keeps it like a password: it doesn't show it (the window shows only the server
of the link), doesn't write it into the logs and doesn't pass it to the agent
or into Linux. The link must use HTTPS with a valid certificate and may
redirect only to `https://` again.

**List of versions.** For a `GET` request on the link the server returns JSON
(`Content-Type: application/json`, at most 1 MB):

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

- `boxmybot_template_source` is the version of this interface, for now always `1`.
- `id` is the identifier of the template from `boxmybot-template.yaml`.
- `versions` contains all versions that can be downloaded. The newest is the
  one with the highest `version`; the order in the list doesn't matter.
- `url` is the address of the zip of the version, either an absolute
  `https://` one or relative to the link. It may carry its own token.
- `sha256` is the checksum of the zip (for example `sha256sum 1.1.zip`, in
  PowerShell `Get-FileHash 1.1.zip`).

**Downloading a version.** The app downloads the zip with a `GET` request on
its `url` and checks that it matches `sha256` and that its
`boxmybot-template.yaml` has the same `id` and `version` as the entry in the
list. It refuses a faulty version with the reason. It waits at most 30
seconds for each response.

**Don't delete older versions.** A project that skipped several versions needs
to download all the missing ones, because each carries its own instructions.

<a id="invalid-link"></a>

## Invalid link

When a user should lose the template, for example after leaving a course,
answer both the request for the list of versions and for the zip with the HTTP
status **401, 403, 404 or 410**. The app then tells the user: "The template
can't be updated: the link is no longer valid, for example after leaving a
course. The project stayed unchanged." and offers to paste a new link.

Any other error, that is another HTTP status, invalid JSON, a timeout or an
unavailable network, means that the source isn't answering right now. The app
tries again at the next check and doesn't change the project.

An invalid link doesn't spoil projects already moved, nor a move in progress
with versions already downloaded.

Other messages for a template from a link:

- **The link belongs to another template**: the version list has a different `id` than the template. The app behaves as with an invalid link and asks for the link to the right template.
- **The template has no saved link**: the template was restored from a backup without the recovery code. The app does not look for new versions until the user pastes the link again.
- **A version from the source is faulty**: the zip does not match its `sha256`, has a different `id` or `version`, or is not valid. The app gives the reason, leaves the project unchanged and tries again at the next check.

<a id="prompt"></a>

## Recommended files

The app neither requires nor reads them, but these are useful in a template:

| File | What for |
|---|---|
| `AGENTS.md` | instructions for the agent: how to work with the project, what to run, what to watch out for; agents find and read it in the project themselves |
| `LICENSE` | the terms under which people may use the template; the app doesn't check them |

<a id="settings"></a>

## Project settings

A template doesn't set allowed addresses, remote servers or secrets. If the
project needs internet access, write in `AGENTS.md` that the agent should ask
for it. The user sees the request in the window and decides.

<a id="refused"></a>

## What the app refuses

The app doesn't accept the template or its version and says why when:

- the zip is damaged or larger than 50 MB;
- the root of the zip has no `boxmybot-template.yaml`, or it lacks a valid
  `id`, `name`, `version` or `public_key`;
- the zip contains nothing besides the template description files;
- a path in the zip leads outside it (contains `..` or starts with `/`);
- the zip contains a link (symlink);
- a file is over 100 MB unpacked, or all files together over 1 GB;
- the zip contains a `.git` folder;
- a later version doesn't have a valid signature of your key and the user
  doesn't accept it after the warning (see Version signature);
- a version from a link doesn't match its `sha256`, or has a different `id`
  or `version` than the entry in the list of versions.

Files that can run commands on the computer by themselves (for example editor
settings in the `.vscode` folder) are listed by the window before adding and
before moving to a new version. Unconfirmed ones are not created in the
project. A file the user changed is not overwritten by the move. The project
detail says that its new version wasn't taken over and the Compare button
shows the difference.

<a id="example"></a>

## Example

A small template for a simple website in Python, version 1.0. The zip contains:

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

`LICENSE`: any license text, for example the MIT license.

Version 1.1 of the same template has only a different number in
`boxmybot-template.yaml` (`version: "1.1"`) and in addition the file
`boxmybot-migration.md` with instructions on how to move a project from
version 1.0 (the example above in the section Instructions for moving to a new
version), and it is signed with the script `sign_template.py`.
