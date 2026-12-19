#!/bin/sh
# update_locks.sh <work dir>: `make update-locks`, writes the locks of packages
# with the current versions (spec features/app/distribution.md §Obnova zámků
# balíčků): Alpine of the same release for the image and QEMU of Ubuntu, MSYS2
# for QEMU of Windows. The signatures of all are checked; the old locks stay
# when anything fails.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
cache=$(cd "$1" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
value() { sed -n "s/^$1=//p" "$here/build.sh"; }
mirror=https://dl-cdn.alpinelinux.org/alpine/$(value branch)
cd "$work"
curl -fsSO "$mirror/releases/x86_64/$(value minirootfs)"
echo "$(value minirootfs_sha)  $(value minirootfs)" | sha256sum -c - >/dev/null
mkdir base packages locks
tar xzf "$(value minirootfs)" -C base ./etc/apk/keys ./sbin/apk ./lib ./usr/lib
printf '%s\n' "$mirror/main" "$mirror/community" > repositories
apk() {
    base/lib/ld-musl-x86_64.so.1 --library-path base/lib:base/usr/lib base/sbin/apk \
        --keys-dir "$work/${KEYS:-base/etc/apk/keys}" "$@"
}
resolve() { # <root> <packages...>; ARCH chooses the processor
    root=$1; shift
    mkdir -p "$root/etc/apk"
    cp -r "${KEYS:-base/etc/apk/keys}/." "$root/etc/apk/keys/" 2>/dev/null ||
        { mkdir -p "$root/etc/apk/keys"; cp -r "${KEYS:-base/etc/apk/keys}/." "$root/etc/apk/keys/"; }
    apk --root "$root" --usermode --initdb --arch "${ARCH:-x86_64}" --repositories-file "$work/repositories" \
        --no-scripts --no-chown --no-progress --quiet add "$@"
}
# shellcheck disable=SC2046
resolve image $(cat "$here/packages")
resolve qemu qemu-system-x86_64 qemu-img
for root in image qemu; do
    find $root -path '*/db/installed' -exec awk '/^P:/{p=substr($0,3)} /^V:/{print p "-" substr($0,3)}' {} +
done | sort -u > names
while read -r name; do
    for repo in main community; do
        if curl -fsSo "packages/$name.apk" "$mirror/$repo/x86_64/$name.apk" 2>/dev/null; then
            echo $repo > "packages/$name.repo"
            break
        fi
    done
    [ -f "packages/$name.repo" ] || { echo "$name is not on the mirror" >&2; exit 1; }
    apk verify "packages/$name.apk" >/dev/null || { echo "$name: wrong signature" >&2; exit 1; }
done < names
# The same image for a Mac (spec macos.md §Virtuální počítač).
# shellcheck disable=SC2046
# Keys of aarch64 come from alpine-keys of the x86_64 image, whose signature
# the keys of the verified minirootfs checked.
[ -d image/usr/share/apk/keys/aarch64 ] || { echo "alpine-keys has no keys of aarch64" >&2; exit 1; }
cp -rL image/usr/share/apk/keys/aarch64 keys64
ARCH=aarch64 KEYS=keys64 resolve image64 $(cat "$here/packages")
mkdir packages64
find image64 -path '*/db/installed' -exec awk '/^P:/{p=substr($0,3)} /^V:/{print p "-" substr($0,3)}' {} + | sort -u > names64
while read -r name; do
    for repo in main community; do
        if curl -fsSo "packages64/$name.apk" "$mirror/$repo/aarch64/$name.apk" 2>/dev/null; then
            echo $repo > "packages64/$name.repo"
            break
        fi
    done
    [ -f "packages64/$name.repo" ] || { echo "$name (aarch64) is not on the mirror" >&2; exit 1; }
    KEYS=keys64 apk verify "packages64/$name.apk" >/dev/null || { echo "$name (aarch64): wrong signature" >&2; exit 1; }
done < names64
python3 -I "$here/alpine.py" lock image qemu packages locks image64 packages64
python3 "$here/msys2.py" lock "$cache" locks/qemu-msys2.lock
for lock in image-alpine image-alpine-aarch64 qemu-alpine qemu-msys2; do
    echo "$lock.lock:"
    python3 -I "$here/lock_changes.py" "$here/../$lock.lock" "locks/$lock.lock"
done
cp locks/*.lock "$here/../"
