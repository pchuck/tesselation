# AGENTS.md

Instructions for AI agents working in this repo. The project lives in
`tessellix/` and is hosted on GitHub as `pchuck/tesselation`. The repo
was re-initialized as a single squashed commit when it moved to GitHub;
the original per-tiling commit-history archive (`tessellix/.git.bak/`)
no longer exists on disk. Fleet-orchestration rules — the program
charter, tier parallelism, worktree/landing protocol, harness and GUI
discipline — live in the repo-root `AGENTS.md`.

## Commands

```sh
cargo test --workspace        # full suite (~2.7k tests; tens of minutes on the shared dev box — run it in the background); must stay green
cargo test -p tess-tilings <test_name>   # single test
cargo test -p tess-tilings --test perf_guard
                                         # T-5 per-family generate-latency guard:
                                         # ON-DEMAND SLOW LANE, deliberately NOT in
                                         # scripts/fast_gate.sh — the islamic family's
                                         # register() alone is ~2 min CPU and latency
                                         # numbers are contention-sensitive (PERFAUDIT.md
                                         # §A.4). Run (via scripts/build_slot.sh) before
                                         # landing perf-sensitive changes: GUI frame
                                         # path, generator core, lattice culling.
                                         # Re-baselining table (no assertion):
                                         #   cargo test -p tess-tilings --test perf_guard -- --ignored --nocapture
cargo test -p tess-tilings --features research --lib theta_search
cargo test -p tess-tilings --features research --lib sweep
cargo test -p tess-tilings --features research --test engine_output_contract
                                         # The two CLI-research engines
                                         # (`sweep`, `theta_search`) live
                                         # behind the NON-default `research`
                                         # feature (Review 2026-12-12
                                         # T-2(c)): default-feature runs
                                         # skip these modules and the
                                         # engine_output_contract target —
                                         # measured 2026-12-12: the
                                         # `theta_search` filter and the
                                         # contract target return 0 tests /
                                         # exit 0; the `sweep` filter
                                         # substring-matches two generator
                                         # tests (taylor_socolar_cstate_sweep,
                                         # pythagorean_ratio_sweep_covers),
                                         # zero engine-module tests.
cargo check --workspace --all-targets  # convention: ZERO warnings, test targets included (enforced on every commit)

cargo run -p tess-tui         # TUI — needs a REAL terminal (raw mode); do not run headless in scripts
cargo run -p tess-tui -- list
cargo run -p tess-tui -- export --tiling ID --width 1200 --height 900 \
    --scale F --rotation DEG --mode single|pattern|proto|gray|pattern-gray --out FILE
cargo run -p tess-gui         # egui window — needs a display (headless containers: can't run)
```

**Test runner decision: keep cargo filtered runs — no cargo-nextest**
(2026-12-12). nextest is absent on this host and had no install path
under the no-network constraint at audit time. Its process-per-test
model pays binary launch per test: PERFAUDIT.md §B.3 measured ~0.3 s
wall to launch + link the 176 MB lib-test binary (a 4-test run totals
0.333 s, ambient loadavg 15–26), which extrapolates to ~660 s of launch
wall across the 2,202-test lib lane — where cargo's in-process threading
pays that launch once. Revisit only if per-test isolation or retries
become a real need; any future install must be ≥ 0.9.150
(GHSA-vc25-qg58-w57c affects 0.9.125–0.9.149).

Per-family test lane: `make test-family FAST_FAMILY=<kit>` runs one
integration binary from `crates/tess-tilings/tests/` at full strength
(no smoke skips) — the honest per-family lane for impact-scoped
verification. Kits are discovered live with
`ls crates/tess-tilings/tests/*.rs` (the stem is the `<kit>` name).
The smoke variant remains `scripts/fast_gate.sh FAST_FAMILY=<kit>`
(equivalently `make fast-gate FAST_FAMILY=<kit>`), which skips the
raster/byte/distinctness batteries.

Visual verification without a display: `export --mode proto` (colors by
prototile index, so tile classes are distinguishable) and inspect the SVG.
`--scale 1.0` gives a 20-world-unit-tall view; use ~2.0 to zoom into one
fundamental region.

### Build admission control (fleet builds)

Every cargo invocation made by a fleet worker in a worktree must go through
`scripts/build_slot.sh`, which takes one of N `flock` slots from
`/tmp/opencode/build-slots` before exec'ing the command. Cargo already
saturates cores; without admission control, 8 concurrent worktree builds
oversubscribe the box (loadavg 20–50 observed). N defaults to 4
(`BUILD_SLOTS=<n>` overrides; N ≈ cores / jobs-per-build). The wrapper is
portable to worker hosts — bash, `flock` and `mkdir` only.

```sh
scripts/build_slot.sh cargo test -p tess-tilings --lib lattice
BUILD_SLOTS=2 scripts/build_slot.sh cargo check --workspace --all-targets
```

The wrapper also exports `CARGO_INCREMENTAL=0` and `RUSTC_WRAPPER=sccache`
when sccache is installed, so near-identical dependency graphs across
worktrees at nearby commits hit one shared cache. That makes per-worktree
`target/` dirs disposable: prune them after a branch lands and let sccache
re-populate cheaply (`SCCACHE_DISABLE=1` opts out). Verified 2026-12-12
(sccache 0.7.7, 24 cores): after wiping a `CARGO_TARGET_DIR`, the second
`cargo check -p tess-core` took 0.23 s vs 1.87 s cold, with 1 cache hit.

**Release builds are orchestrator-only.** Workers never run `cargo build
--release` (or `make release`) unless a brief explicitly requires one; the
orchestrator release-builds only the binaries shipped after a landing
(`cargo build --release -p tess-tui -p tess-gui`). Debug artifacts are the
disk weight (`target/debug` 22 GB vs `target/release` ~1 GB on the main
tree at 2026-12-12), so worker release builds buy nothing.

## Architecture (what is NOT obvious from filenames)

- **`tess-core`** — all abstractions, zero external deps. The
  `Tiling` trait (`src/tiling.rs`) is the only extension point.
  **Contract: `generate` must return exactly the tiles intersecting the
  query `BBox` — no gaps, no overlaps, no outside tiles.** The test
  helpers `check_coverage` (sample points + clipped-area equality to
  1e-6 rel.) and `check_deterministic` (geometry, proto, AND seed) live
  in `tess-tilings/src/lib.rs` and enforce this; every tiling has 3
  standard tests: `*_covers_region`, `*_rotated_scaled`,
  `*_deterministic`. For the periodic tables,
  `lattice_culling_matches_brute_force` additionally re-emits every tile
  over a fixed index window and requires the exact same tile set as the
  generator's range-based culling — post-X1 the family's `TILINGS` table
  row carries the culling label (the family `lattice_tilings()` derives
  from it); the islamic family's hand-pinned `LATTICE_ORDER` roster is
  the one exception to add an entry to when adding a `LatticeTiling`.
- **`tess-tilings`** — the built-ins. Periodic tilings are **data tables**
  (`LatticeTiling` in `src/lattice.rs`: lattice basis, cell polygons,
  wallpaper group, seed pattern), not code. Tilings are grouped into
  eleven **families** (`src/families/`: uniform, quasiperiodic,
  arrangements, pentagons, laves, kuniform, reptiles, aperiodic, pavers,
  islamic, isohedral — the largest family) —
  each family is a cargo feature (all default-on) and owns its modules,
  its `TILINGS` table (the family's single registration source: ids,
  culling labels, constructor fns), its classification arms and its
  census pin; a tiling is added by one `TILINGS` row in its family file
  (the registry-wide census pins are a separate, orchestrator-owned
  surface — see the fleet protocol). The aperiodic /
  nonperiodic members (penrose, pinwheel, hirschhorn, chair, sphinx,
  hat, turtle, spectre, …) implement `Tiling` directly. `research` is
  NOT a family feature and is not default-on: the two CLI-research
  engines (`sweep`, `theta_search`) live behind it, `tess-tui` enables
  it explicitly for its `theta`/`explore` CLI, and the default lib
  binary / lib-test lane stays generators-only — measured live
  (2026-12-12): the default lib-test lane lists 2,178 tests, and
  `--features research` adds exactly the 36 engine-module tests.
- **`tess-tui`** (ratatui+crossterm; software rasterizer into char cells)
  and **`tess-gui`** (eframe/egui 0.29) are both thin layers over
  `tess_core::App`. Parameters are self-describing (`ParamSpec`), so
  **adding a tiling never requires touching UI code**.
- **`docs/`** — documentation in three guard-checked tiers: the
  per-tiling documents (`docs/tilings/<id>.md`, one per registry
  member: algorithm, exact geometry, verification, sources; guarded by
  `tiling_docs_match_registry`), one doc per family
  (`docs/families/<family>.md`: the family's catalog table, its
  numbered build arcs, and its Per-tiling-documents link section;
  guarded by `family_docs_match_registrations`), and the cross-cutting
  reference docs `docs/DESIGN.md` (architecture; carries the full
  Tests description) and `docs/USAGE.md` (TUI/CLI/GUI walkthrough).
  The README is the guard-checked overview (`readme_matches_registry`).
  The candidate queue and research areas live in `docs/ROADMAP.md`, the
  gallery taxonomy in `docs/TAXONOMY.md`, the append-only milestone
  changelog in `docs/history/CHANGELOG.md`; `docs/INDEX.md` is the map.

**Ledger hygiene (REVIEW L1, decided 2026-12-12):** the CHANGELOG is
the immutable append-only ledger — the M-commit is the unit of history
and `census_m_ledger_matches_changelog` reads its headers — never a
browse/index surface: it is not rewritten, reordered, or pruned, and
its size is accepted. Readability lives in the other tiers:
`docs/INDEX.md` the map, `docs/families/*.md` the family guides,
`docs/experimental-reports/` the promoted provenance reports,
`docs/DESIGN.md` the architecture decisions. The source-ledger rule
stands: the `lib.rs` census block stays multi-line `//` comments split
at milestone/clause boundaries (M321 precedent: 582 lines, max 657
chars) — never one mega-line.

**Trait-surface policy (REVIEW E3, decided 2026-12-12):** the core
`Tiling` trait (`tess-core/src/tiling.rs`) stays at **generate +
metadata** — `generate`, the metadata accessors (`id`, `name`,
`description`, `category`, `secondary_categories`, `declared_symmetry`,
`lattice_basis`, `params`, `default_color_mode`, `default_view_center`) —
plus four **legacy carve-outs**: `suppressed_seeds`, `extra_walls`,
`tile_marks`, `prototile_insets`. **A new overlay/render feature never
adds a fifth core-trait method.** Register it as an id-keyed row in the
`medallion_layer_specs` table outside the trait
(`tess-tilings/src/medallion/weave.rs`, the `MedallionLayerSpec` shape;
recorded deviation 2 in `docs/medallion-third-layer-design.md`), or
introduce a dedicated `OverlayTiling` sub-trait beside `Tiling`. The four
carve-outs are retained byte-for-byte until a future consolidation: each
is already implemented across in-family modules (and sits in in-flight
overlay surfaces today), so none is moved in this pass. Guard:
`tiling_trait_surface_is_exactly_the_documented_inventory` scans
`tess-core/src/tiling.rs` at test time and fails when the trait's method
inventory changes without a deliberate policy update.

## Adding a periodic tiling (the common case)

1. Exact geometry first: express vertices in radicals via the `H = √3/2`
   constant (as in the other tables) — never decimal literals. Exception:
   measured ornamental panels (image-derived data tables, e.g. M35
   `girih-star-cross`) may use decimal literals, but must document the
   measurement pipeline and verify the cell partition exactly (step 2
   below) on the rounded data that ships.
2. Verify numerically BEFORE writing Rust (Python, stdlib only) over a
   ±3×±3 lattice patch of your cell:
   - `sum(cell areas) == |det(a1,a2)|` to ~1e-15;
   - every interior edge shared by **exactly 2** cells (key edges by
     rounded endpoint pairs — round to 6 digits; 9 digits create
     spurious T-junctions after translate round-trips);
   - every interior vertex angle multiset == the vertex figure;
   - a fine grid sample (shifted by an irrational offset) covered
     exactly once. This workflow has caught real bugs (wrong edge parity).
3. **Emission gotcha:** when several geometric tiles of one class share a
   vertex, the cell must contain copies so that each geometric tile is
   emitted exactly once by exactly one cell (e.g. 3.12.12: each triangle
   is shared by 3 dodecagons, so a cell emits 2 of the 6 surrounding
   triangles — pick one edge from each 60°-invariant orbit). If edges
   "overlap 3 ways" in the check, the emission set is wrong.
4. Name with the Wikipedia-verified title + vertex figure
   (e.g. "Truncated Hexagonal (3.12.12)"); verify the name before coding
   (4.6.12 = truncated trihexagonal / great rhombitrihexagonal;
   3.6.3.6 = trihexagonal; 3.3.4.3.4 = snub square — in this repo as
   `snub-square`).
5. Append the fn to the family's module (`families/<family>/<name>.rs`,
   e.g. `families/uniform/archimedean.rs`), then edit only the family
   file `families/<family>.rs`: module decl + ONE `TILINGS` table row
   (registry id, lattice-culling label, constructor fn — a `Built`
   wrapper variant where the family mixes payload types) +
   `classification` arm + the family census count (+ the `LATTICE_ORDER`
   entry for islamic, whose roster is hand-pinned; every other family's
   culling entries derive from the row's label column). There is no
   `register` slice, no census `IDS` list and no hand-written
   `lattice_tilings()` body to edit any more (review X1): `register`
   iterates `TILINGS`, the family census derives its expected ids from
   column 0, and the culling entries derive from the table. Declare its
   category in the module
   (`TilingCategory`: Uniform / Laves / Wallpaper / Quasiperiodic /
   Aperiodic / Nonperiodic — see `tess-core/src/category.rs`; the UIs
   group their lists by it), add the 3 standard tests, add the catalog
   row + Per-tiling-documents link to `docs/families/<family>.md`
   (guard-checked), and write the per-tiling document
   `docs/tilings/<id>.md` (guard-checked) — plus a numbered build arc
   when the build introduces a new technique or a hard-won lesson
   (row-only is otherwise fine; M127–M129 precedent). The registry-wide
   census pins this landing moves are NOT part of the worker surface —
   see the cross-cutting sync list under Worker ownership.

## Fleet protocol (parallel agents)

The family refactor made **one family = one collision-free unit**: a
family's code files and its family doc never overlap with another
family's. When several agents work in parallel, each executes exactly
one brief (template: `docs/briefs/TEMPLATE.md`, worked examples in the
same directory) and touches only its own surfaces.

**No scaffolding exists — this protocol is the contribution path.**
There is no skeleton generator (`cargo xtask new-tiling`), no macro, no
template crate: a new tiling is added by copying the nearest precedent
(the module, the family file, the doc shape). A skeleton generator
remains a proposed option, not shipped tooling.

**Worker ownership** (for the brief's duration, exclusive):

- `crates/tess-tilings/src/families/<family>/` — the new module(s).
- `crates/tess-tilings/src/families/<family>.rs` — module decl, ONE
  `TILINGS` table row (id, culling label, constructor fn — a `Built`
  wrapper variant where the family mixes payload types),
  `classification` arm, family census count (+ the `LATTICE_ORDER`
  entry for islamic). The table row is the family's single registration
  source: `register` iterates it, the census derives its ids from
  column 0, the culling entries derive from the label column.
- `docs/families/<family>.md` — the catalog row (and arc if
  arc-worthy) plus the Per-tiling-documents link line.
- `docs/tilings/<id>.md` — the new tiling's per-tiling document
  (`# <registry name>` H1, metadata line, specification / algorithm,
  See-also; guarded by `tiling_docs_match_registry`).
- Scratch under `/tmp/opencode/<brief-id>/` (Python spikes, batteries).

**The worker brief does NOT own the cross-cutting census/doc sync
surface** a registry-membership landing moves — the worker's report
states the expected census deltas and the orchestrator folds all of it
in at integration:

- `crates/tess-tilings/src/lib.rs` — the census pins/guards
  (`registry_groups_are_complete_and_canonically_ordered`: `r.len()`,
  memberships, per-tab sizes; the metadata-token registry-len pin; the
  `docs/INDEX.md` anchors; the `ISLAMIC_IDS`/scope gate) and the
  doc/README guard tests. The registry-wide expected counts themselves
  live in `crates/tess-tilings/src/census.rs`
  (`REGISTRY_SIZE`/`TAB_MEMBERSHIPS`/`PER_TAB_SIZES`/`TILING_DOC_FILES`)
  — the ONE place to update on a registry-membership landing.
- `tess-tui/src/app_ui.rs` — test totals/counts/tab-bar labels.
- `tess-gui/src/ui/tests.rs` — sweep/family pins.
- `tess-core/src/experimental.rs` — the pane-note census prose (when
  applicable).
- Integration tests carrying registry pins:
  `family_tag_survival_census.rs` (registry-size pin — reads
  `tess_tilings::census`) and `islamic_browse_schema.rs` (family/tab/
  section pins).
- The guard-checked global docs: `README.md` census prose (census
  sentence + per-tab counts + family-table counts), `docs/INDEX.md`
  (per-tiling-doc file count + family sizes), `docs/TAXONOMY.md`
  (per-tab figures) — orchestrator edits; the landing guards
  (`family_docs_match_registrations`, `tiling_docs_match_registry`)
  then re-derive the family-doc heading/catalog counts and the
  per-tiling doc set the worker wrote against the registry.

**Palette caveat — the one cross-crate exception:** a family that carries
a palette rule also touches `tess-core` — the closed `FamilyTag` enum in
`tess-core/src/tiling.rs`, the palette arms in `tess-core/src/paint.rs`,
and the emit sites that set `tile.family`. A brief adding or changing
such a rule must name those `tess-core` files in its "Files you own"
(the orchestrator grants them explicitly at dispatch); otherwise the
`tess-core` no-touch rule below stands.

**Orchestrator-only** (workers never edit):

- `crates/tess-tilings/src/lib.rs` — the pinned census
  (`registry_groups_are_complete_and_canonically_ordered` + the census
  comment block; the expected counts themselves live in
  `crates/tess-tilings/src/census.rs`), the doc/README guard tests, and
  the `lattice_culling_tests` wiring. Post-X1 the culling entries derive
  from each family's `TILINGS` table, so a `LatticeTiling` brief needs
  no culling-test wiring at all — its table row carries the label (the
  islamic `LATTICE_ORDER` roster entry is the family-file edit noted
  under Worker ownership).
- The cross-cutting sync surface enumerated above: `README.md`,
  `docs/INDEX.md`, `docs/TAXONOMY.md`, `tess-tui/src/app_ui.rs`,
  `tess-gui/src/ui/tests.rs`, `tess-core/src/experimental.rs` (when
  applicable), and the pinned integration tests.
- `docs/history/CHANGELOG.md` — append-only, integrated by the
  orchestrator.
- `docs/ROADMAP.md` (queue status flips) and `PROPOSED.md` (dossier
  annotations).
- Every other family's files, `tess-core`, `tess-tui`, `tess-gui`.
  Adding a tiling never requires UI code (parameters are
  self-describing); if a brief seems to, stop and report — the design
  is wrong.

A brief whose *goal* is itself cross-cutting (a core trait, taxonomy,
UI feature) is not dispatched this way — run it solo on the affected
files with family work paused there.

**M-number allocation is orchestrator-only.** Workers do not know
their M number and never write changelog entries; numbers are assigned
strictly sequentially at integration (the last entry in
`docs/history/CHANGELOG.md` is the head). The worker's report proposes
the commit-message body; the orchestrator writes the final
`M<n>: <name> tiling (<vertex figure>)` subject.

**Worker report** (what "done" means):

1. Diff-scope statement: exactly the owned files, nothing else.
2. Verification evidence, programmatic only — the Python battery's
   numbers (area sums, edge parity, orbit censuses, dissection counts)
   and the Rust test list with exact pass counts. A visual look is
   recon, never evidence.
3. Expected census deltas (family n → n+1; built-ins; memberships;
   per-tab sizes; `LatticeTiling`? → the `TILINGS` row carries the
   culling label, islamic additionally gets its `LATTICE_ORDER` entry).
4. Proposed commit-message body (lattice, cell contents, verification).

**Integration checklist** (orchestrator, per landing):

1. Scope check: `git diff --stat` shows only owned files.
2. `cargo check --workspace` zero warnings; **targeted suites/guards
   green before the commit**. The full-workspace suite runs
   **asynchronously after the landing** as a bounded parallel pool at the
   merged tip; failures are backed out or repaired in follow-ups — never
   block a tiny iteration on hours of full-suite wall time (user
   directive 2026-12-11).
3. Guards green (`family_docs_match_registrations`,
   `tiling_docs_match_registry`, `readme_matches_registry`,
   `registry_groups_are_complete_and_canonically_ordered`). No culling
   wiring needed: the `TILINGS` row carries the culling label
   (post-X1); the islamic `LATTICE_ORDER` entry is part of the
   worker's family-file edit.
4. Shared-file updates: README census + per-tab prose + family-table
   count, `docs/INDEX.md` size, ROADMAP status flip, PROPOSED
   annotation, CHANGELOG append.
5. Assign `M<n>` and land **one commit per tiling** with the
   shared-file updates folded in — the M-commit is the unit of history.
6. **Impact-scoped verification:** declare the touched module's test
   surface and run only that. `scripts/impacted_tests.sh` derives the
   commands from the changed paths (module prefix or integration binary);
   cross-cutting census/doc guards run only when registry/docs move. The
   whole-workspace suite is the asynchronous merged-tip insurance pool,
   not an iteration gate.

**Seeds:** main/largest tile = 0, other classes 1, 2, …; "pattern" color
= `seed % 8`, "proto" = `proto % 8` (8-color palette in
`tess-core/src/paint.rs`).

## Conventions

- One commit per tiling, message `M<n>: <name> tiling (<vertex figure>)`
  with a body stating the lattice, cell contents, and the verification
  performed (the tiling's family doc `docs/families/<family>.md` records
  the same per-tiling details).
- Keep `cargo check --workspace --all-targets` warning-free (the
  `--all-targets` matters: plain `cargo check` skips `#[cfg(test)]`
  modules, where warnings otherwise hide).
- Tile budget: `MAX_TILES = 250_000` (`lattice.rs`) — exceeding it
  returns the "too many tiles for this view — zoom in" message, which the
  GUI shows on-canvas; keep generators cheap (the GUI regenerates every
  frame).
- No CI, no rustfmt/clippy config, no pre-commit hooks — `cargo fmt`
  defaults only.

## Environment quirks

- `/tmp` is wiped between sessions; use `/tmp/opencode` for scratch.
  Verification scripts (rth_check.py, tt12_*, th13_check.py, svg2png.py —
  a stdlib SVG→PNG rasterizer for inspecting exports) were kept there and
  are the templates to copy.
- Python 3.12, **stdlib first** (no shapely/cairosvg; PIL is installed on
  the dev host and recent battery pixel-censuses use it — verify imports
  before relying on them). Cap experiments at ~240 s.
- Long shell/commit messages can be garbled by transcript rendering —
  always re-verify file/commit state on disk after big writes
  (`grep -c`, `wc -l`, `git log -1 --format=%B`).
