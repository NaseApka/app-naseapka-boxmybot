#!/usr/bin/env python3
"""Growth of packages (spec features/app/distribution.md §Velikost balíčků).

    check_package_size.py check <dist>   compares every package in <dist> with
                                         the same package of the last published
                                         release; fails on growth over 10 %
                                         without a record in
                                         package/size-approvals.yaml, and
                                         always on a package over
                                         250 000 000 bytes (platform/R20)
    check_package_size.py notes <dist>   appends the table of package sizes
                                         (MB) from <dist>/release.json to
                                         <dist>/release-notes.md

The previous release is read from update_url of [package.metadata.release]:
release.json and its signature, checked with the keys the app trusts. The
first release (no release.json there yet) and new kinds of packages are not
compared. When the description cannot be read or verified, the check fails.

package/size-approvals.yaml is written only by a person of NašeApka:

    - version: 1.4.0
      package: windows-x86_64-installer
      max_bytes: 450000000
      reason: why the package grew
"""

import json
import sys
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release  # noqa: E402

ROOT = release.ROOT
APPROVALS = ROOT / "package" / "size-approvals.yaml"
LIMIT = 0.10
# No package of a release may be larger, approved or not (`platform/R20`).
MAX_BYTES = 250_000_000
MB = 1_000_000


class SizeError(Exception):
    pass


def key(package: dict) -> str:
    """The same package across versions, e.g. windows-x86_64-installer."""
    return f"{package['os']}-{package['arch']}-{package['kind']}"


def parse_approvals(text: str) -> list[dict]:
    """The records of size-approvals.yaml: a list of flat mappings."""
    records: list[dict] = []
    for number, raw in enumerate(text.splitlines(), 1):
        line = raw.split(" #")[0].rstrip() if not raw.lstrip().startswith("#") else ""
        if not line.strip():
            continue
        if line.startswith("- "):
            records.append({})
            line = "  " + line[2:]
        if not records or not line.startswith("  ") or ":" not in line:
            raise SizeError(f"{APPROVALS.name}:{number}: neočekávaný řádek {raw!r}")
        name, value = line.strip().split(":", 1)
        records[-1][name.strip()] = value.strip().strip("\"'")
    for record in records:
        missing = {"version", "package", "max_bytes", "reason"} - record.keys()
        if missing or not record["max_bytes"].isdigit() or not record["reason"]:
            raise SizeError(f"{APPROVALS.name}: neúplný záznam {record}")
    return records


def approved(records: list[dict], version: str, package: str) -> int | None:
    sizes = [int(r["max_bytes"]) for r in records if r["version"] == version and r["package"] == package]
    return max(sizes) if sizes else None


def compare(current: list[dict], previous: list[dict] | None, version: str, records: list[dict]) -> list[str]:
    """Problems of the packages of this release, empty when all are fine."""
    problems = [
        f"{p['name']}: {p['size']} B je víc než limit {MAX_BYTES} B (platform/R20); "
        f"limit nejde schválit v package/{APPROVALS.name}"
        for p in current
        if p["size"] > MAX_BYTES
    ]
    if previous is None:
        return problems
    before = {key(p): p for p in previous}
    for package in current:
        old = before.get(key(package))
        if old is None or package["size"] <= old["size"] * (1 + LIMIT):
            continue
        limit = approved(records, version, key(package))
        if limit is not None and package["size"] <= limit:
            continue
        growth = (package["size"] / old["size"] - 1) * 100
        problems.append(
            f"{key(package)}: {old['size']} B ({old['name']}) → {package['size']} B "
            f"({package['name']}), +{growth:.1f} %; největší přírůstky souborů nejde zjistit "
            f"z popisu vydání. Schválit může jen člověk záznamem v package/{APPROVALS.name}."
        )
    return problems


def fetch(url: str, target: Path) -> bool:
    """False when the file is not there (404), SizeError on other failures."""
    try:
        with urllib.request.urlopen(url, timeout=60) as response:
            target.write_bytes(response.read())
        return True
    except urllib.error.HTTPError as e:
        if e.code == 404:
            return False
        raise SizeError(f"{url}: {e}") from e
    except OSError as e:
        raise SizeError(f"{url}: {e}") from e


def previous_release(url: str, app: str) -> list[dict] | None:
    """Packages of the last published release, None before the first one."""
    with tempfile.TemporaryDirectory() as tmp:
        folder = Path(tmp)
        base = url.rstrip("/")
        if not fetch(f"{base}/release.json", folder / "release.json"):
            return None
        if not fetch(f"{base}/release.json.sig", folder / "release.json.sig"):
            raise SizeError(f"{base}/release.json.sig chybí")
        keys = [release.KEYS / f"{name}.pem" for name in release.KEY_NAMES]
        try:
            release.verify_signature(folder / "release.json", folder / "release.json.sig", keys)
        except release.ReleaseError as e:
            raise SizeError(str(e)) from e
        info = json.loads((folder / "release.json").read_text(encoding="utf-8"))
    if info.get("app") != app:
        raise SizeError(f"předchozí popis vydání patří appce {info.get('app')!r}")
    return info["packages"]


def table(info: dict) -> str:
    lines = ["## Velikost balíčků", "", "| Balíček | Velikost |", "| --- | ---: |"]
    for package in info["packages"]:
        size = f"{package['size'] / MB:.1f}".replace(".", ",")
        lines.append(f"| `{package['name']}` | {size} MB |")
    return "\n".join(lines) + "\n"


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[0] not in ("check", "notes"):
        print(__doc__, file=sys.stderr)
        return 2
    command, dist = argv[0], Path(argv[1])
    try:
        if command == "notes":
            info = json.loads((dist / "release.json").read_text(encoding="utf-8"))
            notes = dist / "release-notes.md"
            before = notes.read_text(encoding="utf-8") if notes.exists() else ""
            notes.write_text(table(info) + ("\n" + before if before else ""), encoding="utf-8")
            return 0
        app = release.cargo_value("package", "name")
        version = release.cargo_value("package", "version")
        flat = release.cargo_value("package.metadata.release", "channel") == "github"
        current = release.packages(dist, app, version, flat)
        records = parse_approvals(APPROVALS.read_text(encoding="utf-8")) if APPROVALS.exists() else []
        url = release.cargo_value("package.metadata.release", "update_url")
        problems = compare(current, previous_release(url, app), version, records)
    except (SizeError, release.ReleaseError, OSError, KeyError, ValueError) as e:
        print(f"check_package_size.py: {e}", file=sys.stderr)
        return 1
    for problem in problems:
        print(f"CHYBA: {problem}", file=sys.stderr)
    for package in current:
        print(f"{package['name']}: {package['size'] / MB:.1f} MB")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
