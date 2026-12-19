#!/bin/sh
# prepare.sh <platform> <package dir> <processor>: adds Linux with the
# emulator and the browser to the package.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cache=${CARGO_TARGET_DIR:-$root/target}
case "$1" in
    windows) parts="vm-x86_64 qemu-windows" ;;
    linux) parts=vm-x86_64 ;;
    macos) parts=vm-aarch64 ;;
    *) echo "unsupported platform: $1" >&2; exit 1 ;;
esac
for part in $parts; do
    [ -d "$root/dist/prebuilt/$part" ] || { echo "chybí dist/prebuilt/$part, spusť nejdřív: make prebuilt" >&2; exit 1; }
done
# Only the files of the image: a prototype or a test run over the folder
# leaves its disks there (boxmybot-prototype writes prototype-data/).
copy_vm() {
    mkdir -p "$2"
    for file in kernel initramfs linux.img packages.lock tools.yaml copyleft.tsv \
        empty-data.qcow2 empty-swap.qcow2; do
        [ -f "$1/$file" ] && cp "$1/$file" "$2/"
    done
    for file in kernel initramfs linux.img; do
        [ -f "$2/$file" ] || { echo "chybí $1/$file" >&2; exit 1; }
    done
}
# On a Mac $2 is Contents of the app: Linux goes to Resources/vm, Chromium
# to Helpers (spec macos.md §Balíček a instalace); no QEMU.
if [ "$1" = macos ]; then
    copy_vm "$root/dist/prebuilt/vm-aarch64" "$2/Resources/vm"
    { echo; python3 "$root/package/third_party.py" - "$3" \
        "$root/dist/prebuilt/vm-aarch64/copyleft.tsv"; } >> "$2/Resources/THIRD_PARTY.md"
else
copy_vm "$root/dist/prebuilt/vm-x86_64" "$2/vm"
fi
if [ "$1" = macos ]; then
    :
elif [ "$1" = windows ]; then
    cp -r "$root/dist/prebuilt/qemu-windows" "$2/vm/qemu"
    lock=$root/package/qemu-msys2.lock
else
    # Spec ubuntu.md §Původ QEMU.
    lock=$root/package/qemu-alpine.lock
    python3 -I "$root/package/vm/alpine.py" build "$cache/qemu-alpine" "$lock" "$2/vm/qemu"
fi
# QEMU with its packages and copyleft packages of Linux (generated).
[ "$1" = macos ] || { echo; python3 "$root/package/third_party.py" "$lock" "$3" \
    "$root/dist/prebuilt/vm-x86_64/copyleft.tsv"; } >> "$2/THIRD_PARTY.md"

# Open-source Chromium (spec features/app/distribution.md §Chromium): one
# revision for all packages of a release, present in Win_x64, Win_Arm64,
# Mac_Arm and Linux_x64; changed only deliberately, like the QEMU version.
chromium_revision=1770995
case "$1-$3" in
    windows-x86_64) folder=Win_x64; name=chrome-win; sha=0ca693ec3cabf57ce1a8f6781ce433306116ee438d132e86fdfdc2ad0338c650 ;;
    windows-aarch64) folder=Win_Arm64; name=chrome-win; sha=0849d851b331028a45695df3aa26905ce0942220b915c56150b3eb77aa8d3dc4 ;;
    linux-x86_64) folder=Linux_x64; name=chrome-linux; sha=f76f1f3f818e872836a9a863294281925c03bbad67ed319a1949392919d72271 ;;
    macos-aarch64) folder=Mac_Arm; name=chrome-mac; sha=fc3fec3a42fb7c09bce4323e965b8c8afc58eecdd20387eb5dcc8d24a09d192d ;;
    *) echo "unsupported processor: $3" >&2; exit 1 ;;
esac
cache=$cache/chromium
archive="$cache/$folder-$chromium_revision.zip"
mkdir -p "$cache"
[ -f "$archive" ] || curl -fsSo "$archive.part" \
    "https://commondatastorage.googleapis.com/chromium-browser-snapshots/$folder/$chromium_revision/$name.zip" \
    && { [ -f "$archive" ] || mv "$archive.part" "$archive"; }
# sha256sum on Linux, shasum on a Mac.
if command -v sha256sum >/dev/null; then sum="sha256sum"; else sum="shasum -a 256"; fi
echo "$sha  $archive" | $sum -c - >/dev/null || { rm -f "$archive"; echo "Chromium archive checksum mismatch" >&2; exit 1; }
rm -rf "$cache/unpacked" && mkdir "$cache/unpacked"
# Only the files listed in package/chromium/files-<platform>.txt: no test
# programs, build info or unused languages (spec distribution.md §Velikost
# balíčků). A listed file missing in the archive stops the build.
list="$root/package/chromium/files-$1.txt"
grep -v '^#' "$list" | sed "s|^|$name/|" > "$cache/files.txt"
(cd "$cache/unpacked" && tr '\n' '\0' < "$cache/files.txt" | xargs -0 unzip -q "$archive")
missing=$(cd "$cache/unpacked" && while IFS= read -r f; do [ -e "$f" ] || [ -L "$f" ] || echo "$f"; done < "$cache/files.txt")
[ -z "$missing" ] || { echo "Chromium archive lacks listed files: $missing" >&2; exit 1; }
if [ "$1" = macos ]; then
    chromium=$2/Helpers/Chromium.app
    third_party=$2/Resources/THIRD_PARTY.md
    mkdir -p "$2/Helpers"
    rm -rf "$chromium" && mv "$cache/unpacked/$name/Chromium.app" "$chromium"
    licences=$2/Resources
else
    chromium=$2/chromium
    third_party=$2/THIRD_PARTY.md
    rm -rf "$chromium" && mv "$cache/unpacked/$name" "$chromium"
    licences=$chromium
fi
echo "$chromium_revision" > "$licences/CHROMIUM_REVISION"
[ "$1" = macos ] || mv "$licences/CHROMIUM_REVISION" "$chromium/REVISION"
# Licences of the components (package/chromium_licenses.py, generated for
# this revision; regenerate when the revision changes).
chromium_commit=4108dafc533a1211907d7c23661e2362e4a2580d
grep -q "\"commit\": \"$chromium_commit\"" "$root/package/chromium/chromium-components.json" \
    || { echo "package/chromium/ is not generated for Chromium $chromium_commit" >&2; exit 1; }
cp "$root/package/chromium/CHROMIUM_LICENSES.txt" "$licences/"
{ echo; sed "s/REVISION_PLACEHOLDER/$chromium_revision/" "$root/package/chromium/THIRD_PARTY_CHROMIUM.md"; } >> "$third_party"
