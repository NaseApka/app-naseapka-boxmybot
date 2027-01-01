#!/bin/sh
# Install script of @APP@ for Linux and macOS (template-rust-desktop SPEC.md
# §Instalační skripty), made by `scripts/release.py scripts`. Usage:
#   curl -fsSL <address>/install.sh | sh
#   curl -fsSL <address>/install.sh | sh -s -- --force <switches of the app>
# Installs without administrator rights into ~/.local/lib/@APP@ (Linux) or
# ~/Applications/@APP@.app (macOS), after checking the signature of the
# release and the checksum of the package. Starts the app at the end.
set -eu

APP='@APP@'
UPDATE_URL='@UPDATE_URL@'
MIN_MEMORY_MB='@MIN_MEMORY_MB@'
MIN_CPUS='@MIN_CPUS@'
LINUX_DISTRO='@LINUX_DISTRO@'
LINUX_MIN_VERSION='@LINUX_MIN_VERSION@'
LINUX_VERIFIED_OS='@LINUX_VERIFIED_OS@'
MACOS_MIN='@MACOS_MIN@'
SWITCHES='@SWITCHES@'
KEYS='@KEYS@'
LANGUAGES='@LANGUAGES@'

# Language of the texts (SPEC.md §Jazyk instalace): the system's, or the
# first language of the app.
LANG_CODE=${LC_ALL:-${LC_MESSAGES:-${LANG:-}}}
if [ -z "$LANG_CODE" ] && [ "$(uname -s)" = Darwin ]; then
    LANG_CODE=$(defaults read -g AppleLanguages 2>/dev/null | sed -n 's/^[^a-zA-Z]*\([a-zA-Z-]*\).*/\1/p' | sed -n 1p) || LANG_CODE=""
fi
LANG_CODE=${LANG_CODE%%[_.@]*}
case " $LANGUAGES " in
    *" $LANG_CODE "*) ;;
    *" ${LANG_CODE%%-*} "*) LANG_CODE=${LANG_CODE%%-*} ;;
    *) LANG_CODE=${LANGUAGES%% *} ;;
esac
# The text <key> from locales/*/install.ftl; variables as <name>=<value>.
t() {
    key=$1
    shift
    for assignment in "$@"; do
        eval "v_${assignment%%=*}=\${assignment#*=}"
    done
    case "$LANG_CODE:$key" in
@TEXTS@
        *) printf '%s' "$key" ;;
    esac
}

say() { printf '%s\n' "$*" >&2; }
# Cancelled by the user or a wrong switch: nothing to record.
die() { DONE=1; say "$(t install-failed app="$APP" reason="$*")"; exit 1; }

# Record of a failure for the app (SPEC.md §Záznam o selhání instalace). Never
# a path, an address or the text of an error: the app only takes known values.
case "$(uname -s)" in
    Darwin) CACHE="$HOME/Library/Caches/cz.naseapka.$APP" ;;
    *)
        # Like the app, ignores a relative XDG_CACHE_HOME.
        case "${XDG_CACHE_HOME:-}" in
            /*) CACHE="$XDG_CACHE_HOME/$APP" ;;
            *) CACHE="$HOME/.cache/$APP" ;;
        esac
        ;;
esac
STEP=check-computer
DONE=0
version="" # of the app; known only from the verified release.json
record() { # <code> [<error number>]
    DONE=1
    (
        mkdir -p "$CACHE"
        {
            echo "time=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
            [ -z "$version" ] || echo "version=$version"
            echo "source=script"
            echo "step=$STEP"
            echo "code=$1"
            [ -z "${2:-}" ] || echo "error=$2"
        } >"$CACHE/install-failure.txt"
    ) 2>/dev/null || true
}
fail() { # <code> <message> [<error number>]
    record "$1" "${3:-}"
    say "$(t install-failed-at app="$APP" reason="$2" step="$STEP" code="$1")"
    exit 1
}

TMP=""
finish() {
    status=$?
    [ -z "$TMP" ] || rm -rf "$TMP"
    # A command that ended the script through `set -e`; over 128 = interrupted.
    if [ "$status" != 0 ] && [ "$status" -le 128 ] && [ "$DONE" = 0 ]; then
        record unexpected "$status"
        say "$(t install-failed-unexpected app="$APP" step="$STEP")"
    fi
}
trap finish EXIT

FORCE=0
FIRST_RUN=""
for arg in "$@"; do
    case "$arg" in
        --force) FORCE=1 ;;
        --*)
            known=0
            for switch in $SWITCHES; do
                [ "--$switch" = "$arg" ] && known=1
            done
            [ "$known" = 1 ] || die "$(t install-unknown-switch switch="$arg")"
            FIRST_RUN="$FIRST_RUN $arg"
            ;;
        *) die "$(t install-unknown-argument argument="$arg")" ;;
    esac
done

# 0 when version $1 >= $2 (numbers separated by dots).
at_least() {
    awk -v a="$1" -v b="$2" 'BEGIN {
        n = split(a, x, "."); m = split(b, y, ".")
        for (i = 1; i <= (n > m ? n : m); i++) {
            if (x[i] + 0 > y[i] + 0) exit 0
            if (x[i] + 0 < y[i] + 0) exit 1
        }
        exit 0
    }'
}

UNMET=""
unmet() {
    UNMET="$UNMET
  - $*"
}

ARCH=$(uname -m)
case "$(uname -s)" in
    Linux)
        [ "$ARCH" = x86_64 ] || fail unsupported-processor "$(t install-linux-processor processor="$ARCH")"
        SYSTEM=linux
        SUFFIX=.tar.xz
        os=$(. /etc/os-release 2>/dev/null && printf '%s %s' "${ID:-?}" "${VERSION_ID:-0}") || os="? 0"
        if [ -n "$LINUX_DISTRO" ]; then
            if [ "${os% *}" != "$LINUX_DISTRO" ] || ! at_least "${os#* }" "$LINUX_MIN_VERSION"; then
                unmet "$(t install-unmet-linux required="$LINUX_DISTRO $LINUX_MIN_VERSION" found="$os")"
            fi
        fi
        # Not a requirement: only a warning, never a question.
        if [ -n "$LINUX_VERIFIED_OS" ] && [ "$os" != "$LINUX_VERIFIED_OS" ]; then
            say "$(t install-unverified-linux app="$APP" verified="$LINUX_VERIFIED_OS" found="$os")"
        fi
        # The system reports a little less memory than is installed.
        memory=$(awk '/^MemTotal:/ { print int($2 / 1024) }' /proc/meminfo)
        cpus=$(getconf _NPROCESSORS_ONLN)
        ;;
    Darwin)
        [ "$ARCH" = arm64 ] || fail unsupported-processor "$(t install-mac-intel app="$APP")"
        ARCH=aarch64
        SYSTEM=macos
        SUFFIX=.dmg
        macos_version=$(sw_vers -productVersion)
        at_least "$macos_version" "$MACOS_MIN" || fail unsupported-system "$(t install-macos-old required="$MACOS_MIN" found="$macos_version")"
        memory=$(($(sysctl -n hw.memsize) / 1048576))
        cpus=$(sysctl -n hw.ncpu)
        ;;
    *) fail unsupported-system "$(t install-unsupported-system system="$(uname -s)")" ;;
esac
if [ -n "$MIN_MEMORY_MB" ] && [ "$memory" -lt "$MIN_MEMORY_MB" ]; then
    unmet "$(t install-unmet-memory required="$MIN_MEMORY_MB" found="$memory")"
fi
if [ -n "$MIN_CPUS" ] && [ "$cpus" -lt "$MIN_CPUS" ]; then
    unmet "$(t install-unmet-cpus required="$MIN_CPUS" found="$cpus")"
fi
if [ -n "$UNMET" ]; then
    say "$(t install-unmet-title app="$APP")$UNMET"
    say "$(t install-unmet-risk)"
    if [ "$FORCE" = 0 ]; then
        # Under `curl | sh` the script is the standard input: ask the terminal.
        answer=""
        if { printf '%s ' "$(t install-ask-terminal)" >/dev/tty; } 2>/dev/null; then
            read -r answer </dev/tty || answer=""
        else
            fail unmet-requirements "$(t install-unmet-no-terminal switch=--force)"
        fi
        answer=$(printf '%s' "$answer" | tr '[:upper:]' '[:lower:]')
        case " $(t install-yes-answers) y yes " in
            *" ${answer:-none} "*) ;;
            *) die "$(t install-cancelled)" ;;
        esac
    fi
fi

tools="openssl tar awk sed"
[ "$SYSTEM" = linux ] && tools="$tools xz"
for tool in $tools; do
    command -v "$tool" >/dev/null 2>&1 || fail missing-tool "$(t install-missing-tool tool="$tool")"
done
fetch() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --proto '=https' --tlsv1.2 -o "$2" "$1" || fail download-failed "$(t install-download-failed address="$1")" $?
    elif command -v wget >/dev/null 2>&1; then
        wget -q --https-only -O "$2" "$1" || fail download-failed "$(t install-download-failed address="$1")" $?
    else
        fail missing-tool "$(t install-missing-download-tool)"
    fi
}

STEP=download-description
TMP=$(mktemp -d)
fetch "$UPDATE_URL/release.json" "$TMP/release.json"
fetch "$UPDATE_URL/release.json.sig" "$TMP/release.json.sig"
STEP=verify-description
printf '%s\n' "$KEYS" | awk -v dir="$TMP" '/BEGIN PUBLIC KEY/ { n++ } n { print > (dir "/key" n ".pem") }'
signed=0
for key in "$TMP"/key*.pem; do
    if openssl dgst -sha256 -verify "$key" -signature "$TMP/release.json.sig" "$TMP/release.json" >/dev/null 2>&1; then
        signed=1
    fi
done
[ "$signed" = 1 ] || fail bad-signature "$(t install-bad-signature)"

# release.json has one package per line (scripts/release.py).
top() { sed -n "s/^  \"$1\": \"\(.*\)\",\$/\1/p" "$TMP/release.json"; }
[ "$(top app)" = "$APP" ] || fail wrong-app "$(t install-wrong-app)"
version=$(top version)
name="$APP-$version-$ARCH-$SYSTEM$SUFFIX"
line=$(grep -F "\"name\": \"$name\"" "$TMP/release.json") || fail no-package "$(t install-no-package version="$version" package="$name")"
field() { printf '%s\n' "$line" | sed -n "s/.*\"$1\": \"\{0,1\}\([^\",}]*\).*/\1/p"; }
path=$(field path)
# <version>/<name>, or just <name> on GitHub Releases (SPEC.md §Cesty vydání).
[ "$path" = "$version/$name" ] || [ "$path" = "$name" ] || fail bad-path "$(t install-bad-path path="$path")"
say "$(t install-downloading app="$APP" version="$version")"
STEP=download-package
fetch "$UPDATE_URL/$path" "$TMP/$name"
STEP=verify-package
size=$(wc -c <"$TMP/$name" | tr -d ' ')
[ "$size" = "$(field size)" ] || fail bad-size "$(t install-bad-size)"
if command -v sha256sum >/dev/null 2>&1; then
    sum=$(sha256sum "$TMP/$name" | cut -d ' ' -f 1)
else
    sum=$(shasum -a 256 "$TMP/$name" | cut -d ' ' -f 1)
fi
[ "$sum" = "$(field sha256)" ] || fail bad-checksum "$(t install-bad-checksum)"

if [ "$SYSTEM" = linux ]; then
    dest="$HOME/.local/lib/$APP"
    exe="$dest/$APP"
else
    dest="$HOME/Applications/$APP.app"
    exe="$dest/Contents/MacOS/$APP"
fi
STEP=stop-app
# A running app would keep the old version: ask it to quit. The user
# confirms its running work first (--confirm). 10 = it ran and has ended,
# 11 = the user kept it running (cli.rs QUIT_STOPPED, QUIT_CANCELLED).
if [ -x "$exe" ]; then
    quit=0
    "$exe" --quit --confirm || quit=$?
    case "$quit" in
        0 | 10) ;;
        11)
            DONE=1
            say "$(t installer-kept-previous app="$APP")"
            exit 1
            ;;
        *) fail app-running "$(t install-app-running app="$APP")" "$quit" ;;
    esac
fi
STEP=unpack
mkdir -p "$(dirname "$dest")"
rm -rf "$dest.new"
if [ "$SYSTEM" = linux ]; then
    mkdir "$dest.new"
    tar -xf "$TMP/$name" -C "$dest.new" --strip-components=1 --no-same-owner || fail unpack-failed "$(t install-unpack-failed)" $?
else
    mkdir "$TMP/mnt"
    hdiutil attach -nobrowse -readonly -quiet -mountpoint "$TMP/mnt" "$TMP/$name" || fail attach-failed "$(t install-attach-failed)" $?
    copied=0
    cp -R "$TMP/mnt/$APP.app" "$dest.new" && copied=1
    hdiutil detach -quiet "$TMP/mnt" || true
    [ "$copied" = 1 ] || fail copy-failed "$(t install-copy-failed)"
fi
[ -x "$dest.new/${exe#"$dest/"}" ] || fail program-missing "$(t install-program-missing app="$APP")"
STEP=replace
# The new binary swaps the directories in one step, so an interruption
# leaves a complete version in place (SPEC.md §Přerušená výměna); the
# previous one ends up in "$dest.new".
"$dest.new/${exe#"$dest/"}" --swap-installation || fail replace-failed "$(t install-replace-failed path="$dest")" $?
rm -rf "$dest.new" "$dest.old"

STEP=register
if [ "$SYSTEM" = linux ]; then
    "$exe" --register || fail register-failed "$(t install-register-failed)" $?
    # shellcheck disable=SC2086 # the switches are separate words
    nohup "$exe" $FIRST_RUN >/dev/null 2>&1 &
    say "$(t install-done-linux app="$APP" version="$version")"
else
    STEP=start
    # shellcheck disable=SC2086
    open "$dest" --args $FIRST_RUN
    say "$(t install-done-macos app="$APP" version="$version")"
fi
