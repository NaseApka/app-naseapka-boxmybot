#!/bin/sh
# build.sh <work dir> <output dir> [aarch64] [--lock <rows file>]: builds the
# Linux image of the virtual machine from Debian packages locked in
# package/image-debian.lock, from the snapshot named there (spec
# features/sandbox/linux.md §Obraz). Runs without root on Linux x86_64 with
# apt, dpkg and fakeroot: minbase with mmdebstrap in chrootless mode, the
# other packages installed with their scripts in an emulated Linux of the
# target processor. With --lock it writes the rows of the lock instead of
# checking them (make update-locks).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
work=$1 out=$2 arch=${3:-x86_64}
write_lock=
[ "${4:-}" = --lock ] && write_lock=$5
case $arch in
    x86_64) debarch=amd64 kernel=linux-image-cloud-amd64 qemu=qemu-system-x86_64 ;;
    aarch64) debarch=arm64 kernel=linux-image-arm64 qemu=qemu-system-aarch64 ;;
    *) echo "unsupported processor: $arch" >&2; exit 1 ;;
esac
lock=$here/../image-debian.lock
release=$(sed -n 's/^# release //p' "$lock")
snapshot=${SNAPSHOT:-$(sed -n 's/^# snapshot //p' "$lock")}
[ -n "$release" ] && [ -n "$snapshot" ] || { echo "$lock: no release or snapshot" >&2; exit 1; }
archive=http://snapshot.debian.org/archive
# mmdebstrap and the keys of the archive in fixed versions from the snapshot.
mmdebstrap=pool/main/m/mmdebstrap/mmdebstrap_1.7.0-9_all.deb
mmdebstrap_sha=d4b5dd724a3f1f44652d366236f7ac15f83d0916fe35eab2b8b5a5f29922894f
keyring=pool/main/d/debian-archive-keyring/debian-archive-keyring_2025.1_all.deb
keyring_sha=9ea7778e443144ca490668737a8ab22dd3e748bb99e805e22ec055abeb3c7fac
alpine=https://dl-cdn.alpinelinux.org/alpine/v3.25
minirootfs=alpine-minirootfs-3.25.0-x86_64.tar.gz
minirootfs_sha=2ca566adec81d9e0002c2a50366c3a139236bfc9b5763165fd02809613bab568

mkdir -p "$work" "$out"
work=$(cd "$work" && pwd) out=$(cd "$out" && pwd)
cd "$work"
fetch() { # <url> <file> <sha256>
    [ -f "$2" ] || curl -fsSL -o "$2.part" "$1" && { [ ! -f "$2.part" ] || mv "$2.part" "$2"; }
    echo "$3  $2" | sha256sum -c - >/dev/null || { echo "$2: wrong SHA-256" >&2; rm -f "$2"; exit 1; }
}
fetch "$archive/debian/$snapshot/$mmdebstrap" mmdebstrap.deb $mmdebstrap_sha
fetch "$archive/debian/$snapshot/$keyring" keyring.deb $keyring_sha
fetch "$alpine/releases/x86_64/$minirootfs" $minirootfs $minirootfs_sha
rm -rf mm keys base tools target-tools build-initramfs initramfs kernel-deb image.tar configured.raw
dpkg-deb -x mmdebstrap.deb mm
dpkg-deb -x keyring.deb keys

# Tools of the build from Alpine, which run on any Linux through its own
# loader: the emulator, squashfs, qemu-img, kmod.
mkdir base
tar xzf $minirootfs -C base ./etc/apk/keys ./usr/share/apk/keys ./sbin/apk ./lib ./usr/lib
printf '%s\n' $alpine/main $alpine/community > repositories
mkdir -p tools/etc/apk/keys && cp -r base/etc/apk/keys/. tools/etc/apk/keys/
base/lib/ld-musl-x86_64.so.1 --library-path base/lib:base/usr/lib base/sbin/apk --root tools \
    --usermode --initdb --arch x86_64 --keys-dir "$work/base/etc/apk/keys" --repositories-file "$work/repositories" \
    --no-scripts --no-chown --no-progress --quiet \
    add squashfs-tools busybox-static kmod qemu-img $qemu xz zstd
# busybox of the target processor for the initramfs.
if [ "$arch" = x86_64 ]; then
    busybox=$work/tools/bin/busybox.static
else
    mkdir -p target-tools/etc/apk/keys && cp -r "base/usr/share/apk/keys/$arch/." target-tools/etc/apk/keys/
    base/lib/ld-musl-x86_64.so.1 --library-path base/lib:base/usr/lib base/sbin/apk --root target-tools \
        --usermode --initdb --arch "$arch" --keys-dir "$work/base/usr/share/apk/keys/$arch" --repositories-file "$work/repositories" \
        --no-scripts --no-chown --no-progress --quiet add busybox-static
    busybox=$work/target-tools/bin/busybox.static
fi
tool() {
    name=$1; shift
    tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib "tools/$name" "$@"
}

# Minbase, the list of packages and the downloaded rest (with the kernel).
packages="$(grep -v '^#' "$here/debian-packages" | tr '\n' ' ')$kernel"
mirrors="deb $archive/debian/$snapshot $release main
deb $archive/debian/$snapshot $release-updates main
deb $archive/debian-security/$snapshot $release-security main"
PATH=$work/mm/usr/bin:$PATH fakeroot mmdebstrap --mode=chrootless --variant=minbase \
    --architectures=$debarch --keyring="$work/keys/usr/share/keyrings/debian-archive-keyring.pgp" \
    --aptopt='Acquire::Check-Valid-Until "false"' --aptopt='APT::Install-Recommends "false"' \
    --skip=cleanup/apt/cache --skip=cleanup/apt/lists --quiet \
    --customize-hook="APT_CONFIG=\$MMDEBSTRAP_APT_CONFIG apt-get install --download-only -y -q $packages >/dev/null" \
    "$release" "$work/minbase.tar" "$mirrors"

# The kernel and its modules for the build machine.
tar xf minbase.tar --wildcards './var/cache/apt/archives/linux-image-[0-9]*.deb'
dpkg-deb -x var/cache/apt/archives/linux-image-[0-9]*.deb kernel-deb
rm -rf var
version=$(ls kernel-deb/usr/lib/modules)
tool usr/sbin/depmod -b "$work/kernel-deb/usr" "$version" 2>/dev/null ||
    tool sbin/depmod -b "$work/kernel-deb/usr" "$version"
modules=kernel-deb/usr/lib/modules/$version
# Modules in an order in which each finds its dependencies loaded.
add_module() { # <initramfs dir> <module>
    if ! path=$(grep -E "/$2\.ko(\.xz|\.gz)?:" "$modules/modules.dep"); then
        # Built into the kernel: nothing to load.
        grep -qE "/$2\.ko$" "$modules/modules.builtin" && return 0
        echo "no module $2" >&2; exit 1
    fi
    for file in $(echo "${path#*:}" | awk '{for (i = NF; i > 0; i--) print $i}') "${path%%:*}"; do
        name=$(basename "$file" | sed 's/\.\(xz\|gz\)$//')
        [ -f "$1/modules/$name" ] && continue
        case $file in
            *.xz) xz -dc "$modules/$file" > "$1/modules/$name" ;;
            *.gz) gzip -dc "$modules/$file" > "$1/modules/$name" ;;
            *) cp "$modules/$file" "$1/modules/$name" ;;
        esac
        echo "$name" >> "$1/modules/order"
    done
}
cpio_gz() { # <dir> <out>
    (cd "$1" && find . | sort | "$work/tools/bin/busybox.static" cpio -o -H newc -R 0:0 2>/dev/null) | gzip -9 > "$2"
}
busybox_dir() { # <dir>
    mkdir -p "$1/bin" "$1/proc" "$1/sys" "$1/dev" "$1/new" "$1/modules"
    cp "$busybox" "$1/bin/busybox"
    # The list of the host's busybox: the same version for both processors.
    for applet in $(tools/bin/busybox.static --list); do ln -sf busybox "$1/bin/$applet"; done
}
busybox_dir build-initramfs
add_module build-initramfs virtio_blk
cp "$here/configure-init" build-initramfs/init && chmod 755 build-initramfs/init
sed -i 's|for module in /modules/\*.ko; do insmod "$module"; done|while read -r m; do insmod "/modules/$m"; done < /modules/order|' build-initramfs/init
cpio_gz build-initramfs build-initramfs.gz

# Packages with their scripts, in the emulated target (TCG, a few minutes).
truncate -s 4G configured.raw
case $arch in
    x86_64) machine="-machine q35 -cpu max" console=ttyS0 vmlinuz=$(ls kernel-deb/boot/vmlinuz-*) ;;
    aarch64) machine="-machine virt -cpu max" console=ttyAMA0 vmlinuz=$(ls kernel-deb/boot/vmlinuz-*) ;;
esac
# shellcheck disable=SC2086
tool usr/bin/$qemu -L "$work/tools/usr/share/qemu" $machine -m 3500 -smp 4 -nodefaults -display none -serial stdio -no-reboot \
    -kernel "$vmlinuz" -initrd build-initramfs.gz -append "console=$console quiet panic=-1" \
    -drive file=minbase.tar,format=raw,if=virtio,readonly=on \
    -drive file=configured.raw,format=raw,if=virtio > configure.log 2>&1 || true
grep -q BOXMYBOT-CONFIGURED configure.log || { tail -60 configure.log >&2; echo "installing packages failed" >&2; exit 1; }

# The locked packages exactly (spec features/app/distribution.md §Obnova
# zámků balíčků).
if [ -n "$write_lock" ]; then
    python3 -I "$here/debian.py" rows configured.raw "$arch" > "$write_lock"
else
    python3 -I "$here/debian.py" check "$lock" configured.raw "$arch"
fi
python3 -I "$here/debian.py" copyleft configured.raw > "$out/copyleft.tsv"
python3 -I "$here/debian.py" packages configured.raw > "$out/packages.lock"

# uv from the release of astral-sh/uv (package/uv.lock).
uv_row=$(awk -v a="$arch" -F'\t' '!/^#/ && $2 == a' "$here/../uv.lock")
uv_version=$(echo "$uv_row" | cut -f1)
fetch "$(echo "$uv_row" | cut -f3)" "uv-$arch.tar.gz" "$(echo "$uv_row" | cut -f4)"
rm -rf overlay && mkdir -p overlay/usr/local/bin
cp -r "$here/rootfs/." overlay/
# Packages of the image: an add-on records those already in the system part
# that are not among them (features/app/addons.md, U-164).
cut -d= -f1 "$out/packages.lock" > overlay/usr/lib/boxmybot/image-packages
tar xzf "uv-$arch.tar.gz" -C overlay/usr/local/bin --strip-components=1 --wildcards '*/uv' '*/uvx'

# Tools for the agent with versions of this image (mcp/R16).
python3 -I "$here/debian.py" tools configured.raw "$here/tools" > "$out/tools.yaml"
printf -- '- command: uv\n  package: uv\n  version: "%s"\n  description: "Python package and project manager"\n' \
    "$uv_version" >> "$out/tools.yaml"

# Kernel and the initramfs of the image; modules from the configured image.
tar xf configured.raw ./boot ./usr/lib/modules 2>/dev/null || true
cp boot/vmlinuz-* "$out/kernel.efi" 2>/dev/null || true
if [ "$arch" = x86_64 ]; then
    cp boot/vmlinuz-* "$out/kernel"
else
    # Virtualization.framework starts only an uncompressed arm64 Image
    # ("ARMd" at 0x38, as Debian ships it); other kernels come as EFI zboot.
    if [ "$(dd if="$(ls boot/vmlinuz-*)" bs=1 skip=56 count=4 2>/dev/null)" = ARMd ]; then
        cp boot/vmlinuz-* "$out/kernel"
    else
        python3 -I "$here/zboot.py" boot/vmlinuz-* "$out/kernel"
    fi
fi
rm -f "$out/kernel.efi"
modules=usr/lib/modules/$version
rm -rf initramfs && busybox_dir initramfs
case $arch in
    x86_64) wanted="virtio_blk squashfs overlay qemu_fw_cfg ext4" ;;
    aarch64) wanted="virtio_blk squashfs overlay virtio-rng" ;;
esac
for module in $wanted; do add_module initramfs "$module"; done
cp "$here/initramfs-init" initramfs/init && chmod 755 initramfs/init
cpio_gz initramfs "$out/initramfs"
rm -rf boot usr

python3 -I "$here/debian.py" assemble configured.raw overlay image.tar
rm -f "$out/linux.img"
tool usr/bin/sqfstar -comp zstd -Xcompression-level 19 -quiet -no-progress "$out/linux.img" < image.tar
# Id of the image: a new one replaces system.qcow2 (sandbox/R16).
sha256sum "$out/linux.img" | cut -d' ' -f1 > "$out/image-id"
# On a Mac the core makes sparse raw disks itself (spec macos.md).
if [ "$arch" = x86_64 ]; then
    tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-data.qcow2" 32G
    tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-system.qcow2" 16G
    # Swap, new at every start and encrypted by Linux (sandbox/R12).
    tool usr/bin/qemu-img create -q -f qcow2 "$out/empty-swap.qcow2" 2G
fi
rm -f minbase.tar configured.raw image.tar
