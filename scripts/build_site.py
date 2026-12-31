#!/usr/bin/env python3
"""Public web of the app from `doc/boxmybot/<language>/` (spec features/app/website.md).

    python3 scripts/build_site.py [output]     (default dist/site)

Prepares the input for mdBook (home page, contents) for every language, runs
it into `/<language>/`, adds the root that picks the language, redirects of
the addresses of the one-language web and checks the result. mdBook is
downloaded once, in a fixed version with a checked SHA-256. Every sentence
about the app comes from `doc/boxmybot/` and `assets/<language>/site.yaml`.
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
MEDIA = ROOT / "assets/media"
ASSETS = ROOT / "assets"
TITLE = re.compile(r"<title>(.*?) - BoxMyBot</title>")
# The first one is the fallback of the root (website.md §Jazyky).
LANGUAGES = ("en", "cs", "de", "fr", "es", "pl", "it", "pt")
SOURCE_LANGUAGE = "cs"
# Fields of assets/<language>/site.yaml.
FIELDS = (
    "claim",
    "copy_button",
    "nav_source",
    "nav_license",
    "nav_releases",
    "version_label",
    "language_name",
)
ALT_KEYS = (
    "banner",
    "security_layers",
    "isolation_windows",
    "isolation_macos",
    "isolation_linux",
    "app_icon",
)
# Images (spec website.md, Obrázky): file and its key in image_alt.
ICON = ("app.png", "app_icon")
BANNER = ("banner.png", "banner")
SECURITY = [
    ("security-layers.png", "security_layers"),
    ("isolation-layers-windows.svg", "isolation_windows"),
    ("isolation-layers-macos.svg", "isolation_macos"),
    ("isolation-layers-linux.svg", "isolation_linux"),
]
# Images with text have a variant for every language.
WITH_TEXT = {name for name, _ in SECURITY if name.endswith(".svg")}
ANCHORS = ROOT / "doc/site-anchors.txt"
# Removed pages: their addresses and anchors go to the start of another page
# in the same language (spec features/app/website.md §Stálé odkazy).
REMOVED = {"separate-account.html": "installation.html"}
MOVED = """<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>BoxMyBot</title>
<link rel="canonical" href="%(page)s">
<meta http-equiv="refresh" content="0; url=%(page)s">
</head><body><p><a href="%(page)s">%(page)s</a></p></body></html>
"""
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
language = "{language}"
src = "src"

[output.html]
additional-css = ["site.css"]
no-section-label = true
site-url = "/{language}/"

[output.html.print]
enable = false
"""

CSS = """\
/* Links to the source code, the licence and releases on every page. */
.site-links { padding: 8px 0; font-size: 0.85em; display: flex; flex-wrap: wrap; gap: 4px 16px; }
/* The icon of the app before its name in the header. */
.menu-title .site-icon { vertical-align: middle; margin-right: 8px; }
/* Pictures never overflow a phone. */
.content img { max-width: 100%; height: auto; }
/* Every heading shows the link to itself. */
.content a.header::after { content: " #"; opacity: 0.45; }
/* Long commands wrap and the copy button with its name is always seen. */
pre > code { white-space: pre-wrap; overflow-wrap: anywhere; }
pre > .buttons { position: static; visibility: visible; opacity: 1; display: block; padding: 6px 10px; }
pre > .buttons .clip-button { width: auto; height: auto; padding: 4px 10px; font-size: 1.4rem;
  color: var(--fg); background: var(--bg); border: 1px solid var(--fg); border-radius: 4px; }
/* Same contrast as the page text in every theme, also the dark ones (U-91). */
pre > .buttons .clip-button:hover, pre > .buttons .clip-button:focus { color: var(--bg); background: var(--fg); }
pre > .buttons .clip-button::before { display: none; }
pre > .buttons .clip-button::after { content: "{copy}"; }
/* Language switcher. */
.site-languages { padding: 4px 0; font-size: 0.85em; display: flex; flex-wrap: wrap; gap: 4px 12px; }
.site-languages [aria-current] { font-weight: bold; }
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
    own = dict(headings(readme, "README.md"))
    install = title_of(installation, "installation.md")
    links = [f"- [{own['problem']}](#problem)", f"- [{own['who-it-is-for']}](#who-it-is-for)"]
    links.append(f"- [{install}](#install)")
    links += [f"  - [{names[a]}](#{a})" for a in SYSTEMS if a in names]
    links.append(f"- [{own['contents']}](#contents)")
    blocks = ['<a id="install"></a>', "", f"## {install}", ""]
    for anchor in SYSTEMS:
        part = section(installation, anchor)
        found = commands(part)
        if not found:
            raise SiteError(f"installation.md: v části {anchor} není příkaz")
        # The state of the system, e.g. that it does not work yet.
        note = next((p for p in part.strip().split("\n\n") if p.startswith("**")), "")
        blocks += [f'<a id="{anchor}"></a>', "", f"### {names[anchor]}", ""]
        blocks += [note, ""] if note else []
        blocks += [found[0], "", f"[{names[anchor]} →](installation.md#{anchor})", ""]
    head, rest = readme.split('<a id="contents"></a>', 1)
    contents, _, after = rest.partition('<a id="')
    first, *others = re.split(r'(?=<a id="comparison"></a>)', '<a id="' + after, maxsplit=1)
    parts = [head.rstrip(), "", *links, "", first.rstrip(), "", *blocks]
    parts += ['<a id="contents"></a>' + contents.rstrip(), "", *others]
    return "\n".join(parts)


def site_texts(language: str) -> dict:
    """Texts of the web for a language: flat fields and the map image_alt."""
    path = ASSETS / language / "site.yaml"
    if not path.is_file():
        raise SiteError(f"chybí assets/{language}/site.yaml")
    texts: dict = {}
    alt: dict[str, str] = {}
    inside = False
    for line in path.read_text("utf-8").splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        found = re.fullmatch(r"( *)([a-z_]+):[ \t]*(.*?)[ \t]*", line)
        if not found:
            raise SiteError(f"assets/{language}/site.yaml: nerozumím řádku {line!r}")
        indent, key, value = found.groups()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1].strip()
        if not indent:
            inside = key == "image_alt" and not value
            if not inside:
                texts[key] = value
        elif inside:
            alt[key] = value
        else:
            raise SiteError(f"assets/{language}/site.yaml: odsazené {key} mimo image_alt")
    for field in FIELDS:
        if not texts.get(field):
            raise SiteError(f"assets/{language}/site.yaml: pole {field} chybí nebo je prázdné")
    for key in ALT_KEYS:
        if not alt.get(key):
            raise SiteError(f"assets/{language}/site.yaml: image_alt.{key} chybí nebo je prázdné")
    texts["image_alt"] = alt
    return texts


def claim(language: str = SOURCE_LANGUAGE) -> str:
    return site_texts(language)["claim"]


def media_file(name: str, language: str) -> Path:
    """The variant of the language; images with text must have it."""
    stem, suffix = name.rsplit(".", 1)
    variant = MEDIA / f"{stem}.{language}.{suffix}"
    if variant.is_file():
        return variant
    if name in WITH_TEXT:
        raise SiteError(f"chybí assets/media/{variant.name}")
    return MEDIA / name


def with_images(text: str, texts: dict) -> str:
    """Home page with the banner first and the security pictures before contents."""
    alt = texts["image_alt"]
    title, _, rest = text.partition("\n")
    banner = f"![{alt[BANNER[1]]}](media/{BANNER[0]})"
    pictures = [
        f'<img src="media/{name}" alt="{html.escape(alt[key])}" width="224">'
        if name.endswith(".png")
        else f"![{alt[key]}](media/{name})"
        for name, key in SECURITY
    ]
    head, marker, after = rest.partition('<a id="contents"></a>')
    if not marker:
        raise SiteError("README.md: chybí kotva contents")
    block = "\n\n".join(pictures)
    return f"{title}\n\n{banner}\n{head.rstrip()}\n\n{block}\n\n{marker}{after}"


def copy_media(book: Path, language: str) -> None:
    (book / "src/media").mkdir()
    (book / "theme").mkdir()
    for name, _ in [BANNER, ICON, *SECURITY]:
        shutil.copyfile(media_file(name, language), book / "src/media" / name)
    # The favicon in the size of the icon; browsers scale it.
    shutil.copyfile(MEDIA / ICON[0], book / "theme/favicon.png")


def add_icon(site: Path, alt: str) -> None:
    """The icon of the app in the header of every page."""
    title = '<h1 class="menu-title">'
    for path in site.rglob("*.html"):
        if path.name == "toc.html":
            continue
        text = path.read_text("utf-8")
        if text.count(title) != 1:
            raise SiteError(f"{path.name}: mdBook změnil hlavičku stránky")
        depth = "../" * (len(path.relative_to(site).parts) - 1)
        icon = (
            f'<img class="site-icon" src="{depth}media/{ICON[0]}" alt="{html.escape(alt)}"'
            ' width="24" height="24">'
        )
        path.write_text(text.replace(title, title + icon), "utf-8")


def set_titles(site: Path, slogan: str) -> None:
    """Home: „BoxMyBot – claim“, others: „heading – BoxMyBot“."""
    for path in site.rglob("*.html"):
        if path.name == "toc.html":
            continue
        text = path.read_text("utf-8")
        found = TITLE.findall(text)
        if len(found) != 1:
            raise SiteError(f"{path.name}: mdBook změnil titulek stránky")
        home_page = path.name == "index.html"
        title = f"BoxMyBot – {slogan}" if home_page else f"{found[0]} – BoxMyBot"
        text = TITLE.sub(lambda _: f"<title>{html.escape(title, quote=False)}</title>", text)
        path.write_text(text, "utf-8")


def add_languages(site: Path, language: str, names: dict[str, str]) -> None:
    """Switcher to the same page in every language and hreflang links."""
    for path in site.rglob("*.html"):
        if path.name == "toc.html":
            continue
        page_name = path.relative_to(site).as_posix()
        text = path.read_text("utf-8")
        links = []
        heads = []
        for other in LANGUAGES:
            address = f"/{other}/{page_name}"
            current = ' aria-current="page"' if other == language else ""
            links.append(
                f'<a href="{address}" hreflang="{other}" lang="{other}"{current}>'
                f"{html.escape(names[other])}</a>"
            )
            if other != language:
                heads.append(f'<link rel="alternate" hreflang="{other}" href="{address}">')
        nav = f'<nav class="site-languages" aria-label="Language">{"".join(links)}</nav>'
        if text.count("<main>") != 1 or text.count("</head>") != 1:
            raise SiteError(f"{path.name}: mdBook změnil podobu stránky")
        text = text.replace("<main>", nav + "<main>").replace("</head>", "".join(heads) + "</head>")
        path.write_text(text, "utf-8")


PICK = """<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>BoxMyBot</title>
<script>
(function () {
  var have = %(languages)s;
  var wanted = navigator.languages || [navigator.language || ""];
  var pick = "en";
  for (var i = 0; i < wanted.length; i++) {
    var code = String(wanted[i]).toLowerCase().split("-")[0];
    if (have.indexOf(code) >= 0) { pick = code; break; }
  }
  location.replace("/" + pick + "/%(page)s" + location.hash);
})();
</script>
<noscript><meta http-equiv="refresh" content="0; url=/en/%(page)s"></noscript>
</head><body>
<ul>%(links)s</ul>
</body></html>
"""


def pick_page(page_name: str, names: dict[str, str]) -> str:
    """A page that goes to the page in the language of the browser."""
    import json

    links = "".join(
        f'<li><a href="/{code}/{page_name}" lang="{code}">{html.escape(names[code])}</a></li>'
        for code in LANGUAGES
    )
    return PICK % {"languages": json.dumps(list(LANGUAGES)), "page": page_name, "links": links}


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
    gone = [a for a in published if a not in current and a.partition("#")[0] not in REMOVED]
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
        if name.endswith("404.html"):
            continue  # its addresses start at the root of the web
        for link in parsed.links + [load for load in parsed.loads if load]:
            if urlparse(link).scheme or link.startswith("//"):
                if link in parsed.loads and not link.startswith("data:"):
                    raise SiteError(f"{name}: načítá {link}")
                continue
            path, _, anchor = link.partition("#")
            target = urljoin(name, unquote(path)).lstrip("/") if path else name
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


def add_links(site: Path, texts: dict) -> None:
    links = (
        (texts["nav_source"], REPOSITORY),
        (texts["nav_license"], f"{REPOSITORY}/blob/main/LICENSE"),
        (texts["nav_releases"], f"{REPOSITORY}/releases"),
    )
    shown = "".join(f'<a href="{html.escape(u)}">{html.escape(t)}</a>' for t, u in links)
    label = html.escape(texts["version_label"])
    nav = f'<nav class="site-links" aria-label="{label}">{label} {version()} {shown}</nav>'
    for path in site.rglob("*.html"):
        if path.name == "toc.html":
            continue
        text = path.read_text("utf-8")
        if text.count("<main>") != 1:
            raise SiteError(f"{path.name}: mdBook změnil podobu stránky")
        path.write_text(text.replace("<main>", nav + "<main>"), "utf-8")


def translate(site: Path, copy: str) -> None:
    """Names of the copy button for screen readers and after the click."""
    for script in site.glob("book-*.js"):
        text = script.read_text("utf-8")
        for english, own in (("Copy to clipboard", copy), ("Copied!", f"{copy} ✓")):
            if english not in text:
                raise SiteError(f"mdBook: v {script.name} chybí „{english}“")
            text = text.replace(english, own)
        script.write_text(text, "utf-8")


def documents_of(language: str) -> dict[str, str]:
    folder = DOC / language
    return {p.name: p.read_text("utf-8") for p in sorted(folder.glob("*.md"))}


def check_languages(all_documents: dict[str, dict[str, str]]) -> None:
    """The same files with the same anchors in the same order in every language."""
    source = all_documents[SOURCE_LANGUAGE]
    for language, documents in all_documents.items():
        if sorted(documents) != sorted(source):
            raise SiteError(f"doc/boxmybot/{language}: jiné soubory než {SOURCE_LANGUAGE}")
        for name, text in documents.items():
            own = [a for a, _ in headings(text, f"{language}/{name}")]
            if own != [a for a, _ in headings(source[name], name)]:
                raise SiteError(f"doc/boxmybot/{language}/{name}: kotvy se liší od češtiny")


def readme_files() -> dict[str, Path]:
    """README of the repository in every language (website.md §README)."""
    return {
        language: ROOT / ("README.md" if language == "en" else f"assets/{language}/README.md")
        for language in LANGUAGES
    }


def same_commands(text: str) -> list[str]:
    """Commands without translated comments and placeholders like <file>."""
    out = []
    for block in commands(text):
        lines = [
            re.sub(r"<[^>\s]+>", "<>", line.split("#", 1)[0]).rstrip()
            for line in block.split("\n")
        ]
        out.append("\n".join(line for line in lines if line))
    return out


def check_readmes() -> None:
    """Criterion 9: eight READMEs, same anchors, commands and version, a switcher."""
    files = readme_files()
    texts = {}
    for language, path in files.items():
        if not path.is_file():
            raise SiteError(f"chybí {path.relative_to(ROOT)}")
        texts[language] = path.read_text("utf-8")
    first = texts["en"]
    for language, text in texts.items():
        if [a for a, _ in headings(text, str(files[language].relative_to(ROOT)))] != [
            a for a, _ in headings(first, "README.md")
        ]:
            raise SiteError(f"{files[language].relative_to(ROOT)}: kotvy se liší od README.md")
        if same_commands(text) != same_commands(first):
            raise SiteError(f"{files[language].relative_to(ROOT)}: příkazy se liší od README.md")
        numbers = re.compile(r"\b\d+\.\d+\.\d+\b")
        if set(numbers.findall(text)) != set(numbers.findall(first)):
            raise SiteError(f"{files[language].relative_to(ROOT)}: jiná čísla verzí než README.md")
        for other in files.values():
            target = Path(os.path.relpath(other, files[language].parent)).as_posix()
            if other != files[language] and f"]({target})" not in text:
                raise SiteError(f"{files[language]}: přepínač nevede na {target}")


def build_language(language: str, documents: dict[str, str], names: dict[str, str]) -> Path:
    texts = site_texts(language)
    book = Path(tempfile.mkdtemp())
    (book / "src").mkdir()
    (book / "book.toml").write_text(BOOK.replace("{language}", language), "utf-8")
    copy = texts["copy_button"].replace("\\", "\\\\").replace('"', '\\"')
    (book / "site.css").write_text(CSS.replace("{copy}", copy), "utf-8")
    summary = ["# BoxMyBot", "", "[BoxMyBot](README.md)", ""]
    # In the order of the list in README.md; the rest after them.
    listed = re.findall(r"\]\(([\w-]+\.md)\)", documents["README.md"])
    for name in dict.fromkeys([*listed, *documents]):
        text = documents[name]
        if name == "README.md":
            text = with_images(home(text, documents["installation.md"]), texts)
        else:
            summary.append(f"- [{title_of(text, name)}]({name})")
        (book / "src" / name).write_text(page(text), "utf-8")
    copy_media(book, language)
    (book / "src/SUMMARY.md").write_text("\n".join(summary) + "\n", "utf-8")
    subprocess.run([mdbook(), "build", book, "-d", book / "out"], check=True)
    site = book / "out"
    add_links(site, texts)
    add_icon(site, texts["image_alt"]["app_icon"])
    set_titles(site, texts["claim"])
    add_languages(site, language, names)
    translate(site, texts["copy_button"])
    return site


def build(output: Path) -> None:
    all_documents = {language: documents_of(language) for language in LANGUAGES}
    check_languages(all_documents)
    check_published(current_anchors(all_documents[SOURCE_LANGUAGE]))
    names = {language: site_texts(language)["language_name"] for language in LANGUAGES}
    with tempfile.TemporaryDirectory() as temporary:
        site = Path(temporary) / "site"
        site.mkdir()
        for language in LANGUAGES:
            built = build_language(language, all_documents[language], names)
            shutil.copytree(built, site / language)
            shutil.rmtree(built.parent)
            for removed, target in REMOVED.items():
                (site / language / removed).write_text(MOVED % {"page": target}, "utf-8")
        # The root and the addresses of the one-language web pick the language.
        pages = sorted(p.relative_to(site / "en").as_posix() for p in (site / "en").glob("*.html"))
        for name in pages:
            if name not in ("toc.html", "404.html"):
                (site / name).write_text(pick_page(name, names), "utf-8")
        shutil.copyfile(site / "en/404.html", site / "404.html")
        check(site)
        for language in LANGUAGES:
            for address in published_anchors():
                name, _, anchor = address.partition("#")
                if not name.endswith(".html"):
                    continue
                if not (site / name).is_file():
                    raise SiteError(f"na webu chybí přesměrování {name}")
                parsed = Page()
                parsed.feed((site / language / name).read_text("utf-8"))
                if anchor and name not in REMOVED and anchor not in parsed.ids:
                    raise SiteError(f"na webu chybí /{language}/{address}")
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
