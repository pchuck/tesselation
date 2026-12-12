# AH Job 1 — per-class θ-field engine + 4 alternating-hexagon cards (ah-*)

Worktree `/home/pcharles/.local/share/opencode/worktree/bf69a5/ah-field`, base `9708b26` (= main tip at dispatch). Date 2026-12-02. Brief: `.scratch/pane-rebuild/AH-BRIEFS.md` Job 1 (E1–E6).

## What landed

### E1 — engine entry (`tess-tilings/src/families/islamic/hankin.rs`)

`pub fn build_cells_theta_field(tiles: &[&[Vec2]], theta_e: &[f64], delta: f64) -> (Vec<Cell>, HankinReport)` — one greedy-inference contact angle per tile class (`theta_e.len() == tiles.len()`, per-class `tile_faces(tile, theta_e[c], delta)`), cells returned class-contiguous. `build_cells` now delegates with a uniform slice; backward-compatibility is proven, not asserted:

- `theta_field::uniform_field_is_byte_identical_to_scalar_build` — every vertex bit + report bit identical through both paths (4 substrates × angle/δ sweep).
- `theta_field::mixed_field_reproduces_scalar_reports_per_class` — per-class `TileReport`s from a mixed field equal those of scalar `tile_faces` calls.

Convention: card θ values are θK (Kaplan contact angles); the engine takes θe = 90 − θK (engine ray-vs-edge convention).

### E2 — family + cards (`families/islamic/hankin_hex_field.rs`)

TILE_0 (unit hexagon, `hankin_hex.rs`, visibility raised `pub(crate)`→`pub`) copied per class; one-point contacts δ = 0; Cell seed = class id; `SeedPattern::Uniform`, `ColorMode::Pattern`, similarity map (`SIMILARITY_PARAMS`).

| card | θK per class | engine θe | coloring | lattice | declared group |
|---|---|---|---|---|---|
| `ah-3col-30-45-60` | 30/45/60 | 60/45/30 | c=(m+2n) mod 3 | ⟨(3,0),(1.5,3√3/2)⟩, reps 0,a1,2a1 (det 9√3/2) | p3m1 |
| `ah-3col-45-60-67p5` | 45/60/67.5 | 45/30/22.5 | c=(m+2n) mod 3 | same | p3m1 |
| `ah-col-45-60` | 45/60 | 45/30 | c=m mod 2 | ⟨(3,0),(0,√3)⟩, reps 0,a1 (det 3√3) | pmm |
| `ah-col-30-60` | 30/60 | 60/30 | c=m mod 2 | same | pmm |

Colorings verified algebraically (kernels of c: index 3 / index 2 of the hexagon-centre lattice) and empirically (in-module seed tests; class-contiguity of `field_cells`). Wiring: `islamic.rs` (module, 4 `register()`, 4 classification arms via `hankin_greedy`, `lattice_tilings()`, census IDS, `r.len()` 39→43), `lib.rs` `ISLAMIC_IDS` 39→43 (+ scope gate renamed/repinned), census/README/INDEX/TAXONOMY/aperiodic-status/DESIGN count pins 249→253 built-ins, 344→348 memberships, 39→43 islamic, 109→113 lattice tilings, docs/tilings/ 249→253 files.

Registration placement: the four cards register at the END of the §3 (Hankin) run — after `hankin-hex-motifs`, before the §4 najm block — carrying `method = "Hankin greedy inference"` so `browse::islamic_section_key` buckets them under §3. Placement mattered: registering them at the tab end (after §4) split §3 into two non-contiguous runs and the TUI grid plan (maximal-run headers) then rendered "§3 — Hankin constructions" twice; tess-tui's `islamic_grid_plan_surfaces_tess_core_section_keys` (untouched forbidden file) passes again with the §3-run placement, and the tab keeps its four contiguous section runs.

### NEVER_CLEAN_60 census (`lib.rs`)

All four cards MEASURED at the canonical 60° wall map: Fill refuses with the named **odd-degree** gate — 11160 / 16600 / 11120 / 3480 odd-degree vertices in the census region (per card, kit-measurement log in `kit-evidence.txt`). Appended as `("id", "odd")` ×4; array 35→39; census prose 34→38 odd-degree. No card ever-cleans at 60 (no omission cases).

## E4 gates — `tests/hankin_hex_field_ah.rs` (5 tests, all pass, 17.77 s)

Full measured output pinned in `kit-evidence.txt`. Summary:

1. **Per-class completeness**: every class of every card closes at its own angle — 12 rays, 6 pairs, 7 faces (tricolor 21 faces/supercell ×3 classes… per-cell = classes × 7, matches doc claims 21/21/14/14).
2. **Exact partition**: |Σface areas − tile area| < 1e−9 for every class of every card (asserted in `field_cells` and re-asserted in the kit).
3. **Determinism + pins**: two independent SVG renders per card byte-identical (in-test, and two CLI exports each — see Exports). In-test MD5 is self-verified against RFC 1321 test vectors (`md5_is_rfc1321`). Pins (FNV-1a-64 + MD5 of the kit outline render, wall 45°, band 0.1, region (−15,−15)-(15,15), two-tone):

   | card | FNV-1a-64 | MD5 | bytes |
   |---|---|---|---|
   | ah-3col-30-45-60 | 0xc993aab04fbbb759 | 20f7f65eb15e77b370c7c131464a13c4 | 2 322 565 |
   | ah-3col-45-60-67p5 | 0x353457a59c6babe3 | 945412ff5e7f31a73a210579392b3b71 | 3 432 831 |
   | ah-col-45-60 | 0xa16378ef7bb648fb | d47451f85ffeffb29a52a24cfbdf2b3c | 2 628 397 |
   | ah-col-30-60 | 0xc177243d817c394f | 407894f1ac7f2b8a7c7178899c74ad7a | 2 029 977 |
   | uniform-45 (baseline) | 0x102bb6fcd543b61e | 04f0b126fe69e01fca6d4c8ca9a4f46f | 2 069 484 |
   | uniform-60 (baseline) | 0x11178e1a0bb27da1 | 951b59d565a9b08e4deec5c50369e5b6 | 1 918 359 |

   The baselines run the SAME `build_cells_theta_field` path with uniform vectors and are NOT registered cards; the persisted `ah-uniform-45.svg`/`ah-uniform-60.svg` (via `examples/ah_field_uniform_baseline.rs`) hash identically to these pins — cross-check that the two render routes agree byte-for-byte.

4. **Distinctness matrix** — 480×480 raster of the same `DecorationPlan` (in-test painter, ink = BORDER (30,30,46), paper = BACKGROUND (40,42,58)), pairwise any-channel |Δ|>10 fraction of 230 400 px, floor 0.1 %. 15 pairs, minimum **1.3715 %** (ah-col-45-60 vs uniform-45 — tightest under the wall-overlay view, where face fills are absent); maximum 15.16 % (uniform-45 vs uniform-60). Full matrix in `kit-evidence.txt`. All 6 renders pairwise distinct. (Per the orchestrator ruling the *canonical* persisted matrix is recomputed from the flag-free exports in Exports below: minimum 15.1970 %, closest pair ah-col-45-60 vs ah-col-30-60, with a column-lattice stripe explanation; the in-test decorated matrix stands as overlay-study evidence.)
5. **Symmetry probe** — ±5-lattice-window D6 face-multiset probe adapted to class-tagged faces (face key = class id + 1e−6-quantized centroid + lex-min quantized vertex ring; radius-8 centroid disk about origin; provenance: the `hankin-3-6-3-6` doc-only D6 law, re-implemented class-tagged). Surviving elements (measured):
   - ah-3col-30-45-60 (541 faces): {e, rot120, rot240, reflect@30°, reflect@90°, reflect@150°} — D6 subgroup of order 6 = **p3m1** (rot60 permutes classes 1↔2, fails as class-tagged)
   - ah-3col-45-60-67p5 (535 faces): same 6 elements — **p3m1**
   - ah-col-45-60 (539 faces): {e, rot180, reflect@0°, reflect@90°} — order 4 = **pmm** (rot60/rot120 slide columns into unlike-class positions)
   - ah-col-30-60 (539 faces): same 4 — **pmm**
   - uniform-45 / uniform-60 (547 faces): all 12 D6 elements — p6m (control sanity)

   Measurements match the algebraic derivation exactly; declared `WallpaperGroup`s (P3m1/Pmm) stand; docs state the surviving sets.
6. **Build + suite**: `cargo check --workspace --all-targets` — 0 warnings, 0 errors. `cargo test --workspace` — see below.

## Exports (this directory)

**Canonical set is FLAG-FREE** (orchestrator ruling (ii), 2026-12-02). `--strapwork` was verified LIVE on these cards in the decoration pass — `ah-col-45-60` `--strapwork 45` vs `60` (both `--decoration outline`) md5 `106e895c54cbd480d0cb2e5668bc2db1` vs `04f5234803ff6de632161155401f3854` — so the persisted artifacts are the plain CLI renders:

```
target/debug/tess-tui export --tiling <id> --width 480 --height 480 --out <id>.svg
```

| file | MD5 | two-run identity | vs decorated-45 |
|---|---|---|---|
| ah-3col-30-45-60.svg | ee2ed71c532866f479956b4301558ddd | ✓ byte-identical (.r2.svg) | ✓ differs |
| ah-3col-45-60-67p5.svg | dc578da387b21bc10ac386bd42cf9fbb | ✓ (.r2.svg) | ✓ differs |
| ah-col-45-60.svg | f5d4ff15c8500eae94d2d7897e81a05b | ✓ (.r2.svg) | ✓ differs |
| ah-col-30-60.svg | 6d5fc16c74f2cde8d3077d17ebb9cbf9 | ✓ (.r2.svg) | ✓ differs |
| ah-uniform-45-plain.svg | 1d50c84244efb44521e03e720aec964d | ✓ (example re-run) | — |
| ah-uniform-60-plain.svg | 74d323a3b16ad75ff07ebd9aa6f24392 | ✓ (example re-run) | — |

Baselines are not registry cards; their plain renders come from `examples/ah_field_uniform_baseline.rs`, which mirrors the CLI flag-free path exactly (empty walls, `render_svg_with_walls_orbits_aperiodic_marks_insets`, `ColorMode::Pattern`, world-height-20 square window, viewBox 20×20 — identical scaffold to the CLI card exports).

**Flag-free 480×480 distinctness matrix** (Chrome PNGs of the six files above, pairwise any-channel |Δ|>10 fraction of 230 400 px; `matrix_flagfree.py`): minimum **15.1970 % (ah-col-45-60 vs ah-col-30-60 — the closest pair)**, maximum 70.9861 %; all 15 pairs distinct. Full table in `kit-evidence.txt`.

Closest-pair structural explanation (measured, `structural_flagfree.py`): the two column cards share one supercell ⟨(3,0),(0,√3)⟩ and one column 2-coloring (c = m mod 2); one column class carries the same angle (60°) in both, only the alternating class differs (45° vs 30°). The diff-pixel column profile across x is strongly striped — peak/mean 3.18, 112/480 columns > 2× mean, autocorrelation first peak at exactly **72 px = 3 world units × 24 px/unit, the alternating-column lattice period** — i.e. differing pixels concentrate on the alternating 45°/30° columns while the shared-60° column regions agree (84.80 % of pixels equal channel-wise). At the vector level 600/1818 fill-face paths are byte-identical between the two files (33.0 %), the highest card-vs-card coincidence except pairs sharing an entire class angle with a uniform baseline (ah-col-45-60 vs uniform-45: 609 identical faces; ah-col-30-60 vs uniform-60: 609) — consistent: same angle at the same sites reproduces exactly those faces. (The decorated outline study had reported the closest pair as ah-col-45-60 vs uniform-45 at 1.3715 %; that was a property of the wall-overlay render, where face fills are absent.)

PNGs: ImageMagick `convert` has a broken SVG delegate here (renders 20×20 garbage); rasterized with headless Chrome (`--headless=new --screenshot --window-size=480,480`). In the plain renders the SVG palette fills land pixel-exact (no Chrome color-management shift for these colors), so the artwork census is a direct palette match — every render carries full artwork:

| file | MD5 | face-fill px (of 230 400) |
|---|---|---|
| ah-3col-30-45-60.png | 32c862a3ee679f6692223d5cbfe13156 | 149 380 (64.8 %) |
| ah-3col-45-60-67p5.png | 9d84209036b1c7d3541d3358d91ecc89 | 140 911 (61.2 %) |
| ah-col-45-60.png | 488139815d949bb2ec6b600cc1409c75 | 144 963 (62.9 %) |
| ah-col-30-60.png | 6d8d692addedc7fb80dda8db0256c661 | 150 136 (65.2 %) |
| ah-uniform-45-plain.png | 339ed49d4ca73d83c339e46320c3635e | 148 746 (64.6 %) |
| ah-uniform-60-plain.png | eaf5db0a7bdbbce8976925606055ea93 | 159 427 (69.2 %) |

**Decorated strapwork study (superseded as canonical, retained in `decorated-strap45/`)**: the earlier CLI set (`--strapwork 45 --decoration outline`) — ah-3col-30-45-60 b48bf02f16455e34011c7f57fee96bb8, ah-3col-45-60-67p5 8a81c5a4c847eaf96f6e695709211b67, ah-col-45-60 106e895c54cbd480d0cb2e5668bc2db1, ah-col-30-60 44d22e655fb4f41f7094938401484d7d, each double-export byte-identical — plus the decorated uniform baselines (md5 = the in-test kit pins, cross-route check: `examples/` outline route ≡ CLI decorated route) and their Chrome PNGs (ink-side census 54.4–66.2 %, ink (35,37,52)-vs-paper (40,42,58) nearest rule — Chrome color-manages BORDER (30,30,46)). The in-test decorated pins (SVG_PINS in the table above, gate3 matrix in `kit-evidence.txt`) remain valid decoration-overlay study evidence: cell geometry is fixed at construction (constructor angles), the flag only re-angles the wall map.

## Shape weights — validator verdict (NO SWAP)

**Ruling executed per orchestrator protocol 2026-12-02.** `SHAPE_SLOT_WEIGHTS` is
**untouched** in this landing. The validator ran (full per-tile slot census, 359 884
tiles over the registry under a reference table) and slot flips are **> 0** for
existing cards under any table that fixes my cards' preview-window collisions, so the
swap is withheld and the decision material reported here.

**Evidence (corpus `.scratch/shape-weights/`):**

1. **The M273 two-tone pins are provably shape-weights-independent** — census + code
   reading: `pattern_class` is `family_slot` (pinned branch) or `seed % 8`; the three
   shape-class family-slot fallbacks (`uniform_polygon_slot`/`penrose_slot`/`andritz_slot`)
   **never fire** registry-wide (0 of 359 884 tiles); `two_tone_slot` is a pure centroid
   hash. Pattern-mode slot flips = 0 under ANY shape table. The blast radius of a swap is
   exactly `ColorMode::Shape` (303 592 slot / 171 213 parity flips across 225 / 168
   existing cards under the reference table) and the orbit fallback `shape_class % 4`
   (159 076 slot / 109 870 parity flips across 137 / 119 cards).
2. **k ≤ 4 fixes are exhausted-empty** — exhaustive scans for weight tables differing
   from W0 in ≤ 4 slots that satisfy parity preservation (all existing card windows) +
   injectivity (my 4 windows): k=1 (336 candidates), k=2 (all slot pairs), k=3
   (C(48,3) two-stage), k=4 (C(48,4)=194 580 quads × 7⁴ delta vectors, vectorized).
   No solution (`k4_global.log`).
3. **Full slot-preservation re-derivation is INFEASIBLE (CP-SAT, `solve_preserve.py`)** —
   preserving the exact W0 slot of all 743 distinct existing-card signatures (both
   views) + the 6 class pins + injectivity on my 4 windows. Witness pair: in
   `ah-3col-30-45-60`'s window, the concave 90°/210° dodecagon
   `(12,1570796,1000000,3665191,…)` (also in `hankin-hex-two-point`, both views) and the
   30-60-90 triangle `(3,523599,577350,2094395,…)` (also in `ih40-p6m-triangle`,
   `kuniform-dual-n2`, `pic-3-12-12`, `triakis-triangular`) both carry fixed slots and
   collide.
4. **The orchestrator's own constraint set — parity preservation on all existing pairs
   + injectivity on the 3 ah-* collisions — is also INFEASIBLE (CP-SAT,
   `solve_parity.py`: P+S1+S3+S4 alone SAT, adding my-window separations → INFEASIBLE)**.
   The same witness pair: both signatures live in existing PREVIEW windows, so neither
   slot may move under parity preservation, yet their collision is inside my window.
   The unconstrained minimum is Hamming k=42 (`table_feas.npy`), i.e. 42 of 48 weights.

**Consequence.** My two 3col windows share palette tones under the untouched table:
`ah-3col-30-45-60` (5 shape classes / 4 tones) and `ah-3col-45-60-67p5` (6 classes /
4 tones). These are catalogued as a closed, count-pinned **`PALETTE_COLLISIONS`**
exception in `tests/shape_separation.rs` (the assert now exempts exactly this list and
pins the shared-tone counts; any other card colliding still fails). Their COLLAPSED
census rows land (`ah-3col-30-45-60` (4,6), `ah-3col-45-60-67p5` (2,6),
`ah-col-45-60` (2,4); `ah-col-30-60` does not collapse). Sweep green 4/4.
The Shape-mode *appearance* of the two cards is honest (distinct classes differ in at
least one channel unless tone-shared); only two class pairs share a color.
**For the orchestrator to get collision-free 3col cards**, one of: (a) accept repaint
on existing cards (parity flips > 0), (b) re-derive weights with a richer signature, or
(c) change these two cards' tile sets. None is in this job's scope.

## Suite

**Rebase record.** The base moved 9708b26 (249-base) → **f61b32d** (M286 `ah-col-20-80`,
M287 pane removal, M288 `ah-col-35-60`; registry 251) mid-finalization. The work is one
commit (`a5ddb2e`, rebased) on top of f61b32d. Ten files conflicted — all count/
registration overlaps — resolved to base+4 arithmetic: registry **255**, memberships
**350**, Islamic family **45**, Islamic tab **38**, lattice **115** (M286/M288 each
added their card to `lattice_tilings`; 111 at their tip + my 4), `NEVER_CLEAN_60` **41**
(40 odd + 1 ray-edge), `ISLAMIC_IDS` **45**, COLLAPSED **49 rows** (44 at 249-base +
their 2 + my 3), docs (README/INDEX/TAXONOMY/DESIGN/islamic.md/aperiodic.md) same
arithmetic. My 4 registrations sit at the END of the §3 run (after their two θ-field
cards, before najm) as before.
- **browse.rs section-key arm: no change needed** — my cards classify via the
  `hankin_greedy` helper, method "Hankin greedy inference", an existing §3 arm of
  `islamic_section_key` (M286/M288 needed new arms for their new method strings).
  But the browse.rs **count pins escalate +4 at orchestrator surgery**: fixture-family
  census 38 → 42, §3 hankin 17 → 21 (family-wide and on-tab), on-tab Islamic 32 → 36,
  first-appearance runs vec §3 entry 17 → 21. Not touched here (tess-core test pins,
  orchestrator lands them).
- `paint.rs`: untouched except their M288 doc line rides in the base. The
  "18 of the 250 registry" PatternGuard count string is now stale at 255 — M288-side
  wording drift, not mine; flagged.

**Run 3 (post-rebase, f61b32d base) — FINAL:** `cargo check --workspace --all-targets`
**0 warnings** ✓. `cargo test --workspace --no-fail-fast`: **2,799 passed / 4 failed /
34 binaries** (exit 101), wall **18:59.25**, max RSS 1.97 GB, load 26.3 → 28.2 ambient
(`/usr/bin/time -v`, log `/tmp/opencode/ah-suite-run3.log`). The 4 failures are **exactly
the forbidden-file count pins**, each a deterministic +4 drift from my landing — no
flake, no `run_preview_job_miss_self_heals_store` re-run needed, nothing else red:

| test | site | observed → expected (= base pin + my +4) |
|---|---|---|
| `ui::tests::card_generation_sweep_covers_full_registry` | tess-gui ui.rs:5937 | 255 vs 251 |
| `ui::tests::islamic_section_keys_partition_the_registry` | tess-gui ui.rs | 45 vs 41 |
| `app_ui::tests::registry_tabs_classify_every_tiling_once` | tess-tui app_ui.rs | 350 vs 346 |
| `app_ui::tests::tab_bar_shows_all_categories_with_counts` | tess-tui app_ui.rs:2161 | Islamic 38 vs 34 (vec idx 6) |

The §3 contiguity/section-order test in app_ui.rs **passed** — my registrations land at
the end of the §3 run correctly. Tally is 2,799 vs the orchestrator's predicted 2,798:
the +1 is a main-side test addition in the M286–M288 window, not a flake. Forbidden-pin
escalation (+4 across ui.rs ×2, app_ui.rs ×2, browse.rs counts, README/INDEX, DESIGN
lattice 115, CHANGELOG) is orchestrator surgery at the ff-merge of `a5ddb2e`;
`origin/main` may have moved again — the merge base is what decides final numbers.

**Final state: READY FOR FF-MERGE.** One commit `a5ddb2e` on f61b32d, 19 files, all
in-scope; forbidden files untouched; paint.rs `SHAPE_SLOT_WEIGHTS` untouched (NO-SWAP
per the accepted PALETTE_COLLISIONS finding); worktree clean.

## Origin / pane note (pillar 3)

Original composition: the θ-FIELD idea (per-class contact angle as a creative field over a colored substrate, avenue B) built ON the existing greedy Hankin engine + tricoloring/column colorings; machinery inherited, composition original per the user's originality ruling. Unproven — evaluation pending. No pane work done here (E6 out of scope for this job beyond the evidence files).
