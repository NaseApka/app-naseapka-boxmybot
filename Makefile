# Checks and release builds (template-rust-desktop SPEC.md §Build a výstupy).
APP := naseapka-mcp-buddy
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
TARGET_DIR := $(or $(CARGO_TARGET_DIR),target)
LINUX_TARGET := x86_64-unknown-linux-gnu
# Processors the Windows build is for: x86_64, aarch64 (SPEC.md §Windows na ARM).
WINDOWS_ARCHS := x86_64
WINDOWS_TARGET_x86_64 := x86_64-pc-windows-gnu
WINDOWS_TARGET_aarch64 := aarch64-pc-windows-gnullvm
DIST := dist
# More binaries in the package (SPEC.md §Další binárky): names without .exe.
EXTRA_BINS_LINUX :=
EXTRA_BINS_WINDOWS := naseapka-mcp-buddy-connect
# Windows installer (SPEC.md §Instalátor pro Windows): set to 1 to build it.
WINDOWS_INSTALLER := 1

$(foreach arch,$(WINDOWS_ARCHS),$(if $(WINDOWS_TARGET_$(arch)),,$(error unknown processor in WINDOWS_ARCHS: $(arch))))

# The ARM linker is large and only some apps need it: installed on first use.
LLVM_MINGW := $(abspath $(TARGET_DIR))/llvm-mingw-$(shell sed -n 's/^version="\(.*\)"/\1/p' scripts/install_llvm_mingw.sh)
export PATH := $(PATH):$(LLVM_MINGW)/bin

.PHONY: prototype check check-unsafe fmt linux windows dist clean-dist toolchain-x86_64 toolchain-aarch64

# `unsafe` may be allowed only in src/win32.rs or src/win32/ (SPEC.md §Volání
# Windows API).
check-unsafe:
	@if grep -rnE '(allow|warn|expect)\([^)]*unsafe_code' --include='*.rs' src tests $(wildcard build.rs) \
		| grep -vE '^src/win32(\.rs|/)'; then \
		echo "unsafe_code smí povolit jen src/win32" >&2; exit 1; fi

check: check-unsafe $(addprefix toolchain-,$(WINDOWS_ARCHS))
	python3 scripts/check_i18n.py
	cargo fmt --all -- --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo clippy --all-targets --all-features --locked -- -D warnings
	$(foreach arch,$(WINDOWS_ARCHS),cargo clippy --all-targets --all-features --locked --target $(WINDOWS_TARGET_$(arch)) -- -D warnings &&) true
	cargo test --all-features --locked

toolchain-x86_64:

toolchain-aarch64:
	scripts/install_llvm_mingw.sh $(LLVM_MINGW)

fmt:
	cargo fmt --all

PKG_LINUX := $(APP)-$(VERSION)-x86_64-linux

# Packages (SPEC.md §Distribuční balíček): binary + README + CHANGELOG + LICENSE +
# the app's own files from package/<platform>/, then the optional
# package/prepare.sh <platform> <dir> <processor> hook (e.g. downloads a bundled tool).
linux:
	cargo build --release --locked --target $(LINUX_TARGET)
	$(call package,linux,$(PKG_LINUX),$(TARGET_DIR)/$(LINUX_TARGET)/release,,$(EXTRA_BINS_LINUX),x86_64)
	cd $(DIST) && rm -f $(PKG_LINUX).tar.gz && tar -czf $(PKG_LINUX).tar.gz $(PKG_LINUX)

windows: $(addprefix windows-,$(WINDOWS_ARCHS))

windows-%: PKG = $(APP)-$(VERSION)-$*-windows
windows-%: toolchain-%
	cargo build --release --locked --target $(WINDOWS_TARGET_$*)
	$(call package,windows,$(PKG),$(TARGET_DIR)/$(WINDOWS_TARGET_$*)/release,.exe,$(EXTRA_BINS_WINDOWS),$*)
	cd $(DIST) && rm -f $(PKG).zip && zip -qr $(PKG).zip $(PKG)
ifeq ($(WINDOWS_INSTALLER),1)
	makensis -V2 -WX -DAPP_ID=$(APP) -DVERSION=$(VERSION) -DARCH=$* -DSRC=../$(DIST)/$(PKG) \
		-DOUTFILE=../$(DIST)/$(PKG)-setup.exe installer/windows.nsi
	cd $(DIST) && sha256sum $(PKG)-setup.exe > $(PKG)-setup.exe.sha256
endif

# $(1) platform, $(2) package dir name, $(3) build dir, $(4) binary suffix,
# $(5) extra binaries, $(6) processor
define package
	rm -rf $(DIST)/$(2)
	mkdir -p $(DIST)/$(2)
	cp $(foreach bin,$(APP) $(5),$(3)/$(bin)$(4)) $(DIST)/$(2)/
	cp README.md CHANGELOG.yaml LICENSE $(DIST)/$(2)/
	if [ -d package/$(1) ]; then cp -r package/$(1)/. $(DIST)/$(2)/; fi
	if [ -d package/$(1)-$(6) ]; then cp -r package/$(1)-$(6)/. $(DIST)/$(2)/; fi
	if [ -f package/prepare.sh ]; then sh package/prepare.sh $(1) $(DIST)/$(2) $(6); fi
endef

dist: linux windows

clean-dist:
	rm -rf $(DIST)

# Linux in the virtual machine to be tried on Windows by a person
# (spec/runtime.md §Co ověřit prototypem jako první). Not a part of `dist`.
PROTOTYPE := $(APP)-prototype
VM_WORK := $(TARGET_DIR)/vm-image
# rappct names system libraries with a capital letter; mingw on Linux has
# them in lower case only.
prototype: export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = -L native=$(abspath package/vm/mingw-case)
prototype:
	cargo build --release --locked --features vm --bin $(PROTOTYPE) --target $(WINDOWS_TARGET_x86_64)
	rm -rf $(DIST)/$(PROTOTYPE) && mkdir -p $(DIST)/$(PROTOTYPE)/vm
	package/vm/build.sh $(VM_WORK) $(DIST)/$(PROTOTYPE)/vm
	package/vm/qemu-windows.sh $(VM_WORK) $(DIST)/$(PROTOTYPE)/vm/qemu
	cp $(TARGET_DIR)/$(WINDOWS_TARGET_x86_64)/release/$(PROTOTYPE).exe $(DIST)/$(PROTOTYPE)/
	cd $(DIST) && rm -f $(PROTOTYPE).zip && zip -qr $(PROTOTYPE).zip $(PROTOTYPE)
