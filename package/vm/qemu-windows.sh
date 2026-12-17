#!/bin/sh
# qemu-windows.sh <work dir of build.sh> <output dir> [processor]: QEMU for
# Windows from the MSYS2 packages locked in package/qemu-msys2.lock (spec
# features/app/distribution.md §QEMU pro Windows): the emulator, qemu-img,
# firmware, the DLLs they load and licence texts of the locked packages.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
rm -rf "${out:?}/"*
# zstd of Alpine (installed by build.sh) unless Python has it.
export ZSTD="$work/tools/lib/ld-musl-x86_64.so.1 --library-path $work/tools/lib:$work/tools/usr/lib $work/tools/usr/bin/zstd -dc"
python3 "$here/msys2.py" assemble "${3:-x86_64}" "$work/msys2" "$out" "$here/../qemu-msys2.lock"
