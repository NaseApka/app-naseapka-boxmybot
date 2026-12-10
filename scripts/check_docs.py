#!/usr/bin/env python3
"""Kontrola dokumentace appky v `doc/`.

Ověřuje to, co jde ověřit pravidlem, ne úsudkem (architecture.md §Provozní
dokumentace appky):

1. tři dokumenty existují a nejsou jen kostra ze šablony,
2. každá povinná proměnná z `configuration.yaml` je v `doc/operations.md`
   popsaná,
3. v `doc/` neleží nic, co vypadá jako hodnota tajemství,
4. `LICENSE` v kořeni repa existuje a není prázdný (§Licence appky).

Posouzení srozumitelnosti a shody se skutečností dělá implementátor, ne
tenhle skript.

Spouští se z kořene repa appky: `python3 scripts/check_docs.py`
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

DOC_DIR = Path("doc")
REQUIRED_DOCS = ("concepts.md", "operations.md", "development.md")

# Řetězce, kterými začínají skutečné přístupové údaje. Dokumentace má jmenovat
# proměnné a říkat, kde se hodnota získá — hodnotu samotnou nikdy.
SECRET_PATTERNS = (
    (r"\bghp_[A-Za-z0-9]{20,}", "token GitHubu"),
    (r"\bgithub_pat_[A-Za-z0-9_]{20,}", "token GitHubu"),
    (r"\bsk-[A-Za-z0-9]{20,}", "klíč k AI API"),
    (r"\bAKIA[0-9A-Z]{16}\b", "přístupový klíč AWS"),
    (r"\bhvs\.[A-Za-z0-9_-]{20,}", "token Vaultu"),
    (r"-----BEGIN [A-Z ]*PRIVATE KEY-----", "soukromý klíč"),
    (r"postgres(?:ql)?://[^\s:]+:[^\s@]{6,}@", "heslo v připojovacím řetězci"),
)

# Věty, které zůstaly z kostry — dokument, ve kterém pořád jsou, nikdo nevyplnil.
# Split so init.sh, which rewrites the placeholder in *.py, leaves the marker intact.
SKELETON_MARKERS = ("KOSTRA:", "__APP" + "_ID__")


def fail(msg: str) -> None:
    print(f"CHYBA: {msg}", file=sys.stderr)


def required_variables() -> list[str]:
    path = Path("configuration.yaml")
    if not path.is_file():
        return []
    text = path.read_text(encoding="utf-8")
    try:
        data = json.loads(text)
    except json.JSONDecodeError:
        try:
            import yaml  # type: ignore
        except ImportError:
            print(
                "VAROVÁNÍ: configuration.yaml není JSON a yaml není k dispozici;"
                " kontrola proměnných přeskočena",
                file=sys.stderr,
            )
            return []
        data = yaml.safe_load(text)
    variables = (data or {}).get("variables") or {}
    return [name for name, meta in variables.items() if (meta or {}).get("required")]


def main() -> int:
    problems = 0

    license_file = Path("LICENSE")
    if not license_file.is_file() or not license_file.read_text(encoding="utf-8").strip():
        fail("LICENSE v kořeni repa chybí nebo je prázdný")
        problems += 1

    if not DOC_DIR.is_dir():
        fail("chybí adresář doc/")
        return 1

    texts: dict[str, str] = {}
    for name in REQUIRED_DOCS:
        path = DOC_DIR / name
        if not path.is_file():
            fail(f"chybí {path}")
            problems += 1
            continue
        text = path.read_text(encoding="utf-8")
        texts[name] = text
        left = [m for m in SKELETON_MARKERS if m in text]
        if left:
            fail(f"{path} je pořád kostra ze šablony (zbylo: {', '.join(left)})")
            problems += 1

    ops = texts.get("operations.md", "")
    for variable in required_variables():
        if variable not in ops:
            fail(f"povinná proměnná {variable} není popsaná v doc/operations.md")
            problems += 1

    for path in sorted(DOC_DIR.rglob("*")):
        if not path.is_file():
            continue
        content = path.read_text(encoding="utf-8", errors="replace")
        for pattern, label in SECRET_PATTERNS:
            if re.search(pattern, content):
                fail(
                    f"{path} obsahuje něco, co vypadá jako {label}"
                    " — dokumentace jmenuje proměnné a zdroje, ne hodnoty"
                )
                problems += 1

    if problems:
        print(f"\nNalezeno {problems} problémů v dokumentaci.", file=sys.stderr)
        return 1

    print("Dokumentace v doc/ prošla kontrolou.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
