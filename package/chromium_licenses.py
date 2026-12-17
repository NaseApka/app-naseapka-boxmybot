#!/usr/bin/env python3
"""Licences of the components of Chromium for the package for Windows
(spec features/app/distribution.md §Chromium).

The snapshot builds of Chromium carry no chrome://credits page, and the exact
list of components of a build needs a full checkout with gn. The list is
therefore a superset taken from the sources of the pinned revision:

* every README.chromium in the `src` repository with `Shipped: yes`,
* every git dependency from `DEPS` whose condition can hold on Windows,

minus components that are obviously not part of Chromium for Windows
(EXCLUDED below, each with its reason).

Usage:
    chromium_licenses.py <src checkout> <commit> <output dir>

`<src checkout>` needs at least DEPS, tools, every README.chromium and every
licence file of the `src` repository at `<commit>` (a sparse checkout is
enough). Dependencies from DEPS are read from chromium.googlesource.com.
Writes `<output dir>/CHROMIUM_LICENSES.txt` (all licence texts) and
`<output dir>/chromium-components.json` (the list, for THIRD_PARTY.md and the
archive of sources).
"""

import base64
import json
import os
import re
import sys
import urllib.error
import urllib.request

# Path prefixes (relative to src) of components that Chromium for Windows
# does not contain.
EXCLUDED = {
    "third_party/android_": "only Android",
    "third_party/androidx": "only Android",
    "third_party/arcore-android-sdk": "only Android",
    "third_party/android_deps": "only Android",
    "third_party/android_toolchain": "Android NDK, only for building Android",
    "third_party/android_sdk": "only Android",
    "third_party/android_build_tools": "only Android",
    "clank/": "only Android",
    "third_party/cros": "only ChromeOS",
    "third_party/chromeos": "only ChromeOS",
    "chromeos/": "only ChromeOS",
    "ash/": "only ChromeOS",
    "third_party/libbrlapi": "Braille on Linux and ChromeOS",
    "third_party/liblouis": "Braille on ChromeOS",
    "third_party/speech-dispatcher": "speech on Linux",
    "third_party/wayland": "Linux display server",
    "third_party/wayland-protocols": "Linux display server",
    "third_party/libusb": "USB on Linux (Windows uses the system API)",
    "third_party/fuchsia": "only Fuchsia",
    "third_party/ios": "only iOS",
    "ios/": "only iOS",
    "third_party/kotlin": "only Android",
    "third_party/robolectric": "Android tests",
    "third_party/gradle_wrapper": "Android build",
}

# DEPS conditions that hold only on other systems or only for development.
OTHER_SYSTEM = re.compile(
    r"^\s*\(?\s*(checkout_android|checkout_chromeos|checkout_ios|checkout_fuchsia|"
    r"checkout_mac|checkout_linux|checkout_cast|host_os\s*==\s*\"(linux|mac)\")"
)

# DEPS paths checked out only for another system, with their condition.
OTHER_SYSTEM_DEPS = {}

GITILES = re.compile(r"^https://[a-z0-9-]+\.googlesource\.com/")
INTERNAL = "https://chrome-internal.googlesource.com"


def public(repo):
    return bool(GITILES.match(repo)) and not repo.startswith(INTERNAL)


def excluded(path):
    for prefix, reason in EXCLUDED.items():
        if path == prefix.rstrip("/") or path.startswith(prefix):
            return reason
    return None


def parse_readme(text):
    fields = {}
    for line in text.splitlines():
        m = re.match(r"^([A-Za-z][A-Za-z ]*):\s*(.*)$", line)
        if m and m.group(1) not in fields:
            fields[m.group(1)] = m.group(2).strip()
        if line.startswith("Description:"):
            break
    return fields


CACHE = os.environ.get("CHROMIUM_LICENSES_CACHE")


def fetch(url):
    """A file from gitiles; None when it does not exist. Waits when the
    server limits requests; CHROMIUM_LICENSES_CACHE keeps answers."""
    import hashlib
    import time

    cached = None
    if CACHE:
        os.makedirs(CACHE, exist_ok=True)
        cached = os.path.join(CACHE, hashlib.sha256(url.encode()).hexdigest())
        if os.path.exists(cached):
            data = open(cached, encoding="utf-8").read()
            return None if data == "\0404" else data
    for attempt in range(8):
        try:
            with urllib.request.urlopen(url + "?format=TEXT", timeout=60) as r:
                data = base64.b64decode(r.read()).decode("utf-8", "replace")
            break
        except urllib.error.HTTPError as e:
            if e.code == 404:
                data = None
                break
            if (e.code != 429 and e.code < 500) or attempt == 7:
                raise
            time.sleep(min(120, 5 * 2**attempt))
    if cached:
        open(cached, "w", encoding="utf-8").write("\0404" if data is None else data)
    return data


def component(path, readme, read_file):
    """One component, or None when it is not shipped or its sources are
    checked out only for another system (DEPS condition)."""
    fields = parse_readme(readme)
    if fields.get("Shipped", "").lower() != "yes":
        return None
    names = [n.strip() for n in fields.get("License File", "").split(",") if n.strip()]
    texts = []
    for name in names:
        rel = (name if name.startswith("/") else os.path.join(path, name)).lstrip("/")
        if any(rel.startswith(d + "/") for d in OTHER_SYSTEM_DEPS):
            return None
        text = read_file(rel)
        if text is None:
            raise SystemExit(f"{path}: licence file {name} not found")
        texts.append(text)
    return {
        "path": path,
        "name": fields.get("Name", path),
        "version": fields.get("Version") or fields.get("Revision", ""),
        "url": fields.get("URL", ""),
        "license": fields.get("License", ""),
        "texts": texts,
    }


def deps_entries(src):
    text = open(os.path.join(src, "DEPS"), encoding="utf-8").read()
    scope = {"Var": lambda n: "{%s}" % n, "Str": str, "__builtins__": {}}
    exec(compile(text, "DEPS", "exec"), scope)
    variables = scope["vars"]
    for path, dep in scope["deps"].items():
        if isinstance(dep, str):
            url, condition = dep, ""
        else:
            if dep.get("dep_type", "git") != "git" or not dep.get("url"):
                continue
            url, condition = dep["url"], dep.get("condition", "")
        if OTHER_SYSTEM.match(condition) and "checkout_win" not in condition:
            OTHER_SYSTEM_DEPS[path.removeprefix("src/")] = condition
            continue
        try:
            url = url.format(**variables)
        except (KeyError, ValueError):
            continue  # a variable of another checkout (benchmarks, tools)
        if "@" not in url:
            continue
        repo, rev = url.rsplit("@", 1)
        yield path.removeprefix("src/"), repo, rev


def main():
    src, commit, out = sys.argv[1:4]
    components, skipped = [], []

    deps = sorted(deps_entries(src))

    def local(rel):
        """A file of src, or of the DEPS repository checked out under it."""
        p = os.path.join(src, rel)
        if os.path.isfile(p):
            return open(p, encoding="utf-8", errors="replace").read()
        for path, repo, rev in sorted(deps, key=lambda d: -len(d[0])):
            if rel.startswith(path + "/") and public(repo):
                return fetch(f"{repo}/+/{rev}/{rel[len(path) + 1:]}")
        return None

    for root, dirs, files in os.walk(src):
        dirs[:] = [d for d in dirs if d != ".git"]
        if "README.chromium" not in files:
            continue
        path = os.path.relpath(root, src)
        reason = excluded(path + "/")
        if reason:
            skipped.append((path, reason))
            continue
        c = component(path, local(os.path.join(path, "README.chromium")), local)
        if c:
            components.append(c)

    for path, repo, rev in deps:
        reason = excluded(path + "/")
        if reason:
            skipped.append((path, reason))
            continue
        if not public(repo):
            continue
        readme = fetch(f"{repo}/+/{rev}/README.chromium")
        if readme is None:
            continue  # covered by README.chromium of the parent in src

        c = component(path, readme, local)
        if c:
            c["repository"], c["revision"] = repo, rev
            components.append(c)

    components.sort(key=lambda c: (c["name"].lower(), c["path"]))
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(out, "CHROMIUM_LICENSES.txt"), "w", encoding="utf-8") as f:
        f.write(f"Licences of the components of Chromium {commit}\n")
        f.write("Generated by package/chromium_licenses.py from the sources of that revision.\n\n")
        for c in components:
            f.write("=" * 72 + "\n")
            f.write(f"{c['name']} ({c['path']})\nVersion: {c['version']}\nLicense: {c['license']}\n")
            if c["url"]:
                f.write(f"URL: {c['url']}\n")
            f.write("\n" + "\n\n".join(c["texts"]).rstrip() + "\n\n")
    summary = [
        {k: c[k] for k in c if k != "texts"} for c in components
    ]
    with open(os.path.join(out, "chromium-components.json"), "w", encoding="utf-8") as f:
        json.dump(
            {"commit": commit, "components": summary,
             "excluded": [{"path": p, "reason": r} for p, r in sorted(skipped)]},
            f, ensure_ascii=False, indent=1,
        )
    with open(os.path.join(out, "THIRD_PARTY_CHROMIUM.md"), "w", encoding="utf-8") as f:
        f.write(third_party_section(commit, components))
    print(f"{len(components)} components, {len(skipped)} excluded")


# Licences that oblige to provide the source code (spec distribution.md
# §Zdrojové kódy GPL).
SOURCE_LICENSES = re.compile(r"\b(L?GPL|MPL|EPL|CDDL)", re.IGNORECASE)


def third_party_section(commit, components):
    """The Chromium part of THIRD_PARTY.md, in Czech for the user."""
    lines = [
        "## Chromium (`chromium/`)",
        "",
        "Prohlížeč, ve kterém agent otevírá stránky. Sestavení open-source Chromia",
        "z https://commondatastorage.googleapis.com/chromium-browser-snapshots/,",
        "licence BSD-3-Clause.",
        "",
        "- Revize: REVISION_PLACEHOLDER (commit " + commit + ")",
        "- Zdrojový kód: https://chromium.googlesource.com/chromium/src/+/" + commit,
        f"- Licence všech {len(components)} komponent jsou v `chromium/CHROMIUM_LICENSES.txt`.",
        "",
        "Komponenty s povinností poskytnout zdrojový kód:",
        "",
    ]
    for c in components:
        if not SOURCE_LICENSES.search(c["license"]):
            continue
        source = (
            f"{c['repository']} @ {c['revision']}"
            if "repository" in c
            else f"https://chromium.googlesource.com/chromium/src/+/{commit}/{c['path']}"
        )
        version = c["version"] if c["version"] not in ("", "N/A", "DEPS") else c.get("revision", "")
        lines.append(f"- {c['name']} {version} – {c['license']} – zdroj: {source}")
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    main()
