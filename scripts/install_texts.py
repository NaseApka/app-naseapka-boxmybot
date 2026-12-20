#!/usr/bin/env python3
"""Texts of the installation in the languages of the app (SPEC.md §Jazyk
instalace).

They lie in locales/<language>/install.ftl: simple Fluent messages, one line
each, with variables written as `{ $name }`. Neither a shell script nor NSIS
evaluates Fluent, so nothing else is allowed. The languages and their order
come from `i18n::SOURCES` in src/i18n.rs; the first one is the fallback.

    install_texts.py nsis <file>    writes the NSIS include with the MUI
                                    languages and LangString of all texts

`scripts/release.py scripts` puts the texts into install.sh and install.ps1.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FILE = "install.ftl"
MESSAGE = re.compile(r"([a-z][a-z0-9]*(?:-[a-z0-9]+)*) = (.*)")
VARIABLE = re.compile(r"\{ *\$([a-z][a-z0-9_]*) *\}")
# A text in windows.nsi: $(key_with_underscores).
NSIS_USE = re.compile(r"\$\(([a-z0-9_]+)\)")
# Language code of the app -> language of NSIS (Contrib/Language files).
NSIS_LANGUAGES = {
    "cs": "Czech",
    "sk": "Slovak",
    "en": "English",
    "de": "German",
    "fr": "French",
    "es": "Spanish",
    "pl": "Polish",
    "it": "Italian",
    "pt": "Portuguese",
    "pt-BR": "PortugueseBR",
    "nl": "Dutch",
    "hu": "Hungarian",
    "uk": "Ukrainian",
    "sv": "Swedish",
    "da": "Danish",
    "nb": "Norwegian",
    "fi": "Finnish",
}


class TextsError(Exception):
    pass


def languages(root: Path = ROOT) -> list[str]:
    """Codes of `i18n::SOURCES`, the fallback first."""
    source = (root / "src" / "i18n.rs").read_text(encoding="utf-8")
    block = re.search(r"const SOURCES: &\[\(&str, &str\)\] = &\[(.*?)\];", source, re.DOTALL)
    if not block:
        raise TextsError("src/i18n.rs: nenalezeno SOURCES")
    codes = re.findall(r'\(\s*"([^"]+)"\s*,', block[1])
    if not codes:
        raise TextsError("src/i18n.rs: SOURCES nemá žádný jazyk")
    return codes


def parse(path: Path) -> dict[str, str]:
    """Key -> text with variables as `{ $name }`."""
    texts: dict[str, str] = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        match = MESSAGE.fullmatch(line.rstrip())
        if not match:
            raise TextsError(f"{path}:{number}: čekám jednořádkové `klíč = text`")
        key, text = match[1], match[2]
        if key in texts:
            raise TextsError(f"{path}:{number}: klíč {key} je dvakrát")
        text = VARIABLE.sub(lambda m: "{ $" + m[1] + " }", text)
        if re.search(r"[{}]", VARIABLE.sub("", text)):
            raise TextsError(f"{path}:{number}: dovolená je jen proměnná {{ $název }}")
        texts[key] = text
    return texts


def load(root: Path = ROOT) -> dict[str, dict[str, str]]:
    """Language -> texts, in the order of `i18n::SOURCES`."""
    result = {}
    for code in languages(root):
        path = root / "locales" / code / FILE
        if not path.exists():
            raise TextsError(f"chybí {path.relative_to(root)}")
        result[code] = parse(path)
    return result


def variables(text: str) -> set[str]:
    return set(VARIABLE.findall(text))


def split(text: str) -> list[tuple[str, str]]:
    """(literal, variable) pairs; the last variable is empty."""
    parts = VARIABLE.split(text)
    return [(parts[i], parts[i + 1] if i + 1 < len(parts) else "") for i in range(0, len(parts), 2)]


def sh_case(texts: dict[str, dict[str, str]]) -> str:
    """Branches of `case "$LANG_CODE:$1"` in install.sh; a variable { $x }
    is ${v_x}, set by the caller of t()."""
    lines = []
    for code, messages in texts.items():
        for key, text in messages.items():
            body = "".join(
                re.sub(r'([\\"$`])', r"\\\1", literal) + (f"${{v_{name}}}" if name else "")
                for literal, name in split(text)
            )
            lines.append(f"        {code}:{key}) printf '%s' \"{body}\" ;;")
    return "\n".join(lines)


def ps_table(texts: dict[str, dict[str, str]]) -> str:
    """Body of the $Texts table in install.ps1; T() replaces { $x }."""
    out = []
    for code, messages in texts.items():
        out.append(f"    '{code}' = @{{")
        for key, text in messages.items():
            out.append(f"        '{key}' = '{text.replace(chr(39), chr(39) * 2)}'")
        out.append("    }")
    return "\n".join(out)


def nsis(texts: dict[str, dict[str, str]], script: str) -> str:
    """MUI languages (the fallback first, NSIS falls back to it) and LangString
    of the texts the NSIS `script` uses. A key a-b is $(a_b); a variable { $x }
    is $T_x, which windows.nsi sets before it shows the text."""
    keys = {k.replace("_", "-") for k in NSIS_USE.findall(script)}
    texts = {code: {k: t for k, t in m.items() if k in keys} for code, m in texts.items()}
    names = []
    for code in texts:
        if code not in NSIS_LANGUAGES:
            raise TextsError(f"NSIS nemá jazyk pro {code} (scripts/install_texts.py NSIS_LANGUAGES)")
        names.append(NSIS_LANGUAGES[code])
    used = sorted({v for messages in texts.values() for t in messages.values() for v in variables(t)})
    out = ["; Made by scripts/install_texts.py from locales/*/install.ftl; do not edit."]
    out += [f"Var T_{name}" for name in used]
    # Every variable is set, also those that only some builds use.
    out += ["!macro ClearTextVariables", *(f'  StrCpy $T_{n} ""' for n in used), "!macroend"]
    out += [f'!insertmacro MUI_LANGUAGE "{name}"' for name in names]
    for (code, messages), name in zip(texts.items(), names):
        for key, text in messages.items():
            body = "".join(
                literal.replace("$", "$$").replace('"', '$\\"') + (f"$T_{v}" if v else "")
                for literal, v in split(text)
            )
            out.append(f'LangString {key.replace("-", "_")} ${{LANG_{name.upper()}}} "{body}"')
    return "\n".join(out) + "\n"


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[0] != "nsis":
        print(__doc__, file=sys.stderr)
        return 2
    try:
        script = (ROOT / "installer" / "windows.nsi").read_text(encoding="utf-8")
        Path(argv[1]).write_text(nsis(load(), script), encoding="utf-8")
    except (TextsError, OSError) as e:
        print(f"install_texts.py: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
