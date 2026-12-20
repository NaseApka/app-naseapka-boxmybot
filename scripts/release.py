#!/usr/bin/env python3
"""Signed release description (SPEC.md §Automatická aktualizace).

    release.py sign <dist>      writes <dist>/release.json and .sig; the private
                                key comes in RELEASE_SIGNING_KEY (PEM)
    release.py verify <dir>     checks release.json, its signature, packages
                                and other files
    release.py scripts <dir>    writes install.sh and install.ps1 for this app
                                (SPEC.md §Instalační skripty)
    release.py notes <dist>     writes <dist>/release-notes.md: SHA-256 of every
                                installed file for the release notes
    release.py keygen <dir>     makes the primary and backup key pair once for
                                all apps of NašeApka
    release.py channel <owner/repo>
                                checks the release channel and prints it
                                (SPEC.md §Cesty vydání)
    release.py publish          checks and prints who publishes the release,
                                auto or manual

Other files of a release (e.g. sources) lie in <dist>/release-files/; those in
`required_files` of [package.metadata.release] must be there.

Signature: RSA 3072, PKCS#1 v1.5, SHA-256, made and checked by openssl. The
public keys the app trusts are installer/release-keys/{primary,backup}.pem;
`sign` refuses to finish unless one of them verifies the new signature.
"""

import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
import tarfile
import tempfile
import zipfile
from pathlib import Path

import install_texts

ROOT = Path(__file__).resolve().parent.parent
KEYS = ROOT / "installer" / "release-keys"
KEY_NAMES = ("primary", "backup")
FILES_DIR = "release-files"
CHANNELS = ("github", "private")
PUBLISH = ("auto", "manual")

# <app>-<version>-<processor>-<system><suffix> as made by the Makefile.
SUFFIXES = {
    "-setup.exe": "installer",
    ".zip": "archive",
    ".tar.xz": "archive",
    ".dmg": "dmg",
}


class ReleaseError(Exception):
    pass


def cargo_value(section: str, key: str, manifest: Path = ROOT / "Cargo.toml") -> str:
    """`key = "value"` in `[section]` of Cargo.toml (plain strings only)."""
    inside = False
    for line in manifest.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if line.startswith("["):
            inside = line == f"[{section}]"
        elif inside and "=" in line:
            k, v = line.split("=", 1)
            if k.strip() == key:
                return v.strip().strip('"')
    raise ReleaseError(f"Cargo.toml: chybí {key} v [{section}]")


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def file_path(name: str, version: str, flat: bool) -> str:
    """Path of a release file relative to update_url: `<version>/<name>`, or
    just `<name>` for GitHub Releases, whose assets have no directories."""
    return name if flat else f"{version}/{name}"


def check_channel(channel: str, url: str, repository: str) -> str:
    """The channel the release is published by (SPEC.md §Cesty vydání)."""
    if channel == "private":
        raise ReleaseError("soukromá cesta vydání zatím není určená (SPEC.md §Cesty vydání)")
    if channel != "github":
        raise ReleaseError(f"channel v [package.metadata.release] musí být {' nebo '.join(CHANNELS)}")
    expected = f"https://github.com/{repository}/releases/latest/download"
    if url.rstrip("/") != expected:
        raise ReleaseError(f"update_url musí být {expected}, je {url!r}")
    return channel


def check_publish(value: str) -> str:
    """Who publishes the release (SPEC.md §Cesty vydání)."""
    if value not in PUBLISH:
        raise ReleaseError(f"publish v [package.metadata.release] musí být {' nebo '.join(PUBLISH)}, je {value!r}")
    return value


def packages(dist: Path, app: str, version: str, flat: bool = False) -> list[dict]:
    pattern = re.compile(
        re.escape(f"{app}-{version}-")
        + r"(x86_64|aarch64)-(windows|linux|macos)("
        + "|".join(re.escape(s) for s in SUFFIXES)
        + r")$"
    )
    found = []
    for path in sorted(dist.iterdir()):
        m = pattern.match(path.name)
        if not m or not path.is_file():
            continue
        arch, system, suffix = m.groups()
        found.append(
            {
                "os": system,
                "arch": arch,
                "kind": SUFFIXES[suffix],
                "name": path.name,
                "path": file_path(path.name, version, flat),
                "size": path.stat().st_size,
                "sha256": sha256(path),
            }
        )
    if not found:
        raise ReleaseError(f"{dist}: žádný balíček {app}-{version}-…")
    return found


def other_files(dist: Path, version: str, required: list[str], flat: bool = False) -> list[dict]:
    """Files in <dist>/release-files/; every required one must be there."""
    directory = dist / FILES_DIR
    found = sorted(p for p in directory.iterdir() if p.is_file()) if directory.is_dir() else []
    names = {p.name for p in found}
    missing = [n for n in required if n not in names]
    if missing:
        raise ReleaseError(f"{directory}: chybí {', '.join(missing)} (required_files v Cargo.toml)")
    return [
        {"name": p.name, "path": file_path(p.name, version, flat), "size": p.stat().st_size, "sha256": sha256(p)}
        for p in found
    ]


def archive_files(path: Path) -> list[tuple[str, str]]:
    """(path in the installation, SHA-256) of every file of a package
    archive; the top directory of the archive is the installation folder."""
    try:
        return read_archive(path)
    except (zipfile.BadZipFile, tarfile.TarError) as e:
        raise ReleaseError(f"{path}: balíček nejde přečíst ({e})") from e


def read_archive(path: Path) -> list[tuple[str, str]]:
    found = []
    if path.name.endswith(".zip"):
        with zipfile.ZipFile(path) as archive:
            for info in archive.infolist():
                if not info.is_dir():
                    found.append((info.filename, hashlib.sha256(archive.read(info)).hexdigest()))
    elif path.name.endswith(".tar.xz"):
        with tarfile.open(path) as archive:
            for member in archive:
                if member.isfile():
                    data = archive.extractfile(member).read()
                    found.append((member.name, hashlib.sha256(data).hexdigest()))
    return sorted((name.split("/", 1)[1], digest) for name, digest in found if "/" in name)


def installed_files(dist: Path, items: list[dict]) -> list[dict]:
    """Files each package puts on the computer (spec platform/R15). The
    installer installs the content of the archive of the same version,
    processor and system; a package without an archive has no list."""
    archives = {(p["os"], p["arch"]): dist / p["name"] for p in items if p["kind"] == "archive"}
    result = []
    for p in items:
        archive = archives.get((p["os"], p["arch"]))
        if archive is None:
            continue
        for path, digest in archive_files(archive):
            result.append({"package": p["name"], "path": path, "sha256": digest})
    return result


def notes(dist: Path) -> str:
    """Markdown table of installed files for the release notes."""
    info = json.loads((dist / "release.json").read_text(encoding="utf-8"))
    lines = ["## Otisky instalovaných souborů (SHA-256)", ""]
    for package in info["packages"]:
        rows = [f for f in info.get("installed_files", []) if f["package"] == package["name"]]
        lines += [f"### {package['name']}", "", f"Balíček: `{package['sha256']}`", ""]
        if rows:
            lines += ["| Soubor | SHA-256 |", "| --- | --- |"]
            lines += [f"| `{f['path']}` | `{f['sha256']}` |" for f in rows]
            lines.append("")
    return "\n".join(lines) + "\n"


def describe(
    dist: Path, app: str, version: str, date: str, required: list[str] = (), flat: bool = False
) -> bytes:
    """One package or file per line: the install scripts read it with sed
    after checking the signature."""
    head = {"app": app, "version": version, "date": date}
    lines = ["{"]
    lines += [f"  {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}," for k, v in head.items()]
    found = packages(dist, app, version, flat)
    for key, items in (
        ("packages", found),
        ("files", other_files(dist, version, list(required), flat)),
        ("installed_files", installed_files(dist, found)),
    ):
        body = ",\n".join(f"    {json.dumps(item, ensure_ascii=False)}" for item in items)
        lines.append(f'  "{key}": [' + (f"\n{body}\n  ]" if items else "]") + ",")
    lines[-1] = lines[-1].rstrip(",")
    lines.append("}")
    return ("\n".join(lines) + "\n").encode()


def openssl(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["openssl", *args], capture_output=True, text=True)


def verify_signature(data: Path, signature: Path, keys: list[Path]) -> Path:
    """The key that verifies the signature; ReleaseError when none does."""
    for key in keys:
        if "BEGIN PUBLIC KEY" not in key.read_text(encoding="utf-8", errors="replace"):
            continue
        result = openssl("dgst", "-sha256", "-verify", str(key), "-signature", str(signature), str(data))
        if result.returncode == 0:
            return key
    raise ReleaseError(f"{signature}: podpis neověří žádný klíč z {', '.join(k.name for k in keys)}")


def sign(
    dist: Path,
    private_key: str,
    keys: list[Path],
    app: str,
    version: str,
    date: str,
    required: list[str] = (),
    flat: bool = False,
) -> None:
    if "PRIVATE KEY" not in private_key:
        raise ReleaseError("RELEASE_SIGNING_KEY není soukromý klíč v PEM")
    description = dist / "release.json"
    signature = dist / "release.json.sig"
    description.write_bytes(describe(dist, app, version, date, required, flat))
    with tempfile.TemporaryDirectory() as tmp:
        key = Path(tmp) / "key.pem"
        key.touch(mode=0o600)
        key.write_text(private_key, encoding="utf-8")
        result = openssl("dgst", "-sha256", "-sign", str(key), "-out", str(signature), str(description))
    if result.returncode != 0:
        raise ReleaseError(f"openssl nepodepsal: {result.stderr.strip()}")
    used = verify_signature(description, signature, keys)
    print(f"{description}: podepsáno, ověřeno klíčem {used.name}")


def verify(directory: Path, keys: list[Path], app: str) -> dict:
    """Checks a release as the app does: signature, app id, packages."""
    description = directory / "release.json"
    verify_signature(description, directory / "release.json.sig", keys)
    info = json.loads(description.read_text(encoding="utf-8"))
    if info["app"] != app:
        raise ReleaseError(f"popis vydání patří appce {info['app']}, ne {app}")
    for p in info["packages"] + info.get("files", []):
        path = directory / p["name"]
        if not path.exists():
            path = directory / FILES_DIR / p["name"]
        if p["path"] not in (file_path(p["name"], info["version"], f) for f in (False, True)):
            raise ReleaseError(f"{p['name']}: neplatná cesta {p['path']}")
        if path.stat().st_size != p["size"] or sha256(path) != p["sha256"]:
            raise ReleaseError(f"{p['name']}: velikost nebo součet nesouhlasí s popisem")
    return info


INSTALL_SETTINGS = (
    "min_memory_mb",
    "min_cpus",
    "windows_min_build",
    "linux_min_os",
    "linux_verified_os",
    "first_run_switches",
)
# "<distribution> <version>" as in /etc/os-release.
LINUX_SETTINGS = ("linux_min_os", "linux_verified_os")
SCRIPTS = ROOT / "installer"


def rsa_numbers(pem: str) -> tuple[str, str]:
    """Modulus and exponent of a public key in base64, for PowerShell 5.1,
    which cannot read PEM."""
    import base64

    der = base64.b64decode("".join(l for l in pem.splitlines() if l and not l.startswith("-----")))

    def element(data: bytes, at: int) -> tuple[int, int, int]:
        """(tag, start of content, end of content)"""
        tag, length, at = data[at], data[at + 1], at + 2
        if length & 0x80:
            count = length & 0x7F
            length, at = int.from_bytes(data[at : at + count], "big"), at + count
        return tag, at, at + length

    _, start, _ = element(der, 0)  # SubjectPublicKeyInfo
    _, _, end = element(der, start)  # AlgorithmIdentifier
    _, bits, _ = element(der, end)  # BIT STRING
    _, start, _ = element(der, bits + 1)  # RSAPublicKey
    _, m_start, m_end = element(der, start)
    _, e_start, e_end = element(der, m_end)
    modulus = der[m_start:m_end].lstrip(b"\0")
    return base64.b64encode(modulus).decode(), base64.b64encode(der[e_start:e_end]).decode()


def pascal(switch: str) -> str:
    return "".join(part.capitalize() for part in switch.split("-"))


def write_scripts(
    out: Path, app: str, url: str, keys: list[Path], settings: dict, texts: dict | None = None
) -> None:
    """install.sh and install.ps1 with this app's values and texts (SPEC.md
    §Jazyk instalace; `texts` = install_texts.load()). Keys that are not
    public keys yet (the placeholders) make it fail: a script without a key
    could not check anything."""
    if texts is None:
        texts = install_texts.load()
    if not url.startswith("https://"):
        raise ReleaseError("update_url v [package.metadata.release] musí být adresa https://")
    pems = [k.read_text(encoding="utf-8") for k in keys]
    if not all("BEGIN PUBLIC KEY" in pem for pem in pems):
        raise ReleaseError("installer/release-keys/ nemá skutečné veřejné klíče (release.py keygen)")
    for name, value in settings.items():
        if name not in (*LINUX_SETTINGS, "first_run_switches") and value and not value.isdigit():
            raise ReleaseError(f"[package.metadata.install] {name} musí být číslo: {value}")
    for name in LINUX_SETTINGS:
        if settings[name] and not re.fullmatch(r"[a-z0-9._-]+ [0-9.]+", settings[name]):
            raise ReleaseError(f"{name} má tvar \"ubuntu 24.04\": {settings[name]}")
    switches = settings["first_run_switches"].split()
    for switch in switches:
        if not re.fullmatch(r"[a-z][a-z0-9]*(-[a-z0-9]+)*", switch):
            raise ReleaseError(f"first_run_switches: neplatný přepínač {switch}")
    distro, _, distro_version = settings["linux_min_os"].partition(" ")
    common = {
        "APP": app,
        "UPDATE_URL": url.rstrip("/"),
        "MIN_MEMORY_MB": settings["min_memory_mb"],
        "MIN_CPUS": settings["min_cpus"],
    }
    sh = {
        **common,
        "LINUX_DISTRO": distro,
        "LINUX_MIN_VERSION": distro_version,
        "LINUX_VERIFIED_OS": settings["linux_verified_os"],
        "MACOS_MIN": makefile_value("MACOS_MIN"),
        "SWITCHES": " ".join(switches),
        "KEYS": "".join(pems),
        "LANGUAGES": " ".join(texts),
        "TEXTS": install_texts.sh_case(texts),
    }
    numbers = [rsa_numbers(pem) for pem in pems]
    ps = {
        **common,
        "WINDOWS_MIN_BUILD": settings["windows_min_build"],
        "PARAMS": "".join(f"    [switch]${pascal(s)},\n" for s in switches),
        "SWITCH_ARGS": "".join(
            f"if (${pascal(s)}) {{ $FirstRun += '--{s}' }}\n" for s in switches
        ),
        "KEYS": ",\n".join(f"    @('{m}', '{e}')" for m, e in numbers),
        "TEXTS": install_texts.ps_table(texts),
        "FALLBACK": next(iter(texts)),
    }
    out.mkdir(parents=True, exist_ok=True)
    for template, values in (("install.sh", sh), ("install.ps1", ps)):
        text = (SCRIPTS / template).read_text(encoding="utf-8")
        for key, value in values.items():
            text = text.replace(f"@{key}@", value)
        left = re.findall(r"@[A-Z_]+@", text)
        if left:
            raise ReleaseError(f"{template}: nevyplněné {', '.join(sorted(set(left)))}")
        # PowerShell 5.1 reads a file without BOM as ANSI, not UTF-8.
        data = text.encode("utf-8-sig" if template.endswith(".ps1") else "utf-8")
        (out / template).write_bytes(data)
    print(f"{out}: install.sh a install.ps1 pro {app}")


def makefile_value(name: str) -> str:
    for line in (ROOT / "Makefile").read_text(encoding="utf-8").splitlines():
        m = re.match(rf"{name}\s*:?=\s*(\S*)\s*$", line)
        if m:
            return m.group(1)
    raise ReleaseError(f"Makefile: chybí {name}")


def keygen(directory: Path) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    for name in KEY_NAMES:
        private, public = directory / f"{name}-private.pem", directory / f"{name}.pem"
        if private.exists():
            raise ReleaseError(f"{private} už existuje")
        result = openssl("genpkey", "-algorithm", "RSA", "-pkeyopt", "rsa_keygen_bits:3072", "-out", str(private))
        if result.returncode != 0:
            raise ReleaseError(result.stderr.strip())
        private.chmod(0o600)
        result = openssl("pkey", "-in", str(private), "-pubout", "-out", str(public))
        if result.returncode != 0:
            raise ReleaseError(result.stderr.strip())
    print(
        f"Klíče jsou v {directory}.\n"
        "- primary.pem a backup.pem patří do installer/release-keys/ šablony.\n"
        "- primary-private.pem vlož do GitHubu jako tajemství RELEASE_SIGNING_KEY prostředí release.\n"
        "- backup-private.pem ulož mimo GitHub a mimo tenhle počítač.\n"
        "Pak oba soukromé klíče z tohoto adresáře smaž."
    )


def main(argv: list[str]) -> int:
    if argv == ["publish"]:
        try:
            print(check_publish(cargo_value("package.metadata.release", "publish")))
        except (ReleaseError, OSError) as e:
            print(f"release.py: {e}", file=sys.stderr)
            return 1
        return 0
    if len(argv) != 2 or argv[0] not in ("sign", "verify", "scripts", "keygen", "channel", "notes"):
        print(__doc__, file=sys.stderr)
        return 2
    command, target = argv[0], Path(argv[1])
    keys = [KEYS / f"{name}.pem" for name in KEY_NAMES]
    try:
        if command == "keygen":
            keygen(target)
            return 0
        if command == "notes":
            (target / "release-notes.md").write_text(notes(target), encoding="utf-8")
            return 0
        app = cargo_value("package", "name")
        version = cargo_value("package", "version")
        if command == "channel":
            channel = cargo_value("package.metadata.release", "channel")
            url = cargo_value("package.metadata.release", "update_url")
            print(check_channel(channel, url, argv[1]))
        elif command == "sign":
            key = os.environ.get("RELEASE_SIGNING_KEY", "")
            required = cargo_value("package.metadata.release", "required_files")
            required = [n.replace("{version}", version) for n in required.split()]
            flat = cargo_value("package.metadata.release", "channel") == "github"
            sign(target, key, keys, app, version, datetime.date.today().isoformat(), required, flat)
        elif command == "scripts":
            settings = {k: cargo_value("package.metadata.install", k) for k in INSTALL_SETTINGS}
            url = cargo_value("package.metadata.release", "update_url")
            write_scripts(target, app, url, keys, settings)
        else:
            info = verify(target, keys, app)
            print(f"{target}: vydání {info['version']} v pořádku")
    except (ReleaseError, install_texts.TextsError, OSError, KeyError, ValueError) as e:
        print(f"release.py: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
