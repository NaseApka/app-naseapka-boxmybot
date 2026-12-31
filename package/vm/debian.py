"""Locked Debian packages of the Linux image (package/image-debian.lock, spec
features/app/distribution.md §Obnova zámků balíčků).

  debian.py rows <image tar> <arch>
      Rows of the lock for the installed packages of one processor: arch,
      package, version, SHA-256 of the .deb. Versions come from the dpkg
      database, sums from the package lists apt verified against the signed
      Release files of the snapshot.
  debian.py check <lock> <image tar> <arch>
      Stops the build when the installed packages differ from the lock.
  debian.py copyleft <image tar>
      Packages whose copyright names a licence that obliges us to offer the
      source (spec §Zdrojové kódy GPL): package, version, source, version of
      the source, licences.
  debian.py tools <image tar> <tools list>
      tools.yaml for the agent (mcp/R16).
  debian.py assemble <image tar> <overlay dir> <out tar>
      The image without documentation, manual pages, translations, the boot
      folder and caches (spec features/app/distribution.md §Velikost
      balíčků), with the files of the overlay owned by root over it. The
      dpkg database and the package lists stay (features/sandbox/linux.md).
  debian.py packages <image tar>
      package=version of everything installed (packages.lock of the package).

The lock file starts with `# release <codename>` and `# snapshot <time>`.
"""

import re
import sys
import tarfile

COPYLEFT = re.compile(r"\b(L?GPL|AGPL|MPL|EPL|CDDL|EUPL)")


def paragraphs(text: str):
    """Paragraphs of a Debian control file as dicts."""
    for block in text.split("\n\n"):
        fields, last = {}, None
        for line in block.splitlines():
            if line[:1] in (" ", "\t") and last:
                fields[last] += "\n" + line.strip()
            elif ":" in line:
                last, _, value = line.partition(":")
                fields[last] = value.strip()
        if fields:
            yield fields


def read(image: str):
    """dpkg status, package lists and copyright files of an image tar."""
    status, lists, copyright = "", [], {}
    with tarfile.open(image) as tar:
        for member in tar:
            name = member.name.removeprefix("./")
            if not member.isfile():
                continue
            if name == "var/lib/dpkg/status":
                status = tar.extractfile(member).read().decode()
            elif name.startswith("var/lib/apt/lists/") and name.endswith("_Packages"):
                lists.append(tar.extractfile(member).read().decode())
            elif name.startswith("usr/share/doc/") and name.endswith("/copyright"):
                copyright[name.split("/")[3]] = tar.extractfile(member).read().decode(errors="replace")
    if not status:
        raise SystemExit(f"{image}: no dpkg database")
    if not lists:
        raise SystemExit(f"{image}: no package lists of apt")
    installed = [p for p in paragraphs(status) if p.get("Status", "").endswith(" installed")]
    return installed, lists, copyright


def rows(image: str, arch: str) -> list[str]:
    installed, lists, _ = read(image)
    sums = {}
    for text in lists:
        for p in paragraphs(text):
            sums[(p["Package"], p["Architecture"], p["Version"])] = p.get("SHA256", "")
    out = []
    for p in installed:
        key = (p["Package"], p["Architecture"], p["Version"])
        if key not in sums:
            raise SystemExit(f"{key[0]} {key[2]} ({key[1]}) is in no package list of the snapshot")
        out.append("\t".join([arch, *key[:1], key[2], sums[key]]))
    return sorted(out)


def lock_rows(lock: str, arch: str) -> list[str]:
    lines = open(lock, encoding="utf-8").read().splitlines()
    return sorted(l for l in lines if l and not l.startswith("#") and l.split("\t")[0] == arch)


def check(lock: str, image: str, arch: str) -> None:
    want, have = set(lock_rows(lock, arch)), set(rows(image, arch))
    if want != have:
        missing = sorted(want - have)
        extra = sorted(have - want)
        print("The image differs from package/image-debian.lock:", file=sys.stderr)
        for row in missing:
            print("  locked, not installed: " + " ".join(row.split("\t")[1:3]), file=sys.stderr)
        for row in extra:
            print("  installed, not locked: " + " ".join(row.split("\t")[1:3]), file=sys.stderr)
        print("Renew the locks deliberately with: make update-locks", file=sys.stderr)
        raise SystemExit(1)


def copyleft(image: str) -> list[str]:
    installed, _, copyright = read(image)
    out = []
    for p in installed:
        found = sorted(set(COPYLEFT.findall(copyright.get(p["Package"], ""))))
        if not found:
            continue
        source, _, version = p.get("Source", p["Package"]).partition(" ")
        version = version.strip("()") or p["Version"]
        out.append("\t".join([p["Package"], p["Version"], source, version, " ".join(found)]))
    return sorted(out)


def tools(image: str, listing: str) -> str:
    installed, _, _ = read(image)
    by_name = {p["Package"]: p for p in installed}
    out = []
    for line in open(listing, encoding="utf-8").read().splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        command, package = line.split()
        if package not in by_name:
            raise SystemExit(f"no package {package}")
        p = by_name[package]
        description = p.get("Description", "").split("\n")[0].replace('"', '\\"')
        out.append(f'- command: {command}\n  package: {package}\n  version: "{p["Version"]}"\n  description: "{description}"\n')
    return "".join(out)


DROPPED = ("usr/share/doc/", "usr/share/man/", "usr/share/info/", "usr/share/locale/",
           "usr/share/gtk-doc/", "boot/", "var/cache/apt/",
           "var/log/", "usr/lib/udev/hwdb.bin", "etc/udev/hwdb.bin", "etc/apt/sources.list")
# Package lists of the snapshot under the names of the official repository,
# which /etc/apt/sources.list.d/debian.sources of the overlay names
# (features/sandbox/linux.md §Systémové balíčky).
LISTS = re.compile(r"^var/lib/apt/lists/snapshot\.debian\.org_archive_(debian(?:-security)?)_[0-9TZ]+_(.*)$")
OFFICIAL = {"debian": "deb.debian.org_debian_", "debian-security": "security.debian.org_debian-security_"}


def official_name(name: str) -> str:
    match = LISTS.match(name)
    return f"var/lib/apt/lists/{OFFICIAL[match[1]]}{match[2]}" if match else name


# Programs of the overlay: scripts of the image and uv, uvx (U-141).
EXECUTABLE = ("usr/lib/boxmybot/", "usr/local/bin/")


def assemble(image: str, overlay: str, out: str) -> None:
    from pathlib import Path

    root = Path(overlay)
    replaced = {p.relative_to(root).as_posix() for p in root.rglob("*") if not p.is_dir()}
    written = set()
    with tarfile.open(image) as src, tarfile.open(out, "w") as dst:
        for member in src:
            name = member.name.removeprefix("./")
            if not name or name in replaced or any(name.startswith(d) or name + "/" == d for d in DROPPED):
                continue
            if member.name in ("./usr/share/doc", "./usr/share/man", "./usr/share/locale", "./boot"):
                dst.addfile(member)
                written.add(name)
                continue
            renamed = official_name(name)
            if renamed != name:
                member.name = "./" + renamed
            dst.addfile(member, src.extractfile(member) if member.isfile() else None)
            written.add(renamed.rstrip("/"))
        for path in sorted(root.rglob("*")):
            name = path.relative_to(root).as_posix()
            if path.is_dir() and name in written:
                continue
            info = dst.gettarinfo(str(path), "./" + name)
            info.uid = info.gid = 0
            info.uname = info.gname = "root"
            if path.is_file():
                info.mode = 0o755 if name.startswith(EXECUTABLE) else 0o644
                with path.open("rb") as data:
                    dst.addfile(info, data)
            else:
                info.mode = 0o755
                dst.addfile(info)


def main() -> None:
    command, *args = sys.argv[1:]
    if command == "rows":
        print("\n".join(rows(*args)))
    elif command == "check":
        check(*args)
    elif command == "copyleft":
        print("\n".join(copyleft(*args)))
    elif command == "tools":
        sys.stdout.write(tools(*args))
    elif command == "assemble":
        assemble(*args)
    elif command == "packages":
        installed, _, _ = read(*args)
        print("\n".join(sorted(f"{p['Package']}={p['Version']}" for p in installed)))
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
