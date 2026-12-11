#!/bin/sh
# build.sh <work dir> <output dir>: builds the Linux image of the virtual
# machine from Alpine packages. Runs without root on Linux x86_64; downloads
# only from dl-cdn.alpinelinux.org.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$1 out=$2
branch=v3.25
mirror=https://dl-cdn.alpinelinux.org/alpine/$branch
minirootfs=alpine-minirootfs-3.25.0-x86_64.tar.gz
minirootfs_sha=2ca566adec81d9e0002c2a50366c3a139236bfc9b5763165fd02809613bab568

mkdir -p "$work" "$out"
work=$(cd "$work" && pwd) out=$(cd "$out" && pwd)
cd "$work"
[ -f $minirootfs ] || curl -fsSO $mirror/releases/x86_64/$minirootfs
echo "$minirootfs_sha  $minirootfs" | sha256sum -c - >/dev/null
rm -rf base rootfs tools initramfs && mkdir base
# The verified archive has apk and the keys that check every package. Releases
# stay on the server; old versions of packages, such as a static apk, do not.
tar xzf $minirootfs -C base ./etc/apk/keys ./sbin/apk ./lib ./usr/lib
printf '%s\n' $mirror/main $mirror/community > repositories

install() { # <root> <packages...>
    root=$1; shift
    mkdir -p "$root/etc/apk" && cp -r base/etc/apk/keys "$root/etc/apk/"
    base/lib/ld-musl-x86_64.so.1 --library-path base/lib:base/usr/lib base/sbin/apk --root "$root" --usermode --initdb --arch x86_64 \
        --keys-dir "$work/base/etc/apk/keys" --repositories-file "$work/repositories" \
        --no-scripts --no-chown --no-progress --quiet add "$@"
}
# Tools of Alpine run on any Linux through its own loader.
tool() {
    name=$1; shift
    tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib "tools/$name" "$@"
}
install tools squashfs-tools busybox kmod qemu-img 7zip
# shellcheck disable=SC2046
install rootfs $(cat "$here/packages")
cp repositories rootfs/etc/apk/repositories

# What the skipped package scripts would do.
tool bin/busybox --list-full | while read -r applet; do
    [ -e "rootfs/$applet" ] || [ -L "rootfs/$applet" ] || {
        mkdir -p "rootfs/$(dirname "$applet")"
        ln -s /bin/busybox "rootfs/$applet"
    }
done
grep -q '^sshd:' rootfs/etc/passwd || {
    echo 'sshd:x:22:22:sshd:/dev/null:/sbin/nologin' >> rootfs/etc/passwd
    echo 'sshd:x:22:' >> rootfs/etc/group
}
grep -q '^root:\*' rootfs/etc/shadow || sed -i 's/^root:[^:]*/root:*/' rootfs/etc/shadow
cp -r "$here/rootfs/." rootfs/
chmod 755 rootfs/usr/lib/buddy/*
chmod 4755 rootfs/usr/bin/fusermount3

version=$(ls rootfs/lib/modules)
tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib --argv0 depmod \
    "$(find tools -name kmod -type f | head -1)" -b "$work/rootfs" "$version" 2>/dev/null
modules=rootfs/lib/modules/$version
mkdir -p initramfs/bin initramfs/lib initramfs/proc initramfs/sys initramfs/dev initramfs/modules
cp rootfs/bin/busybox initramfs/bin/
ln -s busybox initramfs/bin/sh
cp rootfs/lib/ld-musl-x86_64.so.1 initramfs/lib/
cp "$here/initramfs-init" initramfs/init && chmod 755 initramfs/init
# Modules in an order in which each finds its dependencies loaded.
add_module() {
    path=$(grep -E "/$1\.ko[.gz]*:" "$modules/modules.dep") || { echo "no module $1" >&2; exit 1; }
    for file in $(echo "${path#*:}" | awk '{for (i = NF; i > 0; i--) print $i}') "${path%%:*}"; do
        name=$(basename "$file" .gz)
        [ -f "initramfs/modules/$name" ] && continue
        case $file in
            *.gz) gzip -dc "$modules/$file" > "initramfs/modules/$name" ;;
            *) cp "$modules/$file" "initramfs/modules/$name" ;;
        esac
        echo "$name" >> initramfs/modules/order
    done
}
for module in virtio_blk squashfs overlay qemu_fw_cfg fuse; do add_module $module; done
(cd initramfs && find . | sort | ../tools/lib/ld-musl-x86_64.so.1 --library-path ../tools/lib \
    ../tools/bin/busybox cpio -o -H newc -R 0:0 2>/dev/null) | gzip -9 > "$out/initramfs"
cp rootfs/boot/vmlinuz-virt "$out/kernel"
rm -rf rootfs/boot
rm -f "$out/linux.img"
tool usr/bin/mksquashfs rootfs "$out/linux.img" -all-root -comp zstd -noappend -quiet -no-progress
tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-data.qcow2" 32G
(cd rootfs && find lib/apk usr/lib/apk -name installed 2>/dev/null | head -1 | xargs awk '/^P:/{p=substr($0,3)} /^V:/{print p "=" substr($0,3)}') | sort > "$out/packages.lock"
