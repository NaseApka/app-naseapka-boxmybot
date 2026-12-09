#!/usr/bin/env bash
# Spouští se v kořeni appky POTÉ, co byla kostra zkopírována z template-rust-desktop.
# Použití: ./init.sh <app-id> [verze-šablony]
set -euo pipefail

APP_ID="${1:?použití: init.sh <app-id> [verze-šablony]}"
# Verzi šablony nese jen hlavička SPEC.md šablony (architecture.md §Šablona a
# závislosti appek); předá ji ten, kdo appku zakládá — cml ji čte odtud.
TEMPLATE_VERSION="${2:?chybí verze šablony — předává ji cml z hlavičky SPEC.md šablony}"
# Library crate name: Rust identifiers cannot contain hyphens.
CRATE_NAME="${APP_ID//-/_}"

grep -rl "app_skeleton\|__APP_ID__" \
    --include="*.rs" --include="*.toml" --include="*.md" --include="Makefile" --include="Cargo.lock" . \
    | xargs sed -i "s/app_skeleton/${CRATE_NAME}/g; s/__APP_ID__/${APP_ID}/g"

# template.yaml of the app: the template's own `kind` (if any) plus where the
# app came from — one file, read by cml and Houston.
cat >> template.yaml <<YAML
template: template-rust-desktop
version: ${TEMPLATE_VERSION}
app_id: ${APP_ID}
YAML

# Cargo.lock ships with the skeleton (package name rewritten above): init.sh
# runs on the host, which has no Rust toolchain — only aibox-rust has one.

echo "Hotovo: appka '${APP_ID}' inicializována ze šablony template-rust-desktop (${TEMPLATE_VERSION})."
