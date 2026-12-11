#!/bin/sh
# prebuild.sh <output dir>: what only Linux can build, for packages of all
# platforms (template SPEC.md §Soubory sestavené na Linuxu). Run by
# `make prebuilt`; prepare.sh puts it into a package.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$(cd "$1" && pwd)
work=${CARGO_TARGET_DIR:-target}/vm-image
"$here/vm/build.sh" "$work" "$out/vm-x86_64"
"$here/vm/qemu-windows.sh" "$work" "$out/qemu-windows"
