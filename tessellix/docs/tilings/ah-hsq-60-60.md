# Hankin theta-field orthogonal hexagons (60/60)

`ah-hsq-60-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

Orthogonal-grid Hankin theta field (stitch — public engine APIs, no edits): stretched flat-top hexagons in a rectangular grid with complementary rotated-45° squares filling the corner interstices — one class per tile type, each class built through the existing public Hankin θ-field engine (`hankin::build_cells_ray_faces`, per-class scaffold + merged ray faces), one supercell tile vector. Both classes at Kaplan contact angle θK = 60° (engine θe = 30°) — one continuous strap system flowing through hexagons and squares alike. **Ray-only presentation** (substrate suppression 2026-12-02): the paired rays of every instance are arranged jointly and the substrate boundaries are dropped — the emitted cells are the merged ray-face orbits, seeded by congruence cluster, filling each ⟨(3, 0), (0, √3)⟩ supercell exactly once (|det| = 3√3; Σ areas = 3√3 engine-asserted). δ = 0 (one-point construction).

## Specification

- **Substrate.** Orthogonal rectangular grid of stretched flat-top hexagons, edge-to-edge, with the complementary rotated-45° squares filling the corners: hexagon vertices (±1.5, 0), (±c, ±h) with h = √3/2 and c = (3−√3)/2 ≈ 0.634 (interior angles 90° at (±1.5, 0), 135° at the (±c, ±h) vertices); hexagon centres at (3p, √3q); squares at cell centers (1.5+3p, h+√3q), vertices (1.5+3p, √3q), (3−c+3p, h+√3q), (1.5+3p, √3+√3q), (c+3p, h+√3q). |det| per supercell = 3√3 = 1 hexagon (3√3 − 3/2) + 1 square (3/2) — exact.
- **Angles (the convention trap).** Kaplan's contact angle θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. Both classes: θK = 60° → θe = 30°. The engine is polygon-agnostic (two rays per edge, any vertex count), so the hexagon (6-gon) and the square (4-gon) are built through the same call.
- **Symmetry (pmm).** The construction is translation-invariant under (3, 0) and (0, √3); mirrors x = 1.5 + 3k (each column is mirrored about its own axis); mirrors y = √3/2·m (each row is mirrored about its own horizontal centerline); rot180 about vertex/edge crossings. The substrate classes (6-gon vs 4-gon) are not exchanged by any symmetry; the declared lattice is rectangular, consistent with the AH-5/AH-6 cards.
- **Render law.** Substrate suppression (AH-7 pattern): the two per-class tile vectors are assembled by `build_cells_ray_faces` on the two in-cell tiles and the global ray arrangement; the hexagon/square substrates are construction scaffolding and never appear in the render.

## Verification

- Per-class Hankin scaffold completeness (pairing) and face-partition exactness |Σ faces − tile area| < 1e-9: both classes pass — class 0 (hexagon): 12 rays, 6 pairs, 7 faces (Σ = 3√3 − 3/2 = 3.6961524227); class 1 (square): 8 rays, 4 pairs, 5 faces (Σ = 3/2 = 1.5) (kit: two `HankinReport`s).
- Merged ray-face census (5 orbits, Σ = 3√3 = 5.1961524227): 2 hexagons (area 1.0209119491, min interior 105°), 2 octagons (0.9509618943 min 120°; 0.5490381057 min 60°), 1 dodecagon (1.6543285245, min interior 60°, runs 60×6/210×2/255×4); torus edge parity: every edge class, modulo the supercell lattice, is shared by exactly 2 cells (kit: `per_class_completeness_and_merged_partition`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length 128195, FNV-1a-64 0x6da27bb73b27c905, MD5 6f94896d9192718a9813fd40cb301ab9 (kit: byte/FNV pins; md5 pinned in REPORT.md).
- Distinctness: 480×480 raster |diff|>10 pixel fraction vs the other hsq card (0.3995) and the uniform 30°/45° baselines (0.3678 / 0.9758), the `ah-col-*` / `ah-3col-*` / `ah-check-*` family cards (all ≥ 0.4154) (kit: `distinctness_against_baselines_and_family`). The 60° uniform baseline is skipped by design: `ah-hsq-60-60` IS `uniform_baseline(60.0)` (same construction), and the 80°/90° baselines panic the unreachable orbit-closure witness (θe = 10°/0° on both classes — `hankin.rs:717`).
- Coverage contract: standard 3-test trio (`check_coverage`, `check_deterministic`, `check_rotated_scaled`) + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition: a NEW substrate (orthogonal hexagon grid + complementary rotated-45° squares — the user directive 2026-12-02) driven by the existing Hankin θ-field engine via the stitch pattern (per-class public `build_cells_ray_faces` on the two in-cell tiles, merged orbits, seeds = congruence cluster; δ = 0). The substrate derivation (vertex table, area census) and the θK assignment (both classes at 60°) are this card's own — it is a curated pillar-3 entry, not a published construction. Unproven status: no published validation exists for this card; the engine's per-class guarantees (pairing completeness, exact face partition) and the merged-orbit contract (Σ areas = |det|) are inherited.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister card, different θK per class: [`ah-hsq-60-90`](ah-hsq-60-90.md)
- Same substrate, different composition: [`hankin-hex-motifs`](hankin-hex-motifs.md)
- Same stitch architecture: [`ah-col-35-60`](ah-col-35-60.md) · [`ah-col-20-80`](ah-col-20-80.md) · [`ah-col-45-60`](ah-col-45-60.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-hsq-60-60 --mode pattern --out ah-hsq-60-60.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
