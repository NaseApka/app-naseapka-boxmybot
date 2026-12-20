#!/usr/bin/env python3
"""Project templates for testing (spec features/templates/templates.md).

    make_template_fixtures.py <dir>

Writes into <dir> the example of doc/boxmybot/cs/project-templates.md as a valid
template (version 1.0.0 and a newer 1.1.0) and zips that must be refused,
each with the reason in its name. The result is fixed (no times), so the
zips in tests/fixtures/templates/ stay the same until the example changes.
"""

import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "doc" / "boxmybot" / "cs" / "project-templates.md"
STAMP = (2026, 1, 1, 0, 0, 0)
LICENSE = "MIT License\n\nCopyright (c) 2026 Jana Nováková\n"


def block(doc: str, heading: str) -> str:
    rest = doc[doc.index(heading) + len(heading):]
    rest = rest[rest.index("```"):]
    rest = rest[rest.index("\n") + 1:]
    return rest[: rest.index("```")]


def write(path: Path, files: dict[str, str]) -> None:
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as zf:
        for name, text in files.items():
            info = zipfile.ZipInfo(name, STAMP)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            zf.writestr(info, text.encode("utf-8"))


def main(out: Path) -> None:
    doc = DOC.read_text(encoding="utf-8")
    manifest = block(doc, "`boxmybot-template.yaml`:\n")
    valid = {
        "boxmybot-template.yaml": manifest,
        "LICENSE": LICENSE,
        "PROMPT.md": block(doc, "`PROMPT.md`:\n"),
        "files/app.py": block(doc, "`files/app.py`:\n"),
        "files/requirements.txt": block(doc, "`files/requirements.txt`:\n"),
    }
    out.mkdir(parents=True, exist_ok=True)
    write(out / "valid-web-v-pythonu-1.0.0.zip", valid)
    newer = dict(valid, **{"boxmybot-template.yaml": manifest.replace("version: 1.0.0", "version: 1.1.0")})
    write(out / "valid-web-v-pythonu-1.1.0.zip", newer)
    password = re.sub(r"(?m)^  agent_notes:", "  password: tajne\n  agent_notes:", manifest)
    write(out / "invalid-password-in-settings.zip", dict(valid, **{"boxmybot-template.yaml": password}))
    write(out / "invalid-path-outside.zip", dict(valid, **{"files/../evil.txt": "x"}))
    no_manifest = {k: v for k, v in valid.items() if k != "boxmybot-template.yaml"}
    write(out / "invalid-missing-manifest.zip", no_manifest)
    whole = (out / "valid-web-v-pythonu-1.0.0.zip").read_bytes()
    (out / "invalid-damaged.zip").write_bytes(whole[: len(whole) // 2])
    print(f"{out}: {len(list(out.glob('*.zip')))} zipů")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    main(Path(sys.argv[1]))
