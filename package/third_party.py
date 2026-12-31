"""Writes the generated part of THIRD_PARTY.md (spec features/app/distribution.md
§Zdrojové kódy GPL): QEMU and its packages from package/qemu-msys2.lock (for
one processor) or package/qemu-alpine.lock, the copyleft Debian packages of the Linux
image from copyleft.tsv and uv from package/uv.lock. Never written by hand.

  third_party.py <lock file or -> <processor> <copyleft.tsv>  > section.md
"""

import sys
from pathlib import Path

MSYS2 = "https://repo.msys2.org/mingw/sources/{base}-{version}.src.tar.zst"
APORTS = "https://gitlab.alpinelinux.org/alpine/aports/-/commit/{commit} ({origin})"
DEBIAN = "https://sources.debian.org/src/{source}/{version}/"
ROOT = Path(__file__).resolve().parent


def alpine(lock: str) -> list[str]:
    rows = [l.split("\t") for l in Path(lock).read_text().splitlines() if l.strip() and not l.startswith("#")]
    qemu = next(r for r in rows if r[1] == "qemu-system-x86_64")
    out = [
        "## QEMU (`vm/qemu/`)",
        "",
        "Emulátor, ve kterém běží Linux, složený z binárních balíčků Alpine Linux (https://alpinelinux.org).",
        f"Verze QEMU {qemu[3]}, licence {qemu[6]}. Zdroje a postup sestavení (`APKBUILD`) položek, jejichž",
        "licence vyžaduje poskytnout zdrojový kód, jsou v archivu `sources-alpine-<verze>.tar`.",
        "",
        "| Balíček Alpine | Verze | Licence | Zdrojový kód |",
        "| --- | --- | --- | --- |",
    ]
    return out + [
        f"| {name} | {version} | {licence} | {APORTS.format(commit=commit, origin=origin)} |"
        for _repo, name, origin, version, _sha, commit, licence in rows
    ]


def msys2(lock: str, processor: str) -> list[str]:
    rows = []
    for line in Path(lock).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            proc, name, base, version, _sha, licence = line.split("\t")
            if proc == processor:
                rows.append((name, base, version, licence))
    if not rows:
        sys.exit(f"no locked packages for {processor}")
    qemu = next(r for r in rows if r[0].endswith("-qemu"))
    out = [
        "## QEMU (`vm/qemu/`)",
        "",
        "Emulátor, ve kterém běží Linux, složený z binárních balíčků MSYS2 (https://www.msys2.org).",
        f"Verze QEMU {qemu[2]}, licence {qemu[3]}. Texty licencí všech balíčků jsou ve `vm/qemu/licenses/`.",
        "Zdrojové kódy všech položek jsou v archivu `sources-msys2-<verze>.tar` vedle balíčku a na adresách níže.",
        "",
        "| Balíček MSYS2 | Verze | Licence | Zdrojový kód |",
        "| --- | --- | --- | --- |",
    ]
    out += [f"| {n} | {v} | {lic} | {MSYS2.format(base=b, version=v)} |" for n, b, v, lic in rows]
    return out


def main(lock: str, processor: str, copyleft: str) -> None:
    if lock == "-":
        # A Mac runs Linux without QEMU (spec macos.md §Balíček a instalace).
        out = []
    elif Path(lock).name == "qemu-alpine.lock":
        out = alpine(lock)
    else:
        out = msys2(lock, processor)
    out += [
        "",
        "## Programy pod GPL a podobnými licencemi v obrazu Linuxu",
        "",
        "Balíčky Debianu, jejichž licence vyžaduje poskytnout zdrojový kód. Zdrojové balíčky",
        "(`.dsc` a jeho soubory) jsou v archivu `sources-debian-<verze>.tar` vedle balíčku.",
        "",
        "| Balíček Debianu | Verze | Zdrojový balíček | Licence | Zdrojový kód |",
        "| --- | --- | --- | --- | --- |",
    ]
    for line in Path(copyleft).read_text().splitlines():
        package, version, source, source_version, licence = line.split("\t")
        url = DEBIAN.format(source=source, version=source_version)
        out.append(f"| {package} | {version} | {source} {source_version} | {licence} | {url} |")
    uv = [l.split("\t") for l in (ROOT / "uv.lock").read_text().splitlines() if l.strip() and not l.startswith("#")]
    out += [
        "",
        "## uv v obrazu Linuxu",
        "",
        f"uv {uv[0][0]} z vydání https://github.com/astral-sh/uv/releases/tag/{uv[0][0]},",
        "licence MIT OR Apache-2.0; znění obou licencí je v `licenses/uv/`.",
    ]
    print("\n".join(out))


if __name__ == "__main__":
    main(*sys.argv[1:4])
