# Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (16)

`ah-dod-16` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

Truncated-hexagonal dodecagon grid — side-1 regular dodecagons on the 3.12.12 dodecagon-centre lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩ leaving equilateral gap triangles where three dodecagons meet (the truncated-hexagonal tiling 3.12.12) — with every dodecagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap triangles, which fire no rays of their own) until it meets a ray. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit. Uniform engine field angle θ = 16° (δ = 0) — the **most acute workable register in the entire program** (the boundary is (15°, 16°]: θ = 15° refuses pairing-incomplete on both dodecagon substrates).

## Specification

- **Substrate.** Regular dodecagon, side 1, vertices at 15° + 30°k about the cell centre — the template literal is bit-identical to the landed `hankin-3-12-12` TILE_0 (and, as a vertex set, a cyclic rotation by 11 of the landed `hankin-4-6-12` TILE_0). Lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩, |det| = 6 + 7√3/2 ≈ 12.062177826491070; per cell: 1 dodecagon (area 3(2+√3) = 6+3√3 ≈ 11.196152422706632) + 2 gap triangles (equilateral side 1, area √3/4 each), Σ = 6 + 3√3 + √3/2 = 6 + 7√3/2 = |det| exactly. Vertex configuration 3.12.12. DOD-ONLY midpoint policy: the gap triangles carry NO rays — the dodecagon class is the single template class of every `build_cells_ray_lines` call.
- **The extended ray law.** At every dodecagon edge midpoint the engine emits the two Hankin rays (interior directions at ±θ from the edge normal) plus their colinear **outward continuations**; pairing is the classic greedy cost law applied **globally** (no tile half-plane filter), each segment running until it meets a ray. Engine entry: `hankin::build_cells_ray_lines` (the same entry the `ah-oct-*` cards landed; the DOD-ONLY single-class policy is this card family's own).
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 74° here, δ = 0. The two ray lines through a shared midpoint meet at 2θ and 180° − 2θ — for θ = 16° that is 32°/148° (the sharpest strap crossings the program runs).
- **Closing window.** (A)'s measured closing set over the probed angles is θe ∈ [16°, 55°] ∪ [65°, 85°]: a genuine parallel-family hole at θe = 60° (the 120°-direction collision — orbits never close; θe = 60° is deliberately NOT a card), and θe = 30° closes only degenerately (medial-triangle closure). θe = 15° refuses pairing-incomplete — 16° is the most acute workable register.
- **Symmetry (p6m).** Hexagonal-lattice translations; the substrate's 12-fold local dihedral symmetry at the dodecagon centre with uniform θ; every substrate mirror/rotation maps edge midpoints to edge midpoints with the same θ, hence the global segment set to itself — the full p6m of the 3.12.12 substrate survives. Consistent with the registered `hankin-3-12-12` declaration (p6m, hexagonal lattice).

## Verification

- Scaffold completeness on the in-cell dodecagon (kit `orbit_census_covers_the_cell_exactly`): 24 rays, 12 pairs, 13 faces, COMPLETE, face partition Σ = dodecagon area 3(2+√3) to < 1e-13.
- Orbit census (kit `orbit_areas_and_face_signatures`): 9 orbit faces per lattice cell — central 24-gon **5.787770733111705** (interior-angle runs 32°×12 / 298°×12), six rim hexagons **1.025233123916576** (62°×2 / 148°×3 / 152°×1), two hexagons **0.061504174939960** (32°×3 / 208°×3); Σ = 6 + 7√3/2 = |det| within 1e-12 relative (measured 7.4e-16 — 2 ulp). The runs are TRUE interior angles (the kit's signed convention): the shallow-θ faces are star-shaped, so reflex angles >180° occur; each run set sums to (n−2)·180°.
- Cross-substrate central-face finding (kit `central_face_is_tile0_local_across_substrates`): the central 24-gon at θe = 16° is congruent (same 24 vertices up to isometry, same angle runs, areas equal to ≤ 1e-13 — measured 3.6e-15, 2 ulp) to the `ah-dod-b-16` central face — it is bounded solely by the dodecagon's own 12 midpoint line-pairs, hence TILE_0-local.
- Never-clean @60: Fill refuses with the honest odd-degree gate; recorded in the lib.rs `NEVER_CLEAN_60` census and gated live (kit `all_five_cards_refuse_delta60_fill`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length and FNV-1a-64 pinned (kit `determinism_byte_and_fnv_pins`).
- Distinctness (480×480 raster, per-pixel channel diff > 10; kit `distinctness_matrix`): full mutual matrix among the five `ah-dod-*` cards, vs the landed `ah-oct-*` extended-ray set, vs the REQUIRED same-family comparator `dodecagon-hexagram-honeycomb`, vs `hankin-4-8-8-rosette`, and vs the same-substrate landed anchors `hankin-3-12-12` / `hankin-4-6-12` — every pair clears the 0.2 floor except the honestly-flagged `ah-dod-45`/`ah-dod-72` pair (same substrate, two high registers; floor 0.15 for that pair only). The `ah-dec-*` sisters live in a sibling worktree — that comparison is a documented gap, not a silent pass.
- Coverage contract: standard 3-test trio (`check_coverage`, `check_deterministic`, `check_rotated_scaled`) + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition (dodecagon θ-field directive, 2026-12-05): the first extended-ray Hankin θ-fields on the two uniform regular-dodecagon substrates. The ray law and engine entry (`build_cells_ray_lines`) are inherited machinery from the `ah-oct-*` landing; the DOD-ONLY midpoint policy, the (A)/(B) substrate pair, the closing-window taxonomy ([16°, 55°] ∪ [65°, 85°] with the genuine 60° hole; the finite (B) window [16°, 50°]), and the θe = 16° most-acute-register finding are this card family's own. Derivation: `.scratch/pane-rebuild/sub-12/REPORT.md` (55-probe battery). Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister cards, other θ registers: [`ah-dod-45`](ah-dod-45.md) · [`ah-dod-72`](ah-dod-72.md)
- Other substrate, same law: [`ah-dod-b-16`](ah-dod-b-16.md) · [`ah-dod-b-45`](ah-dod-b-45.md)
- Substrate anchors: [`hankin-3-12-12`](hankin-3-12-12.md) · octagon extended-ray set: [`ah-oct-45`](ah-oct-45.md)