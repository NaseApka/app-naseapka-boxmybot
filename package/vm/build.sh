#!/bin/sh
# build.sh <work dir> <output dir> [aarch64]: builds the Linux image of the
# virtual machine from the Alpine packages locked in package/image-alpine.lock,
# for a Mac (aarch64) in package/image-alpine-aarch64.lock. Runs without root on Linux x86_64; downloads
# only from dl-cdn.alpinelinux.org.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$1 out=$2 arch=${3:-x86_64}
case $arch in
    x86_64) lock=image-alpine.lock ;;
    aarch64) lock=image-alpine-aarch64.lock ;;
    *) echo "unsupported processor: $arch" >&2; exit 1 ;;
esac
branch=v3.25
mirror=https://dl-cdn.alpinelinux.org/alpine/$branch
minirootfs=alpine-minirootfs-3.25.0-x86_64.tar.gz
minirootfs_sha=2ca566adec81d9e0002c2a50366c3a139236bfc9b5763165fd02809613bab568

mkdir -p "$work" "$out"
work=$(cd "$work" && pwd) out=$(cd "$out" && pwd)
cd "$work"
[ -f $minirootfs ] || curl -fsSO $mirror/releases/x86_64/$minirootfs
echo "$minirootfs_sha  $minirootfs" | sha256sum -c - >/dev/null
rm -rf base rootfs tools locked initramfs && mkdir base
# The verified archive has apk and the keys that check every package. Releases
# stay on the server; old versions of packages, such as a static apk, do not.
tar xzf $minirootfs -C base ./etc/apk/keys ./sbin/apk ./lib ./usr/lib
printf '%s\n' $mirror/main $mirror/community > repositories
repositories=$work/repositories

install() { # <root> <packages...>; ARCH and KEYS for another processor
    root=$1; shift
    keys=${KEYS:-$work/base/etc/apk/keys}
    mkdir -p "$root/etc/apk/keys" && cp -r "$keys/." "$root/etc/apk/keys/"
    base/lib/ld-musl-x86_64.so.1 --library-path base/lib:base/usr/lib base/sbin/apk --root "$root" --usermode --initdb --arch "${ARCH:-x86_64}" \
        --keys-dir "$keys" --repositories-file "$repositories" \
        --no-scripts --no-chown --no-progress --quiet add "$@"
}
# Tools of Alpine run on any Linux through its own loader.
tool() {
    name=$1; shift
    tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib "tools/$name" "$@"
}
install tools squashfs-tools busybox kmod qemu-img 7zip zstd alpine-keys
# The image only from locked packages (spec features/app/distribution.md
# §Obnova zámků balíčků); apk checks their signatures and that none is missing.
python3 -I "$here/alpine.py" fetch "$work/apk" "$here/../$lock" locked
repositories=/dev/null
if [ "$arch" = x86_64 ]; then
    install rootfs locked/*.apk
else
    # Keys of aarch64 from alpine-keys, which apk checked with the keys of
    # the verified minirootfs.
    ARCH=$arch KEYS=$work/tools/usr/share/apk/keys/$arch install rootfs locked/*.apk
fi
# Installed from files they would be tied to exactly these builds.
grep -v '^#' "$here/packages" | sort > rootfs/etc/apk/world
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
# No documentation, manual pages or package cache in the image (spec
# features/app/distribution.md §Velikost balíčků); the apk database stays.
rm -rf rootfs/usr/share/doc rootfs/usr/share/man rootfs/usr/share/info \
    rootfs/usr/share/gtk-doc rootfs/var/cache/apk/*
chmod 755 rootfs/usr/lib/boxmybot/*
chmod 4755 rootfs/usr/bin/fusermount3

version=$(ls rootfs/lib/modules)
tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib --argv0 depmod \
    "$(find tools -name kmod -type f | head -1)" -b "$work/rootfs" "$version" 2>/dev/null
modules=rootfs/lib/modules/$version
mkdir -p initramfs/bin initramfs/lib initramfs/proc initramfs/sys initramfs/dev initramfs/modules
cp rootfs/bin/busybox initramfs/bin/
ln -s busybox initramfs/bin/sh
cp rootfs/lib/ld-musl-$arch.so.1 initramfs/lib/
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
# A Mac has no fw_cfg but a source of randomness (spec macos.md).
case $arch in
    x86_64) modules_wanted="virtio_blk squashfs overlay qemu_fw_cfg fuse" ;;
    aarch64) modules_wanted="virtio_blk squashfs overlay virtio-rng fuse" ;;
esac
for module in $modules_wanted; do add_module $module; done
(cd initramfs && find . | sort | ../tools/lib/ld-musl-x86_64.so.1 --library-path ../tools/lib \
    ../tools/bin/busybox cpio -o -H newc -R 0:0 2>/dev/null) | gzip -9 > "$out/initramfs"
if [ "$arch" = x86_64 ]; then
    cp rootfs/boot/vmlinuz-virt "$out/kernel"
else
    # Virtualization.framework starts only an uncompressed arm64 Image; the
    # package has it inside an EFI zboot file.
    python3 -I "$here/zboot.py" rootfs/boot/vmlinuz-virt "$out/kernel"
fi
rm -rf rootfs/boot
rm -f "$out/linux.img"
tool usr/bin/mksquashfs rootfs "$out/linux.img" -all-root -comp zstd -Xcompression-level 19 -noappend -quiet -no-progress
# On a Mac the core makes sparse raw disks itself (spec macos.md).
if [ "$arch" = x86_64 ]; then
    tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-data.qcow2" 32G
    # Swap, new at every start and encrypted by Linux (sandbox/R12).
    tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-swap.qcow2" 2G
fi
# Tools for the agent with versions of this image (mcp/R16).
db=$(cd rootfs && find lib/apk usr/lib/apk -name installed 2>/dev/null | head -1)
grep -v '^#' "$here/tools" | while read -r command package; do
    [ -n "$command" ] || continue
    awk -v want="$package" -v command="$command" '
        /^P:/ { p = substr($0, 3) }
        /^V:/ { v = substr($0, 3) }
        /^T:/ { t = substr($0, 3) }
        /^$/ { if (p == want) { found = 1; exit } }
        END {
            if (!found && p != want) { print "no package " want > "/dev/stderr"; exit 1 }
            gsub(/"/, "\\\"", t)
            printf "- command: %s\n  package: %s\n  version: \"%s\"\n  description: \"%s\"\n", command, want, v, t
        }' "rootfs/$db"
done > "$out/tools.yaml"
(cd rootfs && find lib/apk usr/lib/apk -name installed 2>/dev/null | head -1 | xargs awk '/^P:/{p=substr($0,3)} /^V:/{print p "=" substr($0,3)}') | sort > "$out/packages.lock"
# Packages whose licence obliges us to offer the source (spec
# features/app/distribution.md §Zdrojové kódy GPL): name, version, aports
# origin and commit, licence. release-files.sh fetches their sources.
(cd rootfs && find lib/apk usr/lib/apk -name installed 2>/dev/null | head -1 | xargs awk -F'\t' '
    /^P:/ { p = substr($0, 3) } /^V:/ { v = substr($0, 3) } /^o:/ { o = substr($0, 3) }
    /^c:/ { c = substr($0, 3) } /^L:/ { l = substr($0, 3) }
    /^$/ { if (l ~ /GPL|MPL|EPL|CDDL|EUPL/) print p "\t" v "\t" o "\t" c "\t" l; p = v = o = c = l = "" }
') | sort > "$out/copyleft.tsv"
