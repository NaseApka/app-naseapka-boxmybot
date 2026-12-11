#!/usr/bin/env python3
"""Signs a macOS app with everything inside it (template-rust-desktop SPEC.md
§macOS).

Called by `make macos`: `python3 scripts/sign_macos.py <App.app> <entitlements dir>`
The signature is local (ad hoc): for trying out, not for users.
"""

from __future__ import annotations

import os
import plistlib
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

BUNDLE_SUFFIXES = (".app", ".appex", ".bundle", ".framework", ".plugin", ".xpc")
# 64-bit and 32-bit Mach-O, little endian on disk.
MACHO_MAGICS = (b"\xcf\xfa\xed\xfe", b"\xce\xfa\xed\xfe")
FAT_MAGIC = b"\xca\xfe\xba\xbe"


class SignError(Exception):
    pass


@dataclass(frozen=True)
class Item:
    path: Path
    # Name its entitlements file is looked up by.
    name: str


def is_program(path: Path) -> bool:
    with path.open("rb") as file:
        head = file.read(8)
    if head[:4] in MACHO_MAGICS:
        return True
    # Java classes share the magic; they have a version number >= 45 where
    # universal binaries have the count of processors.
    return head[:4] == FAT_MAGIC and 0 < int.from_bytes(head[4:8], "big") < 40


def bundle_roots(bundle: Path) -> list[tuple[Path, Path]]:
    """What codesign signs as the bundle, each with its Info.plist. A framework
    is signed by versions; a flat one as a whole."""
    versions = bundle / "Versions"
    if versions.is_dir():
        found = [(v, v / "Resources/Info.plist") for v in sorted(versions.iterdir()) if not v.is_symlink()]
    else:
        plists = (bundle / "Contents/Info.plist", bundle / "Info.plist", bundle / "Resources/Info.plist")
        found = [(bundle, plist) for plist in plists if plist.is_file()][:1]
    return [(root, plist) for root, plist in found if plist.is_file()]


def read_plist(path: Path) -> dict:
    try:
        content = plistlib.loads(path.read_bytes())
    except Exception as error:  # plistlib leaks errors of its XML parser
        raise SignError(f"{path}: neplatný plist ({error})") from error
    if not isinstance(content, dict):
        raise SignError(f"{path}: obsahem musí být slovník")
    return content


def main_program(root: Path, plist: Path) -> Path | None:
    """None for a bundle with data only."""
    name = read_plist(plist).get("CFBundleExecutable")
    if name is None:
        return None
    directory = root / "Contents/MacOS" if plist.parent == root / "Contents" else root
    return directory / name


def find_items(app: Path) -> list[Item]:
    """Everything to sign, the innermost first and the app itself last."""
    root_plist = app / "Contents/Info.plist"
    if not root_plist.is_file():
        raise SignError(f"{app} není appka pro macOS (chybí Contents/Info.plist)")
    root_program = main_program(app, root_plist)
    if root_program is None:
        raise SignError(f"{root_plist}: chybí CFBundleExecutable")
    items = [Item(app, root_program.name)]
    # A bundle's main program is signed together with the bundle.
    covered: set[Path | None] = {root_program}
    programs: list[Path] = []
    for directory, dirs, files in os.walk(app):
        for name in dirs:
            path = Path(directory, name)
            if path.is_symlink() or path.suffix not in BUNDLE_SUFFIXES:
                continue
            for root, plist in bundle_roots(path):
                items.append(Item(root, path.name))
                covered.add(main_program(root, plist))
        for name in files:
            path = Path(directory, name)
            if not path.is_symlink() and is_program(path):
                programs.append(path)

    misplaced = [path for path in programs if path.is_relative_to(app / "Contents/Resources")]
    if misplaced:
        listed = ", ".join(str(path.relative_to(app)) for path in sorted(misplaced))
        raise SignError(f"programy nepatří do Contents/Resources, ale do Contents/Helpers: {listed}")
    items += [Item(path, path.name) for path in programs if path not in covered]
    return sorted(items, key=lambda item: (-len(item.path.parts), str(item.path)))


def find_entitlements(items: list[Item], directory: Path) -> dict[str, Path]:
    files = {path.name.removesuffix(".plist"): path for path in directory.glob("*.plist")}
    unused = sorted(set(files) - {item.name for item in items})
    if unused:
        raise SignError(f"{directory}: k oprávněním se nenašel program: {', '.join(unused)}")
    for path in files.values():
        read_plist(path)
    return files


def commands(app: Path, entitlements_dir: Path) -> list[list[str]]:
    items = find_items(app)
    entitlements = find_entitlements(items, entitlements_dir)
    result = []
    for item in items:
        command = ["codesign", "--force", "--sign", "-"]
        if item.name in entitlements:
            command += ["--entitlements", str(entitlements[item.name])]
        result.append([*command, str(item.path)])
    return [*result, ["codesign", "--verify", "--deep", "--strict", str(app)]]


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        for command in commands(Path(sys.argv[1]), Path(sys.argv[2])):
            print(" ".join(command), flush=True)
            subprocess.run(command, check=True)
    except (SignError, OSError, subprocess.CalledProcessError) as error:
        print(f"CHYBA: podpis {sys.argv[1]}: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
