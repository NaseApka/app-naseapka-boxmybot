#!/usr/bin/env python3
"""Project templates for testing (spec features/templates/templates.md).

    make_template_fixtures.py <dir>

Writes into <dir> the example of doc/boxmybot/cs/project-templates.md as a valid
template in versions 1.0 and 1.1 and zips that must be refused, each with the reason in its name.
Versions are signed by the script of the documentation (§Podpis verze,
templates/R15) with the test keys in scripts/template-fixture-keys/: `author`
is the key of the author, `other` another one. Version 1.1 is also there
without a signature, signed with the other key, changed after signing and
with a new key signed by the author.
The result is fixed (no times, Ed25519 signatures are deterministic), so the
zips in tests/fixtures/templates/ stay the same until the example changes.
"""

import os
import shutil
import subprocess
import sys
import tempfile
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "doc" / "boxmybot" / "cs" / "project-templates.md"
KEYS = ROOT / "scripts" / "template-fixture-keys"
STAMP = (2026, 1, 1, 0, 0, 0)
LICENSE = "MIT License\n\nCopyright (c) 2026 Jana Nováková\n"
SIGNATURE = "boxmybot-signature.sig"


def block(doc: str, heading: str) -> str:
    rest = doc[doc.index(heading) + len(heading):]
    rest = rest[rest.index("```"):]
    rest = rest[rest.index("\n") + 1:]
    return rest[: rest.index("```")]


def write(path: Path, files: dict[str, str | bytes]) -> None:
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as zf:
        for name, text in files.items():
            info = zipfile.ZipInfo(name, STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            zf.writestr(info, text if isinstance(text, bytes) else text.encode("utf-8"))


def signer(doc: str):
    """The digest of the script in the documentation, signed by ssh-keygen."""
    script: dict = {"__name__": "sign_template"}
    exec(compile(block(doc, "jako `sign_template.py`:\n"), "sign_template.py", "exec"), script)

    def sign(files: dict[str, str], key: str) -> bytes:
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp) / "template"
            for name, text in files.items():
                target = folder / name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_text(text, encoding="utf-8", newline="")
            content = Path(tmp) / "content"
            content.write_bytes(script["digest"](script["files"](str(folder))))
            # ssh-keygen refuses a private key others can read.
            private = Path(tmp) / "key"
            shutil.copyfile(KEYS / key, private)
            os.chmod(private, 0o600)
            subprocess.run(
                ["ssh-keygen", "-q", "-Y", "sign", "-f", str(private), "-n", "boxmybot-template", str(content)],
                check=True,
                capture_output=True,
            )
            return Path(str(content) + ".sig").read_bytes()

    return sign


def public_key(key: str) -> str:
    return (KEYS / f"{key}.pub").read_text(encoding="utf-8").strip()


def main(out: Path) -> None:
    doc = DOC.read_text(encoding="utf-8")
    sign = signer(doc)
    example = block(doc, "`boxmybot-template.yaml`:\n")
    # The example shortens the key; the test key of the author is put there.
    lines = example.splitlines(keepends=True)
    keyed = lambda key: "".join(
        f"public_key: {public_key(key)}\n" if line.startswith("public_key:") else line for line in lines
    )
    manifest = keyed("author")
    valid = {
        "boxmybot-template.yaml": manifest,
        "AGENTS.md": block(doc, "`AGENTS.md`:\n"),
        "LICENSE": LICENSE,
        "app.py": block(doc, "`app.py`:\n"),
        "requirements.txt": block(doc, "`requirements.txt`:\n"),
    }
    signed = lambda files, key: dict(files, **{SIGNATURE: sign(files, key)})
    out.mkdir(parents=True, exist_ok=True)
    write(out / "valid-web-v-pythonu.zip", signed(valid, "author"))
    write(out / "invalid-path-outside.zip", dict(valid, **{"../evil.txt": "x"}))
    write(out / "invalid-git-folder.zip", dict(valid, **{".git/HEAD": "ref: refs/heads/main\n"}))
    write(out / "invalid-empty.zip", {})
    newer = dict(
        valid,
        **{
            "boxmybot-template.yaml": manifest.replace('version: "1.0"', 'version: "1.1"'),
            "boxmybot-migration.md": block(doc, "například:\n"),
        },
    )
    write(out / "valid-web-v-pythonu-1.1.zip", signed(newer, "author"))
    write(out / "valid-web-v-pythonu-1.1-unsigned.zip", newer)
    other = dict(
        newer, **{"boxmybot-template.yaml": keyed("other").replace('version: "1.0"', 'version: "1.1"')}
    )
    write(out / "valid-web-v-pythonu-1.1-other-key.zip", signed(other, "other"))
    # A change of the key: the new public_key, signed by the previous key.
    write(out / "valid-web-v-pythonu-1.1-new-key.zip", signed(other, "author"))
    changed = signed(newer, "author")
    changed["app.py"] = newer["app.py"] + "# changed after signing\n"
    write(out / "valid-web-v-pythonu-1.1-changed-after-signing.zip", changed)
    bare = {k: v for k, v in valid.items() if k != "boxmybot-template.yaml"}
    write(out / "invalid-no-description.zip", bare)
    write(
        out / "invalid-bad-id.zip",
        dict(valid, **{"boxmybot-template.yaml": manifest.replace("b5c29f0e-", "b5c29f0e")}),
    )
    unkeyed = "".join(line for line in lines if not line.startswith("public_key:"))
    write(out / "invalid-no-public-key.zip", dict(valid, **{"boxmybot-template.yaml": unkeyed}))
    whole = (out / "valid-web-v-pythonu.zip").read_bytes()
    (out / "invalid-damaged.zip").write_bytes(whole[: len(whole) // 2])
    print(f"{out}: {len(list(out.glob('*.zip')))} zipů")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(Path(sys.argv[1]))
