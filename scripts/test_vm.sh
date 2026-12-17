#!/bin/sh
# test_vm.sh <dir>: the folder for BOXMYBOT_VM, used by tests/linux.rs: the built
# image (`make prebuilt`) with the emulator of the package for Ubuntu.
# Then: BOXMYBOT_VM=<dir> cargo test --test linux
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
image=${DIST:-$root/dist}/prebuilt/vm-x86_64
[ -f "$image/kernel" ] || { echo "run make prebuilt first" >&2; exit 1; }
mkdir -p "$1"
cp "$image"/* "$1/"
python3 -I "$root/package/vm/alpine.py" build \
    "${CARGO_TARGET_DIR:-$root/target}/qemu-alpine" "$root/package/qemu-alpine.lock" "$1/qemu"
echo "BOXMYBOT_VM=$(cd "$1" && pwd)"
