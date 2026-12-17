#!/bin/sh
# Stands in for the C compiler of macOS in `make check-macos` (SPEC.md §Vývoj):
# creates empty outputs, because clippy never links them. Never for a build.
while [ $# -gt 0 ]; do
    if [ "$1" = -o ]; then : > "$2"; fi
    shift
done
