# Extended-ray Hankin θ-field on the orthogonal octagon grid (60)

`ah-oct-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate** until they meet a ray. At this angle the ray lines through every shared axis midpoint form X-crossings meeting at 120°/60°, and the facing midpoints' outward continuations meet **inside** the gap squares, clipping them into octagons. Uniform engine field angle θ = 60°.

## Specification

- **Substrate.** Regular octagon, side 1, centred at (L/2, L/2) with L = 1+√2; vertices (±1/2, ±(1/2+1/√2)) and (±(1/2+1/√2), ±1/2) — the octagon class byte-reused from the registered `hankin-4-8-8` substrate. Per lattice cell: 1 octagon (2(1+√2)) + 1 gap square (1); Σ = 3+2√2 = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Every midpoint emits its two Hankin rays plus their colinear outward continuations; pairing is the classic greedy cost law applied globally (no tile clipping); midpoint-slot dedup merges the neighbour's inward ray with our outward continuation at shared axis midpoints into one continuous strap. Engine entry `hankin::build_cells_ray_lines` (stop-at-meeting; the full-line reading is not locally finite at this angle — offsets L(0.866 j − 0.5 i) + const dense in ℝ — faces would never close). Closure witness closes at k = 3.
- **θ convention.** The card label carries the **engine** angle θe; Kaplan θK = 90° − θe = 30° here. The two ray lines through a shared midpoint meet at 2θ = 120° and 60° — the brief's "X-crossing" register.
- **Symmetry (p4m).** As for `ah-oct-45`: square-lattice translations, 8-fold dihedral at the octagon centre, substrate mirrors preserve the midpoint set with uniform θ, hence the global segment set.

## Verification

- Scaffold completeness on the in-cell octagon: 16 rays, 8 pairs, 9 faces, COMPLETE, partition Σ = 2(1+√2) to < 1e-9 (kit `orbit_census_covers_the_cell_exactly`).
- Orbit census (kit `orbit_areas_and_face_signatures`): 6 orbit faces per lattice cell — centred 16-gon 3.896575472168274 (runs 120°×8/195°×8), four axis hexagons 0.324469264091363 (runs 60°×3/165°×2/210°×1), clipped gap octagon 0.633974596215563 (runs 120°×4/150°×4); Σ = |det| within 1e-12 relative. No Q(√2, √3, √6) closed form was found for these areas (searched, denominators ≤ 40; best residual 1.6e-07) — the pin is the measured engine output.
- Never-clean @60: Fill refuses, odd-degree gate (1088 odd vertices in the ±5 region); `NEVER_CLEAN_60` census + live kit gate.
- Determinism: two plain-export renders byte-identical; byte length 144202, FNV-1a-64 0xb6e6339733ef354c (kit `determinism_byte_and_fnv_pins`; MD5 in REPORT.md).
- Distinctness (480×480 raster diff fraction; kit `distinctness_matrix`): vs the sisters 0.4578 (θ45) / 0.3252 (θ30); vs same-substrate `hankin-4-8-8-rosette` / `-rosette-transform` / `-motifs` 0.8812 / 0.9342 / 0.8770; vs `ah-col-45-60` / `ah-check-45-60` / `ah-3col-30-45-60` / `ah-hsq-60-60` 0.8154 / 0.8011 / 0.7576 / 0.8572; vs no-extension uniform baselines 0.8755 (θ45) / 0.8248 (θ60) / 0.8838 (θ30).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition on the user directive 2026-12-03 ("ah-oct"), θ = 60° register. New ray law + new engine entry `build_cells_ray_lines`; the full-line refutation and the θ register are this card's own. Substrate table (byte-reused `hankin-4-8-8` octagon), greedy pairing cost law and arrangement pipeline are inherited Hankin/Kaplan machinery. Unproven: no published validation exists for this card.

## See also

- Family doc: [docs/families/islamic.md](../families/islamic.md)
- Sister cards: [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-30`](ah-oct-30.md)
- Same substrate, classic (no-extension) Hankin ornament: [`hankin-4-8-8-rosette`](hankin-4-8-8-rosette.md) · [`hankin-4-8-8-motifs`](hankin-4-8-8-motifs.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-60 --mode pattern --out ah-oct-60.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
