"""Collects the sources of shipped programs, see release-files.sh:
sources-alpine-<version>.tar (the Linux images for x86_64 and aarch64
and QEMU for Ubuntu),
sources-msys2-<version>.tar (QEMU for Windows) and
sources-chromium-<version>.tar.

Items: Alpine packages from copyleft.tsv of both images and those of QEMU for
Ubuntu from package/qemu-alpine.lock with such a licence (aports directory at
the commit the package was built from, plus the upstream files of its
APKBUILD from the Alpine distfiles mirror), MSYS2 packages of QEMU for
Windows from package/qemu-msys2.lock, and Chromium components whose licence
obliges to provide the source. The written archives are read back and checked
against the list.
"""

import hashlib
import io
import json
import os
import re
import subprocess
import sys
import tarfile
import urllib.request
from pathlib import Path

ALPINE_BRANCH = "v3.25"
APORTS = "https://gitlab.alpinelinux.org/alpine/aports/-/archive/{c}/aports-{c}.tar.gz?path={repo}/{origin}"
# The same aports on the GitHub mirror, used when the Alpine GitLab does not
# answer (it refuses some CI runners).
APORTS_MIRROR = "https://api.github.com/repos/alpinelinux/aports/contents/{path}?ref={c}"
DISTFILES = f"https://distfiles.alpinelinux.org/distfiles/{ALPINE_BRANCH}/"
MSYS2_SOURCES = "https://repo.msys2.org/mingw/sources/"
CHROMIUM = "https://chromium.googlesource.com/chromium/src/+archive/{commit}/{path}.tar.gz"
ORIGINS = ("alpine", "msys2", "chromium")
# GitHub Releases take only smaller files.
SIZE_LIMIT = 2 << 30
# Processors of the Linux images (x86_64: Windows, Ubuntu; aarch64: Mac).
ARCHS = ("x86_64", "aarch64")
SOURCE_LICENSES = re.compile(r"\b(L?GPL|MPL|EPL|CDDL)", re.IGNORECASE)


def fetch(url: str, cache: Path) -> Path:
    name = hashlib.sha256(url.encode()).hexdigest()[:16] + "-" + re.sub(r"[^A-Za-z0-9._-]", "_", url.rsplit("/", 1)[-1])[:80]
    target = cache / name
    if not target.exists():
        part = target.with_suffix(".part")
        with urllib.request.urlopen(url, timeout=300) as r, open(part, "wb") as f:
            while chunk := r.read(1 << 20):
                f.write(chunk)
        part.rename(target)
    return target


def github_get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={"User-Agent": "release-sources"})
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN")
    if token and url.startswith("https://api.github.com/"):
        request.add_header("Authorization", f"Bearer {token}")
    with urllib.request.urlopen(request, timeout=300) as r:
        return r.read()


def mirror_aports(commit: str, repo: str, origin: str, cache: Path) -> Path:
    """The aports directory from the GitHub mirror, packed like the GitLab
    archive (aports-<commit>/<repo>/<origin>/...)."""
    target = cache / f"mirror-{commit[:12]}-{repo}-{origin}.tar.gz"
    if target.exists():
        return target
    files: list[tuple[str, bytes]] = []

    def walk(path: str) -> None:
        listing = json.loads(github_get(APORTS_MIRROR.format(path=path, c=commit)))
        if not isinstance(listing, list):
            raise ValueError(f"{path} is not a directory")
        for item in listing:
            if item["type"] == "dir":
                walk(item["path"])
            elif item["type"] == "file":
                files.append((item["path"], github_get(item["download_url"])))
            else:
                raise ValueError(f"{item['path']}: unsupported {item['type']}")

    walk(f"{repo}/{origin}")
    if not any(name == f"{repo}/{origin}/APKBUILD" for name, _ in files):
        raise ValueError("no APKBUILD")
    part = target.with_suffix(".part")
    with tarfile.open(part, "w:gz") as t:
        for name, data in files:
            info = tarfile.TarInfo(f"aports-{commit}/{name}")
            info.size, info.mode = len(data), 0o644
            t.addfile(info, io.BytesIO(data))
    part.rename(target)
    return target


def apkbuild_sources(apkbuild: Path) -> list[str]:
    """Upstream files of an APKBUILD for every processor of the images:
    `name::url` or the basename of a url."""
    out = ""
    for arch in ARCHS:
        # The shell of Debian does not know all that Alpine uses in them.
        script = f'CARCH={arch}; CTARGET_ARCH={arch}; . "{apkbuild}" >/dev/null 2>&1; printf "%s\\n" $source'
        out += subprocess.run(["bash", "-c", script], cwd=apkbuild.parent, capture_output=True, text=True, check=True).stdout
    files = []
    for entry in dict.fromkeys(out.split()):
        if "://" not in entry:
            continue  # local patch, already in the aports directory
        name, _, url = entry.partition("::") if "::" in entry else (entry.rsplit("/", 1)[-1], "", entry)
        files.append((name, url or entry))
    return files


def write(out: Path, version: str, expected: list[str], members: list[tuple[str, Path]], index: list[str]) -> None:
    """One archive for each origin; the first part of a path in it says which."""
    found = set()
    for origin in ORIGINS:
        archive = out / f"sources-{origin}-{version}.tar"
        part = archive.with_suffix(".part")
        lines = [f"# Zdrojové kódy programů v balíčcích BoxMyBot {version}: {origin}", ""]
        lines += [line for line in index if line.startswith(f"- {origin}/")]
        data = ("\n".join(lines) + "\n").encode()
        stored: dict[Path, str] = {}
        with tarfile.open(part, "w", format=tarfile.PAX_FORMAT) as t:
            info = tarfile.TarInfo("SOURCES.md")
            info.size = len(data)
            t.addfile(info, io.BytesIO(data))
            for name, path in members:
                if not name.startswith(f"{origin}/"):
                    continue
                if path in stored:
                    # The same source of more packages only once.
                    link = tarfile.TarInfo(name)
                    link.type, link.linkname = tarfile.LNKTYPE, stored[path]
                    t.addfile(link)
                else:
                    t.add(path, arcname=name)
                    stored[path] = name
        if part.stat().st_size >= SIZE_LIMIT:
            part.unlink()
            sys.exit(f"{archive.name} has 2 GiB or more, GitHub Releases would refuse it")
        with tarfile.open(part) as t:
            found |= {"/".join(m.name.split("/")[:2]) for m in t if m.isfile() or m.islnk()}
        part.rename(archive)
    missing = [e for e in expected if e not in found]
    if missing:
        for origin in ORIGINS:
            (out / f"sources-{origin}-{version}.tar").unlink()
        sys.exit("missing in the archives: " + ", ".join(missing))


def main(root: str, work: str, out: str, release: str) -> None:
    root_p, work_p = Path(root), Path(work)
    cache = work_p / "cache"
    cache.mkdir(parents=True, exist_ok=True)
    expected: list[str] = []
    members: list[tuple[str, Path]] = []
    index: list[str] = []

    origins = {}
    for arch in ARCHS:
        for line in (root_p / f"dist/prebuilt/vm-{arch}/copyleft.tsv").read_text().splitlines():
            pkg, version, origin, commit, licence = line.split("\t")
            entry = f"{pkg} {version} ({licence})"
            known = origins.setdefault((origin, commit), [])
            if entry not in known:
                known.append(entry)
    # QEMU for Ubuntu (spec ubuntu.md §Původ QEMU).
    for line in (root_p / "package/qemu-alpine.lock").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        _repo, pkg, origin, version, _sha, commit, licence = line.split("\t")
        entry = f"{pkg} {version} ({licence})"
        known = origins.get((origin, commit), [])
        if SOURCE_LICENSES.search(licence) and entry not in known:
            origins.setdefault((origin, commit), []).append(entry)
    for (origin, commit), pkgs in sorted(origins.items()):
        folder = f"alpine/{origin}-{commit[:12]}"
        expected.append(folder)
        aports, errors = None, []
        for repo in ("main", "community"):
            try:
                aports = fetch(APORTS.format(c=commit, repo=repo, origin=origin), cache)
                with tarfile.open(aports) as t:
                    if any(m.name.endswith(f"/{repo}/{origin}/APKBUILD") for m in t.getmembers()):
                        break
                aports = None
            except (OSError, tarfile.TarError) as e:
                errors.append(f"gitlab {repo}: {e}")
                aports = None
        if aports is None:
            for repo in ("main", "community"):
                try:
                    aports = mirror_aports(commit, repo, origin, cache)
                    break
                except (OSError, ValueError) as e:
                    errors.append(f"github {repo}: {e}")
        if aports is None:
            sys.exit(f"aports {origin} at {commit}: not found ({'; '.join(errors)})")
        unpacked = work_p / "aports" / folder
        if not unpacked.exists():
            unpacked.mkdir(parents=True)
            with tarfile.open(aports) as t:
                t.extractall(unpacked, filter="data")
        apkbuild = next(unpacked.rglob("APKBUILD"))
        members.append((f"{folder}/aports", apkbuild.parent))
        for name, url in apkbuild_sources(apkbuild):
            try:
                path = fetch(DISTFILES + name, cache)
            except OSError:
                path = fetch(url, cache)
            members.append((f"{folder}/{name}", path))
        index.append(f"- {folder}: {', '.join(pkgs)}; postup sestavení: aports/APKBUILD (abuild z Alpine {ALPINE_BRANCH})")

    # QEMU for Windows from MSYS2 packages (spec §QEMU pro Windows): the
    # source package of each locked package, with PKGBUILD and patches.
    for line in (root_p / "package/qemu-msys2.lock").read_text().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        processor, name, pkgbase, version, _sha, licence = line.split("\t")
        folder = f"msys2/{pkgbase}-{version}"
        if folder in expected:
            continue
        expected.append(folder)
        file = f"{pkgbase}-{version}.src.tar.zst"
        members.append((f"{folder}/{file}", fetch(MSYS2_SOURCES + file, cache)))
        index.append(f"- {folder}: {name} ({licence}); postup sestavení: PKGBUILD ve zdrojovém balíčku")

    components = json.loads((root_p / "package/chromium/chromium-components.json").read_text())
    commit = components["commit"]
    for c in components["components"]:
        if not SOURCE_LICENSES.search(c.get("license", "")):
            continue
        folder = "chromium/" + c["path"].replace("/", "_")
        expected.append(folder)
        if "repository" in c:
            url = c["repository"].removesuffix(".git") + f"/+archive/{c['revision']}.tar.gz"
        else:
            url = CHROMIUM.format(commit=commit, path=c["path"])
        members.append((f"{folder}/source.tar.gz", fetch(url, cache)))
        index.append(f"- {folder}: {c['name']} ({c['license']}), {url}")
    index.append(f"- chromium/ – celé Chromium té revize: https://chromium.googlesource.com/chromium/src/+/{commit}")
    write(Path(out), release, expected, members, index)


if __name__ == "__main__":
    main(*sys.argv[1:5])
