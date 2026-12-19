"""Locked Alpine packages: the Linux image (package/image-alpine.lock) and QEMU
of the package for Ubuntu (package/qemu-alpine.lock, spec ubuntu.md §Původ QEMU).

  alpine.py lock <root of the image> <root of QEMU> <dir with .apk> <out dir>
      [<root of the aarch64 image> <dir with its .apk>]
  alpine.py fetch <cache> <lock file> <out dir>
  alpine.py build <cache> <lock file> <out dir>

`lock` is a part of `make update-locks` (update_locks.sh), which has installed
both and checked the signatures of the packages. `fetch` puts the packages of
a lock into a folder. `build` puts together QEMU that runs on any Linux
through its own musl loader. A library or firmware no locked package has, or
a locked package nothing is taken from, stops the build.
"""

import hashlib
import io
import os
import re
import shutil
import struct
import sys
import tarfile
import urllib.error
import urllib.request
from pathlib import Path

BRANCH = "v3.25"
MIRROR = f"https://dl-cdn.alpinelinux.org/alpine/{BRANCH}"
LOADER = "ld-musl-x86_64.so.1"
PROGRAMS = ["usr/bin/qemu-system-x86_64", "usr/bin/qemu-img"]
# What the command line of src/vm_process.rs reads: the BIOS, the start of a
# kernel given on the command line and the option ROM of KVM.
FIRMWARE = ["bios-256k.bin", "kvmvapic.bin", "linuxboot_dma.bin"]
LIBRARY_DIRS = ["lib", "usr/lib", "usr/lib/pulseaudio", "usr/lib/samba"]


def needed(data: bytes) -> list[str]:
    """DT_NEEDED of a 64-bit little-endian ELF file."""
    if data[:6] != b"\x7fELF\x02\x01":
        raise ValueError("not a 64-bit ELF")
    phoff, = struct.unpack_from("<Q", data, 32)
    phentsize, phnum = struct.unpack_from("<HH", data, 54)
    loads, dynamic = [], None
    for i in range(phnum):
        kind, _, offset, vaddr, _, filesz = struct.unpack_from("<IIQQQQ", data, phoff + i * phentsize)
        if kind == 1:
            loads.append((vaddr, offset, filesz))
        elif kind == 2:
            dynamic = (offset, filesz)
    if dynamic is None:
        return []
    names, strings = [], None
    for at in range(dynamic[0], sum(dynamic), 16):
        tag, value = struct.unpack_from("<QQ", data, at)
        if tag == 0:
            break
        if tag == 1:
            names.append(value)
        elif tag == 5:
            strings = next(value - v + o for v, o, size in loads if v <= value < v + size)
    return [data[strings + n : data.index(b"\0", strings + n)].decode() for n in names]


def wanted(files: dict[str, bytes | str]) -> dict[str, str]:
    """Files of the folder by name there, with their path in the packages.
    `files`: path in the packages → content, or the target of a link."""

    def resolve(path: str) -> str | None:
        for _ in range(10):
            entry = files.get(path)
            if not isinstance(entry, str):
                return path if entry is not None else None
            path = os.path.normpath(entry.lstrip("/") if entry.startswith("/") else os.path.join(os.path.dirname(path), entry))
        return None

    def library(name: str) -> str:
        for folder in LIBRARY_DIRS:
            if found := resolve(f"{folder}/{name}"):
                return found
        sys.exit(f"no locked package has the library {name}")

    result = {LOADER: library(LOADER)}
    queue = []
    for program in PROGRAMS:
        if resolve(program) != program:
            sys.exit(f"no locked package has {program}")
        result[os.path.basename(program)] = program
        queue.append(program)
    while queue:
        for name in needed(files[queue.pop()]):
            # musl itself is the loader.
            if name == "libc.musl-x86_64.so.1" or f"lib/{name}" in result:
                continue
            result[f"lib/{name}"] = library(name)
            queue.append(result[f"lib/{name}"])
    for name in FIRMWARE:
        found = resolve(f"usr/share/qemu/{name}")
        if not found:
            sys.exit(f"no locked package has the firmware {name}")
        result[f"share/{name}"] = found
    return result


def read_apk(data: bytes) -> tuple[dict[str, bytes | str], dict[str, str]]:
    """Files of a package and its .PKGINFO. The package is several tar.gz one
    after another (signature, control, data)."""
    files, info = {}, {}
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz", ignore_zeros=True) as tar:
        for member in tar:
            if member.name == ".PKGINFO":
                text = tar.extractfile(member).read().decode()
                info = dict(l.split(" = ", 1) for l in text.splitlines() if " = " in l)
            elif member.issym():
                files[member.name] = member.linkname
            elif member.islnk():
                files[member.name] = "/" + member.linkname
            elif member.isfile() and not member.name.startswith("."):
                files[member.name] = tar.extractfile(member).read()
    return files, info


def read_lock(lock_file: str) -> list[list[str]]:
    text = Path(lock_file).read_text()
    if f"# release {BRANCH}\n" not in text:
        sys.exit(f"{lock_file} is not for Alpine {BRANCH}")
    return [l.split("\t") for l in text.splitlines() if l.strip() and not l.startswith("#")]


def processor(lock_file: str) -> str:
    """The image for a Mac has its own lock, image-alpine-aarch64.lock."""
    return "aarch64" if "aarch64" in Path(lock_file).name else "x86_64"


def download(cache: Path, lock_file: str) -> list[Path]:
    """Packages of the lock with SHA-256 checked, in its order."""
    arch = processor(lock_file)
    cache = cache / arch if arch != "x86_64" else cache
    cache.mkdir(parents=True, exist_ok=True)
    result, gone = [], []
    for repo, name, _origin, version, sha, _commit, _licence in read_lock(lock_file):
        target = cache / f"{name}-{version}.apk"
        if not target.exists():
            try:
                with urllib.request.urlopen(f"{MIRROR}/{repo}/{arch}/{target.name}", timeout=120) as answer:
                    data = answer.read()
            except urllib.error.HTTPError as e:
                if e.code != 404:
                    raise
                gone.append(f"{name}-{version}")
                continue
            part = target.with_suffix(".part")
            part.write_bytes(data)
            part.rename(target)
        if hashlib.sha256(target.read_bytes()).hexdigest() != sha:
            target.unlink()
            sys.exit(f"{target.name}: SHA-256 does not match {lock_file}")
        result.append(target)
    if gone:
        sys.exit(f"v repozitáři Alpine už nejsou zamčené balíčky: {', '.join(gone)}\nZámky obnoví: make update-locks")
    return result


def fetch(cache: str, lock_file: str, out: str) -> None:
    folder = Path(out)
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir(parents=True)
    for package in download(Path(cache), lock_file):
        shutil.copy(package, folder)


def installed(root: str) -> dict[str, str]:
    db = next(p for p in Path(root).rglob("installed") if p.parent.name == "db")
    blocks = (dict(re.findall(r"^([PV]):(.*)$", b, re.MULTILINE)) for b in db.read_text().split("\n\n"))
    return {b["P"]: b["V"] for b in blocks if b}


def lock_rows(root: str, packages: str) -> list[list[str]]:
    rows = []
    for name, version in sorted(installed(root).items()):
        data = (Path(packages) / f"{name}-{version}.apk").read_bytes()
        _, info = read_apk(data)
        repo = (Path(packages) / f"{name}-{version}.repo").read_text().strip()
        rows.append([repo, name, info["origin"], version, hashlib.sha256(data).hexdigest(), info["commit"], info["license"]])
    return rows


def write_lock(path: Path, rows: list[list[str]]) -> None:
    lines = [f"# release {BRANCH}", "# repository	package	origin	version	sha256	commit	licence",
             "# Generated by `make update-locks`; change only deliberately."]
    lines += ["\t".join(row) for row in rows]
    path.write_text("\n".join(lines) + "\n")


def lock(image_root: str, qemu_root: str, packages: str, out: str,
         image64_root: str | None = None, packages64: str | None = None) -> None:
    if image64_root:
        # The same list of packages for a Mac (spec macos.md §Virtuální počítač).
        write_lock(Path(out) / "image-alpine-aarch64.lock", lock_rows(image64_root, packages64))

    image, qemu = installed(image_root), installed(qemu_root)
    differ = [n for n in image.keys() & qemu.keys() if image[n] != qemu[n]]
    if differ:
        sys.exit(f"the repository changed meanwhile, run it again: {', '.join(differ)}")
    files, owner, rows = {}, {}, {}
    for name, version in (image | qemu).items():
        data = (Path(packages) / f"{name}-{version}.apk").read_bytes()
        content, info = read_apk(data)
        repo = (Path(packages) / f"{name}-{version}.repo").read_text().strip()
        rows[name] = [repo, name, info["origin"], version, hashlib.sha256(data).hexdigest(), info["commit"], info["license"]]
        if name in qemu:
            for path, entry in content.items():
                files[path], owner[path] = entry, name
    used = {owner[path] for path in wanted(files).values()}
    for file, names in (("image-alpine.lock", image), ("qemu-alpine.lock", used)):
        lines = [f"# release {BRANCH}", "# repository	package	origin	version	sha256	commit	licence",
                 "# Generated by `make update-locks`; change only deliberately."]
        lines += ["\t".join(rows[name]) for name in sorted(names)]
        (Path(out) / file).write_text("\n".join(lines) + "\n")


def build(cache: str, lock_file: str, out: str) -> None:
    files, owner = {}, {}
    rows = read_lock(lock_file)
    for row, package in zip(rows, download(Path(cache), lock_file), strict=True):
        content, _ = read_apk(package.read_bytes())
        for path, entry in content.items():
            files[path], owner[path] = entry, row[1]
    result = wanted(files)
    unused = {row[1] for row in rows} - {owner[path] for path in result.values()}
    if unused:
        sys.exit(f"locked packages nothing is taken from: {', '.join(sorted(unused))}")
    folder = Path(out)
    shutil.rmtree(folder, ignore_errors=True)
    for name, path in result.items():
        target = folder / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(files[path])
        target.chmod(0o644 if name.startswith("share/") else 0o755)


if __name__ == "__main__":
    {"lock": lock, "fetch": fetch, "build": build}[sys.argv[1]](*sys.argv[2:])
