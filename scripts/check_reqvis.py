#!/usr/bin/env python3
"""Kontrola formátu požadavků `req/` a vizualizací `vis/`.

Formát je formát panelu cml (app-naseapka-cml
spec/features/sessions/panel.md); tenhle skript ho hlídá v CI, panel cml má
vlastní parser téhož formátu. Ověřuje:

1. nadpisy položek `## R<n> · <typ> · <zdroj>` se známým typem a zdrojem,
2. jedinečná čísla v souboru a odkazy `[[id]]` jen na existující položky,
3. jména vizualizací `<oblast>/<jméno>[.<varianta>].puml`, hlavičku `' req:` jen
   s existujícími položkami a `' type:` ze známé sady, `@start…`/`@end…` pár,
4. grafy `<oblast>/<jméno>[.<varianta>].vl.json`: JSON objekt, `usermeta.type`
   `chart`, `usermeta.req` jen s existujícími položkami; odkazy `graf: <id>`
   ve wireframech jen na existující grafy.

Spouští se z kořene repa appky: `python3 scripts/check_reqvis.py`
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

REQ_DIR = Path("req")
VIS_DIR = Path("vis")
REQ_TYPES = {"scénář", "funkční", "kvalitativní", "omezení", "rozhraní"}
REQ_SOURCES = {"zákazník", "konzultant"}
VIS_TYPES = {"er", "wireframe", "state", "sequence", "deployment", "chart", "other"}

AREA = r"[a-z0-9][a-z0-9-]*"
HEADING = re.compile(r"^## (R[1-9][0-9]*) · (\S+) · (\S+)\s*$")
LINK = re.compile(r"\[\[([^\]\s]+)\]\]")
VIS_NAME = re.compile(rf"^{AREA}(?:\.{AREA})?\.puml$")
HEADER = re.compile(r"^'\s*([a-z]+):\s*(.*)$")
CHART_NAME = re.compile(rf"^{AREA}(?:\.{AREA})?\.vl\.json$")
CHART_REF = re.compile(rf"graf:\s*({AREA}/{AREA}(?:#{AREA})?)")


def vis_id(path: Path) -> str:
    name = path.name.removesuffix(".vl.json").removesuffix(".puml")
    base, _, variant = name.partition(".")
    return f"{path.parent.name}/{base}" + (f"#{variant}" if variant else "")


def check_req(problems: list[str]) -> set[str]:
    ids: set[str] = set()
    links: list[tuple[str, str]] = []
    if not REQ_DIR.is_dir():
        return ids
    for path in sorted(REQ_DIR.glob("*.md")):
        area = path.stem
        if not re.fullmatch(AREA, area):
            continue
        seen: set[str] = set()
        current: str | None = None
        for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
            if line.startswith("## "):
                match = HEADING.match(line)
                if match is None:
                    problems.append(f"{path}:{lineno}: nadpis není '## R<n> · <typ> · <zdroj>'")
                    current = None
                    continue
                number, req_type, source = match.groups()
                if req_type not in REQ_TYPES:
                    problems.append(f"{path}:{lineno}: neznámý typ {req_type!r}")
                if source not in REQ_SOURCES:
                    problems.append(f"{path}:{lineno}: neznámý zdroj {source!r}")
                if number in seen:
                    problems.append(f"{path}:{lineno}: číslo {number} je v souboru dvakrát")
                seen.add(number)
                current = f"{area}/{number}"
                ids.add(current)
            elif current is not None:
                for target in LINK.findall(line):
                    links.append((current, target if "/" in target else f"{area}/{target}"))
    for source_id, target in links:
        if target not in ids:
            problems.append(f"{source_id}: odkaz na neexistující [[{target}]]")
    return ids


def check_charts(problems: list[str], req_ids: set[str]) -> set[str]:
    charts: set[str] = set()
    for path in sorted(VIS_DIR.rglob("*.vl.json")):
        relative = path.relative_to(VIS_DIR)
        if len(relative.parts) != 2 or not re.fullmatch(AREA, relative.parts[0]):
            problems.append(f"{path}: patří do vis/<oblast>/")
            continue
        if not CHART_NAME.match(path.name):
            problems.append(f"{path}: jméno není <jméno>[.<varianta>].vl.json")
        charts.add(vis_id(path))
        try:
            spec = json.loads(path.read_text(encoding="utf-8"))
        except ValueError as exc:
            problems.append(f"{path}: neplatný JSON ({exc})")
            continue
        if not isinstance(spec, dict):
            problems.append(f"{path}: není JSON objekt")
            continue
        usermeta = spec.get("usermeta")
        meta: dict = usermeta if isinstance(usermeta, dict) else {}
        if meta.get("type", "chart") != "chart":
            problems.append(f"{path}: typ grafu musí být 'chart'")
        for req_id in meta.get("req", []) if isinstance(meta.get("req"), list) else []:
            if str(req_id) not in req_ids:
                problems.append(f"{path}: neexistující požadavek {req_id}")
    return charts


def check_vis(problems: list[str], req_ids: set[str]) -> None:
    if not VIS_DIR.is_dir():
        return
    charts = check_charts(problems, req_ids)
    for path in sorted(VIS_DIR.rglob("*.puml")):
        relative = path.relative_to(VIS_DIR)
        if len(relative.parts) != 2 or not re.fullmatch(AREA, relative.parts[0]):
            problems.append(f"{path}: patří do vis/<oblast>/")
            continue
        if not VIS_NAME.match(path.name):
            problems.append(f"{path}: jméno není <jméno>[.<varianta>].puml")
        text = path.read_text(encoding="utf-8")
        header: dict[str, str] = {}
        for line in text.splitlines():
            match = HEADER.match(line.strip())
            if match is None:
                if not line.strip() or line.strip().startswith("'"):
                    continue
                break
            header.setdefault(match.group(1), match.group(2).strip())
        vis_type = header.get("type", "other")
        if vis_type not in VIS_TYPES or vis_type == "chart":
            problems.append(f"{path}: neznámý typ {vis_type!r}")
        if vis_id(path) in charts:
            problems.append(f"{path}: stejné id má i .vl.json")
        for ref in CHART_REF.findall(text):
            if ref not in charts:
                problems.append(f"{path}: graf: {ref} neexistuje")
        for req_id in (r.strip() for r in header.get("req", "").split(",")):
            if req_id and req_id not in req_ids:
                problems.append(f"{path}: neexistující požadavek {req_id}")
        starts = re.findall(r"^@start(\w+)", text, re.MULTILINE)
        ends = re.findall(r"^@end(\w+)", text, re.MULTILINE)
        if len(starts) != 1 or starts != ends:
            problems.append(f"{path}: potřebuje právě jeden pár @start…/@end…")


def main() -> int:
    problems: list[str] = []
    req_ids = check_req(problems)
    check_vis(problems, req_ids)
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
