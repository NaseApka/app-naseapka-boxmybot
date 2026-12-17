"""Tests of the built web (spec features/app/website.md, criteria 1 to 3)."""

import re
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
        cls.home = (cls.site / "index.html").read_text("utf-8")

    @classmethod
    def tearDownClass(cls):
        cls.temporary.cleanup()

    def test_home_has_the_commands_of_every_system(self):
        installation = (build_site.DOC / "installation.md").read_text("utf-8")
        blocks = re.findall(r"<pre><code[^>]*>(.*?)</code></pre>", self.home, re.DOTALL)
        shown = [unescape(re.sub(r"<[^>]+>", "", block)).strip() for block in blocks]
        wanted = [
            build_site.commands(build_site.section(installation, system))[0].split("\n")[1]
            for system in build_site.SYSTEMS
        ]
        self.assertEqual(shown, wanted)
        for anchor in ("install", *build_site.SYSTEMS):
            self.assertIn(f'id="{anchor}"', self.home)
        # mdBook gives the copy button to every block of code.
        script = next(self.site.glob("book-*.js")).read_text("utf-8")
        self.assertIn("Zkopírovat", script)

    def test_every_document_has_a_page_with_links_out(self):
        for document in build_site.DOC.glob("*.md"):
            name = "index.html" if document.name == "README.md" else f"{document.stem}.html"
            text = (self.site / name).read_text("utf-8")
            self.assertIn(f"Verze {build_site.version()}", text)
            for link in ("/blob/main/LICENSE", "/releases"):
                self.assertIn(build_site.REPOSITORY + link, text)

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
