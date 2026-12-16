# Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (parametric θ, default 45°)

`ah-dod-b-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated great-rhombitrihexagonal field (engine entry
> `hankin_dod_field::cells_for_angle_b` — global greedy pairing via
> `hankin::build_cells_ray_lines`): parameter `theta` (uniform engine field
> angle θe, declared 16°–50° at 1° steps, default 45° — (B)'s measured
> FINITE closing window). It ABSORBS the former `ah-dod-b-16` register: the
> carrier reproduces it bit-identically at θe = 16° (pinned by the
> `ah_param` identity test), and the default register renders byte-identically
> to the pre-consolidation card.

Great-rhombitrihexagonal dodecagon grid — side-1 regular dodecagons on the 4.6.12 dodecagon-centre lattice ⟨(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)⟩ leaving unit gap squares and unit gap hexagons where dodecagon, square and hexagon meet (the great rhombitrihexagonal tiling 4.6.12) — with every dodecagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap squares and hexagons, which fire no rays of their own) until it meets a ray. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit. Uniform engine field angle θ = 45° (δ = 0) — the landmark register of substrate (B): it emits THREE orbit faces of area exactly 1/2, half a unit gap square each (the diagonal bisection).

## Specification

- **Substrate.** Regular dodecagon, side 1, vertices at 15° + 30°k about the cell centre — the template literal is bit-identical to the landed `hankin-3-12-12` TILE_0 and (as a vertex set, a cyclic rotation by 11) to the landed `hankin-4-6-12` TILE_0. Lattice ⟨(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)⟩ (s = 3+√3), |det| = 9 + 6√3 ≈ 19.392304845413264; per cell: 1 dodecagon (area 3(2+√3) = 6+3√3) + 3 gap squares (area 1 each) + 2 gap hexagons (area 3√3/2 each), Σ = 9 + 6√3 = |det| exactly. Vertex configuration 4.6.12 (90° + 120° + 150° = 360°). DOD-ONLY midpoint policy: the gap squares and hexagons carry NO rays.
- **The extended ray law.** At every dodecagon edge midpoint the engine emits the two Hankin rays (interior directions at ±θ from the edge normal) plus their colinear **outward continuations**; pairing is the classic greedy cost law applied **globally** (no tile half-plane filter), each segment running until it meets a ray. Engine entry: `hankin::build_cells_ray_lines`.
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 45° here, δ = 0. The two ray lines through a shared midpoint meet at 2θ = 90° and 180° − 2θ = 90° — the orthogonal X register.
- **The exact-½ landmark.** At θe = 45° the three gap-square sites emit orbit faces of area EXACTLY 1/2 — the diagonal bisection of a unit gap square (the same "exactly 1/2" landmark the `ah-oct-45` card carries as its gap face). The kit asserts all three within 1e-13 and at least one bit-exactly 0.5 (measured: two of the three bit-exactly 0.5, the third 3.6e-15 below — the register's closed form is 1/2).
- **Closing window.** θe = 45° sits inside (B)'s FINITE closing window [16°, 50°] (measured 2026-12-15, sweep battery 1° ladder: the full declared window closes, 35/35 points); θe > 50° refuses (orbits never close), and the FULL midpoint policy is structurally dead on (B) (the 6 square-hexagon edge midpoints per cell have no dodecagon owner — FULL fires a ray family that never closes the census).
- **Symmetry (p6m).** Hexagonal-lattice translations; the substrate's 12-fold local dihedral symmetry at the dodecagon centre with uniform θ; every substrate mirror/rotation maps edge midpoints to edge midpoints with the same θ, hence the global segment set to itself — the full p6m of the 4.6.12 substrate survives. Consistent with the registered `hankin-4-6-12` declaration (p6m, hexagonal lattice).

## Verification

- Scaffold completeness on the in-cell dodecagon (kit `orbit_census_covers_the_cell_exactly`): 24 rays, 12 pairs, 13 faces, COMPLETE, face partition Σ = dodecagon area 3(2+√3) to < 1e-13.
- Orbit census (kit `orbit_areas_and_face_signatures` + `theta45_b_three_exact_half_squares`): 12 orbit faces per lattice cell — three squares of area **exactly 1/2** (90°×4), two hexagons **1.426442841485020** (90°×3 / 150°×3), six octagons **1.034882023920171** (90°×4 / 120°×2 / 210°×1 / 270°×1), central 24-gon **8.830127018922196** (90°×12 / 240°×12); Σ = 9 + 6√3 = |det| within 1e-12 relative (measured ≤ 2 ulp). The runs are TRUE interior angles (the kit's signed convention): reflex angles >180° occur on the star-shaped faces; each run set sums to (n−2)·180°.
- Cross-substrate central-face finding (kit `central_face_is_tile0_local_across_substrates`): the central 24-gon at θe = 45° is congruent (same 24 vertices up to isometry, same angle runs, areas equal to ≤ 1e-13 — measured 3.6e-15) to the `ah-dod-45` central face — the spec's derivation verified bit-identity of the two central faces at 40°/50° where the digits happened to coincide; the kit pins the congruence form (area + angle runs + isometry-invariant vertex-distance census).
- Never-clean @60: Fill refuses with the honest odd-degree gate; recorded in the lib.rs `NEVER_CLEAN_60` census and gated live (kit `all_five_cards_refuse_delta60_fill`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length and FNV-1a-64 pinned (kit `determinism_byte_and_fnv_pins`).
- Distinctness (480×480 raster, per-pixel channel diff > 10; kit `distinctness_matrix`): full mutual matrix among the five `ah-dod-*` cards, vs the landed `ah-oct-*` extended-ray set, vs the REQUIRED same-family comparator `dodecagon-hexagram-honeycomb`, vs `hankin-4-8-8-rosette`, and vs the same-substrate landed anchors `hankin-3-12-12` / `hankin-4-6-12` — every pair clears the 0.2 floor except the honestly-flagged `ah-dod-45`/`ah-dod-72` pair (that pair lives on substrate (A); floor 0.15 for it only). The `ah-dec-*` sisters live in a sibling worktree — that comparison is a documented gap, not a silent pass.
- Coverage contract: standard 3-test trio (`check_coverage`, `check_deterministic`, `check_rotated_scaled`) + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition (dodecagon θ-field directive, 2026-12-05): the first extended-ray Hankin θ-fields on the two uniform regular-dodecagon substrates. The ray law and engine entry (`build_cells_ray_lines`) are inherited machinery from the `ah-oct-*` landing; the DOD-ONLY midpoint policy, the (A)/(B) substrate pair, the finite (B) closing window [16°, 50°] (FULL structurally dead), and the θe = 45° exact-½ diagonal-bisection landmark are this card family's own. Derivation: `.scratch/pane-rebuild/sub-12/REPORT.md` (55-probe battery). Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister register: this carrier's θe = 16° (the former `ah-dod-b-16` card, absorbed wave-2)
- Other substrate, same law: [`ah-dod-45`](ah-dod-45.md) (whose θe = 16°/72° absorbed the former `ah-dod-16` / `ah-dod-72` cards)
- Substrate anchor: [`hankin-4-6-12`](hankin-4-6-12.md) (the θK = 60° motif-inference card on this very lattice)