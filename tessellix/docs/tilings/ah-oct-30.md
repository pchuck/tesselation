# Extended-ray Hankin θ-field on the orthogonal octagon grid (30)

`ah-oct-30` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate** until they meet a ray. This is the acute register: the ray lines through every shared axis midpoint form wide X-crossings meeting at 60°/120°, and the facing midpoints' outward continuations still meet inside the gap squares, clipping them into octagons whose exact area is (√3−1)/2. Uniform engine field angle θ = 30°.

## Specification

- **Substrate.** Regular octagon, side 1, centred at (L/2, L/2) with L = 1+√2; vertices (±1/2, ±(1/2+1/√2)) and (±(1/2+1/√2), ±1/2) — the octagon class byte-reused from the registered `hankin-4-8-8` substrate. Per lattice cell: 1 octagon (2(1+√2)) + 1 gap square (1); Σ = 3+2√2 = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Every midpoint emits its two Hankin rays plus their colinear outward continuations; pairing is the classic greedy cost law applied globally (no tile clipping); midpoint-slot dedup merges the neighbour's inward ray with our outward continuation at shared axis midpoints into one continuous strap. Engine entry `hankin::build_cells_ray_lines` (stop-at-meeting; the full-line reading is not locally finite at this angle — offsets L(0.866 j − 0.5 i) + const dense in ℝ — faces would never close). Closure witness closes at k = 3.
- **θ convention.** The card label carries the **engine** angle θe; Kaplan θK = 90° − θe = 60° here. The two ray lines through a shared midpoint meet at 2θ = 60° and 120° — the brief's "wide X" register.
- **Symmetry (p4m).** As for `ah-oct-45`: square-lattice translations, 8-fold dihedral at the octagon centre, substrate mirrors preserve the midpoint set with uniform θ, hence the global segment set.

## Verification

- Scaffold completeness on the in-cell octagon: 16 rays, 8 pairs, 9 faces, COMPLETE, partition Σ = 2(1+√2) to < 1e-9 (kit `orbit_census_covers_the_cell_exactly`).
- Orbit census (kit `orbit_areas_and_face_signatures`): 6 orbit faces per lattice cell — centred 16-gon 2.811411238993077 (runs 60°×8/255°×8), four axis hexagons 0.662747620491543 (runs 105°×2/120°×3/150°×1), gap octagon **exactly (√3−1)/2** (runs 60°×4/210°×4); Σ = |det| within 1e-12 relative. The pocket/16-gon areas have no Q(√2, √3, √6) closed form (searched, denominators ≤ 40) — measured engine pins.
- Never-clean @60: Fill refuses, odd-degree gate (1248 odd vertices in the ±5 region); `NEVER_CLEAN_60` census + live kit gate.
- Determinism: two plain-export renders byte-identical; byte length 153082, FNV-1a-64 0xf560fde1e95717a0 (kit `determinism_byte_and_fnv_pins`; MD5 in REPORT.md).
- Distinctness (480×480 raster diff fraction; kit `distinctness_matrix`): vs the sisters 0.5582 (θ45) / 0.3252 (θ60); vs same-substrate `hankin-4-8-8-rosette` / `-rosette-transform` / `-motifs` 0.6752 / 0.8934 / 0.8652; vs `ah-col-45-60` / `ah-check-45-60` / `ah-3col-30-45-60` / `ah-hsq-60-60` 0.8237 / 0.7561 / 0.7355 / 0.7845; vs no-extension uniform baselines 0.8855 (θ45) / 0.8120 (θ60) / 0.8679 (θ30).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition on the user directive 2026-12-03 ("ah-oct"), θ = 30° register. New ray law + new engine entry `build_cells_ray_lines`; the full-line refutation and the θ register are this card's own. Substrate table (byte-reused `hankin-4-8-8` octagon), greedy pairing cost law and arrangement pipeline are inherited Hankin/Kaplan machinery. Unproven: no published validation exists for this card.

## See also

- Family doc: [docs/families/islamic.md](../families/islamic.md)
- Sister cards: [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-60`](ah-oct-60.md)
- Same substrate, classic (no-extension) Hankin ornament: [`hankin-4-8-8-rosette`](hankin-4-8-8-rosette.md) · [`hankin-4-8-8-motifs`](hankin-4-8-8-motifs.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-30 --mode pattern --out ah-oct-30.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
