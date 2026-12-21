#!/usr/bin/env python3
"""Checks the texts for the user (template-rust-desktop SPEC.md §Překlady).

1. every key used by the code exists and gets exactly its variables,
2. no text is unused,
3. all languages have the same keys and variables,
4. no Czech text is written directly in the code outside tests and comments,
5. the texts of the installation (locales/*/install.ftl, SPEC.md §Jazyk
   instalace) have the allowed form, the same keys and variables in all
   languages, and the scripts in installer/ use exactly them,
6. every entry of CHANGELOG.yaml has `title` and `text` in all languages of
   `i18n::SOURCES` (a map by language); a single-language app may write
   plain strings (SPEC.md §Changelog a verze). The Rust test
   `changelog::tests::repo_changelog_is_valid` checks the same; this check
   needs PyYAML and is skipped with a warning without it.

Text without diacritics is not recognised as Czech; code review covers that.

Run from the app root: `python3 scripts/check_i18n.py`
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

import install_texts

LOCALES = Path("locales")
FALLBACK = "cs"
CZECH = re.compile(r"[áčďéěíňóřšťúůýž]", re.IGNORECASE)
TOKEN = re.compile(
    r"""//[^\n]*|/\*.*?\*/|r(?P<h>#*)".*?"(?P=h)|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\\n])'""",
    re.DOTALL,
)
TESTS = re.compile(r"^#\[cfg\(test\)\]\nmod \w+ \{.*?^\}", re.MULTILINE | re.DOTALL)
CALL = re.compile(r"(?<![\w.])(?:i18n::)?(tr|tr_args)\(\s*")
# Used by i18n.rs itself through its private function.
INTERNAL_KEYS = {"language-name"}
# How the files in installer/ use a text of install.ftl.
INSTALL_USES = {
    "install.sh": re.compile(r"\$\(t ([a-z0-9-]+)"),
    "install.ps1": re.compile(r"\(T '([a-z0-9-]+)'"),
    "windows.nsi": install_texts.NSIS_USE,
}


def check_install() -> list[str]:
    try:
        texts = install_texts.load(Path("."))
    except install_texts.TextsError as e:
        return [str(e)]
    problems = []
    first, *others = texts
    reference = texts[first]
    for code in others:
        for key in sorted(reference.keys() ^ texts[code].keys()):
            problems.append(f"{code}/install.ftl: klíč {key} není ve všech jazycích")
        for key in sorted(reference.keys() & texts[code].keys()):
            if install_texts.variables(reference[key]) != install_texts.variables(texts[code][key]):
                problems.append(f"{code}/install.ftl: {key} má jiné proměnné než {first}")
    used = set()
    for name, pattern in INSTALL_USES.items():
        for key in pattern.findall((Path("installer") / name).read_text(encoding="utf-8")):
            key = key.replace("_", "-")
            used.add(key)
            if key not in reference:
                problems.append(f"installer/{name}: neznámý klíč {key} (install.ftl)")
    for key in sorted(reference.keys() - used):
        problems.append(f"install.ftl: nepoužitý klíč {key}")
    return problems


def check_changelog(root: Path = Path(".")) -> list[str]:
    try:
        languages = install_texts.languages(root)
    except install_texts.TextsError as e:
        return [str(e)]
    try:
        import yaml  # type: ignore
    except ImportError:
        print("VAROVÁNÍ: yaml není k dispozici, jazyky CHANGELOG.yaml kontroluje jen cargo test",
              file=sys.stderr)
        return []
    try:
        entries = yaml.safe_load((root / "CHANGELOG.yaml").read_text(encoding="utf-8"))
    except (OSError, yaml.YAMLError) as e:
        return [f"CHANGELOG.yaml: {e}"]
    if not isinstance(entries, list):
        return ["CHANGELOG.yaml: čekám seznam záznamů"]
    problems = []
    for number, entry in enumerate(entries, 1):
        if not isinstance(entry, dict):
            problems.append(f"CHANGELOG.yaml: záznam {number} není mapa")
            continue
        for field in ("title", "text"):
            where = f"CHANGELOG.yaml: záznam {number}, {field}"
            value = entry.get(field)
            if isinstance(value, str):
                if len(languages) > 1:
                    problems.append(f"{where}: vícejazyčná appka píše mapu {languages}")
                elif not value.strip():
                    problems.append(f"{where}: prázdný text")
            elif isinstance(value, dict):
                for code in sorted(set(map(str, value)) - set(languages)):
                    problems.append(f"{where}: neznámý jazyk {code}")
                for code in languages:
                    text = value.get(code)
                    if not isinstance(text, str) or not text.strip():
                        problems.append(f"{where}: chybí jazyk {code}")
            else:
                problems.append(f"{where}: chybí text")
    return problems


def blank(text: str) -> str:
    """The same number of lines, so that reported line numbers stay right."""
    return "\n" * text.count("\n")


def load(path: Path) -> dict[str, set[str]]:
    """Key -> names of its variables."""
    texts: dict[str, set[str]] = {}
    key = None
    for line in path.read_text(encoding="utf-8").splitlines():
        match = re.match(r"([a-zA-Z][\w-]*)\s*=", line)
        if match:
            key = match[1]
            texts[key] = set()
        elif line and not line[0].isspace() and line[0] != "}":
            key = None
        if key:
            texts[key] |= set(re.findall(r"\$([\w-]+)", line))
    return texts


def line_of(text: str, position: int) -> int:
    return text.count("\n", 0, position) + 1


def call_text(source: str, start: int) -> str:
    """Arguments of the call whose opening bracket ends at `start`."""
    depth, i = 1, start
    while i < len(source) and depth:
        token = TOKEN.match(source, i)
        if token:
            i = token.end()
            continue
        depth += {"(": 1, ")": -1}.get(source[i], 0)
        i += 1
    return source[start : i - 1]


def main() -> int:
    problems: list[str] = []
    languages = {p.parent.name: load(p) for p in sorted(LOCALES.glob("*/app.ftl"))}
    if FALLBACK not in languages:
        print(f"CHYBA: chybí {LOCALES / FALLBACK / 'app.ftl'}", file=sys.stderr)
        return 1
    texts = languages[FALLBACK]
    for code, other in languages.items():
        for key in sorted(texts.keys() ^ other.keys()):
            problems.append(f"{code}: klíč {key} není ve všech jazycích")
        for key in sorted(texts.keys() & other.keys()):
            if texts[key] != other[key]:
                problems.append(f"{code}: {key} má jiné proměnné než {FALLBACK}")

    used = set(INTERNAL_KEYS)
    for path in sorted(Path("src").rglob("*.rs")):
        source = TESTS.sub(lambda m: blank(m[0]), path.read_text(encoding="utf-8"))
        for token in TOKEN.finditer(source):
            if token[0].startswith(("//", "/*")) or not CZECH.search(token[0]):
                continue
            # Values of a data format (CHANGELOG.yaml), not texts for the user.
            if source[: token.start()].endswith("rename = "):
                continue
            problems.append(
                f"{path}:{line_of(source, token.start())}: český text patří do {LOCALES}/"
            )

        code = TOKEN.sub(
            lambda m: blank(m[0]) if m[0].startswith(("//", "/*")) else m[0], source
        )
        for call in CALL.finditer(code):
            if code[: call.start()].endswith("fn "):
                continue
            where = f"{path}:{line_of(code, call.start())}"
            arguments = call_text(code, call.end())
            key = re.match(r'"([^"]*)"', arguments)
            if not key:
                problems.append(f"{where}: klíč musí být napsaný přímo ve volání")
                continue
            used.add(key[1])
            if key[1] not in texts:
                problems.append(f"{where}: neznámý klíč {key[1]}")
                continue
            given = set(re.findall(r'\(\s*"([\w-]+)"\s*,', arguments[key.end() :]))
            if given != texts[key[1]]:
                problems.append(
                    f"{where}: {key[1]} čeká proměnné {sorted(texts[key[1]])},"
                    f" dostává {sorted(given)}"
                )
    for key in sorted(texts.keys() - used):
        problems.append(f"nepoužitý klíč {key}")

    problems += check_install()
    problems += check_changelog()
    for problem in problems:
        print(f"CHYBA: {problem}", file=sys.stderr)
    if problems:
        return 1
    print(f"Texty prošly kontrolou ({len(texts)} klíčů, {len(languages)} jazyků).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
