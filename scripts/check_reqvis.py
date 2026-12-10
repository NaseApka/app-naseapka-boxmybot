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
   ve wireframech jen na existující grafy (i na stránku sady),
5. sady `<oblast>/<jméno>/`: stránky `NN-<název>.puml` / `.vl.json` s jedinečným
   číslem a `title` v hlavičce, volitelný `_sada.md`, aspoň jedna stránka,
   žádné varianty, id není zároveň samostatná vizualizace.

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
CHART_REF = re.compile(rf"graf:\s*({AREA}/{AREA}(?:#{AREA}|/{AREA})?)")
PAGE_NAME = re.compile(rf"^([0-9]{{2}})-({AREA})(\.puml|\.vl\.json)$")
SET_INTRO = "_sada.md"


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


def single_files(problems: list[str], pattern: str) -> list[Path]:
    """Samostatné vizualizace; soubory v adresářích sad řeší `find_pages`."""
    found: list[Path] = []
    for path in sorted(VIS_DIR.rglob(pattern)):
        parts = path.relative_to(VIS_DIR).parts
        if len(parts) > 2:
            continue
        if len(parts) != 2 or not re.fullmatch(AREA, parts[0]):
            problems.append(f"{path}: patří do vis/<oblast>/")
            continue
        found.append(path)
    return found


def find_pages(problems: list[str], singles: set[str]) -> dict[str, Path]:
    """Stránky všech sad podle id `<oblast>/<sada>/<název>`."""
    pages: dict[str, Path] = {}
    for directory in sorted(p for p in VIS_DIR.glob("*/*") if p.is_dir()):
        area, name = directory.parent.name, directory.name
        if not re.fullmatch(AREA, area) or not re.fullmatch(AREA, name):
            problems.append(f"{directory}/: adresář sady není <oblast>/<jméno>/ (bez variant)")
            continue
        set_id = f"{area}/{name}"
        if any(v == set_id or v.startswith(f"{set_id}#") for v in singles):
            problems.append(f"{directory}/: {set_id} je zároveň sada i samostatná vizualizace")
            continue
        orders: set[str] = set()
        for path in sorted(directory.iterdir()):
            if path.name == SET_INTRO and path.is_file():
                continue
            match = PAGE_NAME.match(path.name)
            if match is None or not path.is_file():
                problems.append(f"{path}: jméno stránky není NN-<název>.puml / .vl.json")
                continue
            order, page, _suffix = match.groups()
            page_id = f"{set_id}/{page}"
            if page_id in pages:
                problems.append(f"{path}: stránka {page_id} je v sadě dvakrát")
                continue
            if order in orders:
                problems.append(f"{path}: číslo stránky {order} je v sadě dvakrát")
            orders.add(order)
            pages[page_id] = path
        if not orders:
            problems.append(f"{directory}/: sada nemá žádnou stránku")
    return pages


def check_chart(problems: list[str], req_ids: set[str], path: Path, is_page: bool) -> None:
    try:
        spec = json.loads(path.read_text(encoding="utf-8"))
    except ValueError as exc:
        problems.append(f"{path}: neplatný JSON ({exc})")
        return
    if not isinstance(spec, dict):
        problems.append(f"{path}: není JSON objekt")
        return
    raw_meta = spec.get("usermeta")
    meta: dict = raw_meta if isinstance(raw_meta, dict) else {}
    if is_page and not isinstance(meta.get("title"), str):
        problems.append(f"{path}: stránka sady nemá v hlavičce title")
    if meta.get("type", "chart") != "chart":
        problems.append(f"{path}: typ grafu musí být 'chart'")
    for req_id in meta.get("req", []) if isinstance(meta.get("req"), list) else []:
        if str(req_id) not in req_ids:
            problems.append(f"{path}: neexistující požadavek {req_id}")


def check_diagram(
    problems: list[str], req_ids: set[str], charts: set[str], path: Path, is_page: bool
) -> None:
    text = path.read_text(encoding="utf-8")
    header: dict[str, str] = {}
    for line in text.splitlines():
        match = HEADER.match(line.strip())
        if match is None:
            if not line.strip() or line.strip().startswith("'"):
                continue
            break
        header.setdefault(match.group(1), match.group(2).strip())
    if is_page and "title" not in header:
        problems.append(f"{path}: stránka sady nemá v hlavičce title")
    vis_type = header.get("type", "other")
    if vis_type not in VIS_TYPES or vis_type == "chart":
        problems.append(f"{path}: neznámý typ {vis_type!r}")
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


def check_vis(problems: list[str], req_ids: set[str]) -> None:
    if not VIS_DIR.is_dir():
        return
    chart_files = single_files(problems, "*.vl.json")
    diagram_files = single_files(problems, "*.puml")
    for path in chart_files:
        if not CHART_NAME.match(path.name):
            problems.append(f"{path}: jméno není <jméno>[.<varianta>].vl.json")
    charts = {vis_id(path) for path in chart_files}
    for path in diagram_files:
        if not VIS_NAME.match(path.name):
            problems.append(f"{path}: jméno není <jméno>[.<varianta>].puml")
        if vis_id(path) in charts:
            problems.append(f"{path}: stejné id má i .vl.json")
    pages = find_pages(problems, charts | {vis_id(path) for path in diagram_files})
    page_files = set(pages.values())
    charts |= {page_id for page_id, path in pages.items() if path.name.endswith(".vl.json")}
    for path in [*chart_files, *diagram_files, *pages.values()]:
        if path.name.endswith(".vl.json"):
            check_chart(problems, req_ids, path, path in page_files)
        else:
            check_diagram(problems, req_ids, charts, path, path in page_files)


def main() -> int:
    problems: list[str] = []
    req_ids = check_req(problems)
    check_vis(problems, req_ids)
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
