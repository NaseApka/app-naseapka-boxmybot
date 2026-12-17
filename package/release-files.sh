#!/bin/sh
# release-files.sh <output dir> <version>: extra files of a release (template
# SPEC.md §Další soubory vydání). Makes sources-{alpine,msys2,chromium}-<version>.tar with the source
# of every shipped program under a licence that obliges to provide it (spec
# features/app/distribution.md §Zdrojové kódy GPL). Fails when any item of
# the list cannot be fetched, so the release does not come out.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/.." && pwd)
mkdir -p "$1"
out=$(cd "$1" && pwd)
work=${CARGO_TARGET_DIR:-$root/target}/release-sources
for list in "$root/dist/prebuilt/vm-x86_64/copyleft.tsv" "$root/package/qemu-msys2.lock" \
    "$root/package/qemu-alpine.lock"; do
    [ -f "$list" ] || { echo "missing $list, run: make prebuilt (lock: package/qemu-msys2.lock)" >&2; exit 1; }
done
python3 -I "$here/release_sources.py" "$root" "$work" "$out" "$2"
