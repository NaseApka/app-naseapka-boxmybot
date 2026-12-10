#!/usr/bin/env bash
# Linker for Windows on ARM (template-rust-desktop SPEC.md §Windows na ARM).
# `make` runs it only when the app builds for aarch64 and the tool is missing.
# Usage: scripts/install_llvm_mingw.sh <target directory>
set -euo pipefail

dest="${1:?usage: install_llvm_mingw.sh <target directory>}"
version="20261202"
sha256="a6e2251b0e80035795726afe6b8f5be7c095826ff28434188ce18c4b82f0802b"
name="llvm-mingw-${version}-ucrt-ubuntu-22.04-x86_64"

rustup target add aarch64-pc-windows-gnullvm

if [ -x "${dest}/bin/aarch64-w64-mingw32-clang" ]; then
  exit 0
fi
mkdir -p "$(dirname "${dest}")"
work="$(mktemp -d "$(dirname "${dest}")/llvm-mingw.XXXXXX")"
trap 'rm -rf "${work}"' EXIT
curl -fsSL -o "${work}/archive.tar.xz" \
  "https://github.com/mstorsjo/llvm-mingw/releases/download/${version}/${name}.tar.xz"
echo "${sha256}  ${work}/archive.tar.xz" | sha256sum -c - >/dev/null
tar -xf "${work}/archive.tar.xz" -C "${work}"
# The rename makes the tool appear only when it is complete.
rm -rf "${dest}"
mv "${work}/${name}" "${dest}"
