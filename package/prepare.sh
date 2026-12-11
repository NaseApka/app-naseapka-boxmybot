#!/bin/sh
# prepare.sh <platform> <package dir> <processor>: adds Linux with the
# emulator to the package for Windows. The package for Linux serves only
# development and tests, which start it on their own.
set -eu
[ "$1" = windows ] || exit 0
root=$(cd "$(dirname "$0")/.." && pwd)
for part in vm-x86_64 qemu-windows; do
    [ -d "$root/dist/prebuilt/$part" ] || { echo "chybí dist/prebuilt/$part, spusť nejdřív: make prebuilt" >&2; exit 1; }
done
mkdir -p "$2/vm"
cp -r "$root/dist/prebuilt/vm-x86_64/." "$2/vm/"
cp -r "$root/dist/prebuilt/qemu-windows" "$2/vm/qemu"
