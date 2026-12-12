# ah-oct — Extended-ray Hankin θ-field on the orthogonal octagon grid

**Job:** register three cards `ah-oct-45` / `ah-oct-60` / `ah-oct-30` (engine angle
θ = 45/60/30) on one shared exact substrate table — regular side-1 octagons on the
square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ (the truncated-square tiling 4.8.8, 45°-rotated
gap squares) — with rays fired from every octagon edge midpoint and **extended
cross-boundary until they meet a ray**, via a NEW additive engine entry in
`hankin.rs`. Classic cards byte-identical.

**Worktree:** `/home/pcharles/.local/share/opencode/worktree/bf69a5/ah-oct` · base
`7b1075f` (verified `git log -1` equals main tip at start). No CHANGELOG, no M-number,
no push, `experimental.rs` untouched.

---

## 1. The ray law — semantics decision and the full-line refutation

The directive says each ray "runs past the tile boundary, until a ray meets a ray."
Two readings:

1. **Full lines** — replace each ray with its complete carrier line and take the
   arrangement. **Provably invalid at θ = 60 and θ = 30:** the lines fired from the
   axis-edge midpoints of the E/W neighbours are the translates of a common direction
   by offsets `L(0.866 j − 0.5 i) + const` (i, j ∈ ℤ); at those angles the coefficient
   0.866 ≈ sin 60° is commensurable-with-irrationality in the lattice metric that
   makes the offset set **dense in ℝ** — the arrangement is not locally finite, faces
   never close, and any k-patch orbit witness spins forever. Verified numerically in
   the Python prototype (`/tmp/opencode/ah-oct/engine.py`, `engine2.py`) before
   committing to the alternative.
2. **Stop-at-meeting** (adopted) — each emitted segment is a *ray* that runs from its
   midpoint until it first meets another emitted segment; the pairing is the classic
   greedy cost law applied **globally** (no tile half-plane filter), with a colinear
   head-on branch, contact exclusion at the shared midpoint, t ≥ TOL. This is locally
   finite, closes at all three angles, and is the literal reading of the directive.

**Midpoint-slot dedup (the strap trick).** At a shared axis-edge midpoint both octagon
owners fire simultaneously: the neighbour's inward ray is the exact colinear negation
of our outward continuation (CCW traversal reverses t; the products are bit-exact
sign-flips). The TOL-merged (start-point slot, direction) dedup collapses them into
**one continuous ray**, so straps flow through the axis edges with no kink and no
special case. Diagonal-edge outward continuations cross the gap square and stop at
their first meeting. **Gap squares fire no rays of their own** (they are crossed by
octagon rays only).

**Emission:** per midpoint, 4 rays (inward ±θ, outward continuations −d±); dedup
merges them per slot; greedy pairing → segments; arrangement + face extraction
(classic pipeline) → `build_cells_ray_lines` merges each face into its lattice orbit
by an **intrinsic anchor** key (min over vertex anchors of 1e-6-quantized relative
lattice coordinates — deliberately NOT the M290 centroid-floor key, which fails for
faces whose centroid wobbles across the merge boundary). Orbit closure is witnessed
over k = 3..=6 patches; **all three cards close at k = 3**; panic at k = 6 if unclosed.

**θ convention (final).** Card labels carry the **engine** angle θe (measured from the
edge normal); equivalent Kaplan θK = 90° − θe. The two ray lines through a shared
midpoint meet at 2θ and 180° − 2θ: θ = 45 → orthogonal X; θ = 60 → X-crossings at
120°/60°; θ = 30 → wide X at 60°/120°. `cells_for_angle(theta_e_deg)` passes the
value straight to the engine (no 90− conversion at the module boundary).

## 2. Shared exact substrate table

- Octagon = `hankin_4_8_8::TILE_0` **byte-reused via alias** (module `TILE_OCT`):
  centred (L/2, L/2), L = 1+√2 = 2.414213562373095; vertices (±1/2, ±(1/2+1/√2)) and
  (±(1/2+1/√2), ±1/2).
- Per lattice cell: 1 octagon (2(1+√2)) + 1 gap square (1).
  Σ = 3+2√2 = L² = |det| **exactly** (kit `substrate_table_is_exact`).
- Vertex configuration 4.8.8 (135° + 135° + 90° = 360°). p4m, square lattice
  (substrate-mirror argument: every substrate symmetry maps the midpoint set to
  itself with uniform θ, hence preserves the global segment set).

## 3. Orbit census — 6 faces per cell, Σ = |det| (all three cards, ≤ 2 ulp)

| card | orbit face | seed | vertices | area | angle runs |
|---|---|---|---|---|---|
| θ45 | gap face | 0 | 4 | **0.5 exactly** (axis-aligned square of side 1/√2 through the gap-square edge midpoints; vertices exactly gap-centre ± 1/(2√2) axis-aligned) | 90×4 |
| θ45 | axis pentagon ×4 | 1 | 5 | 0.478553390593274 = 1/8 + √2/4 (exact) | 90×3 / 135×2 |
| θ45 | centred 16-gon | 2 | 16 | 3.414213562373092 = 2+√2 (exact) | 90×8 / 225×8 |
| θ60 | axis hexagon ×4 | 0 | 6 | 0.324469264091363 | 60×3 / 165×2 / 210×1 |
| θ60 | clipped gap octagon | 1 | 8 | 0.633974596215563 | 120×4 / 150×4 |
| θ60 | centred 16-gon | 2 | 16 | 3.896575472168274 | 120×8 / 195×8 |
| θ30 | axis hexagon ×4 | 0 | 6 | 0.662747620491543 | 105×2 / 120×3 / 150×1 |
| θ30 | clipped gap octagon | 1 | 8 | **0.36602540378443837 = (√3−1)/2 exactly** | 60×4 / 210×4 |
| θ30 | centred 16-gon | 2 | 16 | 2.811411238993077 | 60×8 / 255×8 |

Σ = 5.828427124746191 = |det| for all three (relative residual ≤ 1e-12, measured
≤ 2 ulp). θ45 areas are all exact Q(√2) closed forms (pinned symbolically); the
θ30 gap octagon is exactly (√3−1)/2. The θ60 areas and the θ30 hexagon/16-gon areas
admit no Q(√2, √3, √6) form with denominators ≤ 40 (exhaustive search, best residual
1.6e-07) — pinned at the measured engine output to 1e-12. Scaffold witness per card:
16 rays / 8 pairs / 9 faces on the in-cell octagon, COMPLETE, face partition
Σ = 2(1+√2) < 1e-9. Global pairing COMPLETE at every k = 3..=6.

## 4. Kit gates — `crates/tess-tilings/tests/hankin_oct_field.rs` (8 tests, all green)

| test | asserts |
|---|---|
| `substrate_table_is_exact` | L == 1+√2 bit-exact; octagon class byte-identical to `hankin_4_8_8` TILE_0 (pointwise); octagon area 2(1+√2), gap 1, Σ == L² bit-exact; vertex-config closure 135+135+90 == 360 |
| `orbit_census_covers_the_cell_exactly` | per card: scaffold 16/8/9 COMPLETE; Σ orbit areas == \|det\| ≤ 1e-12 rel; exactly 6 orbit faces; pairing complete k = 3..=6 |
| `orbit_areas_and_face_signatures` | per card: seeds, vertex counts, per-face area pins (exact closed forms where they exist — θ45 all three, θ30 gap; decimal 1e-12 pins otherwise), interior-angle run signatures |
| `theta45_gap_face_is_the_inscribed_axis_square` | θ45 gap face has exactly 4 vertices at gap-centre ± 1/(2√2) axis-aligned (≤ 1e-12), side 1/√2, area exactly 1/2 |
| `all_three_cards_refuse_delta60_fill` | Fill at δ = 60 refuses all 3 cards with kind `"odd"` (honest odd-degree gate; 1088/1088/1248 odd vertices in the ±5 census region) |
| `cards_registered_with_exact_names` | ids, names, method string EXACTLY `"Hankin θ-field (orthogonal octagon grid, extended rays)"`, p4m, square lattice |
| `determinism_byte_and_fnv_pins` | flag-free double export byte-identical; pins (480×480 region ±10, `ColorMode::Pattern`, plain-export route): 45 → 125,919 B / FNV-1a-64 `0xd6eedf8052eada63`; 60 → 144,202 B / `0xb6e6339733ef354c`; 30 → 153,082 B / `0xf560fde1e95717a0` |
| `distinctness_matrix` | every pair below ≥ 0.2 floor (measurements §5) |

## 5. Distinctness matrix (480×480 raster, per-pixel channel diff > 10; floor 0.2)

| comparator | θ45 | θ60 | θ30 |
|---|---|---|---|
| sister θ45 | — | 0.4578 | 0.5582 |
| sister θ60 | 0.4578 | — | 0.3252 |
| sister θ30 | 0.5582 | 0.3252 | — |
| `hankin-4-8-8-rosette` (same substrate) | 0.9863 | 0.8812 | 0.6752 |
| `hankin-4-8-8-rosette-transform` | 0.9276 | 0.9342 | 0.8934 |
| `hankin-4-8-8-motifs` | 0.9526 | 0.8770 | 0.8652 |
| `ah-col-45-60` | 0.8222 | 0.8154 | 0.8237 |
| `ah-check-45-60` | 0.8093 | 0.8011 | 0.7561 |
| `ah-3col-30-45-60` | 0.7669 | 0.7576 | 0.7355 |
| `ah-hsq-60-60` | 0.8693 | 0.8572 | 0.7845 |
| uniform baseline θ45 (no extension) | 0.6381 | 0.8755 | 0.8855 |
| uniform baseline θ60 (no extension) | 0.7756 | 0.8248 | 0.8120 |
| uniform baseline θ30 (no extension) | 0.6902 | 0.8838 | 0.8679 |

All ≥ 0.2 with margin (worst pair 0.3252 = θ60 vs θ30). The vs-own-baseline rows
prove the cross-boundary extension is the visual payload; the vs-`hankin-4-8-8` rows
prove the same-substrate classic cards stay distinct.

## 6. Classic byte-identity battery (additivity gate)

Base tree @ 7b1075f vs final worktree, identical CLI invocations
(`export --mode pattern --width 1200 --height 1200`):

| card | base md5 | final md5 | cmp |
|---|---|---|---|
| `hankin-3-6-3-6` | `bf918521ee9c22235423d92c08d14ec7` | `bf918521ee9c22235423d92c08d14ec7` | BYTE-IDENTICAL |
| `hankin-4-8-8-rosette` | `3c995189541467aa4a77be88a34249fe` | same | BYTE-IDENTICAL |
| `hankin-4-8-8-motifs` | `9a8ba8b13d181571f20455857f81a9b9` | same | BYTE-IDENTICAL |

(The engine entry is purely additive: `greedy_pair_lines` + `build_cells_ray_lines` +
a `mod ray_lines` unit test in `hankin.rs`; no classic path touched.)

## 7. Registration and pin-delta table

| surface | old → new | where |
|---|---|---|
| registry cards | 260 → 263 | lib.rs sweep pins, README census, ui.rs sweep, TAXONOMY, INDEX, aperiodic.md status line |
| islamic family | 50 → 53 | ISLAMIC_IDS, family docs heading + rows, ui.rs partition, browse fixture |
| tab memberships | 355 → 358 | README, TAXONOMY, app_ui.rs, (extra secondaries 95 unchanged) |
| Islamic tab | 43 → 46 | README per-tab prose, TAXONOMY per-tab, app_ui.rs vec[6] + tab bar, ui.rs partition |
| §3 Hankin section | 26 → 29 | browse fixture + ui.rs partition (both family and on-tab) |
| browse fixture cards | 47 → 50 | browse.rs |
| browse fixture Islamic tab | 41 → 44 | browse.rs |
| lattice_tilings roster | 120 → 123 | islamic.rs +3, lib.rs, DESIGN.md |
| NEVER_CLEAN_60 census | 46 → 49 | lib.rs list + 3 comments |
| docs/tilings | 260 → 263 files | INDEX.md anchor (uniqueness guarded), lib.rs metadata-tier pin |

Method-string §3 arm added to `browse::islamic_section_key`; the 3 register lines sit
at the END of the §3 run (before §4 najm) in both `islamic.rs` and the `browse.rs`
`islamic_specs` fixture, mirroring registration order. Doc H1s are the exact registry
names; metadata tokens (`p4m` · `square lattice`) match `declared_symmetry` Display.

## 8. Files

Modified: `hankin.rs` (engine entry, additive), `islamic.rs` (mod/register/classify/
census/lattice), `lib.rs` (census pins, NEVER_CLEAN, landing comment), `browse.rs`
(§3 arm + fixture rows + counts), `ui.rs` (sweep + partition counts), `app_ui.rs`
(tab vec + memberships + tab bar), `README.md`, `docs/INDEX.md`, `docs/TAXONOMY.md`,
`docs/DESIGN.md`, `docs/families/islamic.md`, `docs/families/aperiodic.md`.
New: `hankin_oct_field.rs` (module: `THETA_45/60/30`, `TILE_OCT` alias, `LATTICE`,
`cells_for_angle`, `card`, 3 constructors, `uniform_baseline` — kit-internal),
`tests/hankin_oct_field.rs` (kit), `docs/tilings/ah-oct-{45,60,30}.md`.

## 9. Verification log

- Kit: 8/8 green (fast 6 in 11.9 s; determinism + distinctness 147 s; measurements
  byte-stable across two runs).
- Doc guards (`readme_matches_registry`, `census_surface_docs_match_registry`,
  `tiling_docs_match_registry`, `tiling_docs_metadata_tokens_match_registry`,
  `family_docs_match_registrations`, `never_clean_cards_fail_fast`,
  `registry_groups_are_complete`): 8/8 green.
- tess-core browse section tests: 6/6 green.
- tess-gui `islamic_section_keys_partition_the_registry` +
  `card_generation_sweep_covers_full_registry`: 2/2 green (175.9 s).
- tess-tui `registry_tabs_classify_every_tiling_once` +
  `tab_bar_shows_all_categories_with_counts`: 2/2 green (25.0 s).
- tess-tilings `lattice_culling_matches_brute_force`: green (8.5 s, roster 123).
- `cargo check --workspace --all-targets`: **0 warnings, 0 errors**.
- Byte-identity battery re-run after all edits: PASS (§6).

## 10. Proposed commit message

```
Extended-ray Hankin θ-field on the orthogonal octagon grid: ah-oct-45/60/30

Three cards on one shared exact table — side-1 regular octagons on the
square lattice <(1+sqrt2,0),(0,1+sqrt2)> (4.8.8, 45deg-rotated gap
squares, octagon class byte-reused from hankin-4-8-8, |det| = 3+2sqrt2
exactly) — every octagon edge midpoint firing its Hankin rays plus
colinear outward continuations, each running until it meets a ray under
global greedy pairing; midpoint-slot dedup merges the neighbour's
inward ray with our outward continuation into one continuous strap;
gap squares carry no rays of their own. Realized by a NEW additive
engine entry hankin::build_cells_ray_lines (stop-at-meeting; the
infinite-full-line reading is provably not locally finite at
theta = 60/30); intrinsic-anchor orbit merge; closure witness k=3..=6,
all three cards close at k=3. Six orbit faces per cell, sigma areas =
|det| within 1e-12; theta45 areas exact in Q(sqrt2) (gap face exactly
1/2, the inscribed axis square), theta30 gap octagon exactly
(sqrt3-1)/2. Uniform engine angle per card, labels carry theta_e
(Kaplan theta_K = 90 - theta_e): orthogonal X at 45, 120/60 crossings
at 60, wide X at 30. p4m by the substrate-mirror argument. Never clean
at delta=60 (odd-degree gate, 1088/1088/1248). Classic hankin exports
byte-identical (battery re-run at final tree). Registry 260 -> 263,
islamic 50 -> 53, Islamic tab 43 -> 46, lattice 120 -> 123,
NEVER_CLEAN_60 46 -> 49.
```

## 11. Constraint compliance

- One job, one worktree, base = main tip 7b1075f ✓; never touched the main tree ✓
- No CHANGELOG / M-number ✓; no push ✓; `experimental.rs` untouched ✓
- Engine entry additive; classic battery byte-identical ✓
- Scratch: prototypes and byte-identity evidence in `/tmp/opencode/ah-oct/`;
  this report in persistent `.scratch/pane-rebuild/ah-oct/` ✓
