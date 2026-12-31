"""Growth of packages (scripts/check_package_size.py; spec
features/app/distribution.md §Velikost balíčků, criterion 15)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))
import check_package_size as size


def package(name, bytes_, os="windows", kind="installer"):
    return {"os": os, "arch": "x86_64", "kind": kind, "name": name, "size": bytes_}


APPROVAL = """# comment
- version: 1.1.0
  package: windows-x86_64-installer
  max_bytes: 130
  reason: nový Linux
"""


class Growth(unittest.TestCase):
    def test_over_the_limit_fails_even_approved_and_first(self):
        # distribution.md criterion 15, platform/R20.
        big = [package("a-1.1.0-x86_64-windows-setup.exe", size.MAX_BYTES + 1)]
        records = [{"version": "1.1.0", "package": "windows-x86_64-installer", "max_bytes": 10**10, "reason": "x"}]
        for previous in (None, [package("a-1.0.0-x86_64-windows-setup.exe", size.MAX_BYTES)]):
            problems = size.compare(big, previous, "1.1.0", records)
            self.assertEqual(len(problems), 1, problems)
            self.assertIn(str(size.MAX_BYTES), problems[0])
        self.assertEqual(size.compare([package("x", size.MAX_BYTES)], None, "1.1.0", []), [])

    def test_growth_over_ten_percent_fails_without_approval(self):
        old = [package("a-1.0.0-x86_64-windows-setup.exe", 100)]
        new = [package("a-1.1.0-x86_64-windows-setup.exe", 111)]
        problems = size.compare(new, old, "1.1.0", [])
        self.assertEqual(len(problems), 1)
        self.assertIn("100 B", problems[0])
        self.assertIn("111 B", problems[0])
        self.assertEqual(size.compare([package("x", 110)], old, "1.1.0", []), [])

    def test_approval_holds_for_its_version_and_size_only(self):
        records = size.parse_approvals(APPROVAL)
        old = [package("old", 100)]
        self.assertEqual(size.compare([package("new", 125)], old, "1.1.0", records), [])
        self.assertEqual(len(size.compare([package("new", 131)], old, "1.1.0", records)), 1)
        self.assertEqual(len(size.compare([package("new", 125)], old, "1.2.0", records)), 1)

    def test_first_release_and_new_kind_are_not_compared(self):
        self.assertEqual(size.compare([package("new", 999)], None, "1.0.0", []), [])
        old = [package("old", 100, kind="archive")]
        self.assertEqual(size.compare([package("new", 999)], old, "1.1.0", []), [])

    def test_incomplete_approval_is_refused(self):
        with self.assertRaises(size.SizeError):
            size.parse_approvals("- version: 1.0.0\n  package: x\n  max_bytes: 5\n")
        self.assertEqual(size.parse_approvals("# only comments\n"), [])

    def test_unreadable_previous_release_fails(self):
        with self.assertRaises(size.SizeError):
            size.previous_release("http://127.0.0.1:9/none", "boxmybot")

    def test_table_has_every_package_in_mb(self):
        info = {"packages": [package("a.zip", 513_400_000, kind="archive"), package("a.exe", 401_000_000)]}
        text = size.table(info)
        self.assertIn("| `a.zip` | 513,4 MB |", text)
        self.assertIn("| `a.exe` | 401,0 MB |", text)


if __name__ == "__main__":
    unittest.main()
