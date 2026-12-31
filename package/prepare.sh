#!/bin/sh
# prepare.sh <platform> <package dir> <processor>: adds Linux with the
# emulator to the package. The browser is an add-on installed in Linux on
# request, never in the package (addons/R1).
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
        empty-data.qcow2 empty-swap.qcow2 empty-system.qcow2 image-id; do
        [ -f "$1/$file" ] && cp "$1/$file" "$2/"
    done
    for file in kernel initramfs linux.img; do
        [ -f "$2/$file" ] || { echo "chybí $1/$file" >&2; exit 1; }
    done
}
# On a Mac $2 is Contents of the app: Linux goes to Resources/vm (spec
# macos.md §Balíček a instalace); no QEMU.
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

# Licences of uv in the Linux image (spec distribution.md §Zdrojové kódy GPL).
if [ "$1" = macos ]; then licenses=$2/Resources/licenses/uv; else licenses=$2/licenses/uv; fi
mkdir -p "$licenses"
cp "$root/package/uv/LICENSE-MIT" "$root/package/uv/LICENSE-APACHE" "$licenses/"
