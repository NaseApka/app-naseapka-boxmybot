# Checks and release builds (template-rust-desktop SPEC.md §Build a výstupy).
APP := naseapka-mcp-buddy
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
TARGET_DIR := $(or $(CARGO_TARGET_DIR),target)
LINUX_TARGET := x86_64-unknown-linux-gnu
WINDOWS_TARGET := x86_64-pc-windows-gnu
DIST := dist

.PHONY: check fmt linux windows dist clean-dist

check:
	cargo fmt --all -- --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo test --locked

fmt:
	cargo fmt --all

PKG_LINUX := $(APP)-$(VERSION)-x86_64-linux
PKG_WINDOWS := $(APP)-$(VERSION)-x86_64-windows

# Packages (SPEC.md §Distribuční balíček): binary + README + CHANGELOG +
# the app's own files from package/<platform>/, then the optional
# package/prepare.sh <platform> <dir> hook (e.g. downloads a bundled tool).
linux:
	cargo build --release --locked --target $(LINUX_TARGET)
	$(call package,linux,$(PKG_LINUX),$(TARGET_DIR)/$(LINUX_TARGET)/release/$(APP),$(APP))
	cd $(DIST) && rm -f $(PKG_LINUX).tar.gz && tar -czf $(PKG_LINUX).tar.gz $(PKG_LINUX)

windows:
	cargo build --release --locked --target $(WINDOWS_TARGET)
	$(call package,windows,$(PKG_WINDOWS),$(TARGET_DIR)/$(WINDOWS_TARGET)/release/$(APP).exe,$(APP).exe)
	cd $(DIST) && rm -f $(PKG_WINDOWS).zip && zip -qr $(PKG_WINDOWS).zip $(PKG_WINDOWS)

# $(1) platform, $(2) package dir name, $(3) built binary, $(4) name in package
define package
	rm -rf $(DIST)/$(2)
	mkdir -p $(DIST)/$(2)
	cp $(3) $(DIST)/$(2)/$(4)
	cp README.md CHANGELOG.yaml $(DIST)/$(2)/
	if [ -d package/$(1) ]; then cp -r package/$(1)/. $(DIST)/$(2)/; fi
	if [ -f package/prepare.sh ]; then sh package/prepare.sh $(1) $(DIST)/$(2); fi
endef

dist: linux windows

clean-dist:
	rm -rf $(DIST)
