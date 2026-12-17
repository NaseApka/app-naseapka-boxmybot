"""Archives with sources (spec features/app/distribution.md criterion 10)."""

import importlib.util
import tarfile
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("release_sources", ROOT / "package/release_sources.py")
release_sources = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release_sources)


class Sources(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.out = Path(folder.name)
        self.file = self.out / "source"
        self.file.write_bytes(b"x" * 5000)
        self.expected = ["alpine/a-1", "alpine/b-1", "msys2/c-1", "chromium/d"]
        self.members = [(f"{item}/source.tar.gz", self.file) for item in self.expected]
        self.index = [f"- {item}: popis" for item in self.expected]

    def write(self):
        release_sources.write(self.out, "1.0.0", self.expected, self.members, self.index)

    def archives(self):
        return sorted(p.name for p in self.out.glob("sources-*"))

    def test_three_archives_each_with_its_list(self):
        self.write()
        self.assertEqual(self.archives(), [f"sources-{o}-1.0.0.tar" for o in ("alpine", "chromium", "msys2")])
        with tarfile.open(self.out / "sources-alpine-1.0.0.tar") as t:
            text = t.extractfile("SOURCES.md").read().decode()
            self.assertIn("alpine/b-1", text)
            self.assertNotIn("msys2/", text)
            # The same source is stored once and still found at both.
            self.assertEqual(sum(m.isfile() and m.size == 5000 for m in t), 1)
            self.assertEqual(t.extractfile("alpine/b-1/source.tar.gz").read(), b"x" * 5000)

    def test_missing_source_stops(self):
        self.members = self.members[:-1]
        with self.assertRaisesRegex(SystemExit, "chromium/d"):
            self.write()
        self.assertEqual(self.archives(), [])

    def test_too_big_archive_stops(self):
        with mock.patch.object(release_sources, "SIZE_LIMIT", 5000), self.assertRaisesRegex(SystemExit, "2 GiB"):
            self.write()

    def test_archives_are_named_after_the_release(self):
        root = self.out / "root"
        files = {
            "dist/prebuilt/vm-x86_64/copyleft.tsv": "",
            "package/qemu-alpine.lock": "",
            "package/qemu-msys2.lock": "x86_64\tmingw-c\tmingw-c\t2.5.0-1\tsha\tGPL-2.0-only\n",
            "package/chromium/chromium-components.json": '{"commit": "c", "components": []}',
        }
        for name, text in files.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text)
        with mock.patch.object(release_sources, "fetch", return_value=self.file):
            release_sources.main(str(root), str(self.out / "work"), str(self.out), "1.0.0")
        self.assertEqual(self.archives(), [f"sources-{o}-1.0.0.tar" for o in ("alpine", "chromium", "msys2")])


if __name__ == "__main__":
    unittest.main()
