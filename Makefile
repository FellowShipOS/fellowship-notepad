# Development gates. Run `make setup` once per clone to install the pre-push
# hook; from then on every push runs `make check`, the same steps CI runs.
TARGET_DIR := $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)
FELLOWSHIP_TARGET := $(TARGET_DIR)/fellowship
NOTEPAD_BIN := $(TARGET_DIR)/release/fellowship-notepad
FELLOWSHIP_BIN := $(FELLOWSHIP_TARGET)/release/fellowship-notepad
E2E_DIR := $(TARGET_DIR)/e2e
.PHONY: check fmt-check fmt clippy test e2e e2e-fellowship build-fellowship goldens goldens-update build run setup

check: fmt-check clippy test

fmt-check:
	cargo fmt --all -- --check

fmt:
	cargo fmt --all

clippy:
	cargo clippy -p rustxt-core -p fellowship-notepad --all-targets --locked -- -D warnings
	cargo clippy -p fellowship-notepad --all-targets --locked --features fellowship -- -D warnings

test:
	cargo test -p rustxt-core -p fellowship-notepad --locked
	cargo test -p fellowship-notepad --locked --features fellowship
	cargo test -p iced_tiny_skia --lib --locked

# The end-to-end tests alone. They open real windows, so they need a display.
e2e: build
	xvfb-run -a -s '-screen 0 1280x1024x24' python3 tools/iced-e2e.py $(NOTEPAD_BIN) $(E2E_DIR)/iced-e2e
	xvfb-run -a -s '-screen 0 1600x1200x24' python3 tools/iced-rendering-e2e.py $(NOTEPAD_BIN) $(E2E_DIR)/iced-rendering-e2e
	xvfb-run -a -s '-screen 0 1280x1024x24' python3 tools/iced-regressions-e2e.py $(NOTEPAD_BIN) $(E2E_DIR)/iced-regressions
	xvfb-run -a -s '-screen 0 1280x1024x24' python3 tools/notepad-programming-e2e.py $(NOTEPAD_BIN) $(E2E_DIR)/notepad-programming-e2e
	$(MAKE) e2e-fellowship

build-fellowship:
	CARGO_TARGET_DIR=$(FELLOWSHIP_TARGET) cargo build --release --locked -p fellowship-notepad --features fellowship

e2e-fellowship: build-fellowship
	xvfb-run -a -s '-screen 0 1280x1024x24' python3 tools/fellowship-theme-e2e.py $(FELLOWSHIP_BIN) $(E2E_DIR)/fellowship-theme-e2e

# Golden screenshots, compared against tools/goldens (made on the CI image, so
# not part of e2e; see tools/goldens/README.md). goldens-update rewrites them.
goldens: build
	xvfb-run -a -s '-screen 0 1600x1200x24' python3 tools/iced-golden-e2e.py $(NOTEPAD_BIN) $(TARGET_DIR)/iced-golden

goldens-update: build
	xvfb-run -a -s '-screen 0 1600x1200x24' python3 tools/iced-golden-e2e.py $(NOTEPAD_BIN) $(TARGET_DIR)/iced-golden --update

build:
	cargo build --release --locked -p fellowship-notepad

run:
	cargo run -p fellowship-notepad

setup:
	git config core.hooksPath .githooks
	@echo "Pre-push hook installed: every push now runs 'make check'."
