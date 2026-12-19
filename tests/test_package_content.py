"""Content of the built packages (spec features/app/distribution.md §Velikost
balíčků, criterion 16): only files allowed by the lists in package/, no debug
symbols, manual pages or build leftovers. Checks the package folders in dist/
made by `make dist`; without them there is nothing to check."""

import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
FOLDER = re.compile(r"^boxmybot-.+-(x86_64|aarch64)-(linux|windows)$")
# Added by prepare.sh next to the listed files of the archive.
CHROMIUM_EXTRA = {"REVISION", "CHROMIUM_LICENSES.txt"}
FORBIDDEN = re.compile(r"(\.pdb|\.debug|\.part|\.tmp|~)$|(^|/)(man|doc)/|(^|/)share/man/", re.I)


def folders():
    if not DIST.is_dir():
        return []
    return [(p, FOLDER.match(p.name).group(2)) for p in sorted(DIST.iterdir()) if p.is_dir() and FOLDER.match(p.name)]


def listed(platform):
    text = (ROOT / "package" / "chromium" / f"files-{platform}.txt").read_text(encoding="utf-8")
    return {line for line in text.splitlines() if line and not line.startswith("#")}


def section_names(data: bytes) -> list[str]:
    """Names of the sections of an ELF or PE program."""
    if data[:4] == b"\x7fELF":
        shoff = int.from_bytes(data[0x28:0x30], "little")
        size, count, names = (int.from_bytes(data[o : o + 2], "little") for o in (0x3A, 0x3C, 0x3E))
        headers = [data[shoff + i * size : shoff + (i + 1) * size] for i in range(count)]
        table = int.from_bytes(headers[names][0x18:0x20], "little")
        out = []
        for header in headers:
            start = table + int.from_bytes(header[0:4], "little")
            out.append(data[start : data.index(b"\0", start)].decode())
        return out
    pe = int.from_bytes(data[0x3C:0x40], "little")
    count = int.from_bytes(data[pe + 6 : pe + 8], "little")
    optional = int.from_bytes(data[pe + 20 : pe + 22], "little")
    first = pe + 24 + optional
    strings = int.from_bytes(data[pe + 12 : pe + 16], "little") + 18 * int.from_bytes(data[pe + 16 : pe + 20], "little")
    out = []
    for i in range(count):
        raw = data[first + i * 40 : first + i * 40 + 8].rstrip(b"\0").decode()
        if raw.startswith("/") and strings:
            start = strings + int(raw[1:])
            raw = data[start : data.index(b"\0", start)].decode()
        out.append(raw)
    return out


def elf_has_symbols(data: bytes) -> bool:
    return any(n == ".symtab" or n.startswith(".debug") for n in section_names(data))


class PackageContent(unittest.TestCase):
    def test_chromium_has_only_listed_files(self):
        for folder, platform in folders():
            with self.subTest(folder=folder.name):
                chromium = folder / "chromium"
                found = {str(p.relative_to(chromium)).replace("\\", "/") for p in chromium.rglob("*") if p.is_file()}
                self.assertEqual(found - CHROMIUM_EXTRA, listed(platform))

    def test_no_debug_symbols_manuals_or_leftovers(self):
        for folder, platform in folders():
            with self.subTest(folder=folder.name):
                paths = [str(p.relative_to(folder)).replace("\\", "/") for p in folder.rglob("*")]
                # Licence texts are never left out, wherever their package keeps them.
                bad = [p for p in paths if FORBIDDEN.search(p) and "/licenses/" not in p]
                self.assertEqual(bad, [])
                program = folder / ("boxmybot.exe" if platform == "windows" else "boxmybot")
                self.assertFalse(elf_has_symbols(program.read_bytes()), f"{program} has debug symbols")

    def test_lists_name_no_test_programs_or_unused_languages(self):
        for platform in ("linux", "windows"):
            files = listed(platform)
            self.assertFalse([f for f in files if "test" in f.lower() or f.endswith(".pak.info")])
            languages = {f for f in files if f.startswith("locales/")}
            self.assertEqual(languages, {"locales/cs.pak", "locales/en-US.pak"})


if __name__ == "__main__":
    unittest.main()
