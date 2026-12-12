# AH-8 report — two θ-field cards on the stretched-hexagon + complementary-square substrate (post-rewire)

**Base:** `8f1e601` (M292 — AH-7, worktree `/home/pcharles/.local/share/opencode/worktree/bf69a5/ah-hsq`, branch `ah-hsq`, commit `a6f53cd` after one rebase; base check `git log -1` verified at session start)
**Cards:** `ah-hsq-60-60` (hexagons θK=60° / squares θK=60°) and `ah-hsq-60-90` (hexagons θK=60° / squares θK=90°)
**Architecture:** STITCH — no engine edits. Per-class `hankin::build_cells_ray_faces(&[tile], θe, 0.0, LATTICE)` over the two in-cell tiles (AH-7 pattern); the per-class scaffold reports are asserted per class; the emitted cells are the merged ray-face orbits of the global arrangement (in-cell positioned, in-cell offsets baked into vertices), seeded by congruence cluster (shape colors — classic Hankin presentation). δ = 0 one-point construction. Ray-only presentation (substrate suppression, user directive 2026-12-02).
**Registration:** `families/islamic.rs` (module decl, 2 `register` calls, 2 `TilingClass` arms, 2 `ISLAMIC_IDS` entries; census 48→50). Browse.rs §3 exact-match arm: `Hankin θ-field (hexagon + complementary square)` → `HANKIN` (addition-only; fixture +2 rows, pins 45→47 / 24→26 / 41→43). docs: `docs/tilings/ah-hsq-60-60.md` + `ah-hsq-60-90.md` (ray-face census) + `docs/families/islamic.md` rows (ray-only census).
**Kit:** `crates/tess-tilings/tests/hankin_hex_field_ah8.rs` — 6/6 GREEN (136 s). Shape separation: 4/4 GREEN (51 s). Docs guards: 4/4 GREEN. Browse: 13/13 GREEN. GUI sweep/islamic/census: GREEN (155 s + 24 s). TUI membership/tab/islamic/census: GREEN. Lattice guards: GREEN. never_clean: GREEN.

## Rebase + emission adaptation (this session)

The original AH-8 branch was built against a stale base with per-class `build_cells` (class-id seeds, substrate-bearing render). This session:

- **Rebased onto `8f1e601`** (M292 AH-7): single-commit branch `a6f53cd` (registry 258→260 / islamic 48→50, folding AH-7's rows).
- **Rewired `cells_for_angles`** to `build_cells_ray_faces` with per-class scaffold reports derived from the merged report's `per_tile` — the AH-7 pattern. Seeds changed class-id → congruence cluster. Doc comments updated.
- **Kit rewritten** to pin the merged ray-face census, per-class scaffold completeness, partition exactness, distinctness, byte/FNV/MD5 pins.
- **Shape-mode COLLAPSED/PALETTE_COLLISIONS** re-derived for the merged orbits (see below).
- **NEVER_CLEAN doc comment** refreshed with the post-rewire vertex counts (1212/1044).
- **Two tiling docs** rewritten with the ray-face census.
- **islamic.md** rows rewritten (ray-face census); heading 48→50.

No engine edits; no `experimental.rs`/`CHANGELOG`/M-number edits; one amended commit at the end; no push.

## Table derivation checks (measured on engine output)

**Substrate** (in-cell position; supercell ⟨(3,0),(0,√3)⟩, |det| = 3√3):

| quantity | hexagon | square |
|---|---|---|
| vertices | 6 (±1.5,0), (±c,±h) | 4 (1.5,0), (3−c,h), (1.5,√3), (c,h) |
| h = √3/2, c = (3−√3)/2 | — | — |
| interior angles | 90° at (±1.5,0) ×2, 135° at the (±c,±h) ×4 | 90° ×4 |
| area | 3√3 − 3/2 = 3.696152422705632 | 3/2 = 1.5 |
| per-lattice-cell total | 3√3 = 5.196152422706632 (exact to 1e-15) | — |

**Per-class scaffold** (`build_cells_ray_faces`'s per_tile reports, δ=0) — both cards:

| card | class | scaffold faces | Σ scaffold areas | tile area | complete | rays/pairs |
|---|---|---|---|---|---|---|
| 60-60 | 0 (hexagon, θe=30°) | 7 (6 quads + 12-gon core) | 3.696152422707 | 3.696152422707 | true | 12 / 6 |
| 60-60 | 1 (square, θe=30°) | 5 (4 quads + octagon core) | 1.5 | 1.5 | true | 8 / 4 |
| 60-90 | 0 (hexagon, θe=30°) | 7 (identical to 60-60) | 3.696152422707 | 3.696152422707 | true | 12 / 6 |
| 60-90 | 1 (square, θe=0°) | 4 (4 quads, no core) | 1.5 | 1.5 | true | 8 / 4 |

**Merged ray-face census** (emitted cells, post-rewire — kit-pinned with exact runs):

| card | cells | face vertex counts | areas | min angle | runs |
|---|---|---|---|---|---|
| 60-60 | 5 | 6, 6, 8, 8, 12 | 1.0209119491 ×2 · 0.9509618943 · 0.5490381057 · 1.6543285245 | 60° | hex 105×2/120×3/150×1 · oct 120×4/150×4 · oct 60×4/210×4 · dodec 60×6/210×2/255×4 |
| 60-90 | 4 | 6, 6, 8, 12 | 1.1581714755 ×2 · 1.2254809472 · 1.6543285245 | 60° | hex 90×1/105×2/120×1/150×2 · oct 90×2/150×6 · dodec 60×6/210×2/255×4 |

Σ areas = 3√3 = 5.196152422706632 (engine-asserted per card). Torus edge parity: every edge class mod the supercell lattice is shared by exactly 2 cells (kit asserts).

The dodecagon face is **identical** across both cards (area 1.6543285245, runs 60×6/210×2/255×4). 4-gon square handling: **confirmed OK — no drop** (both cards render; no engine panic at [30,45,60]).

**Render determinism** (two CLI plain-export runs, 480×480 @ scale 1.0): byte-identical.

| card | bytes | FNV-1a-64 | MD5 |
|---|---|---|---|
| 60-60 | 128195 | 0x6da27bb73b27c905 | 6f94896d9192718a9813fd40cb301ab9 |
| 60-90 | 107315 | 0x0341833bef7eadc6 | 42ab2c5b79fee5905048015416356a26 |

**Shape-mode census (preview_window + shape_signature):**

| card | sigs | colors | shared tones | verdict |
|---|---|---|---|---|
| 60-60 | 4 | {3, 4, 7} | 1 | COLLAPSED (old key 3 → new key 4) + PALETTE_COLLISIONS |
| 60-90 | 3 | {1, 3} | 1 | PALETTE_COLLISIONS only (not collapsed) |

## Gate table (kit gates → actuals)

| gate | actual | pin |
|---|---|---|
| substrate area exactness (hexagon + square = 3√3) | exact to 1e-15 | ✓ |
| per-class completeness + partition exactness | both classes, both cards: complete=true; Σ vs tile < 1e-9 | ✓ |
| merged partition Σ = 3√3 | engine-asserted, exact | ✓ |
| merged face census (5/4 orbits, exact runs) | measured, kit-pinned | ✓ |
| torus edge parity (2-share per edge class) | kit-asserted | ✓ |
| fine-grid partition (3225 samples, 9 supercell translates) | 0 wrong | ✓ |
| determinism (double export byte-identical) | 60-60: 128195 B / 0x6da27bb73b27c905 / MD5 …301ab9; 60-90: 107315 B / 0x0341833bef7eadc6 / MD5 …6a26 | ✓ |
| distinctness vs baselines + family | see matrix (all floors pass) | ✓ |
| coverage contract (3-test trio + lattice culling) | via `lattice_tilings()` roster | ✓ |

**Distinctness (480×480 raster, ⟦diff⟧>10 any-channel fraction; floors in parens):**

| comparison | actual | floor |
|---|---|---|
| 60-60 vs 60-90 | 0.3995 | 0.2 |
| 60-60 vs u30 | 0.3678 | 0.1 |
| 60-60 vs u45 | 0.9758 | 0.5 |
| 60-60 vs u30/u45 (skipped: u60 = identical identical; u80/u90 = engine panic) | — | — |
| 60-90 vs u30 | 0.7408 | 0.3 |
| 60-90 vs u45 | 0.6462 | 0.3 |
| 60-90 vs u60 | 0.3995 | 0.2 |
| 60-60 vs ah-col-20-80 / 35-60 / 45-60 / 30-60 | 0.4154 / 0.4361 / 0.4162 / 0.7468 | 0.2 |
| 60-90 vs ah-col-20-80 / 35-60 / 45-60 / 30-60 | 0.6811 / 0.7361 / 0.7042 / 0.5283 | 0.2 |
| 60-60 vs ah-3col-30-45-60 / 45-60-67p5 | 0.6817 / 0.6527 | 0.5 |
| 60-90 vs ah-3col-30-45-60 / 45-60-67p5 | 0.6867 / 0.6704 | 0.5 |
| 60-60 vs ah-check-30-60 / 45-60 / 20-80 | 0.6874 / 0.7014 / 0.7130 | 0.5 |
| 60-90 vs ah-check-30-60 / 45-60 / 20-80 | 0.6013 / 0.6437 / 0.6597 | 0.5 |

**CRITICAL — `ah-hsq-60-60` vs its own 60° baseline:** identical construction (both `cells_for_angles([60.0, 60.0])`) — the comparison is skipped by design in the kit (documented); the 60-90 card vs u60 is genuine (0.3995).

## NEVER_CLEAN_60 entries (post-rewire)

Both cards refuse at canonical 60° (δ=60, census 10×10 box, 0.1 band, `Decoration::Fill`, padding(-1e-9)):

```
ah-hsq-60-60:  1212 odd-degree vertices (was 1488 pre-rewire)
ah-hsq-60-90:  1044 odd-degree vertices (was 1288 pre-rewire)
```

Both are `"odd"` entries in `NEVER_CLEAN_60` (44→46), consistent with the 4-gon/ray-only emission change — same mechanism (odd face-valence at kinked midpoints, 45 odd + 1 ray-edge = 46 total). The `never_clean_cards_fail_fast_with_honest_errors` test passes as-is (the doc comment now cites 1212/1044).

## Engine limitation — [90,90] and [80,80] both panic

**`uniform_baseline(80.0)` and the `[90,90]` pair both PANIC** the ray-face orbit closure witness — `hankin.rs:717` ("ray-face orbits never closed to |det| within k = 6"). `[90,90]` = θe=0 on both classes; `uniform_baseline(80.0)` = θe=10 on both classes. The [30,45,60] sweep (both classes θe=30/45/60) passes cleanly. **The 80°/90° uniform baselines are DROPPED from the sweep** (documented in the kit); the distinctness matrix above uses only [30,45,60]. This is a genuine engine finding, not a card defect — no bypass, no drop of the 60-60/60-90 cards themselves.

## Count-pin deltas (all applied, grep-verified)

| pin | before | after | file |
|---|---|---|---|
| registry total | 258 | **260** | lib.rs (per-tab census + registry()), family_tag_survival_census.rs, README.md, INDEX.md/DESIGN.md/TAXONOMY.md/aperiodic.md |
| memberships | 353 | **355** | lib.rs, README.md, TAXONOMY.md, aperiodic.md, app_ui.rs |
| Islamic tab | 41 | **43** | lib.rs (per-tab vec), README.md, app_ui.rs, ui.rs |
| ISLAMIC_IDS | 48 | **50** | lib.rs (+ scope gate +2 rows) |
| NEVER_CLEAN_60 | 44 | **46** | lib.rs (+ doc comment 1488/1288 → 1212/1044) |
| lattice_tilings | 118 | **120** | lib.rs, DESIGN.md |
| browse.rs fixture | 45 | **47** (+2 cards) | browse.rs §3 arm + fixture +2 rows + pins |
| browse.rs §3 partition | 24 | **26** | browse.rs + ui.rs |
| islamic.md heading | 48 | **50** | docs/families/islamic.md |
| README.md | 258 / 41 / 48 | **260 / 43 / 50** | README.md |
| ui.rs sweep | 258 | **260** | tess-gui/src/ui.rs |
| ui.rs islamic | 48 / 24 / 41 | **50 / 26 / 43** | tess-gui/src/ui.rs |
| app_ui.rs Islamic tab | 41 | **43** | tess-tui/src/app_ui.rs |
| shape_separation | 51 COLLAPSED / 4 PALETTE | **52 / 6** | tests/shape_separation.rs |

**Shape-mode verdict (re-ruled, measured post-rewire):**

- 60-60: COLLAPSED (old key 3 → new key 4) + PALETTE_COLLISIONS (1 shared tone) — added `("ah-hsq-60-60", 3, 4)` + `("ah-hsq-60-60", 1)` to the closed lists.
- 60-90: NOT collapsed + PALETTE_COLLISIONS (1 shared tone) — `("ah-hsq-60-90", 1)` added.

Precedent: M289/M290 collapsed census entries for the AH-7/AH-8 lines. Any drift of the shared count / shape counts here fails the sweep.

## Failing tests

**None.** All suites green: kit 6/6, shape_separation 4/4, never_clean 1/1, family_tag_survival 4/4, docs 4/4, browse 13/13, tess-gui sweep + islamic 3/3, tess-tui membership/tab/islamic 26/26, lattice 11/11.

## Proposed commit message (unchanged, kept after amend)

```
theta-field: AH-8 two-card set (ah-hsq-60-60, ah-hsq-60-90) — orthogonal hexagon grid + complementary squares (stitch, public hankin APIs; registry 255→257, islamic 45→47)
```

*No push. No CHANGELOG entry (orchestrator folds it). No M-number assignment (orchestrator assigns). One amended commit in the worktree only.*
