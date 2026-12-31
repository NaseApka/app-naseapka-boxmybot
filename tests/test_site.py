"""Tests of the built web (spec features/app/website.md, criteria 1 to 5, 8 and 9)."""

import html
import json
import re
import subprocess
import sys
import tempfile
import unittest
from html import unescape
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import build_site  # noqa: E402


class SiteTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temporary = tempfile.TemporaryDirectory()
        cls.site = Path(cls.temporary.name) / "site"
        build_site.build(cls.site)

    @classmethod
    def tearDownClass(cls):
        cls.temporary.cleanup()

    def pages(self, language):
        for path in sorted((self.site / language).glob("*.html")):
            # A removed page only redirects (test below).
            if path.name != "toc.html" and path.name not in build_site.REMOVED:
                yield path, path.read_text("utf-8")

    def test_home_has_the_commands_of_every_system(self):
        """Criterion 1 in every language."""
        for language in build_site.LANGUAGES:
            home = (self.site / language / "index.html").read_text("utf-8")
            installation = (build_site.DOC / language / "installation.md").read_text("utf-8")
            blocks = re.findall(r"<pre><code[^>]*>(.*?)</code></pre>", home, re.DOTALL)
            shown = [unescape(re.sub(r"<[^>]+>", "", block)).strip() for block in blocks]
            wanted = [
                build_site.commands(build_site.section(installation, system))[0].split("\n")[1]
                for system in build_site.SYSTEMS
            ]
            self.assertEqual(shown, wanted, language)
            for anchor in ("install", *build_site.SYSTEMS):
                self.assertIn(f'id="{anchor}"', home)
            # mdBook gives the copy button to every block of code.
            script = next((self.site / language).glob("book-*.js")).read_text("utf-8")
            self.assertIn(build_site.site_texts(language)["copy_button"], script)
            self.assertNotIn("Copy to clipboard", script)

    def test_copy_button_has_the_text_contrast_in_every_theme(self):
        """U-91: the button uses the colours of the page text, also in dark themes."""
        for language in build_site.LANGUAGES:
            css = next((self.site / language).glob("site-*.css")).read_text("utf-8")
            rule = re.search(r"pre > \.buttons \.clip-button \{([^}]*)\}", css).group(1)
            for declaration in ("color: var(--fg)", "background: var(--bg)", "border: 1px solid var(--fg)"):
                self.assertIn(declaration, rule, language)

    def test_every_document_has_a_page_with_links_out(self):
        """Criterion 2 and 6: every page in every language, the same version."""
        for language in build_site.LANGUAGES:
            texts = build_site.site_texts(language)
            for document in (build_site.DOC / language).glob("*.md"):
                name = "index.html" if document.name == "README.md" else f"{document.stem}.html"
                text = (self.site / language / name).read_text("utf-8")
                self.assertIn(f"{texts['version_label']} {build_site.version()}", text)
                for link in ("/blob/main/LICENSE", "/releases"):
                    self.assertIn(build_site.REPOSITORY + link, text)

    def test_images_are_on_their_pages(self):
        """Criterion 3 in every language."""
        for language in build_site.LANGUAGES:
            alt = build_site.site_texts(language)["image_alt"]
            home = (self.site / language / "index.html").read_text("utf-8")
            images = re.findall(r"<img [^>]*>", home)
            order = []
            for name, key in [build_site.BANNER, *build_site.SECURITY]:
                tag = next(t for t in images if f'src="media/{name}"' in t)
                self.assertIn(f'alt="{html.escape(alt[key])}"', tag, f"{language} {name}")
                built = self.site / language / "media" / name
                source = build_site.media_file(name, language)
                self.assertEqual(built.read_bytes(), source.read_bytes())
                if name in build_site.WITH_TEXT:
                    self.assertEqual(source.name.split(".")[-2], language)
                order.append(home.index(tag))
            self.assertEqual(order, sorted(order))
            self.assertTrue(images[1].startswith('<img src="media/banner.png"'))
            for path, text in self.pages(language):
                self.assertIn('class="site-icon"', text, path.name)
                self.assertIn(f'alt="{html.escape(alt["app_icon"])}"', text)
                favicon = re.search(r'<link rel="[^"]*icon" href="([^"]+)"', text)
                self.assertTrue(favicon, path.name)
                if path.name != "404.html":
                    self.assertTrue((path.parent / favicon[1]).is_file(), path.name)

    def test_titles_of_pages(self):
        """Criterion 4: „BoxMyBot – claim“ and „heading – BoxMyBot“."""
        for language in build_site.LANGUAGES:
            slogan = build_site.claim(language)
            for path, text in self.pages(language):
                title = unescape(re.search(r"<title>(.*?)</title>", text)[1])
                self.assertEqual(title.count("BoxMyBot"), 1, title)
                if path.name == "index.html":
                    self.assertEqual(title, f"BoxMyBot – {slogan}")
                elif path.name != "404.html":
                    main = text.split("<main>")[1]
                    first = re.search(r"<h1[^>]*>(.*?)</h1>", main, re.DOTALL)[1]
                    heading = unescape(re.sub(r"<[^>]+>", "", first)).strip()
                    # mdBook writes typographic apostrophes only in the page.
                    heading = heading.replace("’", "'")
                    self.assertEqual(unescape(title), f"{heading} – BoxMyBot")
                else:
                    self.assertTrue(title.endswith(" – BoxMyBot"), title)

    def test_addresses_exist_in_every_language_and_redirect(self):
        """Criterion 5: every published address in eight languages and without one."""
        for address in build_site.published_anchors():
            name, _, anchor = address.partition("#")
            if not name.endswith(".html"):
                continue
            self.assertTrue((self.site / name).is_file(), name)
            for language in build_site.LANGUAGES:
                text = (self.site / language / name).read_text("utf-8")
                if name in build_site.REMOVED:
                    # To the start of its replacement in the same language.
                    target = build_site.REMOVED[name]
                    self.assertIn(f'url={target}"', text, f"{language}/{name}")
                    self.assertTrue((self.site / language / target).is_file())
                elif anchor:
                    self.assertIn(f'id="{anchor}"', text, f"{language}/{address}")

    def pick(self, languages, page="index.html"):
        """Where the root sends a browser with these languages."""
        text = (self.site / page).read_text("utf-8")
        script = re.search(r"<script>(.*?)</script>", text, re.DOTALL)[1]
        program = (
            "(function (navigator, location) {"
            + script
            + f"}})({{languages: {json.dumps(languages)}}},"
            " {hash: '#x', replace: function (to) { console.log(to); }});"
        )
        done = subprocess.run(
            ["node", "-e", program], capture_output=True, text=True, check=True
        )
        return done.stdout.strip()

    def test_root_picks_the_language(self):
        """Criterion 8: the root, the switcher and lang."""
        self.assertEqual(self.pick(["de-AT", "en"]), "/de/index.html#x")
        self.assertEqual(self.pick(["ja"]), "/en/index.html#x")
        self.assertEqual(self.pick(["pl"], "limitations.html"), "/pl/limitations.html#x")
        root = (self.site / "index.html").read_text("utf-8")
        self.assertIn('<meta http-equiv="refresh" content="0; url=/en/index.html">', root)
        self.assertNotIn("cookie", root)
        for language in build_site.LANGUAGES:
            for path, text in self.pages(language):
                self.assertIn(f'<html lang="{language}"', text, path.name)
                nav = re.search(r'<nav class="site-languages".*?</nav>', text)[0]
                for other in build_site.LANGUAGES:
                    self.assertIn(f'href="/{other}/{path.name}"', nav)
                    if other != language:
                        self.assertIn(f'hreflang="{other}" href="/{other}/{path.name}"', text)

    def test_texts_of_the_web_are_required(self):
        with tempfile.TemporaryDirectory() as folder:
            original = build_site.ASSETS
            build_site.ASSETS = Path(folder)
            try:
                Path(folder, "xx").mkdir()
                for content in (None, "claim:\n", 'claim: ""\n'):
                    path = Path(folder, "xx/site.yaml")
                    if content is not None:
                        path.write_text(content, "utf-8")
                    with self.assertRaises(build_site.SiteError):
                        build_site.site_texts("xx")
            finally:
                build_site.ASSETS = original


class RepositoryTest(unittest.TestCase):
    def test_readme_in_eight_languages(self):
        """Criterion 9: same anchors, commands and version, a language switcher."""
        build_site.check_readmes()

    def test_documents_have_the_anchors_of_czech(self):
        """Criterion 5: anchors that differ between languages are refused."""
        documents = {
            language: build_site.documents_of(language) for language in build_site.LANGUAGES
        }
        build_site.check_languages(documents)
        documents["de"]["README.md"] = documents["de"]["README.md"].replace(
            '<a id="contents"></a>', '<a id="inhalt"></a>'
        )
        with self.assertRaises(build_site.SiteError):
            build_site.check_languages(documents)

    def test_broken_site_is_refused(self):
        for wrong in (
            '<a href="nowhere.html">x</a>',
            '<a href="index.html#nowhere">x</a>',
            '<script src="https://example.com/x.js"></script>',
            '<img src="//example.com/x.png">',
            "<script>document.cookie = 1</script>",
        ):
            with tempfile.TemporaryDirectory() as folder:
                Path(folder, "index.html").write_text(wrong, "utf-8")
                with self.assertRaises(build_site.SiteError, msg=wrong):
                    build_site.check(Path(folder))

    def test_headings_need_anchors_and_addresses_stay(self):
        with self.assertRaises(build_site.SiteError):
            build_site.headings("## Nadpis\n", "x.md")
        twice = '<a id="a"></a>\n\n## A\n\n<a id="a"></a>\n\n### B\n'
        with self.assertRaises(build_site.SiteError):
            build_site.headings(twice, "x.md")
        self.assertEqual(build_site.headings("```\n## code\n```\n", "x.md"), [])
        published = build_site.published_anchors()
        build_site.check_published(published)
        with self.assertRaises(build_site.SiteError):
            build_site.check_published(published[1:])
        with self.assertRaises(build_site.SiteError):
            build_site.check_published([*published, "new.html"])


if __name__ == "__main__":
    unittest.main()
