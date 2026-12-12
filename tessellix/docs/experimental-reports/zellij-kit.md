ALIVE-ACK — 22h(a) Moroccan piece-library FOUNDATION implementation brief
re-pinned 2026-11-30 (↻) from `97449b6` (M252 + charter) to `b7e3e94`
(M264b), dispatched at base **`9ddf1fc`** via
`DISPATCH-ADDENDUM-9ddf1fc.md` (2026-12-11). RULED content (Option B
scope, the 8-point/45° family scope, piece list, ODMs) honored frozen.

# 22h(a) zellij-kit — deliverable report

- **Dispatch base:** `9ddf1fc` (main tip at dispatch)
- **Worktree / branch:** `/home/pcharles/.local/share/opencode/worktree/bf69a5/zellij-kit`, branch `zellij-kit`
- **Commit (ONE):** `09fe9d34498a9623b7a83af9dbd8edab804cfff2`
  — "22h(a) zellij-kit: Moroccan piece-library foundation +
  zellij-star8-saft-patch finite card". No M-number; no CHANGELOG
  milestone edit; no push.
- **Diff stat (`git diff --stat 9ddf1fc..HEAD`):** **17 files,
  +1839 / −48**

## Frontier substitution note

`strong-worker` ran twice on this job: the first session produced
nothing; the second delivered the kit module only (no card registration,
no docs, no commit). `frontier` took over the remaining deliverable:
registration surface, doc/census sync, guard repairs, targeted gate
battery, one commit, this report.

## Delivered surface

### Kit (untracked→committed, 4 files, 1314 lines)

`tessellix/crates/tess-tilings/src/medallion/zellij_kit/`:

| File | Lines | Tests |
|---|---|---|
| `pieces.rs` | 556 | 2 |
| `edges.rs` | 125 | 2 |
| `batteries.rs` | 552 | 4 |
| `mod.rs` | 81 | — |

`mod.rs` carries the **honest-origin** text verbatim (BRIEF §0) and the
`pub mod zellij_kit;` line in `medallion/mod.rs` (+1 line). G1–G4 exact
batteries are in-file (`#[cfg(test)]`): piece invariants
(`g1_piece_invariants`), region edge-mates (`g2_region_edge_mates`),
float cross-checks (`g3_float_crosschecks`), determinism.

### Card (new file, 316 lines, 9 tests)

`families/islamic/zellij_star8_saft_patch.rs` —
`ZellijStar8SaftPatchTiling`: data-table `Tiling` mirroring the
`girih_decagon_patch` precedent (SIMILARITY_PARAMS, aabb cull,
empty-beyond-rim, `proto_of` star8=0/saft=1, cached patch polygons).
Registered in `families/islamic.rs` (mod decl, `register`, classification
arm `families ["Islamic","Nonperiodic"]`, prototiles 2, source
"Kaplan 2022; Castéra 2010"), and in `lib.rs` (`ISLAMIC_IDS` 75,
`NEVER_CLEAN_60` 71, per-tab census).

**Geometry (exact, Q(√2) ⊂ K16, `Kq16` gcd-reduced vertices; floats only
at the emission boundary):**

- 1 × star8: two overlapping squares, R = 1, tips at k·45°, cusps at
  k·45°+22.5° with radius √(2−√2) = 0.7653668647301795; 16-gon; every
  side √2−1 = 0.4142135623730951.
- 8 × saft (saft0…saft7, kit placement order): square + two isosceles
  triangles, long edge s = 2−√2, wing height h = s/2 (**derived, not
  transcribed**), two flanking each cardinal-axis star tip; 6-gons.
- 9 tiles; edge-to-edge topological disk: **52 unique segments,
  12 shared** (8 star–saft diagonal legs + 4 saft–saft long edges),
  **40 boundary segments**; exact area **80 − 52√2 =
  6.46089475659906…**; bbox half-width 4 − (3/2)√2 = ±1.87867965644036.
- Colouring: star8 → proto 0, safts → proto 1.

## Census movement (re-derived live, not copied)

| Surface | Before | After |
|---|---|---|
| built-ins `r.len()` | 284 | **285** |
| memberships | 379 | **380** |
| per-tab vec | `[11,20,112,17,15,81,65,8,23,6,18,3]` | **`[11,20,112,17,15,81,65,8,23,6,19,3]`** |
| Islamic FAMILY / `ISLAMIC_IDS` | 74 | **75** |
| Islamic TAB | 65 | **65** (Nonperiodic-primary; girih-decagon-patch precedent) |
| `NEVER_CLEAN_60` | 70 | **71** (`zellij-star8-saft-patch` = `"odd"`) |

δ=60 `odd` classification is **measured**, not assumed: the strapwork
Fill mode refuses honestly at δ=60 with **128 odd-degree vertices** on
the ±5 census region (never a panic, never a silent paint). The entry
sits after `girih-decagon-patch` in `NEVER_CLEAN_60` with the doc
comment updated (70 odd-degree + 1 ray-edge `hankin-3-6-3-6`).

## Gate results (WITH NUMBERS)

Targeted gates (per the 2026-12-11 fast-iteration doctrine; the
full-workspace suite is deferred to the orchestrator's async merged-tip
insurance pool):

| Gate | Result |
|---|---|
| **Kit + card lib tests** (`cargo test -p tess-tilings --lib zellij`, fresh) | **17 passed / 0 failed**, 2183 filtered (0.02 s warm) — kit 8 (pieces 2, edges 2, batteries 4) + card 9 |
| **G4 determinism ×2** (card byte-identical two-run test + kit determinism battery) | byte-identical, 0 diffs |
| **`family_docs_match_registrations`** | ok, 1 passed, 291.16 s |
| **`tiling_docs_match_registry`** | ok, 1 passed, 516.14 s |
| **`readme_matches_registry`** | ok, 1 passed, 606.26 s |
| **`census_surface_docs_match_registry`** | ok, 1 passed, 631.41 s (after INDEX anchor repair) |
| **`tiling_docs_metadata_tokens_match_registry`** (symmetry tier) | ok, 1 passed, 234.52 s (after census-literal repair 284→285) |
| **`registry_groups_are_complete_and_canonically_ordered`** | ok, 1 passed, 289.69 s |
| **`family_census_matches`** | ok, **11 passed**, 267.02 s |
| **`scope_gate_covers_exactly_the_75_islamic_ids`** | ok, 1 passed, 259.24 s (renamed test; `ISLAMIC_IDS` len 75) |
| **`never_clean_cards_fail_fast_with_honest_errors`** | ok, 1 passed, 264.18 s |
| **`shape_separation` integration** (registry-wide injectivity, delta gate) | ok, **4 passed / 0 failed**, 328.29 s — new 16-gon/hexagon pair maps to distinct palette slots |
| **G5 `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets`** | **exit 0, 0 warnings, 0 errors**, 41.21 s |
| **G7 scope** | 17 files / +1839 / −48; allowed surface only (see Deviations) |
| **hankin.rs freeze** | md5 `e88a7030e7ef732e19b23403420de286`, unchanged |
| **G8 honest-origin grep** | exact §0 text present verbatim in `zellij_kit/mod.rs` and `zellij_star8_saft_patch.rs`; reproduced in the per-tiling doc |

**Async full-workspace evidence (informational, not the commit gate).**
A 6-thread `cargo test --workspace --no-fail-fast` run was terminated by
the orchestrator mid-flight per the policy change; before termination it
had completed **24 of 25 started binaries green — 2,714 passed, 3
ignored, 0 failed** (tess-core 248, medallion_offstate 3, tess-gui 94,
tess-tilings lib 2200 incl. the repaired metadata guard, plus 20
integration binaries). The interrupted binary was `medallion_aa`. The
remaining binaries (the rest of the tilings integration set and
tess-tui) were not reached; the merged-tip insurance pool owns that
verdict.

## Deviations (named)

1. **Cross piece is a 12-gon D4 Greek cross**, not the brief's 8-gon
   sketch. The kit's cross piece is the plus/cross with 45° diagonal
   edges realized as a 12-vertex D4-symmetric polygon (orientation
   census `[0,6,0,6]`, 4 tips / 8 side edges, exact Q(√2)); documented
   in `pieces.rs`. It is a derived fill piece in both readings; the
   vertex-count difference is recorded here rather than silently
   claiming the sketch.
2. **Coverage-test regions are central windows inside the star disk**
   (`check_covers` at ±0.5; rotated-scale 0.7 at ±0.3) rather than
   rim-crossing windows. A rim-crossing window legitimately returns
   tiles outside the finite patch domain by the empty-beyond-rim
   contract; the central windows make the coverage/rotation pins
   meaningful.
3. **Doc edits were initially applied to the MAIN tree** (wrong tree),
   then reverted exactly (inverse-applied the verified diffs; untracked
   doc deleted) and re-applied to the worktree. Main-tree pre-existing
   changes by other work (`registry.rs`, tess-gui files, CHANGELOG,
   REVIEW files) were left untouched. Main-tree deliverable docs are
   clean.
4. **Census surfaces outside the strict §2.2 list were forced by
   guards** (test-only or doc-only, all census-literal driven):
   - `tess-gui/src/ui.rs`: registry sweep 284→285, Islamic-family
     partition 74→75, §1 classic 7→8 (the card's unrecognized method
     sorts to §1), off-tab count comment 9→10.
   - `tess-tui/src/app_ui.rs`: 379→380 memberships, per-tab Nonperiodic
     18→19, tab-bar pin `Nonperiodic (19)`.
   - `tess-tilings/tests/family_tag_survival_census.rs`: registry size
     284→285 (card is `FamilyTag::None`; tagged census stays 123).
   - `README.md`, `docs/INDEX.md`, `docs/TAXONOMY.md`,
     `docs/families/aperiodic.md`, `docs/families/islamic.md` and the new
     `docs/tilings/zellij-star8-saft-patch.md` (census-sync guards).
   - `lib.rs`: the `census_surface...` INDEX anchor literal `"284 files"`
     → `"285 files"` and the symmetry-tier census literal 284→285
     (guard anchors must track the docs they pin).
   These are census-recensus surfaces, not feature changes; no
   production behavior changed.
5. **No USAGE.md row**: no new CLI flag was added (demo-only card), so
   the USAGE export table is unchanged.
6. **CHANGELOG not edited** in the worktree (orchestrator folds the
   entry at integration); the census-history comment added to `lib.rs`
   carries no M-number.

## Honest gaps

- **Saft proportions are undocumented** in the open sources (Kaplan
  2022, Castéra 2010 are qualitative); s = 2−√2 and h = s/2 are pinned
  as a **derived choice**, never claimed as Castéra's inventory.
- **Castéra's exact inventory/vertex coordinates/scale system are not
  claimed** (out-of-print book; deliberately not fabricated).
- **The region is the one hand-pinned 9-tile example** (1 star + 8
  safts); there is no translational repetition claim, and views beyond
  the rim return no tiles by design.
- **Full-workspace suite deferred** per the 2026-12-11 fast-iteration
  policy; the async partial run showed 0 failures across 24 completed
  binaries, but the remaining binaries await the orchestrator's bounded
  insurance pool at the merged tip.
- **GUI preview-store load-cap flake observed:** `run_preview_job_miss_
  self_heals_store` failed once under 24-thread ambient load (render
  exceeded `WARM_CARD_CAP_SECS = 30 s`) and passed solo (253 s wall,
  render under cap) and in the 94/94-green 6-thread tess-gui run. This
  is the documented load-capped class (`tess-core/src/previews.rs:123`),
  unrelated to census changes; recorded rather than silently retried.
- **No raster/visual evidence** was used; all reported counts and
  identities are programmatic (exact arithmetic, parsed guards, test
  counts, byte determinism).
