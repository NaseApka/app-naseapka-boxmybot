#!/bin/sh
# ci_prebuilt.sh <linux|windows|macos> [alone]: files only Linux can build for one
# platform's packages, for release.yml and macos.yml (SPEC.md §Soubory
# sestavené na Linuxu). Writes built=0|1 and parts=0|1 to $GITHUB_OUTPUT.
#
# An app's package/prebuild.sh that knows --parts builds only the parts of
# the platform (--platform). Without --parts everything is built for linux
# and nothing for the other platforms, which then take linux's files; with
# `alone` (macos.yml, no other platform job) everything is built for any.
set -eu
platform=$1
alone=${2:-}
out=${GITHUB_OUTPUT:-/dev/stdout}
built=0
parts=0
rm -rf dist/prebuilt
if [ -f package/prebuild.sh ]; then
    # Only a script that mentions the option is asked: an older one takes its
    # first argument as the output directory.
    if grep -q -- '--parts' package/prebuild.sh; then
        parts=1
        # The list is taken first and its exit status checked: in a pipe
        # a failing --parts would only look like "nothing for this platform"
        # and the package would ship without its parts.
        list=$(sh package/prebuild.sh --parts) || {
            echo "ci_prebuilt: package/prebuild.sh --parts failed" >&2
            exit 1
        }
        if printf '%s\n' "$list" | awk -F: -v p="$platform" '
            { n = split($2, w, " "); for (i = 1; i <= n; i++) if (w[i] == p) found = 1 }
            END { exit !found }'; then
            mkdir -p dist/prebuilt
            sh package/prebuild.sh --platform "$platform" dist/prebuilt
            built=1
        fi
    elif [ "$platform" = linux ] || [ "$alone" = alone ]; then
        make prebuilt
        built=1
    fi
fi
echo "built=$built" >> "$out"
echo "parts=$parts" >> "$out"
