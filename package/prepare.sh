#!/bin/sh
# prepare.sh <platform> <package dir> <processor>: adds Linux with the
# emulator and the browser to the package.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cache=${CARGO_TARGET_DIR:-$root/target}
case "$1" in
    windows) parts="vm-x86_64 qemu-windows" ;;
    linux) parts=vm-x86_64 ;;
    *) echo "unsupported platform: $1" >&2; exit 1 ;;
esac
for part in $parts; do
    [ -d "$root/dist/prebuilt/$part" ] || { echo "chybí dist/prebuilt/$part, spusť nejdřív: make prebuilt" >&2; exit 1; }
done
mkdir -p "$2/vm"
cp -r "$root/dist/prebuilt/vm-x86_64/." "$2/vm/"
if [ "$1" = windows ]; then
    cp -r "$root/dist/prebuilt/qemu-windows" "$2/vm/qemu"
    lock=$root/package/qemu-msys2.lock
else
    # Spec ubuntu.md §Původ QEMU.
    lock=$root/package/qemu-alpine.lock
    python3 -I "$root/package/vm/alpine.py" build "$cache/qemu-alpine" "$lock" "$2/vm/qemu"
fi
# QEMU with its packages and copyleft packages of Linux (generated).
{ echo; python3 "$root/package/third_party.py" "$lock" "$3" \
    "$root/dist/prebuilt/vm-x86_64/copyleft.tsv"; } >> "$2/THIRD_PARTY.md"

# Open-source Chromium (spec features/app/distribution.md §Chromium): one
# revision for all packages of a release, present in Win_x64, Win_Arm64,
# Mac_Arm and Linux_x64; changed only deliberately, like the QEMU version.
chromium_revision=1770995
case "$1-$3" in
    windows-x86_64) folder=Win_x64; name=chrome-win; sha=0ca693ec3cabf57ce1a8f6781ce433306116ee438d132e86fdfdc2ad0338c650 ;;
    windows-aarch64) folder=Win_Arm64; name=chrome-win; sha=0849d851b331028a45695df3aa26905ce0942220b915c56150b3eb77aa8d3dc4 ;;
    linux-x86_64) folder=Linux_x64; name=chrome-linux; sha=f76f1f3f818e872836a9a863294281925c03bbad67ed319a1949392919d72271 ;;
    *) echo "unsupported processor: $3" >&2; exit 1 ;;
esac
# The Mac of the same revision, kept here so all stay in step:
# Mac_Arm/chrome-mac.zip fc3fec3a42fb7c09bce4323e965b8c8afc58eecdd20387eb5dcc8d24a09d192d
cache=$cache/chromium
archive="$cache/$folder-$chromium_revision.zip"
mkdir -p "$cache"
[ -f "$archive" ] || curl -fsSo "$archive.part" \
    "https://commondatastorage.googleapis.com/chromium-browser-snapshots/$folder/$chromium_revision/$name.zip" \
    && { [ -f "$archive" ] || mv "$archive.part" "$archive"; }
echo "$sha  $archive" | sha256sum -c - >/dev/null || { rm -f "$archive"; echo "Chromium archive checksum mismatch" >&2; exit 1; }
rm -rf "$cache/unpacked" && mkdir "$cache/unpacked"
# Test programs are not part of the browser and would double the package.
(cd "$cache/unpacked" && unzip -q "$archive" -x "$name/interactive_ui_tests.exe")
rm -rf "$2/chromium" && mv "$cache/unpacked/$name" "$2/chromium"
echo "$chromium_revision" > "$2/chromium/REVISION"
# Licences of the components (package/chromium_licenses.py, generated for
# this revision; regenerate when the revision changes).
chromium_commit=4108dafc533a1211907d7c23661e2362e4a2580d
grep -q "\"commit\": \"$chromium_commit\"" "$root/package/chromium/chromium-components.json" \
    || { echo "package/chromium/ is not generated for Chromium $chromium_commit" >&2; exit 1; }
cp "$root/package/chromium/CHROMIUM_LICENSES.txt" "$2/chromium/"
{ echo; sed "s/REVISION_PLACEHOLDER/$chromium_revision/" "$root/package/chromium/THIRD_PARTY_CHROMIUM.md"; } >> "$2/THIRD_PARTY.md"
