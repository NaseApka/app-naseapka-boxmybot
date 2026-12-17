#!/usr/bin/env python3
"""Public web of the app from `doc/boxmybot/` (spec features/app/website.md).

    python3 scripts/build_site.py [output]     (default dist/site)

Prepares the input for mdBook (home page, contents), runs it and checks the
result. mdBook is downloaded once, in a fixed version with a checked SHA-256.
Every sentence about the app comes from `doc/boxmybot/`.
"""

from __future__ import annotations

import hashlib
import html
import io
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import unquote, urljoin, urlparse

ROOT = Path(__file__).resolve().parent.parent
DOC = ROOT / "doc/boxmybot"
ANCHORS = ROOT / "doc/site-anchors.txt"
REPOSITORY = "https://github.com/NaseApka/app-naseapka-boxmybot"
MDBOOK = "0.5.4"
MDBOOK_SHA256 = "3f28de05dafca9d0f2eab99c662116b0e37b89b1d96a08f8f430b9eeae958cd7"
MDBOOK_URL = (
    "https://github.com/rust-lang/mdBook/releases/download/"
    f"v{MDBOOK}/mdbook-v{MDBOOK}-x86_64-unknown-linux-gnu.tar.gz"
)

ANCHOR = re.compile(r'<a id="([a-z0-9]+(?:-[a-z0-9]+)*)"></a>')
HEADING = re.compile(r"(#{2,3}) +(.+?)\s*$")
# Installation of each system in installation.md, as the home page shows it.
SYSTEMS = ("install-windows", "install-macos", "install-linux")

BOOK = """\
[book]
title = "BoxMyBot"
language = "cs"
src = "src"

[output.html]
additional-css = ["site.css"]
no-section-label = true
site-url = "/"

[output.html.print]
enable = false
"""

CSS = """\
/* Links to the source code, the licence and releases on every page. */
.site-links { padding: 8px 0; font-size: 0.85em; display: flex; flex-wrap: wrap; gap: 4px 16px; }
/* Every heading shows the link to itself. */
.content a.header::after { content: " #"; opacity: 0.45; }
/* Long commands wrap and the copy button with its name is always seen. */
pre > code { white-space: pre-wrap; overflow-wrap: anywhere; }
pre > .buttons { position: static; visibility: visible; opacity: 1; display: block; padding: 6px 10px; }
pre > .buttons .clip-button { width: auto; height: auto; padding: 4px 10px; font-size: 1.4rem; }
pre > .buttons .clip-button::before { display: none; }
pre > .buttons .clip-button::after { content: "Zkopírovat"; }
"""


class SiteError(Exception):
    """The reason is for the person running the build."""


def lines_with_code(text: str):
    """Lines with whether they are inside a code block."""
    code = False
    for line in text.split("\n"):
        fence = line.lstrip().startswith("```")
        yield line, code or fence
        if fence:
            code = not code


def headings(text: str, name: str) -> list[tuple[str, str]]:
    """Anchors with headings of the second and third level; each must have one."""
    found: list[tuple[str, str]] = []
    anchor = None
    for line, code in lines_with_code(text):
        if code:
            anchor = None
            continue
        own = ANCHOR.fullmatch(line.strip())
        heading = HEADING.fullmatch(line)
        if own:
            anchor = own[1]
        elif heading:
            if anchor is None:
                raise SiteError(f"{name}: nadpis „{heading[2]}“ nemá před sebou kotvu")
            if anchor in (a for a, _ in found):
                raise SiteError(f"{name}: kotva {anchor} je dvakrát")
            found.append((anchor, heading[2]))
            anchor = None
        elif line.strip():
            anchor = None
    return found


def section(text: str, anchor: str) -> str:
    """The text under a heading up to the next one of its level or higher."""
    out: list[str] = []
    level = 0
    waiting = False
    for line, code in lines_with_code(text):
        if not code and line.strip() == f'<a id="{anchor}"></a>':
            waiting = True
            continue
        heading = None if code else HEADING.fullmatch(line)
        if waiting and heading:
            waiting, level = False, len(heading[1])
            continue
        if level and heading and len(heading[1]) <= level:
            break
        if level:
            out.append(line)
    if not level:
        raise SiteError(f"installation.md: chybí část {anchor}")
    return "\n".join(out)


def commands(text: str) -> list[str]:
    """Code blocks of the text as they are."""
    return re.findall(r"^```\w+\n.*?^```$", text, re.MULTILINE | re.DOTALL)


def title_of(text: str, name: str) -> str:
    first = text.split("\n", 1)[0]
    if not first.startswith("# "):
        raise SiteError(f"{name}: první řádek není nadpis")
    return first[2:].strip()


def page(text: str) -> str:
    """Own anchors become the ids of headings, so mdBook links to them."""
    out: list[str] = []
    anchor = None
    for line, code in lines_with_code(text):
        own = None if code else ANCHOR.fullmatch(line.strip())
        heading = None if code else HEADING.fullmatch(line)
        if own:
            anchor = own[1]
            continue
        if heading and anchor:
            line, anchor = f"{heading[1]} {heading[2]} {{#{anchor}}}", None
        out.append(line)
    return "\n".join(out)


def home(readme: str, installation: str) -> str:
    """README of the folder with links to its main parts and the commands."""
    names = dict(headings(installation, "installation.md"))
    links = ["- [Co appka dělá](#problem)", "- [Pro koho je](#who-it-is-for)"]
    links.append("- [Instalace](#install)")
    links += [f"  - [{names[a]}](#{a})" for a in SYSTEMS if a in names]
    links.append("- [Dokumentace](#contents)")
    blocks = ['<a id="install"></a>', "", "## Instalace", ""]
    for anchor in SYSTEMS:
        part = section(installation, anchor)
        found = commands(part)
        if not found:
            raise SiteError(f"installation.md: v části {anchor} není příkaz")
        # The state of the system, e.g. that it does not work yet.
        note = next((p for p in part.strip().split("\n\n") if p.startswith("**Zatím")), "")
        blocks += [f'<a id="{anchor}"></a>', "", f"### {names[anchor]}", ""]
        blocks += [note, ""] if note else []
        blocks += [found[0], "", f"[Celý postup](installation.md#{anchor})", ""]
    head, rest = readme.split('<a id="contents"></a>', 1)
    contents, _, after = rest.partition('<a id="')
    first, *others = re.split(r'(?=<a id="comparison"></a>)', '<a id="' + after, maxsplit=1)
    parts = [head.rstrip(), "", *links, "", first.rstrip(), "", *blocks]
    parts += ['<a id="contents"></a>' + contents.rstrip(), "", *others]
    return "\n".join(parts)


def mdbook() -> Path:
    cache = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / f"mdbook-{MDBOOK}"
    program = cache / "mdbook"
    if program.is_file():
        return program
    with urllib.request.urlopen(MDBOOK_URL, timeout=120) as response:
        archive = response.read()
    if hashlib.sha256(archive).hexdigest() != MDBOOK_SHA256:
        raise SiteError("mdBook: nesouhlasí SHA-256 staženého archivu")
    cache.mkdir(parents=True, exist_ok=True)
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        member = tar.extractfile("mdbook")
        assert member is not None
        partial = cache / f"mdbook.{os.getpid()}"
        partial.write_bytes(member.read())
    partial.chmod(0o755)
    partial.rename(program)
    return program


def version() -> str:
    found = re.search(r'^version = "(.+)"', (ROOT / "Cargo.toml").read_text("utf-8"), re.MULTILINE)
    assert found
    return found[1]


def published_anchors() -> list[str]:
    lines = ANCHORS.read_text("utf-8").splitlines()
    return [line for line in lines if line and not line.startswith("#")]


def current_anchors(documents: dict[str, str]) -> list[str]:
    """Addresses of the web and the anchors of README.md of the repository."""
    out = []
    for name, text in documents.items():
        address = "index.html" if name == "README.md" else name[:-3] + ".html"
        out.append(address)
        out += [f"{address}#{anchor}" for anchor, _ in headings(text, name)]
    readme = (ROOT / "README.md").read_text("utf-8")
    out += [f"README.md#{anchor}" for anchor, _ in headings(readme, "README.md")]
    return out


def check_published(current: list[str]) -> None:
    published = published_anchors()
    gone = [a for a in published if a not in current]
    new = [a for a in current if a not in published]
    if gone:
        raise SiteError(f"zveřejněná adresa zmizela: {', '.join(gone)}")
    if new:
        raise SiteError(f"do doc/site-anchors.txt přidejte: {', '.join(new)}")


class Page(HTMLParser):
    def __init__(self) -> None:
        super().__init__()
        self.ids: set[str] = set()
        self.links: list[str] = []
        self.loads: list[str] = []

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        values = dict(attrs)
        if values.get("id"):
            self.ids.add(values["id"] or "")
        if tag == "a" and values.get("href"):
            self.links.append(values["href"] or "")
        if tag == "link" and values.get("rel") != "canonical":
            self.loads.append(values.get("href") or "")
        if tag in ("script", "img", "iframe", "source", "video", "audio", "embed"):
            self.loads.append(values.get("src") or "")


def check(site: Path) -> None:
    """Links and anchors lead somewhere and nothing comes from elsewhere."""
    pages = {}
    for path in site.rglob("*.html"):
        parsed = Page()
        parsed.feed(path.read_text("utf-8"))
        pages[path.relative_to(site).as_posix()] = parsed
    for name, parsed in pages.items():
        if name == "404.html":
            continue  # its addresses start at the root of the web
        for link in parsed.links + [load for load in parsed.loads if load]:
            if urlparse(link).scheme or link.startswith("//"):
                if link in parsed.loads and not link.startswith("data:"):
                    raise SiteError(f"{name}: načítá {link}")
                continue
            path, _, anchor = link.partition("#")
            target = urljoin(name, unquote(path)) if path else name
            if not (site / target).is_file():
                raise SiteError(f"{name}: odkaz {link} nikam nevede")
            if anchor and target in pages and unquote(anchor) not in pages[target].ids:
                raise SiteError(f"{name}: kotva {link} neexistuje")
    for path in site.rglob("*"):
        if path.suffix == ".css":
            text = path.read_text("utf-8")
            if re.search(r"""(@import|url\()\s*['"]?(https?:)?//""", text):
                raise SiteError(f"{path.name}: styl se načítá z cizí adresy")
        if path.suffix in (".js", ".html") and "document.cookie" in path.read_text("utf-8"):
            raise SiteError(f"{path.name}: pracuje s cookies")


def add_links(site: Path) -> None:
    links = (
        ("Zdrojový kód", REPOSITORY),
        ("Licence", f"{REPOSITORY}/blob/main/LICENSE"),
        ("Vydání", f"{REPOSITORY}/releases"),
    )
    shown = "".join(f'<a href="{html.escape(u)}">{t}</a>' for t, u in links)
    nav = f'<nav class="site-links" aria-label="Odkazy">Verze {version()} {shown}</nav>'
    for path in site.rglob("*.html"):
        if path.name == "toc.html":
            continue
        text = path.read_text("utf-8")
        if text.count("<main>") != 1:
            raise SiteError(f"{path.name}: mdBook změnil podobu stránky")
        path.write_text(text.replace("<main>", nav + "<main>"), "utf-8")


def translate(site: Path) -> None:
    """Names of the copy button for screen readers and after the click."""
    for script in site.glob("book-*.js"):
        text = script.read_text("utf-8")
        for english, czech in (("Copy to clipboard", "Zkopírovat"), ("Copied!", "Zkopírováno")):
            if english not in text:
                raise SiteError(f"mdBook: v {script.name} chybí „{english}“")
            text = text.replace(english, czech)
        script.write_text(text, "utf-8")


def build(output: Path) -> None:
    documents = {p.name: p.read_text("utf-8") for p in sorted(DOC.glob("*.md"))}
    check_published(current_anchors(documents))
    with tempfile.TemporaryDirectory() as temporary:
        book = Path(temporary)
        (book / "src").mkdir()
        (book / "book.toml").write_text(BOOK, "utf-8")
        (book / "site.css").write_text(CSS, "utf-8")
        summary = ["# Obsah", "", "[BoxMyBot](README.md)", ""]
        # In the order of the list in README.md; the rest after them.
        listed = re.findall(r"\]\(([\w-]+\.md)\)", documents["README.md"])
        names = list(dict.fromkeys([*listed, *documents]))
        for name in names:
            text = documents[name]
            if name == "README.md":
                text = home(text, documents["installation.md"])
            else:
                summary.append(f"- [{title_of(text, name)}]({name})")
            (book / "src" / name).write_text(page(text), "utf-8")
        (book / "src/SUMMARY.md").write_text("\n".join(summary) + "\n", "utf-8")
        subprocess.run([mdbook(), "build", book, "-d", book / "out"], check=True)
        site = book / "out"
        add_links(site)
        translate(site)
        check(site)
        for address in published_anchors():
            name, _, anchor = address.partition("#")
            if name.endswith(".html"):
                parsed = Page()
                parsed.feed((site / name).read_text("utf-8"))
                if anchor and anchor not in parsed.ids:
                    raise SiteError(f"na webu chybí {address}")
        shutil.rmtree(output, ignore_errors=True)
        shutil.copytree(site, output)


def main() -> int:
    output = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "dist/site"
    try:
        build(output)
    except SiteError as e:
        print(f"CHYBA: {e}", file=sys.stderr)
        return 1
    print(f"Web je v {output}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
