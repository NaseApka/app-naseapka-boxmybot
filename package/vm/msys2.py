"""QEMU for Windows from MSYS2 binary packages (spec features/app/distribution.md
§QEMU pro Windows).

  msys2.py lock <cache dir> <lock file>
      Part of `make update-locks`: for each processor the QEMU packages and
      every package a bundled DLL comes from, found by walking the import
      tables from the dependency closure, in the current versions. Each must be
      signed by a packager from msys2-packagers.asc.
  msys2.py assemble <processor> <cache dir> <output dir> <lock file>
      Downloads the locked packages with SHA-256 check, unpacks them and
      copies the emulator, qemu-img, firmware and exactly the DLLs they load.
      A loaded DLL that is neither in a locked package nor a Windows system
      library stops the build.

Packages are .pkg.tar.zst; zstd comes from Python 3.14+ or from the command
in the ZSTD environment variable (reads stdin, writes stdout).
"""

import hashlib
import io
import os
import re
import shlex
import shutil
import struct
import subprocess
import sys
import tarfile
import urllib.error
import urllib.request
from pathlib import Path

REPO = "https://repo.msys2.org/mingw/{env}/"
PROCESSORS = {
    "x86_64": {"env": "ucrt64", "prefix": "mingw-w64-ucrt-x86_64-", "root": "ucrt64",
               "emulator": "qemu-system-x86_64.exe",
               "firmware": ["bios-256k.bin", "kvmvapic.bin", "linuxboot_dma.bin"]},
    "aarch64": {"env": "clangarm64", "prefix": "mingw-w64-clang-aarch64-", "root": "clangarm64",
                "emulator": "qemu-system-aarch64.exe",
                "firmware": ["edk2-aarch64-code.fd"]},
}
# Packages whose programs are bundled (qemu-img lives in qemu-image-util).
PROGRAM_PACKAGES = ["qemu", "qemu-image-util", "qemu-common"]
# DLLs a program loads by name at run time, invisible in the import table.
# SDL2 is a wrapper over SDL3: without it QEMU stops in a message box at start.
RUNTIME_DLLS = {"sdl2.dll": ["SDL3.dll"]}
SYSTEM_DLL = re.compile(
    r"^(api-ms-win-.*|ext-ms-.*|kernel32|kernelbase|user32|gdi32|advapi32|shell32|ole32|oleaut32|ws2_32|"
    r"winmm|bcrypt|crypt32|ncrypt|secur32|iphlpapi|dnsapi|setupapi|cfgmgr32|shlwapi|comctl32|comdlg32|"
    r"imm32|version|userenv|psapi|dbghelp|winhttp|wininet|netapi32|dwmapi|uxtheme|usp10|opengl32|dxgi|"
    r"d3d9|d3d11|d3dcompiler_47|dwrite|d2d1|hid|winspool\.drv|wtsapi32|mpr|powrprof|rpcrt4|ntdll|"
    r"msvcrt|ucrtbase|virtdisk|mswsock|normaliz|wldap32|avrt|mfplat|mf|mfreadwrite|ksuser|"
    r"propsys|mmdevapi|msimg32|winusb|d3d12|dcomp|usp10|gdiplus|windowscodecs|xinput1_4|dinput8|hidapi|winhvplatform|winhvemulation|synchronization|cabinet)\.dll$|^winspool\.drv$", re.IGNORECASE)


def unzstd(data: bytes) -> bytes:
    try:
        from compression import zstd  # type: ignore[import-not-found]
        return zstd.decompress(data)
    except ImportError:
        command = os.environ.get("ZSTD")
        if not command:
            sys.exit("zstd: needs Python 3.14 or the ZSTD environment variable")
        return subprocess.run(shlex.split(command), input=data, capture_output=True, check=True).stdout


class Gone(Exception):
    """The repository no longer has the file."""


def fetch(url: str, target: Path, sha256: str | None = None) -> Path:
    if not target.exists():
        part = target.with_name(target.name + ".part")
        try:
            with urllib.request.urlopen(url, timeout=600) as r, open(part, "wb") as f:
                while chunk := r.read(1 << 20):
                    f.write(chunk)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                raise Gone(target.name) from e
            raise
        part.rename(target)
    if sha256 and hashlib.sha256(target.read_bytes()).hexdigest() != sha256:
        target.unlink()
        sys.exit(f"{target.name}: SHA-256 mismatch")
    return target


def pe_imports(data: bytes) -> list[str]:
    """Names of DLLs in the import table of a PE file (PE32+ of any machine)."""
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    if data[pe:pe + 4] != b"PE\0\0":
        raise ValueError("not a PE file")
    sections_count = struct.unpack_from("<H", data, pe + 6)[0]
    optional_size = struct.unpack_from("<H", data, pe + 20)[0]
    optional = pe + 24
    magic = struct.unpack_from("<H", data, optional)[0]
    directories = optional + (112 if magic == 0x20B else 96)
    import_rva = struct.unpack_from("<I", data, directories + 8)[0]
    delay_rva = struct.unpack_from("<I", data, directories + 13 * 8)[0]
    sections = []
    for i in range(sections_count):
        s = optional + optional_size + i * 40
        vsize, va, rawsize, raw = struct.unpack_from("<IIII", data, s + 8)
        sections.append((va, max(vsize, rawsize), raw))

    def offset(rva: int) -> int:
        for va, size, raw in sections:
            if va <= rva < va + size:
                return rva - va + raw
        raise ValueError(f"rva {rva:#x} outside sections")

    def name_at(rva: int) -> str:
        o = offset(rva)
        return data[o:data.index(b"\0", o)].decode()

    names = []
    for rva, entry_size, name_field in ((import_rva, 20, 12), (delay_rva, 32, 4)):
        if not rva:
            continue
        o = offset(rva)
        while True:
            name_rva = struct.unpack_from("<I", data, o + name_field)[0]
            if not name_rva:
                break
            names.append(name_at(name_rva))
            o += entry_size
    return names


def read_db(env: str, cache: Path) -> dict[str, dict]:
    db = fetch(REPO.format(env=env) + f"{env}.db", cache / f"{env}.db")
    packages = {}
    with tarfile.open(fileobj=io.BytesIO(unzstd(db.read_bytes()))) as t:
        for m in t.getmembers():
            if not m.name.endswith("/desc"):
                continue
            fields, key = {}, None
            for line in t.extractfile(m).read().decode().splitlines():  # type: ignore[union-attr]
                if line.startswith("%") and line.endswith("%"):
                    key = line.strip("%")
                    fields[key] = []
                elif line and key:
                    fields[key].append(line)
            packages[fields["NAME"][0]] = fields
    return packages


def dll_owners(p: dict, cache: Path) -> dict[str, str]:
    files = fetch(REPO.format(env=p["env"]) + f"{p['env']}.files", cache / f"{p['env']}.files")
    owners = {}
    with tarfile.open(fileobj=io.BytesIO(unzstd(files.read_bytes()))) as t:
        for m in t.getmembers():
            if m.name.endswith("/files"):
                package = m.name.split("/")[0].rsplit("-", 2)[0]
                for line in t.extractfile(m).read().decode().splitlines():  # type: ignore[union-attr]
                    if line.startswith(p["root"] + "/bin/") and line.lower().endswith(".dll"):
                        owners.setdefault(Path(line).name.lower(), package)
    return owners


def unpack(path: Path, into: Path) -> list[str]:
    with tarfile.open(fileobj=io.BytesIO(unzstd(path.read_bytes()))) as t:
        t.extractall(into, filter="data")
        return [m.name for m in t.getmembers() if m.isfile()]


def collect(processor: str, packages: dict[str, dict], cache: Path,
            missing: list[str] | None = None) -> tuple[Path, dict[str, str], list[str]]:
    """Unpacks packages; returns the unpacked bin dir, dll -> package, bundled files."""
    p = PROCESSORS[processor]
    unpacked = cache / f"unpacked-{processor}"
    owner: dict[str, str] = {}
    for name, fields in packages.items():
        file = fields["FILENAME"][0]
        path = fetch(REPO.format(env=p["env"]) + file, cache / file, fields["SHA256SUM"][0])
        for member in unpack(path, unpacked):
            if member.startswith(p["root"] + "/bin/") and member.lower().endswith(".dll"):
                owner.setdefault(Path(member).name.lower(), name)
    bin_dir = unpacked / p["root"] / "bin"
    needed: list[str] = []

    def take(file: str) -> None:
        if file.lower() in (n.lower() for n in needed):
            return
        needed.append(file)
        loaded = pe_imports((bin_dir / file).read_bytes())
        for dll in loaded + RUNTIME_DLLS.get(file.lower(), []):
            if dll.lower() in owner:
                take(next(f.name for f in bin_dir.iterdir() if f.name.lower() == dll.lower()))
            elif not SYSTEM_DLL.match(dll):
                if missing is not None:
                    missing.append(dll)
                    continue
                sys.exit(f"{file} loads {dll}, which no locked package provides")

    take(p["emulator"])
    take("qemu-img.exe")
    return bin_dir, owner, needed


def check_signature(package: Path, url: str, keyring: Path) -> None:
    """The package is signed by a packager of MSYS2; the checksum alone comes
    from the same server as the package."""
    signature = fetch(url + ".sig", package.with_name(package.name + ".sig"))
    done = subprocess.run(["gpgv", "--keyring", str(keyring), str(signature), str(package)], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"{package.name}: wrong signature\n{done.stderr}")


def lock(cache_dir: str, lock_file: str) -> None:
    cache = Path(cache_dir)
    cache.mkdir(parents=True, exist_ok=True)
    for old in [*cache.glob("*.db"), *cache.glob("*.files")]:
        old.unlink()
    for old in cache.glob("unpacked-*"):
        shutil.rmtree(old)
    keyring = cache / "packagers.gpg"
    keys = Path(__file__).with_name("msys2-packagers.asc")
    keyring.write_bytes(subprocess.run(["gpg", "--dearmor"], input=keys.read_bytes(), capture_output=True, check=True).stdout)
    lines = ["# processor\tpackage\tpkgbase\tversion\tsha256\tlicence",
             "# Generated by `make update-locks`; change only deliberately."]
    for processor, p in PROCESSORS.items():
        db = read_db(p["env"], cache)
        provides = {}
        for name, fields in db.items():
            for item in fields.get("PROVIDES", []):
                provides.setdefault(re.split(r"[<>=]", item)[0], name)
        closure: dict[str, dict] = {}
        todo = [p["prefix"] + n for n in PROGRAM_PACKAGES]
        while todo:
            name = re.split(r"[<>=]", todo.pop())[0]
            name = name if name in db else provides.get(name, name)
            if name in closure:
                continue
            if name not in db:
                sys.exit(f"{processor}: package {name} not in {p['env']}")
            closure[name] = db[name]
            todo += db[name].get("DEPENDS", [])
        # Some packages miss a dependency they load; the files database tells
        # which package ships such a DLL, and it joins the closure.
        files_owner = None
        while True:
            missing: list[str] = []
            _bin, owner, needed = collect(processor, closure, cache, missing)
            if not missing:
                break
            files_owner = files_owner or dll_owners(p, cache)
            for dll in missing:
                name = files_owner.get(dll.lower()) or sys.exit(f"{dll}: no package in {p['env']} ships it")
                closure[name] = db[name]
        used = {p["prefix"] + "qemu", p["prefix"] + "qemu-image-util", p["prefix"] + "qemu-common"}
        used |= {owner[f.lower()] for f in needed if f.lower() in owner}
        for name in sorted(used):
            f = closure[name]
            file = f["FILENAME"][0]
            check_signature(cache / file, REPO.format(env=p["env"]) + file, keyring)
            licence = " ".join(f.get("LICENSE", ["unknown"])).replace("spdx:", "")
            lines.append("\t".join([processor, name, f["BASE"][0], f["VERSION"][0], f["SHA256SUM"][0], licence]))
    Path(lock_file).write_text("\n".join(lines) + "\n")


def read_lock(lock_file: str, processor: str) -> dict[str, dict]:
    packages = {}
    for line in Path(lock_file).read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        proc, name, base, version, sha, licence = line.split("\t")
        if proc == processor:
            arch = "any"
            packages[name] = {"FILENAME": [f"{name}-{version}-{arch}.pkg.tar.zst"], "SHA256SUM": [sha],
                              "BASE": [base], "VERSION": [version], "LICENSE": [licence]}
    if not packages:
        sys.exit(f"no locked packages for {processor}")
    return packages


def assemble(processor: str, cache_dir: str, out_dir: str, lock_file: str) -> None:
    cache, out = Path(cache_dir), Path(out_dir)
    cache.mkdir(parents=True, exist_ok=True)
    packages = read_lock(lock_file, processor)
    files = [f["FILENAME"][0] for f in packages.values()]
    url = REPO.format(env=PROCESSORS[processor]["env"])
    gone = []
    for file in files:
        try:
            fetch(url + file, cache / file)
        except Gone as e:
            gone.append(str(e))
    if gone:
        sys.exit(f"v repozitáři MSYS2 už nejsou zamčené balíčky: {', '.join(gone)}\nZámky obnoví: make update-locks")
    shutil.rmtree(cache / f"unpacked-{processor}", ignore_errors=True)
    bin_dir, _owner, needed = collect(processor, packages, cache)
    (out / "share").mkdir(parents=True, exist_ok=True)
    for file in needed:
        (out / file).write_bytes((bin_dir / file).read_bytes())
    share = bin_dir.parent / "share" / "qemu"
    for file in PROCESSORS[processor]["firmware"]:
        (out / "share" / file).write_bytes((share / file).read_bytes())
    version = next(f["VERSION"][0] for n, f in packages.items() if n.endswith("-qemu"))
    (out / "VERSION").write_text(version + "\n")
    # Licence texts of every locked package, as the package ships them.
    licenses = bin_dir.parent / "share" / "licenses"
    prefix = PROCESSORS[processor]["prefix"]
    for name in packages:
        for folder in {name.removeprefix(prefix), packages[name]["BASE"][0].removeprefix("mingw-w64-")}:
            if (licenses / folder).is_dir():
                shutil.copytree(licenses / folder, out / "licenses" / folder, dirs_exist_ok=True)

if __name__ == "__main__":
    command, *args = sys.argv[1:]
    {"lock": lock, "assemble": assemble}[command](*args)
