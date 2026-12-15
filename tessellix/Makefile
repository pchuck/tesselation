# tessellix — developer shortcuts
#
# The project root is this directory (Cargo.toml lives here); from the git
# root one level up, use `make -C tessellix <target>`.
# See README.md (usage) and AGENTS.md (conventions) for details.

CARGO ?= cargo
# Fleet builds: the compile-heavy targets below (build, check, check-no-features,
# clippy, test, test-family, test-one, perf-guard, perf-table) take a slot via
# scripts/build_slot.sh — one of BUILD_SLOTS flock slots, sccache enabled
# (CARGO_INCREMENTAL=0). See AGENTS.md "Build admission control". Run/
# interactive targets (gui, tui, list, export) stay unwrapped.
BUILD_SLOTS ?= 4
SLOT_BUILD ?= scripts/build_slot.sh $(CARGO)

# Export defaults (see `make list` for tiling ids).
TILING ?= truncated-hexagonal
W      ?= 1200
H      ?= 800
SCALE  ?= 1.0
ROT    ?= 0
MODE   ?= pattern
OUT    ?= tessellix.svg

.DEFAULT_GOAL := help
.PHONY: help build release check check-no-features clippy fmt fmt-check \
        test fast-gate test-family test-one perf-guard perf-table \
        gui tui list export clean

help: ## list available targets
	@grep -E '^[a-zA-Z_-]+:.*?## ' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'

build: ## debug build of all crates
	$(SLOT_BUILD) build

# orchestrator-only per M331 / AGENTS.md: workers must not run release builds
release: ## optimized build (opt-level 2)
	$(CARGO) build --release

check: ## repo bar: cargo check --workspace --all-targets, must stay warning-free
	$(SLOT_BUILD) check --workspace --all-targets

check-no-features: ## build tess-tilings with every feature off (gating hygiene)
	$(SLOT_BUILD) check -p tess-tilings --no-default-features

clippy: ## stricter lint bar: zero warnings across all targets
	$(SLOT_BUILD) clippy --workspace --all-targets

fmt: ## format (advisory; compact data tables are hand-tuned)
	$(CARGO) fmt

fmt-check: ## show what fmt would change (no edits)
	$(CARGO) fmt --check

test: ## full suite (~2.7k tests, tens of minutes) — must stay green
	$(SLOT_BUILD) test --workspace

fast-gate: ## <5 min merge-cycle smoke (NOT insurance); FAST_FAMILY=<kit> for family smoke
	scripts/fast_gate.sh $(FAST_FAMILY)

test-family: ## per-family integration suite (FAST_FAMILY=<kit name>)
	@test -n "$(FAST_FAMILY)" || { echo "usage: make test-family FAST_FAMILY=<kit>"; exit 1; }
	$(SLOT_BUILD) test -p tess-tilings --test $(FAST_FAMILY)

test-one: ## run tests matching a name: make test-one T=square_covers_region
	@test -n "$(T)" || { echo "usage: make test-one T=<test name>"; exit 1; }
	$(SLOT_BUILD) test --workspace $(T)

# T-5 perf lane (M333/M336). Deliberately NOT part of fast-gate: the islamic
# register() alone is ~2 min CPU and latency numbers are contention-sensitive
# (PERFAUDIT.md §A.4). Run before landing perf-sensitive changes.
perf-guard: ## per-family warm-generate latency budget (on-demand slow lane)
	$(SLOT_BUILD) test -p tess-tilings --test perf_guard

perf-table: ## print the T-5 latency table (ignored measurement companion)
	$(SLOT_BUILD) test -p tess-tilings --test perf_guard -- --ignored --nocapture

gui-debug: ## desktop GUI (egui window) — needs a display
	$(CARGO) run -p tess-gui

gui: ## desktop GUI (egui window), optimized — needs a display
	$(CARGO) run --release -p tess-gui

tui: ## terminal UI — needs a REAL terminal (raw mode); not for headless scripts
	$(CARGO) run -p tess-tui

list: ## print the tiling registry (id, name, description)
	$(CARGO) run -q -p tess-tui -- list

export: ## write an SVG: make export TILING=... OUT=... [W H SCALE ROT MODE]
	$(CARGO) run -q -p tess-tui -- export \
		--tiling $(TILING) --width $(W) --height $(H) \
		--scale $(SCALE) --rotation $(ROT) --mode $(MODE) --out $(OUT)

clean: ## remove build artifacts
	$(CARGO) clean
