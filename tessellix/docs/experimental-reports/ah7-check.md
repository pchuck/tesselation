# AH-7 Report — `ah-check-30-60`, `ah-check-45-60`, `ah-check-20-80` (checkerboard family)

**Date:** 2026-12-03 · **Worktree:** `/home/pcharles/.local/share/opencode/worktree/bf69a5/ah-check-30-60/tessellix` (base `eafea3d` = M290 ray-only presentation, verified) · **Branch:** worktree (single amended commit `b39d88c`, detached, never pushed; no CHANGELOG/M-numbers)

Three new Islam-tab cards on the 6³ tricolor substrate (class = (m+2n) mod 3, supercell ⟨(3,0),(1.5,3√3/2)⟩, det 9√3/2), two-angle mapping: **class 0 (islands) → θa, classes 1+2 (θb hexagons) → θb**, zero split (δ = 0), via the AH-5/AH-6 **ray-only** recipe. Wallpaper group **p6m** (D6 two-tone-tag probe: all 12 point elements preserve the two-tone tag; not assumed). Lattice: hexagonal.

## Emission adaptation (ray-only, M290)

The AH-5/AH-6 rewire (M290, `eafea3d`) changed the presentation from per-class `build_cells` stitch + hex boundaries to the ray-only law: the paired rays of all three classes at every lattice instance are arranged jointly through `hankin::build_cells_ray_faces(&tiles, &theta_e, 0.0, LATTICE)` with **`theta_e = [90° − θa, 90° − θb, 90° − θb]`** (classes 1 and 2 both at θb), seeded by congruence cluster. The emitted cells are the merged ray-bounded faces of the global arrangement (hex boundaries dropped; substrate is construction scaffolding, not rendered). The per-class greedy pairing on the three shifted hexagon copies stays the construction scaffold — asserted per class (complete pairing, partition-exact; Σ = 3√3/2 per class). Cells are in-cell positioned (per-class coset offsets are baked in).

Registration order: 30-60, 45-60, 20-80 (after `ah_col_30_60()` in `families/islamic.rs`).

## Gate table (kit: `crates/tess-tilings/tests/hankin_hex_field_ah7.rs`, 5 gates, **5/5 pass**)

| Gate | Measured | Verdict |
|---|---|---|
| (a) table_exactness | exact table (3 coset representatives, lattice det 9√3/2, Σ faces − tile area per class < 1e-12) | PASS — 5 checks, ±3×±3 patch |
| (b) per_class_completeness_and_merged_partition | all 9 class-runs (3 cards × 3 classes): `complete=true`, Σ faces − tile area < 1e-9, tile area = 3√3/2; merged ray-face cell list: Σ orbit areas = 9√3/2 exact; torus edge parity exact (every edge shared by exactly 2 cells) | PASS — 30/36/36 edge classes (30-60/45-60/20-80) |
| (c) checkerboard_censuses_per_card | per card (identical — substrate property): patch counts [θa=17, θb=16, θb=16], θa density 0.3469 (≈1/3 + boundary), ring-alternation ok 32, class-0 islands ok 17, 96 same-θ 1↔2 adjacency endpoints, 0 same-class, 0 island-involving same-θ | PASS |
| (d) determinism_byte_and_fnv_pins | two in-process renders through the CLI plain-export route byte-identical; byte length + FNV-1a-64 pinned | PASS — **pinned** (see final pins table) |
| (e) distinctness_matrix | matrix below — all pairs above floors | PASS |

## Merged ray-face census (kit, measured, 480×480 / ray-only emission)

| Card | Faces | Min area | Min interior angle | Vertex counts | Orbit areas | Edge classes |
|---|---|---|---|---|---|---|
| ah-check-30-60 | 9 | 0.5412658774 | 60.000° | [5×6, 6×1, 12×2] | [1.948557, 1.299038, 1.299038, 0.541266 ×6] | 30 |
| ah-check-45-60 | 9 | 0.5915063509 | 60.000° | [6×6, 12×3] | [1.647114, 1.299038, 1.299038, 0.591506 ×6] | 36 |
| ah-check-20-80 | 9 | 0.6078343668 | 20.000° | [6×6, 12×3] | [2.146925, 0.738606 ×6, 0.607834 ×2] | 36 |

All three cards: 9 faces (30-60: 6 pentagons + 1 hexagon core + 2 dodecagon cores; 45-60: 6 hexagons + 3 dodecagon cores; 20-80: 6 hexagons + 3 dodecagon cores), Σ orbit areas = 9√3/2 exactly, torus edge parity exact. Per-class scaffold (unchanged engine, Σ = 3√3/2 per class): 12 rays, 6 pairs, 7 faces per class.

## Checkerboard census (kit, ±3 (m,n) patch, all 3 cards identical — substrate property)

- Patch: 7×7 hexagons (49 centers) — class counts [θa=17, θb=16, θb=16]; θa density 0.3469 (≈1/3 + boundary effect)
- Ring-alternation: **32/32** (class-1/2 centers, all ring-alternating θa/θb)
- Class-0 islands: **17/17** (no same-class class-0 adjacency; uniform θb ring)
- Same-θ adjacency endpoints: **96**, all 1↔2 (classes 1 and 2) — zero same-class, zero island-involving same-θ
- Same-class adjacency: **0** (proper 3-coloring of the hexagonal adjacency graph)

## Distinctness battery (480×480 raster, any-channel |diff|>10, pixel fraction)

### Mutual among the 3 cards — floor 0.25 (min 0.3458)
| Pair | Fraction |
|---|---|
| ah-check-30-60 vs ah-check-45-60 | 0.5462 (125842 px) |
| ah-check-30-60 vs ah-check-20-80 | 0.6349 (146270 px) |
| ah-check-45-60 vs ah-check-20-80 | 0.3458 (79676 px) |

### vs `ah-col-*` column-sweep cards — floor 0.45 (min 0.6269, vs ah-col-30-60)
| Card | vs col-20-80 | vs col-35-60 | vs col-45-60 | vs col-30-60 |
|---|---|---|---|---|
| ah-check-30-60 | 0.7796 | 0.6476 | 0.6273 | **0.6269** |
| ah-check-45-60 | 0.8137 | 0.7239 | **0.6795** | 0.7201 |
| ah-check-20-80 | 0.7760 | 0.7835 | 0.7655 | **0.7537** |

### vs `ah-3col-*` tricolor sweep — floor 0.15 (min 0.2248, vs ah-3col-30-45-60)
| Card | vs 3col-30-45-60 | vs 3col-45-60-67p5 |
|---|---|---|
| ah-check-30-60 | **0.2248** | 0.4484 |
| ah-check-45-60 | 0.6212 | **0.3552** |
| ah-check-20-80 | 0.6812 | **0.5554** |

### vs uniform baselines (θK = 30/45/60/80°) — floor 0.15 (min 0.2091, vs uniform 60°)
| Card | vs 30° | vs 45° | vs 60° | vs 80° |
|---|---|---|---|---|
| ah-check-30-60 | 0.5317 | 0.5140 | **0.4126** | 0.5674 |
| ah-check-45-60 | 0.4789 | 0.3328 | **0.2091** | 0.4673 |
| ah-check-20-80 | 0.6919 | 0.6212 | 0.5303 | **0.2786** |

**Floors carried with headroom:** mutual min 0.3458 (floor 0.25, +0.0958); col min 0.6269 (floor 0.45, +0.1769); sweep min 0.2248 (floor 0.15, +0.0748); uniform min 0.2091 (floor 0.15, +0.0591). No floor was lowered — all pass with measured margin.

## Final pins (kit, ray-only, measured and pinned 2026-12-03)

| Card | Render bytes (hex) | Render bytes (dec) | FNV-1a-64 |
|---|---|---|---|
| ah-check-30-60 | 0x211ac | 135596 | 0x5171c68470bdb8ce |
| ah-check-45-60 | 0x26a93 | 158355 | 0x3e45d90944ce2b7e |
| ah-check-20-80 | 0x26a93 | 158355 | 0xc5edfd7ffddb63ee |

The identical byte count for 45-60 and 20-80 is not a coincidence: both cards have the same face topology (6 hexagons + 3 dodecagon cores per card, 9 orbit faces); only vertex coordinates differ slightly, and the FNVs differ accordingly. The 30-60 card has genuinely different topology (6 pentagons + hexagon core + 2 dodecagon cores, 9 faces), hence its different size/FNV.

## Registration & classification (islamic tab)

- 3 cards registered immediately after `ah_col_30_60()` in `families/islamic.rs` (registration order: 30-60, 45-60, 20-80).
- Classification arms: `Some("Hankin θ-field (tricolor two-tone checkerboard)")` (new method string → **also added to the §3 section-key match** in `crates/tess-core/src/browse.rs`, next to the other θ-field arms — this addition is in scope per the brief).
- Ids appended to `ISLAMIC_IDS` (after the `ah-col-45-60`/`ah-col-30-60` tail); `NEVER_CLEAN_60` gains 3 `("ah-check-*", "odd")` entries.
- 3 catalog rows + 3 per-tiling link lines added to `docs/families/islamic.md` (rows only — heading NOT bumped, see "expected worktree failures").
- 3 per-tiling docs written: `docs/tilings/ah-check-{30-60,45-60,20-80}.md` — H1 = exact registry name; metadata line `p6m` · `hexagonal`; origin line (creative derivation on corrected Avenue-B analysis + user's checkerboard directive; inherited: Hankin contact machinery, ray-only stitch, published 6³ substrate; unproven).

## Final count pins (this worktree — all verified green)

| Pin | Value | Notes |
|---|---|---|
| Registry census (`lib.rs` `r.len()`) | **258** | registry_groups test green |
| islamic.rs `family_census_matches` | **48** (islamic ids) | family_census_matches green |
| Memberships (`isohedral`/`tab` census) | **353** | isohedral green |
| 12-tab census vec (Islamic slot, index 6) | **41** | islamic tab census green |
| `ISLAMIC_IDS` | **48** | scope_gate_covers_exactly_the_48_islamic_ids green |
| `NEVER_CLEAN_60` (odd-degree) | **44** | never_clean_cards_fail_fast green |
| COLLAPSED census (`shape_separation.rs`) | **51** | +2 (see below) |
| Lattice census (`lib.rs` `lattice_area_identity`) | **118** | lattice_area_identity_over_the_lattice_class green |
| `tiling_docs_metadata_tokens_match_registry` | 258 | docs guards |
| browse.rs §3 hankin count — both views (test-pin, report-only) | 24 | NOT edited (fixture-hardcoded; FORBIDDEN per brief) |

**COLLAPSED +2 (measured, not estimated +3):** only `ah-check-45-60` and `ah-check-20-80` appear in COLLAPSED (old vertex-count key class count 2 → new geometric-signature class count 3); `ah-check-30-60` does NOT appear — its old- and new-key class counts agree under the window (its distinct sliver/core faces are distinguishable under both keys). `PALETTE_COLLISIONS` gains exactly one entry: `("ah-check-45-60", 1)` (4 total: 3 from the AH-5/AH-6 re-derivation + 1 new).

## Expected worktree failures (documented, NOT fixed in this worktree — orchestrator reconciles at integration)

1. `tests::readme_matches_registry` — README forbidden per brief ("README census" listed under FORBIDDEN). Fails on "255 built-in tilings" vs 258. Orchestrator reconciles at rebase/integration.
2. `tests::census_surface_docs_match_registry` — same README-pin root cause (line 195: "255").
3. `tests::family_docs_match_registrations` — heading "## Implemented (45 tilings)" in `docs/families/islamic.md` not bumped (heading is ORCHESTRATOR surgery per brief, not a fast-tier row edit). Fails on heading 45 vs 48 — everything else in this guard passes.
4. browse.rs §3 test count pins (`hankin == 21`, `cards.len() == 42`, `isl.cards.len() == 36`) — the pins are **fixture-hardcoded** (`islamic_fixture()` builds from `islamic_specs()`, NOT the real registry) and unaffected by the 3 new cards. Expected real-family delta: 21→24 hankin both views (reported only; test pins are FORBIDDEN to edit). These tests pass as-is; the delta is a report-only expected-future-pin note for the orchestrator's integration pass.

## Verification record (all GREEN as of 2026-12-03, worktree working tree)

- `cargo check --workspace --all-targets` — 0 warnings.
- `cargo test -p tess-tilings --test hankin_hex_field_ah7` — **5/5 PASS** (362.65 s): table_exactness, per_class_completeness_and_merged_partition, checkerboard_censuses_per_card, determinism_byte_and_fnv_pins, distinctness_matrix.
- `cargo test -p tess-tilings --test shape_separation` — **4/4 PASS** (37.51 s).
- `cargo test -p tess-tilings --test family_tag_survival_census` — **4/4 PASS** (33.74 s).
- `never_clean_cards_fail_fast_with_honest_errors` — green.
- `cargo test -p tess-tilings --lib islamic` — **284 passed, 0 failed** (156.32 s) — includes `scope_gate_covers_exactly_the_48_islamic_ids`.
- `lattice_area_identity_over_the_lattice_class` — green (118).
- `registry_groups_are_complete_and_canonically_ordered` — green.
- `readme_matches_registry`, `census_surface_docs_match_registry`, `family_docs_match_registrations` — 3 named failures, all FORBIDDEN-scope (README content + heading bump); orchestrator reconciles at integration.

## Honest flags

- **COLLAPSED estimate was wrong (+3 → +2):** the brief anticipated 3 rows; the measured census shows 2 (30-60 does NOT appear — its 5-/6-/12-gon sliver structure is distinct under both keys). Reported as measured, not pinned as estimated.
- **byte count identical across 45-60/20-80** (0x26a93) — topology-identical pair (same 6 hexagons + 3 dodecagon cores per card), not a bug; FNVs differ.
- **The 30-60 ↔ 45-60 mutual margin (0.5462)** — both share θb = 60°; only class-0 register differs (30° vs 45°). Floor 0.25, headroom +0.2962.
- **Uniform 60° pair (45-60 vs uniform 60° = 0.2091)** — shares θb with the baseline; floor 0.15 carries with +0.0591 headroom.
- **45-60 ↔ ah-3col-45-60-67p5 (0.3552)** and **30-60 ↔ ah-3col-30-45-60 (0.2248)** — share θb = 60° with these comparators; floor 0.15 carries both.
- **The never-clean comment** for the AH-7 entries states the odd-degree gate kind without quoting a vertex count (unquantified, deliberately — a one-off census pass would be needed; not guessed).
- **Stray work in `.scratch/` (this report set)** is git-ignored via `.git/info/exclude` and will not appear in the commit.
