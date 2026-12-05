# Extended-ray Hankin θ-field on the orthogonal octagon grid (85)

`ah-oct-85` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap squares, which fire no rays of their own) until it meets a ray from an adjacent octagon. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit, seeded by congruence cluster. Uniform engine field angle θe = 85° (δ = 0). One of the eight 2026-12-05 uniform registers of the `ah-oct-45/60/30/70/80` series.

## Specification

- **Substrate.** Regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2; the octagon class is byte-reused from the registered `hankin-4-8-8` substrate (class-0 tile). The 4 axis-parallel edges are shared edge-to-edge with the N/S/E/W neighbour octagons; the 4 diagonal edges bound the **gap squares**. Per lattice cell: 1 octagon (area 2(1+√2)) + 1 gap square (area 1); Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Identical to `ah-oct-45`: every octagon edge midpoint emits its two Hankin rays plus colinear outward continuations; the classic greedy cost law is applied **globally** (no tile half-plane filter), each segment running until it meets a ray. At a shared axis-edge midpoint the neighbour's inward ray is the exact colinear negation of our outward continuation, so the midpoint-slot dedup merges them into ONE ray — continuous straps through the axis edges. Engine entry: `hankin::build_cells_ray_lines`. The orbit-closure witness patches k = 3..=6; θe = 85° closes with a COMPLETE pairing (oct-sweep battery, `.scratch/pane-rebuild/oct-sweep/REPORT.md`).
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 5° here, δ = 0. The two ray lines through a shared midpoint meet at 2θ = 170° and 180° − 2θ = 10° (a near-parallel X).

## Verification

- Scaffold completeness on the in-cell octagon: 16 rays, 8 pairs, 9 faces, COMPLETE, face partition Σ = octagon area 2(1+√2).
- Orbit census: 6 orbit faces per lattice cell — centred 16-gon, four axis hexagons, clipped gap 8-gon; Σ = 3+2√2 = |det| exactly (kit `orbit_census`).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs the landed registers and the no-extension uniform baseline (kit `distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition on the user directive 2026-12-05 ("non-checkerboard with new angle combinations"): one of the eight missing uniform registers of the extended-ray octagon θ-field family. The ray law and the engine entry `build_cells_ray_lines` are inherited machinery (M295/M296); the register selection and its placement in the series are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister cards, other θ registers: [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-60`](ah-oct-60.md) · [`ah-oct-30`](ah-oct-30.md) · [`ah-oct-70`](ah-oct-70.md) · [`ah-oct-80`](ah-oct-80.md)
- Checkerboard (two-angle) sibling: [`ah-oct-50-70`](ah-oct-50-70.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-85 --mode pattern --out ah-oct-85.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
