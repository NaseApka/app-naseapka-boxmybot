#!/bin/sh
# qemu-windows.sh <work dir of build.sh> <output dir>: QEMU for Windows in
# a fixed version, only the x86_64 emulator and the libraries it loads.
set -eu
work=$(cd "$1" && pwd)
mkdir -p "$2"
out=$(cd "$2" && pwd)
setup=qemu-w64-setup-20260811.exe # QEMU 11.1.0
sha=f98a8aeb5f7faea9765b6dee28316c266cd179d80354a2fed8e50176f9a2e59f

cd "$work"
[ -f $setup ] || curl -fsSO https://qemu.weilnetz.de/w64/2026/$setup
echo "$sha  $setup" | sha256sum -c - >/dev/null
rm -rf qemu-all
tools/lib/ld-musl-x86_64.so.1 --library-path tools/lib:tools/usr/lib \
    tools/usr/bin/7z x -y -oqemu-all $setup >/dev/null

rm -rf "${out:?}/"* && mkdir "$out/share"
take() { # a library and everything it loads
    [ -f "qemu-all/$1" ] && [ ! -f "$out/$1" ] || return 0
    cp "qemu-all/$1" "$out/"
    for library in $(x86_64-w64-mingw32-objdump -p "qemu-all/$1" | sed -n 's/.*DLL Name: //p'); do
        take "$library"
    done
}
take qemu-system-x86_64.exe
take qemu-img.exe
for file in bios-256k.bin kvmvapic.bin linuxboot_dma.bin; do
    cp "qemu-all/share/$file" "$out/share/"
done
cp qemu-all/COPYING qemu-all/COPYING.LIB qemu-all/VERSION "$out/"
rm -rf qemu-all
