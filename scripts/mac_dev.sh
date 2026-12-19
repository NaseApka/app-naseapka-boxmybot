#!/bin/sh
# mac_dev.sh: builds and installs the app on a Mac for trying it out (spec
# macos.md §Co ověřit prototypem). Needs the sources with dist/prebuilt/vm-aarch64
# built on Linux (`make prebuilt`). Installs what is missing: the command line
# tools of Xcode must be there already (`xcode-select --install`), Rust is
# installed by rustup into the home folder. Ends with the app in
# ~/Applications, started.
#
# `mac_dev.sh test` runs the tests instead, the tests of Linux too: on a Mac the
# virtual machine runs in the process that starts it, so the test programs are
# signed for virtualization first. Two at a time: each starts its own Linux.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
[ "$(uname -s)" = Darwin ] || { echo "only on a Mac" >&2; exit 1; }
[ "$(uname -m)" = arm64 ] || { echo "only on a Mac with an Apple processor" >&2; exit 1; }
xcode-select -p >/dev/null 2>&1 || { echo "run first: xcode-select --install" >&2; exit 1; }
[ -d dist/prebuilt/vm-aarch64 ] || { echo "dist/prebuilt/vm-aarch64 is missing: make prebuilt on Linux" >&2; exit 1; }
if ! command -v cargo >/dev/null 2>&1; then
    [ -x "$HOME/.cargo/bin/cargo" ] ||
        curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable
    PATH=$HOME/.cargo/bin:$PATH
fi
rustup target add aarch64-apple-darwin >/dev/null
if [ "${1:-}" = test ]; then
    cargo test --all-features --locked
    linux=$(cargo test --all-features --locked --test linux --no-run 2>&1 |
        sed -n 's/.*Executable tests\/linux.rs (\(.*\))$/\1/p')
    for program in target/debug/boxmybot "$linux"; do
        codesign --force --sign - --entitlements installer/entitlements/boxmybot.plist "$program"
    done
    BOXMYBOT_VM=$root/dist/prebuilt/vm-aarch64 "$linux" --test-threads=2
    exit
fi
make macos MACOS=1
app=dist/boxmybot-$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)-aarch64-macos/boxmybot.app
pkill -x boxmybot 2>/dev/null || true
mkdir -p "$HOME/Applications"
rm -rf "$HOME/Applications/boxmybot.app"
ditto "$app" "$HOME/Applications/boxmybot.app"
open "$HOME/Applications/boxmybot.app"
echo "Installed: $HOME/Applications/boxmybot.app"
