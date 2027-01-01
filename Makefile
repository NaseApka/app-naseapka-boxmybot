# Checks and release builds (template-rust-desktop SPEC.md §Build a výstupy).
APP := boxmybot
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
TARGET_DIR := $(or $(CARGO_TARGET_DIR),target)
LINUX_TARGET := x86_64-unknown-linux-gnu
# Processors the Windows build is for: x86_64, aarch64 (SPEC.md §Windows na ARM).
WINDOWS_ARCHS := x86_64
WINDOWS_TARGET_x86_64 := x86_64-pc-windows-gnu
WINDOWS_TARGET_aarch64 := aarch64-pc-windows-gnullvm
DIST := dist
# More binaries in the package (SPEC.md §Další binárky): names without .exe.
EXTRA_BINS_LINUX := boxmybot-connect
EXTRA_BINS_WINDOWS := boxmybot-connect
# Windows installer (SPEC.md §Instalátor pro Windows): set to 1 to build it.
WINDOWS_INSTALLER := 1
# macOS on Apple Silicon (SPEC.md §macOS): set to 1 to let macos.yml build it.
MACOS := 1
MACOS_TARGET := aarch64-apple-darwin
# The oldest macOS the app runs on; an app may raise it.
MACOS_MIN := 15.0
EXTRA_BINS_MACOS := boxmybot-connect

# Requirements of the computer from [package.metadata.install] in Cargo.toml
# (SPEC.md §Instalační skripty) for the Windows installer; empty = not checked.
install_setting = $(shell sed -n '/^\[package\.metadata\.install\]/,/^\[/s/^$(1) *= *"\(.*\)"/\1/p' Cargo.toml)
nsis_define = $(if $(call install_setting,$(2)),'-D$(1)=$(call install_setting,$(2))')
NSIS_REQUIREMENTS := $(call nsis_define,MIN_BUILD,windows_min_build) $(call nsis_define,MIN_RAM_MB,min_memory_mb) $(call nsis_define,MIN_CPUS,min_cpus) $(call nsis_define,SUPPORT_CONTACT,support_contact)

# An interrupted build must not leave a truncated archive under the final
# name: it is written as .part, checked against the package directory and
# only then renamed (SPEC.md §Distribuční balíček).
archive_count = n=$$(find $(1) ! -type d | wc -l)
define archive_tar
cd $(DIST) && rm -f $(1).tar.xz $(1).tar.xz.part && tar -cf - $(1) | xz -T0 -6 > $(1).tar.xz.part \
	&& $(archive_count) && test "$$(tar -tJf $(1).tar.xz.part | grep -cv '/$$')" -eq "$$n" \
	&& mv $(1).tar.xz.part $(1).tar.xz
endef
define archive_zip
cd $(DIST) && rm -f $(1).zip $(1).zip.part && zip -qr $(1).zip.part $(1) && unzip -tqq $(1).zip.part \
	&& $(archive_count) && test "$$(zipinfo -1 $(1).zip.part | grep -cv '/$$')" -eq "$$n" \
	&& mv $(1).zip.part $(1).zip
endef

$(foreach arch,$(WINDOWS_ARCHS),$(if $(WINDOWS_TARGET_$(arch)),,$(error unknown processor in WINDOWS_ARCHS: $(arch))))

# The ARM linker is large and only some apps need it: installed on first use.
LLVM_MINGW := $(abspath $(TARGET_DIR))/llvm-mingw-$(shell sed -n 's/^version="\(.*\)"/\1/p' scripts/install_llvm_mingw.sh)
export PATH := $(PATH):$(LLVM_MINGW)/bin

.PHONY: site prototype update-locks check check-macos check-unsafe check-events fmt prebuilt dev windows-dev linux windows macos dist release-files install-scripts template-fixtures clean-dist check-size toolchain-x86_64 toolchain-aarch64

# `unsafe` may be allowed only in src/win32 and src/macos, a file or a directory
# (SPEC.md §Volání systému s `unsafe`).
check-unsafe:
	@if grep -rnE '(allow|warn|expect)\([^)]*unsafe_code' --include='*.rs' src tests scripts $(wildcard build.rs) \
		| grep -vE '^src/(win32|macos)(\.rs|/)'; then \
		echo "unsafe_code smí povolit jen src/win32 a src/macos" >&2; exit 1; fi

# Failures are reported only through src/events.rs (SPEC.md §Hlášení událostí);
# messages of the command line for the user stay in main.rs and src/bin.
check-events:
	@if grep -rnE '\b(eprint|eprintln|dbg)!' --include='*.rs' src | grep -vE '^src/(events|main)\.rs:|^src/bin/'; then \
		echo "chyby se hlásí jen přes src/events.rs, ne přes eprintln!" >&2; exit 1; fi

check: check-unsafe check-events $(addprefix toolchain-,$(WINDOWS_ARCHS))
	python3 scripts/check_i18n.py
	cargo fmt --all -- --check
	cargo clippy --all-targets --locked -- -D warnings
	cargo clippy --all-targets --all-features --locked -- -D warnings
	# Requirements of the computer from [package.metadata.install] in Cargo.toml
# (SPEC.md §Instalační skripty); an empty value is not checked.
	$(foreach arch,$(WINDOWS_ARCHS),cargo clippy --all-targets --all-features --locked --target $(WINDOWS_TARGET_$(arch)) -- -D warnings &&) true
	cargo test --all-features --locked
	python3 -B -m unittest discover -s tests -p 'test_*.py'

# Code for macOS checked on Linux (SPEC.md §Vývoj). The C code of ring is only
# pretended to be compiled, hence the separate target directory. How the app
# behaves shows only on a Mac.
check-macos: export CC_aarch64_apple_darwin := $(abspath scripts/stub_cc.sh)
check-macos: export AR_aarch64_apple_darwin := true
check-macos:
	rustup target add $(MACOS_TARGET)
	cargo clippy --all-targets --all-features --locked --target $(MACOS_TARGET) --target-dir $(TARGET_DIR)/check-macos -- -D warnings

toolchain-x86_64:

toolchain-aarch64:
	rustup target add $(WINDOWS_TARGET_aarch64)
	scripts/install_llvm_mingw.sh $(LLVM_MINGW)

fmt:
	cargo fmt --all

# What can be built only on Linux and belongs to a package for another platform
# (SPEC.md §Soubory sestavené na Linuxu); package/prepare.sh takes it from there.
prebuilt:
	rm -rf $(DIST)/prebuilt
	if [ -f package/prebuild.sh ]; then mkdir -p $(DIST)/prebuilt && sh package/prebuild.sh $(DIST)/prebuilt; fi

# Locks of the Alpine and MSYS2 packages with the current versions (spec
# features/app/distribution.md §Obnova zámků balíčků); before every release.
update-locks:
	sh package/vm/update_locks.sh $(TARGET_DIR)/vm-image/msys2

PKG_LINUX := $(APP)-$(VERSION)-x86_64-linux

# Cargo profile of the packages for users (Cargo.toml [profile.release]) and of
# the local builds (`make dev`, `make windows-dev`: [profile.fast], no LTO).
# The output directory of a profile is named after it.
build_linux = cargo build --profile $(1) --locked --target $(LINUX_TARGET)
build_windows = cargo build --profile $(1) --locked --target $(WINDOWS_TARGET_$(2))

# Local development and the local release candidate (SPEC.md §Build a výstupy):
# only the package directory, the same as `make linux` / `make windows` make,
# without archive and installer.
dev:
	$(call build_linux,fast) --features dev-start-delay
	$(call package,linux,$(PKG_LINUX),$(TARGET_DIR)/$(LINUX_TARGET)/fast,,$(EXTRA_BINS_LINUX),x86_64)
	# The test data of templates for the tester, as they are now.
	rm -rf $(DIST)/templates
	cp -r tests/fixtures/templates $(DIST)/templates

windows-dev: $(addprefix dev-windows-,$(WINDOWS_ARCHS))
	@:

dev-windows-%: toolchain-%
	$(call build_windows,fast,$*) --features dev-start-delay
	$(call package,windows,$(APP)-$(VERSION)-$*-windows,$(TARGET_DIR)/$(WINDOWS_TARGET_$*)/fast,.exe,$(EXTRA_BINS_WINDOWS),$*)

# Packages (SPEC.md §Distribuční balíček): binary + README + CHANGELOG + LICENSE +
# the app's own files from package/<platform>/, then the optional
# package/prepare.sh <platform> <dir> <processor> hook (e.g. downloads a bundled tool).
# Archives and the installer are built on GitHub by release.yml, not locally.
linux:
	$(call build_linux,release)
	$(call package,linux,$(PKG_LINUX),$(TARGET_DIR)/$(LINUX_TARGET)/release,,$(EXTRA_BINS_LINUX),x86_64)
	$(call archive_tar,$(PKG_LINUX))

windows: $(addprefix windows-,$(WINDOWS_ARCHS))

windows-%: PKG = $(APP)-$(VERSION)-$*-windows
windows-%: toolchain-%
	$(call build_windows,release,$*)
	$(call package,windows,$(PKG),$(TARGET_DIR)/$(WINDOWS_TARGET_$*)/release,.exe,$(EXTRA_BINS_WINDOWS),$*)
	$(call archive_zip,$(PKG))
ifeq ($(WINDOWS_INSTALLER),1)
	python3 scripts/make_icon.py assets/media/app.png $(DIST)/app.ico
	python3 scripts/install_texts.py nsis $(DIST)/install-lang.nsh
	makensis -V2 -WX $(NSIS_REQUIREMENTS) -DAPP_ID=$(APP) -DVERSION=$(VERSION) -DARCH=$* -DSRC=../$(DIST)/$(PKG) -DICON=../$(DIST)/app.ico \
		-DLANG_NSH=../$(DIST)/install-lang.nsh \
		-DOUTFILE=../$(DIST)/$(PKG)-setup.exe.part installer/windows.nsi
	mv $(DIST)/$(PKG)-setup.exe.part $(DIST)/$(PKG)-setup.exe
endif

# The name shown to the user (SPEC.md §Ikona appky); its only source is
# DISPLAY_NAME in src/lib.rs (APP_NAME is the technical id in this app).
DISPLAY_NAME := $(shell sed -n 's/^pub const DISPLAY_NAME: &str = "\(.*\)";$$/\1/p' src/lib.rs)
PKG_MACOS := $(APP)-$(VERSION)-aarch64-macos
MACOS_CONTENTS := $(DIST)/$(PKG_MACOS)/$(APP).app/Contents

# Only on a Mac (SPEC.md §macOS): needs the Apple SDK, codesign and hdiutil.
macos: export MACOSX_DEPLOYMENT_TARGET := $(MACOS_MIN)
macos:
	@if [ "$(MACOS)" != 1 ]; then echo "macOS je vypnutý: v Makefile nastav MACOS := 1" >&2; exit 1; fi
	@if [ "$$(uname -s)" != Darwin ]; then echo "make macos běží jen na macOS (na GitHubu macos.yml)" >&2; exit 1; fi
	cargo build --release --locked --target $(MACOS_TARGET)
	rm -rf $(DIST)/$(PKG_MACOS) $(DIST)/$(PKG_MACOS).dmg
	mkdir -p $(MACOS_CONTENTS)/MacOS $(MACOS_CONTENTS)/Resources
	cp $(foreach bin,$(APP) $(EXTRA_BINS_MACOS),$(TARGET_DIR)/$(MACOS_TARGET)/release/$(bin)) $(MACOS_CONTENTS)/MacOS/
	@if [ -z "$(DISPLAY_NAME)" ]; then echo "DISPLAY_NAME v src/lib.rs nejde přečíst" >&2; exit 1; fi
	sed -e 's/@VERSION@/$(VERSION)/g' -e 's/@MACOS_MIN@/$(MACOS_MIN)/g' -e 's|@DISPLAY_NAME@|$(DISPLAY_NAME)|g' installer/Info.plist > $(MACOS_CONTENTS)/Info.plist
	plutil -lint $(MACOS_CONTENTS)/Info.plist
	python3 scripts/make_icon.py assets/media/app.png $(MACOS_CONTENTS)/Resources/app.icns
	$(call package_docs,$(MACOS_CONTENTS)/Resources)
	$(call package_files,macos,$(MACOS_CONTENTS),aarch64)
	python3 scripts/sign_macos.py $(DIST)/$(PKG_MACOS)/$(APP).app installer/entitlements
	ln -s /Applications $(DIST)/$(PKG_MACOS)/Applications
	# hdiutil on CI runners fails now and then with "Resource busy"; retried.
	for i in 1 2 3 4 5; do hdiutil create -volname $(APP) -srcfolder $(DIST)/$(PKG_MACOS) -format UDZO -ov $(DIST)/$(PKG_MACOS).dmg && exit 0; echo "hdiutil failed, retry $$i" >&2; sleep 10; done; exit 1

# $(1) platform, $(2) package dir name, $(3) build dir, $(4) binary suffix,
# $(5) extra binaries, $(6) processor
define package
	rm -rf $(DIST)/$(2)
	mkdir -p $(DIST)/$(2)
	cp $(foreach bin,$(APP) $(5),$(3)/$(bin)$(4)) $(DIST)/$(2)/
	$(call package_docs,$(DIST)/$(2))
	$(call package_files,$(1),$(DIST)/$(2),$(6))
endef

# $(1) target dir
define package_docs
	cp README.md CHANGELOG.yaml LICENSE $(1)/
endef

# $(1) platform, $(2) target dir, $(3) processor; -P keeps links in frameworks.
define package_files
	if [ -d package/$(1) ]; then cp -RP package/$(1)/. $(2)/; fi
	if [ -d package/$(1)-$(3) ]; then cp -RP package/$(1)-$(3)/. $(2)/; fi
	if [ -f package/prepare.sh ]; then sh package/prepare.sh $(1) $(2) $(3); fi
endef

dist: linux windows

# Other files of a release, e.g. sources (SPEC.md §Automatická aktualizace):
# package/release-files.sh <dir> <version> writes them into $(DIST)/release-files/.
# Public web of the app (spec features/app/website.md), also without publishing.
site:
	python3 -B scripts/build_site.py $(DIST)/site

release-files:
	rm -rf $(DIST)/release-files
	mkdir -p $(DIST)/release-files
	if [ -f package/release-files.sh ]; then sh package/release-files.sh $(DIST)/release-files $(VERSION); fi

# install.sh and install.ps1 of this app (SPEC.md §Instalační skripty).
install-scripts:
	python3 scripts/release.py scripts $(DIST)/install

# Zips of project templates for testing: the fixtures of the tests and a copy
# for the UX tester in dist/templates (spec features/templates/templates.md).
template-fixtures:
	python3 scripts/make_template_fixtures.py tests/fixtures/templates
	rm -rf $(DIST)/templates
	cp -r tests/fixtures/templates $(DIST)/templates

# Growth of the packages against the last release, before tagging it (spec
# features/app/distribution.md §Velikost balíčků).
check-size:
	python3 -B scripts/check_package_size.py check $(DIST)

clean-dist:
	rm -rf $(DIST)

# Linux in the virtual machine to be tried on Windows by a person
# (spec/runtime.md §Co ověřit prototypem jako první). Not a part of `dist`.
PROTOTYPE := $(APP)-prototype
prototype: prebuilt
	cargo build --release --locked --features vm --bin $(PROTOTYPE) --target $(WINDOWS_TARGET_x86_64)
	rm -rf $(DIST)/$(PROTOTYPE) && mkdir -p $(DIST)/$(PROTOTYPE)
	sh package/prepare.sh windows $(DIST)/$(PROTOTYPE) x86_64
	cp $(TARGET_DIR)/$(WINDOWS_TARGET_x86_64)/release/$(PROTOTYPE).exe $(DIST)/$(PROTOTYPE)/
	cd $(DIST) && rm -f $(PROTOTYPE).zip && zip -qr $(PROTOTYPE).zip $(PROTOTYPE)
