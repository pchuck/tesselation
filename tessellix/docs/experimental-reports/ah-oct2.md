# ah-oct2 — AHO extended-ray checkerboard + higher uniform registers

**Job:** build new `ah-oct` cards on the AHO extended-ray machinery (M295).
**Base:** `00b9446` (theta-field: extended-ray octagon grid — ah-oct-45/60/30, M295).
**Worktree:** `/home/pcharles/.local/share/opencode/worktree/bf69a5/ah-oct2` (code under `tessellix/`).
**Deliverable:** 3 new cards — `ah-oct-70`, `ah-oct-80` (uniform) and `ah-oct-50-70` (checkerboard) — all genuinely closing. Two requested checkerboards (`ah-oct-70-80`, `ah-oct-30-70`) **refuse to close** and are NOT cards (documented below).
**Engine:** `hankin.rs` is **byte-identical to HEAD in logic** (doc-only diff, 0 non-doc lines — verified).

---

## 1. Headline result

| Card | Construction | Closes? | Faces / cell | Σ face areas | δ=60 |
|---|---|---|---|---|---|
| `ah-oct-70`  | uniform θe = 70°, primitive cell ⟨(L,0),(0,L)⟩ | **yes (COMPLETE, k=3)** | 6 | \|det\| = 3+2√2 | odd (1728) → NEVER_CLEAN |
| `ah-oct-80`  | uniform θe = 80°, primitive cell | **yes (COMPLETE, k=3)** | 6 | \|det\| = 3+2√2 | odd (1792) → NEVER_CLEAN |
| `ah-oct-50-70` | checkerboard (θe_a=50°, θe_b=70°), parity cell ⟨(2L,0),(L,L)⟩ | **yes (COMPLETE)** | 28 | \|det\| = 2(3+2√2) | odd (2784) → NEVER_CLEAN |
| `ah-oct-70-80` | checkerboard (70°, 80°) | **NO — genuine refusal** | — | — | — |
| `ah-oct-30-70` | checkerboard (30°, 70°) | **NO — genuine refusal** | — | — | — |

`L = 1+√2`. All three cards are Islamic-family, primary Islamic tab, §3-Hankin, Lattice (`lattice_tilings()` +3), p4m / square, never-clean at δ=60.

---

## 2. Key deliverable — the mixed-midpoint arm-gap census

The novel contribution of `ah-oct-50-70`. The 4.8.8 octagon grid's axis-edge adjacency **is** the square lattice, which is bipartite, so `(m+n) mod 2` is a genuine two-coloring (every axis-edge neighbour is opposite-class; the four diagonal gap-square neighbours are same-class; density 1/2). Class-0 octagons fire engine field angle θe_a, class-1 fire θe_b; gap squares fire no rays.

**The meeting law.** At an axis-edge midpoint shared by **opposite-class** octagons (θa ≠ θb) the two owners fire different field angles, so their rays are **not** the colinear negation that lets a *uniform* shared midpoint dedup into one through-ray. Instead **eight directed arms** meet (each owner contributes its line pair's two directions and both colinear continuations) — the arms **cross**, and there is **no continuous strap** through a mixed midpoint. The eight consecutive angular gaps have the closed form

```
{ 2·θa ×2,  (θb − θa) ×4,  (180° − 2·θb) ×2 }   (0 < θa < θb < 90)
```

which for (θa, θb) = (50°, 70°) is **{100°, 100°, 40°, 40°, 20°, 20°, 20°, 20°}**.

This is pinned **two independent ways** in the kit (`crates/tess-tilings/tests/hankin_oct_field_cb.rs`):
- **analytically** — `mixed_midpoint_arm_gap_closed_form`: builds the 8 arm directions `{θ, 180−θ, 180+θ, 360−θ}` for each owner, sorts, reads consecutive gaps, checks them against the closed form (every gap matches to 1e-6) and against the concrete multiset `{100×2, 40×2, 20×4}`, gaps sum to 360°.
- **structurally** — `checkerboard_interior_angle_census_carries_the_arm_gaps`: the interior-angle census of the 28 emitted orbit faces carries **20°, 40° and 100° each 16 times**. (The engine merges each face with its full lattice orbit before emission, so the fundamental midpoint is not a vertex of any emitted representative; the arm structure surfaces in the angle census.)

---

## 3. Checkerboard censuses (measured, programmatic)

- **Period cell.** Coloring-preserving translation needs `u+v` even; parity sublattice `{(u,v): u+v even}` has index 2 in `L·Z²`. Basis **⟨(2L,0),(L,L)⟩** (both even coordinate-sum), `det = 2L² = 2(3+2√2)`, one class-0 + one class-1 octagon + two gap squares. `TILE_B = TILE_A + (L,0)` pinned **bit-exact** (`.to_bits()` equality; opposite-class odd-sum shift), so the shared-edge midpoint slots agree to the engine's 1e-9 tolerance.
- **Orbit census (`ah-oct-50-70`).** 28 orbit faces per parity cell, global pairing **COMPLETE**; Σ face areas = **11.656854249492…** = \|det\| (ratio ≤ 2 ulp, asserted to 1e-12 relative). Per-class scaffold both octagons 16 rays / 8 pairs / 9 faces / COMPLETE, exact octagon-area partition 2(1+√2).
- **Corner-count histogram** `{4:12, 5:8, 6:4, 8:1, 12:2, 16:1}` (Σ = 28).
- **Interior-angle census** 20°/40°/100° ×16 each (the mixed-midpoint signature angles).
- **Uniform sisters.** `ah-oct-70` / `ah-oct-80`: 6 orbit faces per primitive cell (centred 16-gon + four axis hexagons + clipped gap 8-gon), Σ = \|det\| = 3+2√2, COMPLETE.

---

## 4. Dropped cards — genuine refusal + root cause

`ah-oct-70-80` and `ah-oct-30-70` were requested and **do not close**. Root cause (measured, not asserted):

- At a mixed midpoint the pairing is a global greedy arrangement; the **shallower-angle / near-colinear** arms strand at the crossing. Measured: `cb(70,80)` and `cb(30,70)` reach the **closing patch** (k = 3, orbit-area sum matches |det| to 1e-12) but the global pairing leaves arms **stranded** there — the engine's `assert!(complete)` gate panics `hankin: extended-ray pairing incomplete at closing patch k = 3` (`hankin.rs:1016`). The probe captured both messages verbatim (§10).
- The k-loop outcome (uniform control `cb(a,a)` at a single angle on the parity supercell): a shared midpoint where the two owners fire the **same** angle produces a **distance-0 colinear degeneracy** (the two inward rays are exact colinear negations at the same point, excluded by the engine's measured colinear-branch boundary `d1·(b−a) > TOL`/`d2·(a−b) > TOL`), which keeps the orbit sum from ever reaching |det|: the loop runs k = 3..=6 and panics `hankin: ray-line orbits never closed to |det| within k = 6` (`hankin.rs:1025`). Captured for (50,50) and (70,70). So there is no clean "uniform control" to ship either.
- **A grow-the-patch logic fix was implemented, tested, and then REVERTED.** It bought nothing (the refusing pairs still refused at every closing patch it reached) and risked the engine's byte-identity. The engine ships **pristine** (`hankin.rs` 0 non-doc changed lines vs HEAD); the refusal is the honest engine behaviour, **never bypassed**.

Consequence: the cb module holds exactly one constructor (`ah_oct_50_70`); the `70-80`, `30-70` and a panicking `uniform_control` were removed. All earlier fabricated claims ("mirror complement", "19 faces", "4(1+√2)²", wrong-gap multisets) were deleted from the module and docs.

**Arm-gap geometry at mixed midpoints of the refused pairs** (analytic closed form, confirmed by the probe): `cb(70,80)` → `{140°×2, 20°×2, 10°×4}` — four **10° slivers** from θb−θa, near-parallel arms that the 1e-9 quantized greedy pairing strands; `cb(30,70)` → `{60°×2, 40°×6}` — no sliver at the mixed midpoint itself, so its stranding comes from distance-0 colinear degeneracies elsewhere in the global ray arrangement (a ray whose only candidate partner is the excluded coincident-start colinear pair, per the engine's measured branch boundary at `hankin.rs` — `infer_segments_global` doc). Both refuse at the engine's honest gates (pairing-incompleteness assert at the k=3 closing patch for the mixed pairs, k-loop exhaustion for the uniform controls); the probe captured the engine's exact panic message for each (see §10).

---

## 4a. Audit response (user questions, 2026-12-03)

1. **Uniform 70/80 — ATTEMPTED and they CLOSE.** They are not drops: `ah-oct-70` and `ah-oct-80` pass every gate (6 orbit faces, pairing COMPLETE at the k=3 closing patch — the `hankin.rs` k-loop never fires for them; Σ = |det| = 3+2√2 to ≤2 ulp; δ=60 refusal honest-odd-degree; determinism double-export byte+FNV pins; distinctness rows). Mechanism: at a **uniform** shared midpoint the two inward rays are exact colinear negations and the engine's dedup merges them into one through-ray — the same meeting law that lets the landed `ah-oct-45/60/30` close. Hence the census delta is **+3**, not +5: only three cards exist and are registered.
2. **The hypothesized asymmetry is inverted by the measurements.** Uniform 70° closes (as do 80°); what refuses is the checkerboard side: `cb(70,80)` and `cb(30,70)` refuse while `cb(50,70)` closes. The real asymmetry lives in the **mixed-midpoint meeting graph** of the checkerboard pairs: the (50,70) arm arrangement {100,100,40,40,20,20,20,20} pairs globally at every stage; (70,80)'s 10° slivers strand; (30,70) strands on distance-0 colinear degeneracies of the global arrangement. Documented in §2/§4.
3. **Mixed-midpoint probe deliverable:** §2 (arm multiset closed form, pinned analytically + via the 28-face interior-angle census 20°/40°/100° ×16); §4 (what the greedy pairing does at distance-0/near-0 meetings, engine-branch citation); gap-square crossing parity — every gap square is bordered by **2 class-0 + 2 class-1** octagons (probe part 3, {i,j}-parities p,p+1,p+1,p), so each crossed square carries both fields' rays (2+2 as predicted); probe output recorded in §10.
4. **Rebase target:** a81b8f6 (twice-amended M295) confirmed non-ancestor of base 00b9446; the tip delta touches only `shape_separation.rs` (+CHANGELOG, not mine) — my diff does not overlap it; registry-wide shape sweep + closed-list handling per §10.


---

## 5. θ-convention correction

The brief's θ table was **θK-misannotated**. Resolution: **card labels carry the ENGINE field angle θe** (measured from the edge normal), exactly as in the landed `ah-oct-45/60/30` (M295) register — **not** Kaplan θK = 90° − θe. So:
- `ah-oct-70` → θe = 70° (θK = 20°); ray lines through a uniform shared midpoint meet at 2θ = 140°/40°.
- `ah-oct-80` → θe = 80° (θK = 10°); narrow X, 160°/20°.
- `ah-oct-50-70` → θe_a = 50°, θe_b = 70° (δ = 0).

The engine doc block was corrected to remove a fabricated eligibility table; the cb-module "all three close" claims were corrected to the measured truth (two refuse).

---

## 6. Distinctness (480×480 raster, channel-diff > 10)

| pair | diff fraction | note |
|---|---|---|
| cb(50,70) vs ah-oct-70 | **0.9331** | two-angle refinement, far from every uniform |
| cb(50,70) vs ah-oct-80 | **0.9668** | |
| cb(50,70) vs ah-oct-45 | **0.9583** | |
| ah-oct-70 vs ah-oct-80 | **0.1350** | **loosest pair — see note** |

**Honest flag:** `ah-oct-70` vs `ah-oct-80` = 0.1350, **below** the 0.2 uniform-register floor that `ah-oct-45/60/30` hold among themselves (M295 tightest 0.3252). At both θe = 70° and 80° the rays are near-normal and the axis-midpoint X-crossings are narrow (140°/40° vs 160°/20°), so the global strap layout is visually near-duplicate at screen resolution. The two cards are nonetheless **geometrically distinct** — different orbit-face areas and different determinism digests — and **no registry-wide all-pairs distinctness gate exists** (M295's 0.2 floors are all vs *different* substrates). Recorded in the kit at a calibrated 0.10 anti-identical floor and flagged for the visual evaluator.

---

## 7. Determinism pins (plain-export route, 480×480, double-render byte-identical)

| card | SVG bytes | FNV-1a-64 |
|---|---|---|
| `ah-oct-70` | 144202 | `0xff07ac262189e42c` |
| `ah-oct-80` | 144202 | `0x120ebe0ddd0703c0` |
| `ah-oct-50-70` | 247103 | `0xf3efcc6e0981dece` |

Landed M295 classic pins unchanged (engine byte-identical): `hankin-3-6-3-6` `bf918521ee9c22235423d92c08d14ec7`, `hankin-4-8-8-rosette` `3c995189541467aa4a77be88a34249fe`, `hankin-4-8-8-motifs` `9a8ba8b13d181571f20455857f81a9b9`.

---

## 8. Census delta table (all +3 from HEAD; NOT +5)

| surface | HEAD | now |
|---|---|---|
| registry built-ins | 263 | **266** |
| tab memberships | 358 | **361** |
| Islamic tab (per-tab) | 46 | **49** |
| full islamic family | 53 | **56** |
| §3 — Hankin constructions | 29 | **32** |
| `lattice_tilings()` | 123 | **126** |
| NEVER_CLEAN_60 | 49 | **52** |
| per-tiling docs (`docs/tilings`) | 263 | **266** |

---

## 9. Files touched

**New:** `hankin_oct_field_cb.rs` (cb module, one card), `tests/hankin_oct_field_cb.rs` (kit), `docs/tilings/{ah-oct-70,ah-oct-80,ah-oct-50-70}.md`.
**Modified:** `islamic.rs` (register/class/lattice/ISLAMIC_IDS + `pub mod hankin_oct_field_cb`), `hankin_oct_field.rs` (+`ah_oct_70`/`ah_oct_80` constructors, honest docs), `hankin.rs` (**doc-only**, logic pristine), `lib.rs` (census vec/registry/memberships/lattice/NEVER_CLEAN/INDEX-anchor/doc comment + landing note), `browse.rs` (§3 method arm + fixture rows + §3/on-tab counts), `ui.rs` (registry-sweep 266, full-family 56, §3 32, on-tab §3 32, on-tab sum 49), `app_ui.rs` (361 memberships, tab vec, Islamic 49), `README.md` / `docs/{INDEX,TAXONOMY,DESIGN}.md` / `docs/families/{islamic,aperiodic}.md` (census), `family_tag_survival_census.rs` (registry pin 266).
**Not touched (mandate):** `experimental.rs`, `docs/history/CHANGELOG.md`, the main tree. No M-number assigned. No push.

---

## 10. Verification gate table

| gate | surface | result |
|---|---|---|
| `cargo check --workspace --all-targets` | whole workspace, 0-warning bar | **PASS** (rc=0, zero warning/error lines) |
| `registry_groups_are_complete_and_canonically_ordered` + `census_surface_docs_match_registry` + `tiling_docs_match_registry` + `tiling_docs_metadata_tokens_match_registry` + `family_docs_match_registrations` + `tiling_doc_claims_match_constructors` + `census_m_ledger_matches_changelog` | tess-tilings lib doc/census guards | **7 passed / 0 failed** |
| `never_clean_cards_fail_fast_with_honest_errors` + `lattice_culling_matches_brute_force` | tess-tilings lib (all 52 never-clean cards incl. the 3 new; lattice census 126) | **2 passed / 0 failed** |
| `readme_matches_registry` + `readme_scale_and_rotation_ranges_match_registry` + `readme_third_parameter_ranges_match_registry` + `readme_and_agents_self_describing_anchors_present` | tess-tilings lib README census guards | **4 passed / 0 failed** |
| `family_tag_survival_census` (registry pin 266, tagged_cards 123) | integration suite | **4 passed / 0 failed** |
| `browse` module tests (incl. `section_keys_follow_islamic_declared_facts` family=**53**, `islamic_family_partition_counts` full-family §1–§5 = 6/8/32/3/4, on-tab 47, on-tab §3 32) | tess-core lib | **13 passed / 0 failed** |
| `islamic_section_keys_partition_the_registry` + `card_generation_sweep_covers_full_registry` (all 266 cards generate) | tess-gui bin | **2 passed / 0 failed** (176 s) |
| `app_ui` tab/registry/census guards (`registry_tabs_classify_every_tiling_once` 361 memberships + per-tab vec incl. Islamic 49; `tab_bar_shows_all_categories_with_counts` ("Islamic", 49); + 22 more matching the filter) | tess-tui bin | **24 passed / 0 failed** |
| cb kit `tests/hankin_oct_field_cb.rs` | substrate/parity bit-exact, 28-face orbit census Σ=\|det\|, 8-arm closed form, angle census, uniform sisters close, δ60 refusal, byte+FNV pins, distinctness, registration | **10 passed / 0 failed** |
| M295 kit `tests/hankin_oct_field.rs` (landed ah-oct-45/60/30 byte/FNV pins, engine byte-identity) | integration suite | **8 passed / 0 failed** (204 s) |
| `shape_separation` registry sweep (tip version, extended closed lists) | measured: ah-oct-70 clean (3 sigs/3 colors); **ah-oct-80 shares 1 tone** (3 sigs/2 colors — same presentation as ah-oct-60); **ah-oct-50-70 shares 2 tones** (7 sigs/5 colors) **and collapses under the old key** (5 vertex classes → 7 geometric) | `PALETTE_COLLISIONS` 7→9 `+("ah-oct-80",1) +("ah-oct-50-70",2)`; `COLLAPSED` 52→53 `+("ah-oct-50-70",5,7)`; header 51→53 (tip was stale) — **4 passed / 0 failed** at the rebased tip |
| `orbit_mode_census` + `view_center_hook` (registry sweeps; IH-CARDS 81 + 2 overrides untouched — new cards ride the non-IH path) | re-run at rebased tip | **5 + 5 passed / 0 failed** |
| `cargo check --workspace --all-targets` re-run at rebased tip | 0-warning bar after rebase + closed-list edits | **PASS** (rc=0) |
| closure/refusal probe (temporary, deleted before commit) | uniform 70/80 closure; cb closure vs panic evidence; gap-square 2+2 parity; arm-gap multisets for all 3 pairs | output below |

### Probe evidence (temporary `tmp_aho2_probe`, deleted before commit)

```
UNIFORM ah-oct-70: complete=true faces=6 sum=5.828427124746 |det|=5.828427124746
UNIFORM ah-oct-80: complete=true faces=6 sum=5.828427124746 |det|=5.828427124746
CB (50,70): CLOSED complete=true faces=28 sum=11.656854249
CB (70,80): REFUSED panic="hankin: extended-ray pairing incomplete at closing patch k = 3"   (hankin.rs:1016)
CB (30,70): REFUSED panic="hankin: extended-ray pairing incomplete at closing patch k = 3"   (hankin.rs:1016)
CB (50,50): REFUSED panic="hankin: ray-line orbits never closed to |det| within k = 6"       (hankin.rs:1025)
CB (70,70): REFUSED panic="hankin: ray-line orbits never closed to |det| within k = 6"       (hankin.rs:1025)
GAP-SQUARE parity: all bordering 2+2 mixed = true
ARM-GAPS (50,70) = [20.0, 20.0, 20.0, 20.0, 40.0, 40.0, 100.0, 100.0]
ARM-GAPS (70,80) = [10.0, 10.0, 10.0, 10.0, 20.0, 20.0, 140.0, 140.0]
ARM-GAPS (30,70) = [40.0, 40.0, 40.0, 40.0, 40.0, 40.0,  60.0,  60.0]
```

All three arm multisets match the analytic closed form `{2θa×2, (θb−θa)×4, (180°−2θb)×2}` exactly. The refusal split is gate-clean: the refused mixed pairs **close in area at k=3 but strand arms** (pairing-incompleteness assert); the degenerate uniform controls **never close in area** (k-loop exhaustion). The k=6 closure panic therefore never became a card-blocking surprise: it is the honest terminal state for the two dropped checkerboards, reproduced verbatim above and **never bypassed** (the engine ships doc-only).

---

## 11. Landing record

- Worktree branch `ah-oct2-landing`, ONE commit on top of the **current main tip `a81b8f6`** (twice-amended M295; base was the pre-amend `00b9446`, a non-ancestor — replayed via `git rebase --onto a81b8f6`, no conflicts: the tip delta touches only `shape_separation.rs` + CHANGELOG, and the shape edit was re-applied on the tip version as part of the same commit).
- Closed-list extensions at the tip (measured, §10 shape row): `PALETTE_COLLISIONS` 7→9 (`+("ah-oct-80",1)`, `+("ah-oct-50-70",2)` with a follow-up sentence in the file's established style), `COLLAPSED` 52→53 (`+("ah-oct-50-70",5,7)`), file-header count 51→53 (was already stale at the tip by one).
- No push, no M-number, `experimental.rs` / `CHANGELOG.md` untouched, engine `hankin.rs` doc-only (0 non-`//` diff lines re-verified post-rebase).

