# Extended-ray Hankin θ-field on the orthogonal octagon grid (45)

`ah-oct-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap squares, which fire no rays of their own) until it meets a ray from an adjacent octagon. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit, seeded by congruence cluster — plane-wide straps that ignore the construction substrate entirely. Uniform engine field angle θ = 45° (δ = 0).

## Specification

- **Substrate.** Regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2; vertices (±1/2, ±(1/2+1/√2)) and (±(1/2+1/√2), ±1/2), translated to the cell — the octagon class is byte-reused from the registered `hankin-4-8-8` substrate (class-0 tile). The 4 axis-parallel edges are shared edge-to-edge with the N/S/E/W neighbour octagons; the 4 diagonal edges (directions 45°/135°) bound the **gap squares** (side 1, rotated 45°, centred at the lattice points). Per lattice cell: 1 octagon (area 2(1+√2)) + 1 gap square (area 1); Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8 (135° + 135° + 90° = 360°).
- **The extended ray law (the new part).** At every octagon edge midpoint the engine emits the two Hankin rays (interior directions at ±θ from the edge normal) plus their colinear **outward continuations**; pairing is the classic greedy cost law applied **globally** (no tile half-plane filter), each segment running until it meets a ray. At a shared axis-edge midpoint both owners fire at the same point: the neighbour's inward ray is the exact colinear negation of our outward continuation (CCW traversal reverses t, bit-exact sign-flipped products), so the midpoint-slot dedup merges them into ONE ray — continuous straps through the axis edges with no kink and no special case. Diagonal-edge continuations cross the gap square and stop at their first meeting. Engine entry: `hankin::build_cells_ray_lines` (the stop-at-meeting reading of "extend until a ray meets a ray"; the infinite-full-line reading is provably not locally finite at θ = 60/30 — the line offsets L(0.866 j − 0.5 i) + const are dense in ℝ — so faces would never close). The orbit-closure witness patches k = 3..=6; this angle closes at k = 3.
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 45° here, δ = 0. The two ray lines through a shared midpoint meet at 2θ and 180° − 2θ — for θ = 45° that is 90°/90° (orthogonal X).
- **Symmetry (p4m).** Square-lattice translations; 8-fold local dihedral symmetry at the octagon centre inherited from the substrate with uniform θ; every substrate mirror/rotation maps edge midpoints to edge midpoints with the same θ, hence the global segment set to itself — the full p4m of the 4.8.8 substrate survives. Consistent with the registered `hankin-4-8-8` declaration (p4m, square lattice).

## Verification

- Scaffold completeness on the in-cell octagon (kit `orbit_census_covers_the_cell_exactly`): 16 rays, 8 pairs, 9 faces, COMPLETE, face partition Σ = octagon area 2(1+√2) to < 1e-9.
- Orbit census (kit `orbit_areas_and_face_signatures`): 6 orbit faces per lattice cell — centred 16-gon **2+√2** (runs 90°×8/225°×8), four axis pentagons **1/8+√2/4** (runs 90°×3/135°×2), gap face **exactly 1/2** (runs 90°×4); Σ = 3+2√2 = |det| within 1e-12 relative (measured ≤ 2 ulp). The gap face is the axis-aligned square **inscribed in the gap square through its edge midpoints**: vertices exactly (±1/(2√2), ±1/(2√2)) about the gap centre, side 1/√2 (kit `theta45_gap_face_is_the_inscribed_axis_square`) — the directive's secondary square pattern reappearing inside the ornament.
- Never-clean @60: Fill refuses with the honest odd-degree gate (1088 odd vertices in the ±5 census region); recorded in the lib.rs `NEVER_CLEAN_60` census and gated live (kit `all_three_cards_refuse_delta60_fill`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length 125919, FNV-1a-64 0xd6eedf8052eada63 (kit `determinism_byte_and_fnv_pins`; MD5 pinned in REPORT.md).
- Distinctness (480×480 raster, per-pixel channel diff > 10; kit `distinctness_matrix`): vs the sisters 0.4578 (θ60) / 0.5582 (θ30); vs the SAME-substrate `hankin-4-8-8-rosette` / `-rosette-transform` / `-motifs` 0.9863 / 0.9276 / 0.9526 (the cross-boundary extension is the differentiator); vs `ah-col-45-60` / `ah-check-45-60` / `ah-3col-30-45-60` / `ah-hsq-60-60` 0.8222 / 0.8093 / 0.7669 / 0.8693; vs the no-extension uniform baselines 0.6381 (θ45) / 0.7756 (θ60) / 0.6902 (θ30).
- Coverage contract: standard 3-test trio (`check_coverage`, `check_deterministic`, `check_rotated_scaled`) + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition on the user directive 2026-12-03 ("ah-oct"): regular octagons in an orthogonal grid leaving smaller corner squares, rays extended inside AND outside the octagons until a ray meets a ray. The ray law is NEW and realized by the NEW engine entry `build_cells_ray_lines` (midpoint-slot dedup + global stop-at-meeting pairing + intrinsic-anchor orbit merge — this job's machinery); the full-line refutation and the θ register are this card's own. The substrate table (byte-reused `hankin-4-8-8` octagon class), the greedy pairing cost law and the arrangement pipeline are inherited Hankin/Kaplan machinery. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister cards, other θ registers: [`ah-oct-60`](ah-oct-60.md) · [`ah-oct-30`](ah-oct-30.md)
- Same substrate, classic (no-extension) Hankin ornament: [`hankin-4-8-8-rosette`](hankin-4-8-8-rosette.md) · [`hankin-4-8-8-motifs`](hankin-4-8-8-motifs.md)
- Same engine family, tile-clipped entry: [`ah-hsq-60-60`](ah-hsq-60-60.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-45 --mode pattern --out ah-oct-45.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
