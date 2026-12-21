"""Changelog languages in scripts/check_i18n.py (SPEC.md §Changelog a verze).
Run by `make check`; needs PyYAML."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))
import check_i18n

SOURCES = 'const SOURCES: &[(&str, &str)] = &[{}];\n'
MAP = """- type: novinka
  title:
    cs: Export
    en: Export
  text:
    cs: Přibylo tlačítko.
    en: A new button.
"""
PLAIN = "- type: oprava\n  title: Oprava\n  text: Opraveno.\n"


@unittest.skipUnless(
    __import__("importlib").util.find_spec("yaml"), "PyYAML není k dispozici"
)
class ChangelogTest(unittest.TestCase):
    def check(self, languages, changelog):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "src").mkdir()
            sources = ", ".join(f'("{c}", include_str!("x"))' for c in languages)
            (root / "src" / "i18n.rs").write_text(SOURCES.format(sources))
            (root / "CHANGELOG.yaml").write_text(changelog, encoding="utf-8")
            return check_i18n.check_changelog(root)

    def test_single_language_may_write_strings(self):
        self.assertEqual(self.check(["cs"], PLAIN), [])
        self.assertEqual(self.check(["cs"], "[]"), [])

    def test_multilingual_needs_maps_with_all_languages(self):
        self.assertEqual(self.check(["cs", "en"], MAP), [])
        self.assertEqual(len(self.check(["cs", "en"], PLAIN)), 2)
        older = MAP + "- type: oprava\n  title: {cs: x}\n  text: {cs: y, en: z}\n"
        self.assertEqual(
            self.check(["cs", "en"], older),
            ["CHANGELOG.yaml: záznam 2, title: chybí jazyk en"],
        )

    def test_unknown_language(self):
        self.assertEqual(
            self.check(["cs"], MAP),
            [
                "CHANGELOG.yaml: záznam 1, title: neznámý jazyk en",
                "CHANGELOG.yaml: záznam 1, text: neznámý jazyk en",
            ],
        )


if __name__ == "__main__":
    unittest.main()
