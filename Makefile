# tcscrc: every CRC, in Rust, for C and C++, and for Python.
#
# Run every recipe under bash with pipefail, so that a failing stage of a
# pipeline fails the recipe.
SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c

RM      := rm -f
RMDIR   := rm -rf

# The version, from the workspace's Cargo.toml, which every crate here,
# the Python distribution and the packages take.
VERSION := $(shell sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml)
# The C ABI's version, which is not the package's: a whole number in
# tcscrc-c/abi-version, from which tcscrc-c/build.rs sets the shared
# library's soname, so that the soname and the installed names cannot
# disagree. See build.rs for when it moves.
ABI     := $(strip $(file < tcscrc-c/abi-version))
SONAME  := libtcscrc-c.so.$(ABI)

# Where `make install-files` puts everything: /opt/tcs, the tree the TCS
# packages share under FHS 3.0's /opt/<package>. DESTDIR stages the
# install for packaging; a developer installing somewhere of their own
# sets PREFIX, such as PREFIX=$HOME.
PREFIX  ?= /opt/tcs
DESTDIR ?=
# Whether install-files also writes the hooks outside $(PREFIX) that make
# an installed /opt/tcs usable without being told where it is: the
# loader's directory in /etc/ld.so.conf.d, PKG_CONFIG_PATH in
# /etc/profile.d, and Python's path in a .pth file. Off unless asked for;
# `make stage` asks, the packages being where these belong.
HOOKS   ?= 0
# Whether install-files strips what it installs.
STRIP   ?= 1
# tcs-helpers, the packaging scripts the TCS projects share: a checkout of
# https://github.com/vomlehn/tcs-helpers, beside this one unless
# TCS_HELPERS names another, used where it is rather than installed.
TCS_HELPERS ?= $(abspath $(CURDIR)/../tcs-helpers)
TCS_HELPERS_REQUIRED := 0.15.0

# Where cargo puts its release build: under target, or under
# CARGO_TARGET_DIR where that is set, as portable-packages sets it for its
# container's build, so that what is installed is what was just built.
RELEASE_DIR := $(or $(CARGO_TARGET_DIR),target)/release

INCDIR  := $(DESTDIR)$(PREFIX)/include
LIBDIR  := $(DESTDIR)$(PREFIX)/lib
PCDIR   := $(LIBDIR)/pkgconfig
DOCDIR  := $(DESTDIR)$(PREFIX)/share/doc/tcscrc
EXDIR   := $(DESTDIR)$(PREFIX)/share/examples/tcscrc
LDCONF  := $(DESTDIR)/etc/ld.so.conf.d/tcscrc.conf
PROFILE := $(DESTDIR)/etc/profile.d/tcscrc.sh
PTH     := $(DESTDIR)/usr/lib/python3/dist-packages/tcscrc.pth
# Where install-files puts the Python 3 package: the same directory for
# every Python 3, so that its path names no minor version to go stale.
PYDIR   ?= $(PREFIX)/lib/python3/site-packages
PACKAGES := tcscrc
DOCS     := README.md LICENSE-APACHE LICENSE-MIT CHANGELOG.md \
	docs/tcscrc.html docs/tcscrc-design.html docs/catalogue.html
EXAMPLES := tcscrc-c/examples/check.c tcscrc-c/examples/check.cpp
ifeq ($(HOOKS),1)
ifneq ($(PREFIX),/opt/tcs)
$(error HOOKS=1 installs files that name /opt/tcs; give PREFIX=/opt/tcs \
	or leave HOOKS unset)
endif
endif

PYTHON := python3
RUFF   := ruff
MYPY   := mypy
# The Python package's directory, and the extension module built into it
# in place, as maturin builds it into a wheel: a shared library is .so to
# Python on Linux.
PYPKG   := tcscrc-python/python
NATIVE  := $(PYPKG)/tcscrc/_native.abi3.so
# A target with no standard library, which make check builds the crate
# for, to show it needs none.
NO_STD_TARGET := thumbv7em-none-eabihf
# Where maturin puts the wheels and the sdist PyPI would have.
DIST    := dist

.PHONY: all
all: build		## Build everything (default target)

# Every entry is the `##` comment on the target's own rule, so the list
# cannot drift from the targets there are.
.PHONY: help
help:			## Show this help
	@grep -hE '^[a-zA-Z_-]+:.*## ' $(MAKEFILE_LIST) \
		| sed 's/:.*## /|/' \
		| awk -F'|' '{printf "  make %-18s - %s\n", $$1, $$2}'

.PHONY: build
build:			## Build the crates and the Python module
	cargo build --workspace
	$(MAKE) --no-print-directory $(NATIVE)

# Built by cargo, as maturin builds it for the wheels, and copied where
# Python looks for it.
$(NATIVE): $(wildcard tcscrc-python/src/*.rs tcscrc/src/*.rs) \
	tcscrc-python/Cargo.toml
	cargo build --release -p tcscrc-python
	cp $(RELEASE_DIR)/lib_native.so $@

# The catalogue, generated from Greg Cook's catalogue's page of every
# algorithm, saved as PAGE: see tools/gen-catalogue. Not part of the
# build: the generated files are committed, and are remade only when the
# catalogue changes.
.PHONY: catalogue
catalogue:		## Regenerate the catalogue from PAGE=<all.htm>
	@[ -n "$(PAGE)" ] || { echo "give PAGE=, the catalogue's all.htm" \
		"saved from https://reveng.sourceforge.io/crc-catalogue/" >&2; \
		exit 1; }
	$(PYTHON) -I tools/gen-catalogue $(PAGE)
	cargo fmt --all

.PHONY: test
test: $(NATIVE)		## Run every test: Rust, C and C++, and Python
	cargo test --workspace
	cd $(PYPKG) && $(PYTHON) -I -m unittest discover -s tests -t .
	cd $(PYPKG) && PYTHONPATH=. $(PYTHON) -c \
		'import doctest, sys, tcscrc; \
		 sys.exit(doctest.testmod(tcscrc).failed)'

# The top page, made from README.md, which GitHub Pages serves from this
# directory. The crate's page and the Python distribution's are made by
# the Makefiles beside them, as html-pages asks of every directory.
index.html: README.md
	pandoc --standalone --shift-heading-level-by=-1 --toc --toc-depth=3 \
		--metadata toc-title="Table of Contents" \
		--metadata pagetitle=tcscrc README.md -o index.html

.PHONY: docs
docs:
	$(MAKE) -C docs

# Every page committed beside its source.
.PHONY: html
html: index.html docs	## Build the HTML pages
	$(MAKE) -C tcscrc html
	$(MAKE) -C $(PYPKG) html

# Fails, naming them, where a committed page is behind its source; the
# pages found behind are rebuilt, and need only committing.
.PHONY: html-check
html-check: tcs-helpers	## Fail where an HTML page is behind its source
	$(TCS_HELPERS)/bin/html-pages check . tcscrc $(PYPKG) docs

# No line wider than 80 columns, a tab counting as 8, in the code and its
# build files; generated code included, which its generator keeps to it.
WIDTH_FILES = $(shell git ls-files '*.rs' '*.h' '*.c' '*.cpp' '*.py' \
	'*.pyi' '*.toml' Makefile docs/Makefile tools/gen-catalogue)
.PHONY: line-width
line-width:		## Fail where a line is wider than 80 columns
	@bad=0; for f in $(WIDTH_FILES); do \
		expand -t 8 "$$f" | awk -v f="$$f" \
			'length > 80 { print f ":" NR ": " length " columns"; \
			  bad = 1 } END { exit bad }' || bad=1; \
	done; exit $$bad

.PHONY: check
check:			## Run every check: clippy, fmt, ruff, mypy, and more
	@$(MAKE) --no-print-directory rust-current
	cargo check --workspace --all-targets
	cargo clippy --workspace --all-targets -- -D warnings
	cargo fmt --all -- --check
	# The crate builds without std, as flight software may need, where
	# a target without one is installed; said, and skipped, where not.
	if rustup target list --installed 2>/dev/null \
		| grep -qx $(NO_STD_TARGET); then \
		cargo build -p tcscrc --target $(NO_STD_TARGET); \
	else \
		echo "No $(NO_STD_TARGET) target, so tcscrc is not built" \
			"without std: rustup target add $(NO_STD_TARGET)"; \
	fi
	cd $(PYPKG) && $(RUFF) check . && $(RUFF) format --check . \
		&& $(MYPY) --strict tcscrc tests
	@echo "Checking the Python distribution's version is the crates'..."
	py=$$(sed -n 's/^version = "\(.*\)"/\1/p' $(PYPKG)/pyproject.toml); \
	[ "$(VERSION)" = "$$py" ] \
		|| { echo "$(PYPKG)/pyproject.toml is $$py, the crates" \
			"$(VERSION)" >&2; exit 1; }
	$(MAKE) --no-print-directory line-width
	$(MAKE) --no-print-directory html-check
	$(MAKE) --no-print-directory operational-names
	$(MAKE) --no-print-directory release-set
	$(MAKE) --no-print-directory test

.PHONY: format
format:			## Format the code with cargo fmt and ruff
	cargo fmt --all
	cd $(PYPKG) && $(RUFF) format .

# Stop, saying what to do, unless the tcs-helpers checkout is there and
# at least TCS_HELPERS_REQUIRED.
.PHONY: tcs-helpers
tcs-helpers:		## Check the tcs-helpers checkout
	@if [ ! -x "$(TCS_HELPERS)/bin/tcs-helpers" ]; then \
		echo "No tcs-helpers checkout at $(TCS_HELPERS): clone" \
			"https://github.com/vomlehn/tcs-helpers beside this" \
			"repository, or set TCS_HELPERS to where it is." >&2; \
		exit 1; \
	fi
	@"$(TCS_HELPERS)/bin/tcs-helpers" --require $(TCS_HELPERS_REQUIRED)

# Fail where the Rust this would be built with is not the newest stable:
# see "The newest stable Rust" in tcs-helpers' README.
.PHONY: rust-current
rust-current: tcs-helpers	## Fail unless Rust is the newest stable
	"$(TCS_HELPERS)/bin/rust-current"

# Fail where operational code -- all of tcscrc's -- is built from code
# with a non-operational name, or categories.toml leaves a directory out
# of every category: see tcs-helpers' README.
.PHONY: operational-names
operational-names: tcs-helpers	## Check names and code categories
	$(TCS_HELPERS)/bin/operational-names \
		--pyproject $(PYPKG)/pyproject.toml

# Fail where a TCS deliverable this is built from -- a crate on crates.io
# or a Python distribution -- is at another version than the release
# set's, or taken from a checkout of another project rather than from
# crates.io. The set, and the check, are tcs-helpers' release-set: see
# "The release set" in its README.
.PHONY: release-set
release-set: tcs-helpers	## Check deliverables are the release set's
	"$(TCS_HELPERS)/bin/release-set"

# Have git run tcs-helpers' pre-commit hook in this checkout, which checks
# the names and remakes the page of each document a commit changes.
.PHONY: hooks
hooks: tcs-helpers		## Have git run tcs-helpers' pre-commit hook
	git config core.hooksPath "$(TCS_HELPERS)/githooks"

# The Python distribution, as PyPI would have it: wheels for this
# platform and every Python from 3.10, and the sdist, built by maturin,
# then checked by twine. Publishing them is not done here: see "Publishing
# a release" in README.md.
.PHONY: python-dist
python-dist:		## Build the Python wheel and sdist into dist/
	@$(PYTHON) -m maturin --version > /dev/null 2>&1 || { \
		echo "make python-dist builds with maturin, which is not" \
			"installed: see Building in README.md" >&2; exit 1; }
	$(RMDIR) $(DIST)
	cd $(PYPKG) && $(PYTHON) -m maturin build --release --quiet \
		--out ../../$(DIST)
	cd $(PYPKG) && $(PYTHON) -m maturin sdist --quiet --out ../../$(DIST)
	$(PYTHON) -m twine check $(DIST)/*

# The crate as crates.io would have it, packaged and built from the
# package, without publishing it.
.PHONY: crate-dist
crate-dist:		## Package the crate as crates.io would take it
	cargo package -p tcscrc

.PHONY: install-files
install-files: $(addprefix install-,$(PACKAGES)) ## Build and copy under PREFIX

# The library, its header and pkg-config file, the Python package, the
# documents and the examples.
.PHONY: install-tcscrc
install-tcscrc: tcs-helpers $(NATIVE)
	@echo "Installing tcscrc $(VERSION) to $(DESTDIR)$(PREFIX)..."
	cargo build --release -p tcscrc-c
	install -D -m 644 -t $(INCDIR) tcscrc-c/include/tcscrc-c.h
	install -D -m 644 $(RELEASE_DIR)/libtcscrc_c.so $(LIBDIR)/$(SONAME)
	ln -sf $(SONAME) $(LIBDIR)/libtcscrc-c.so
	install -D -m 644 $(RELEASE_DIR)/libtcscrc_c.a $(LIBDIR)/libtcscrc-c.a
	if [ "$(STRIP)" = 1 ]; then \
		strip --strip-unneeded $(LIBDIR)/$(SONAME); \
		strip --strip-debug $(LIBDIR)/libtcscrc-c.a; \
	fi
	install -d $(PCDIR)
	sed -e 's|@PREFIX@|$(PREFIX)|' -e 's|@VERSION@|$(VERSION)|' \
		packaging/tcscrc-c.pc.in > $(PCDIR)/tcscrc-c.pc
	chmod 644 $(PCDIR)/tcscrc-c.pc
	install -D -m 644 -t $(DESTDIR)$(PYDIR)/tcscrc \
		$(PYPKG)/tcscrc/__init__.py $(PYPKG)/tcscrc/_native.pyi \
		$(PYPKG)/tcscrc/py.typed
	install -D -m 644 $(NATIVE) \
		$(DESTDIR)$(PYDIR)/tcscrc/_native.abi3.so
	if [ "$(STRIP)" = 1 ]; then \
		strip --strip-unneeded \
			$(DESTDIR)$(PYDIR)/tcscrc/_native.abi3.so; \
	fi
	install -D -m 644 -t $(DOCDIR) $(DOCS)
	$(THIRD_PARTY_NOTICES) . $(DOCDIR)/THIRD-PARTY-NOTICES tcscrc \
		tcscrc-c tcscrc-python
	install -D -m 644 -t $(EXDIR) $(EXAMPLES)
	if [ "$(HOOKS)" = 1 ]; then \
		install -D -m 644 packaging/hooks/tcscrc.conf $(LDCONF); \
		install -D -m 644 packaging/hooks/tcscrc.sh $(PROFILE); \
		install -D -m 644 packaging/hooks/tcscrc.pth $(PTH); \
	fi
	@echo "[OK] Installed under $(DESTDIR)$(PREFIX)"

# Removes what install-files put there, honouring the same variables.
.PHONY: uninstall-files
uninstall-files:	## Remove what install-files put under PREFIX
	$(RM) $(INCDIR)/tcscrc-c.h
	$(RM) $(LIBDIR)/$(SONAME) $(LIBDIR)/libtcscrc-c.so \
		$(LIBDIR)/libtcscrc-c.a $(PCDIR)/tcscrc-c.pc
	$(RMDIR) $(DESTDIR)$(PYDIR)/tcscrc $(DOCDIR) $(EXDIR)
	if [ "$(HOOKS)" = 1 ]; then \
		$(RM) $(LDCONF) $(PROFILE) $(PTH); \
	fi

.PHONY: clean
clean:			## Remove what building made
	cargo clean
	$(RM) $(NATIVE)
	$(RMDIR) $(DIST) build

# The packaging targets -- install, uninstall, stage, deb, rpm, packages,
# lint-packages, links and unlinks -- are tcs-helpers' packaging.mk's,
# shared by the TCS projects; see it for what each does. The one package,
# tcscrc, is staged by install-tcscrc and built from
# packaging/deb/tcscrc and packaging/rpm/tcscrc.spec, given the library's
# ABI version.
STAGE_TARGET  = install-$$package
RPM_DEFINES   = --define "tcs_abi $(ABI)"
ifneq ($(wildcard $(TCS_HELPERS)/packaging/install-packages.sh),)
include $(TCS_HELPERS)/packaging/packaging.mk
else
.PHONY: install
install: tcs-helpers
.PHONY: uninstall
uninstall: tcs-helpers
.PHONY: stage
stage: tcs-helpers
.PHONY: deb
deb: tcs-helpers
.PHONY: rpm
rpm: tcs-helpers
.PHONY: packages
packages: tcs-helpers
.PHONY: lint-packages
lint-packages: tcs-helpers
.PHONY: links
links: tcs-helpers
.PHONY: unlinks
unlinks: tcs-helpers
endif
