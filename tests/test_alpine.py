"""Locked Alpine packages and QEMU of the package for Ubuntu (spec ubuntu.md
criterion 5, features/app/distribution.md criterion 11)."""

import hashlib
import importlib.util
import io
import struct
import tarfile
import tempfile
import unittest
import urllib.error
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parent.parent
spec = importlib.util.spec_from_file_location("alpine", ROOT / "package/vm/alpine.py")
alpine = importlib.util.module_from_spec(spec)
spec.loader.exec_module(alpine)


def elf(*libraries: str) -> bytes:
    """The smallest file that names the libraries it needs."""
    strings, offsets = b"\0", []
    for name in libraries:
        offsets.append(len(strings))
        strings += name.encode() + b"\0"
    entries = [(1, o) for o in offsets]
    start = 64 + 2 * 56
    size = (len(entries) + 2) * 16
    entries += [(5, start + size), (0, 0)]
    dynamic = b"".join(struct.pack("<QQ", *e) for e in entries)
    total = start + size + len(strings)
    header = b"\x7fELF\x02\x01" + bytes(10) + struct.pack("<HHIQQQIHHHHHH", 3, 62, 1, 0, 64, 0, 0, 64, 56, 2, 0, 0, 0)
    load = struct.pack("<IIQQQQQQ", 1, 5, 0, 0, 0, total, total, 4096)
    dyn = struct.pack("<IIQQQQQQ", 2, 6, start, start, start, size, size, 8)
    return header + load + dyn + dynamic + strings


class Alpine(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.path = Path(self.dir.name)
        self.packages = {
            "musl": {"lib/ld-musl-x86_64.so.1": elf()},
            "qemu": {
                "usr/bin/qemu-system-x86_64": elf("liba.so.1", "libc.musl-x86_64.so.1"),
                "usr/bin/qemu-img": elf(),
                **{f"usr/share/qemu/{name}": b"rom" for name in alpine.FIRMWARE},
            },
            "a": {"usr/lib/liba.so.1": "liba.so.1.2", "usr/lib/liba.so.1.2": elf("libb.so")},
            "b": {"usr/lib/libb.so": elf()},
        }

    def build(self, broken: str = "") -> Path:
        lines = [f"# release {alpine.BRANCH}"]
        for name, files in self.packages.items():
            buffer = io.BytesIO()
            with tarfile.open(fileobj=buffer, mode="w:gz") as tar:
                for path, content in files.items():
                    info = tarfile.TarInfo(path)
                    if isinstance(content, str):
                        info.type, info.linkname = tarfile.SYMTYPE, content
                        tar.addfile(info)
                    else:
                        info.size = len(content)
                        tar.addfile(info, io.BytesIO(content))
            data = buffer.getvalue()
            (self.path / f"{name}-1-r0.apk").write_bytes(data)
            sha = hashlib.sha256(b"x" if name == broken else data).hexdigest()
            lines.append("\t".join(["main", name, name, "1-r0", sha, "c", "MIT"]))
        lock = self.path / "lock"
        lock.write_text("\n".join(lines) + "\n")
        out = self.path / "out"
        alpine.build(str(self.path), str(lock), str(out))
        return out

    def test_takes_programs_and_libraries_they_load(self):
        out = self.build()
        found = sorted(p.relative_to(out).as_posix() for p in out.rglob("*") if p.is_file())
        share = [f"share/{name}" for name in alpine.FIRMWARE]
        programs = ["ld-musl-x86_64.so.1", "qemu-img", "qemu-system-x86_64"]
        self.assertEqual(found, sorted(["lib/liba.so.1", "lib/libb.so", *programs, *share]))

    def test_wrong_hash_stops(self):
        with self.assertRaisesRegex(SystemExit, "SHA-256"):
            self.build(broken="a")

    def test_missing_library_stops(self):
        del self.packages["b"]
        with self.assertRaisesRegex(SystemExit, "libb.so"):
            self.build()

    def test_package_gone_from_the_repository_stops(self):
        self.build()
        (self.path / "a-1-r0.apk").unlink()
        gone = urllib.error.HTTPError("url", 404, "Not Found", None, None)
        with (
            mock.patch("urllib.request.urlopen", side_effect=gone) as asked,
            self.assertRaisesRegex(SystemExit, "a-1-r0.*\\n.*make update-locks"),
        ):
            alpine.build(str(self.path), str(self.path / "lock"), str(self.path / "out"))
        # No other version was tried.
        self.assertEqual(asked.call_count, 1)

    def test_package_not_needed_stops(self):
        self.packages["extra"] = {"usr/lib/extra.so": elf()}
        with self.assertRaisesRegex(SystemExit, "extra"):
            self.build()


if __name__ == "__main__":
    unittest.main()
