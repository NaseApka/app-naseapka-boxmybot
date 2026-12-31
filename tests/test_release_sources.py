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
        self.expected = ["alpine/a-1", "alpine/b-1", "msys2/c-1", "debian/d-1"]
        self.members = [(f"{item}/source.tar.gz", self.file) for item in self.expected]
        self.index = [f"- {item}: popis" for item in self.expected]

    def write(self):
        release_sources.write(self.out, "1.0.0", self.expected, self.members, self.index)

    def archives(self):
        return sorted(p.name for p in self.out.glob("sources-*"))

    def test_three_archives_each_with_its_list(self):
        self.write()
        self.assertEqual(self.archives(), [f"sources-{o}-1.0.0.tar" for o in ("alpine", "debian", "msys2")])
        with tarfile.open(self.out / "sources-alpine-1.0.0.tar") as t:
            text = t.extractfile("SOURCES.md").read().decode()
            self.assertIn("alpine/b-1", text)
            self.assertNotIn("msys2/", text)
            # The same source is stored once and still found at both.
            self.assertEqual(sum(m.isfile() and m.size == 5000 for m in t), 1)
            self.assertEqual(t.extractfile("alpine/b-1/source.tar.gz").read(), b"x" * 5000)

    def test_missing_source_stops(self):
        self.members = self.members[:-1]
        with self.assertRaisesRegex(SystemExit, "debian/d-1"):
            self.write()
        self.assertEqual(self.archives(), [])

    def test_too_big_archive_stops(self):
        with mock.patch.object(release_sources, "SIZE_LIMIT", 5000), self.assertRaisesRegex(SystemExit, "2 GiB"):
            self.write()

    def test_archives_are_named_after_the_release(self):
        root = self.out / "root"
        files = {
            "dist/prebuilt/vm-x86_64/copyleft.tsv": "",
            "dist/prebuilt/vm-aarch64/copyleft.tsv": "",
            "package/qemu-alpine.lock": "",
            "package/qemu-msys2.lock": "x86_64\tmingw-c\tmingw-c\t2.5.0-1\tsha\tGPL-2.0-only\n",
            "package/image-debian.lock": "# release trixie\n# snapshot 20261223T000000Z\n",
        }
        for name, text in files.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text)
        with mock.patch.object(release_sources, "fetch", return_value=self.file):
            release_sources.main(str(root), str(self.out / "work"), str(self.out), "1.0.0")
        self.assertEqual(self.archives(), [f"sources-{o}-1.0.0.tar" for o in ("alpine", "debian", "msys2")])

    def test_debian_sources_of_both_images_with_checked_files(self):
        # A package only in the aarch64 image; its .dsc names one file.
        root = self.out / "root"
        tarball = self.out / "gcc.orig.tar.xz"
        tarball.write_bytes(b"source of gcc")
        sha = __import__("hashlib").sha256(b"source of gcc").hexdigest()
        dsc = self.out / "gcc.dsc"
        dsc.write_text(f"Source: gcc-14\nChecksums-Sha256:\n {sha} 13 gcc-14_14.2.orig.tar.xz\n")
        files = {
            "dist/prebuilt/vm-x86_64/copyleft.tsv": "",
            "dist/prebuilt/vm-aarch64/copyleft.tsv": "libgcc-s1\t14.2-19\tgcc-14\t1:14.2-19\tGPL\n",
            "package/qemu-alpine.lock": "",
            "package/qemu-msys2.lock": "",
            "package/image-debian.lock": "# release trixie\n# snapshot 20261223T000000Z\n",
        }
        for name, text in files.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text)
        fetched = []

        def fetch(url, cache):
            fetched.append(url)
            return dsc if url.endswith(".dsc") else tarball

        with mock.patch.object(release_sources, "fetch", side_effect=fetch):
            release_sources.main(str(root), str(self.out / "work"), str(self.out), "1.0.0")
        self.assertEqual(
            fetched[0],
            "https://snapshot.debian.org/archive/debian/20261223T000000Z/pool/main/g/gcc-14/gcc-14_14.2-19.dsc",
        )
        with tarfile.open(self.out / "sources-debian-1.0.0.tar") as t:
            text = t.extractfile("SOURCES.md").read().decode()
            names = t.getnames()
        self.assertIn("debian/gcc-14-1_14.2-19: libgcc-s1 14.2-19 (GPL)", text)
        self.assertIn("debian/gcc-14-1_14.2-19/gcc-14_14.2.orig.tar.xz", names)
        # A file that does not match its .dsc stops it.
        tarball.write_bytes(b"changed")
        with mock.patch.object(release_sources, "fetch", side_effect=fetch), self.assertRaisesRegex(SystemExit, "SHA-256"):
            release_sources.main(str(root), str(self.out / "work2"), str(self.out / "o2"), "1.0.0")

    def test_aports_come_from_the_mirror_when_gitlab_fails(self):
        apkbuild = b'source="https://x.org/sed-1.tar.gz"\n'
        listings = {
            "main/sed": [
                {"type": "file", "path": "main/sed/APKBUILD", "download_url": "raw/APKBUILD"},
                {"type": "dir", "path": "main/sed/files"},
            ],
            "main/sed/files": [{"type": "file", "path": "main/sed/files/a.patch", "download_url": "raw/a.patch"}],
        }

        def get(url):
            if url.startswith("raw/"):
                return apkbuild if url.endswith("APKBUILD") else b"patch"
            path = url.split("/contents/")[1].split("?")[0]
            if path not in listings:
                raise OSError("HTTP Error 404")
            return __import__("json").dumps(listings[path]).encode()

        root = self.out / "root"
        files = {
            "dist/prebuilt/vm-x86_64/copyleft.tsv": "",
            "dist/prebuilt/vm-aarch64/copyleft.tsv": "",
            "package/qemu-alpine.lock": "main\tsed\tsed\t4-r0\tsha\tabcdef0123456789\tGPL-3.0-or-later\n",
            "package/qemu-msys2.lock": "",
            "package/image-debian.lock": "# release trixie\n# snapshot 20261223T000000Z\n",
        }
        for name, text in files.items():
            (root / name).parent.mkdir(parents=True, exist_ok=True)
            (root / name).write_text(text)
        real_fetch = release_sources.fetch

        def fetch(url, cache):
            if "gitlab" in url:
                raise OSError("HTTP Error 403")
            return self.file

        with mock.patch.object(release_sources, "fetch", side_effect=fetch), mock.patch.object(
            release_sources, "github_get", side_effect=get
        ):
            release_sources.main(str(root), str(self.out / "work"), str(self.out), "1.0.0")
        self.assertIs(release_sources.fetch, real_fetch)
        with tarfile.open(self.out / "sources-alpine-1.0.0.tar") as t:
            names = t.getnames()
        self.assertIn("alpine/sed-abcdef012345/aports/APKBUILD", names)
        self.assertIn("alpine/sed-abcdef012345/aports/files/a.patch", names)
        self.assertIn("alpine/sed-abcdef012345/sed-1.tar.gz", names)

if __name__ == "__main__":
    unittest.main()
