# Hankin theta-field orthogonal hexagons (60/90)

`ah-hsq-60-90` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

Orthogonal-grid Hankin theta field (stitch — public engine APIs, no edits): stretched flat-top hexagons in a rectangular grid with complementary rotated-45° squares filling the corner interstices — hexagons at Kaplan contact angle θK = 60°, squares at θK = 90° (perpendicular side bisection — the square quarters into 4 congruent mini-diamonds). δ = 0 (one-point construction). **Ray-only presentation** (substrate suppression 2026-12-02): the paired rays of every instance are arranged jointly and the substrate boundaries are dropped — the emitted cells are the merged ray-face orbits, seeded by congruence cluster, filling each ⟨(3, 0), (0, √3)⟩ supercell exactly once (|det| = 3√3; Σ areas = 3√3 engine-asserted).

## Specification

- **Substrate.** Orthogonal rectangular grid of stretched flat-top hexagons, edge-to-edge, with the complementary rotated-45° squares filling the corners — identical to `ah-hsq-60-60` (hexagon vertices (±1.5, 0), (±c, ±h); h = √3/2, c = (3−√3)/2; hexagon centres at (3p, √3q); squares at cell centers (1.5+3p, h+√3q)). |det| per supercell = 3√3 = 1 hexagon (3√3 − 3/2) + 1 square (3/2) — exact.
- **Angles (the convention trap).** Kaplan's contact angle θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. Hexagons: θK = 60° → θe = 30°. Squares: θK = 90° → θe = 0° (the rays coincide; the greedy pairing still completes by adjacent-edge midpoint pairing, collapsing the 4 duplicated ray segments via the arrangement's edge dedup into the octagonal core).
- **Symmetry (pmm).** Same substrate and class assignment as `ah-hsq-60-60`; the θ assignment (60° hexagons / 90° squares) is constant per class and per tile type, so it preserves the same mirrors (x = 1.5 + 3k, y = √3/2·m, rot180 at crossings). No symmetry exchanges the two classes (disjoint vertex count).
- **Render law.** Substrate suppression (AH-7 pattern): the two per-class tile vectors are assembled by `build_cells_ray_faces` on the two in-cell tiles and the global ray arrangement; the hexagon/square substrates are construction scaffolding and never appear in the render.

## Verification

- Per-class Hankin scaffold completeness (pairing) and face-partition exactness |Σ faces − tile area| < 1e-9: both classes pass — class 0 (hexagon): 12 rays, 6 pairs, 7 faces (identical to ah-hsq-60-60; Σ = 3√3 − 3/2 = 3.6961524227); class 1 (square): 8 rays, 4 pairs, 4 faces (Σ = 3/2 = 1.5) (kit: two `HankinReport`s).
- Merged ray-face census (4 orbits, Σ = 3√3 = 5.1961524227): 2 hexagons (area 1.1581714755, min interior 90°, runs 90×1/105×2/120×1/150×2), 1 octagon (area 1.2254809472, min interior 90°, runs 90×2/150×6), 1 dodecagon (area 1.6543285245, min interior 60°, runs 60×6/210×2/255×4); torus edge parity: every edge class, modulo the supercell lattice, is shared by exactly 2 cells (kit: `per_class_completeness_and_merged_partition`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length 107315, FNV-1a-64 0x0341833bef7eadc6, MD5 42ab2c5b79fee5905048015416356a26 (kit: byte/FNV pins; md5 pinned in REPORT.md).
- Distinctness: 480×480 raster |diff|>10 pixel fraction vs the other hsq card (0.3995) and the uniform 30°/45°/60° baselines (0.7408 / 0.6462 / 0.3995), the `ah-col-*` / `ah-3col-*` / `ah-check-*` family cards (all ≥ 0.5283) (kit: `distinctness_against_baselines_and_family`). The 60° uniform baseline IS the same construction as `ah-hsq-60-60` (skipped for that card, pinned here); the 80°/90° baselines panic the unreachable orbit-closure witness (θe = 10°/0° on both classes — `hankin.rs:717`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition: a NEW substrate (orthogonal hexagon grid + complementary rotated-45° squares — the user directive 2026-12-02) paired with per-class θK assignment; the card is the literal realization of the user's "those squares can, in turn, also be divided by rays bisecting each side (similar to the hexagons), producing an interesting secondary tiling pattern" — the 90° perpendicular-bisection square class quarters each square into 4 mini-diamonds, which the arrangement's edge dedup merges into the single octagonal core. Unproven status: no published validation exists for this card; the engine's per-class guarantees (pairing completeness, exact face partition) and the merged-orbit contract (Σ areas = |det|) are inherited.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister card, single θK for both classes: [`ah-hsq-60-60`](ah-hsq-60-60.md)
- Same substrate, different composition: [`hankin-hex-motifs`](hankin-hex-motifs.md)
- Same stitch architecture: [`ah-col-35-60`](ah-col-35-60.md) · [`ah-col-20-80`](ah-col-20-80.md) · [`ah-col-45-60`](ah-col-45-60.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-hsq-60-90 --mode pattern --out ah-hsq-60-90.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
