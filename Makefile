# **************************************************************************** #
#                                                                              #
#   File:    Makefile                                                          #
#   By:      onurdrsn <github.com/onurdrsn>                                    #
#   Created: 2026/12/27                                                        #
#   Project: control-panel                                                     #
#   Purpose: developer entry point — build, test, lint, norm, install (build + #
#            clean + app menu), release                                        #
#                                                                              #
# **************************************************************************** #

CARGO ?= cargo
SHELL := /bin/bash
SHOTS ?= build/shots

.DEFAULT_GOAL := all
.PHONY: all build release run test lint fmt fmt-check norm norm-fix i18n-sync check cross-check install uninstall \
        fonts shots clean distclean help

all: build ## Debug build of every crate

build: ## Debug build
	$(CARGO) build --workspace

release: ## Optimised build of the GUI and the helper
	$(CARGO) build --release -p cp-gui -p cp-helper

run: ## Run the GUI (debug)
	$(CARGO) run -p cp-gui

test: ## Unit tests of every crate
	$(CARGO) test --workspace

lint: ## Clippy with warnings as errors
	$(CARGO) clippy --workspace --all-targets -- -D warnings

fmt: ## Format the code
	$(CARGO) fmt --all

fmt-check: ## Fail when the code is not formatted
	$(CARGO) fmt --all -- --check

norm: ## 42-style norm: headers, fn <= 50 lines, file <= 300 lines, line <= 120 columns
	$(CARGO) run --quiet -p cp-norm -- .

norm-fix: ## Insert missing file headers
	$(CARGO) run --quiet -p cp-norm -- --fix .

i18n-sync: ## Add new interface strings to crates/gui/i18n/*.json (keeps existing translations)
	$(CARGO) run --quiet -p cp-norm -- --i18n-sync .

check: fmt-check lint test norm ## Everything CI runs

cross-check: ## Type-check the Windows and macOS builds (needs: rustup target add …)
	$(CARGO) check --workspace --target x86_64-pc-windows-gnu
	$(CARGO) check --workspace --target x86_64-apple-darwin

install: ## Build release, install to ~/.local/bin + app menu + helper, then clean
	./scripts/install.sh

uninstall: ## Remove everything install added
	./scripts/uninstall.sh

fonts: ## Re-download and subset the embedded fonts (verifies SHA-256)
	./scripts/fonts.sh

shots: release ## Screenshot every page into $(SHOTS) using a saved report (REPORT=path.json)
	@test -n "$(REPORT)" || { echo "usage: make shots REPORT=report.json"; exit 2; }
	mkdir -p $(SHOTS)
	CP_TEST_REPORT=$(REPORT) CP_SHOT=$(SHOTS) ./target/release/control-panel

clean: ## Remove build output
	$(CARGO) clean
	rm -rf build

distclean: clean ## Also remove the CMake build tree
	rm -rf build cmake-build-*

help: ## List targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  \033[36m%-12s\033[0m %s\n", $$1, $$2}'
