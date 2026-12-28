# Spaced Hexagon Hankin Gap-Grid (g=1.5, δ=0.45 cross, θ=56.970°)

`hankin-hex-gap-grid-g1p5-d0p45-cross` · family [Islamic](../families/islamic.md) (`islamic`) · Experimental-primary · wallpaper group `p1` · hexagonal lattice

Spaced regular hexagons (side 1) on the triangular centre lattice with edge-to-edge gap g = 1.5, outward-only Hankin rays at θ = 56.970432° from the outward normal (the θ*(g,δ)−0.1° boundary-defining crossover point), cross two-point split δ = 0.45 (12 orbit faces per cell: one hex 18-gon 2.598076, six triangles 0.032913, three quads 1.121219, two 18-gons 1.443709; Σ = |det| = 9.046633369868303). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry is declared as the honest P1 placeholder (unmeasured in the Rust prototype); Experimental-primary, unproven pending visual evaluation.

## Construction

This is a spaced-grid Hankin gap-grid card: a spaced regular base tile
(side 1) sits on its periodic centre lattice with an interstitial gap,
and the outward-only Hankin ray construction closes the gap bands into a
periodic complementary tiling. The build uses the additive outward
gap-grid entry `hankin::build_cells_outward_gap_grid` (global greedy
Kaplan pairing, no-re-entry filter, closing patch `k = 3`); the shipped
Hankin functions are untouched. See the corresponding prototype module
under `crates/tess-tilings/src/families/islamic/hankin_gap_grid*.rs` for
the exact constructor and the per-card pin tables.

## Exact geometry

The face census and area sum are stated in the card description above
(orbit faces per cell, each orbit area, `Σ = |det|`). The prototype
modules' Rust tests pin the face census, closure at `k = 3`, and the
area residual (≤ 2.29e-16 across the certified family); the Python
certification manifests live in `.scratch/hankin-gap-grid/`.

## Status

Experimental-primary from the 2026-12-28 Hankin gap-grid experiment registration
(M436): an unproven visual-evaluation candidate pending the user's
verdict. Family claim (Islamic) is unchanged; the gallery tab is
Experimental. The construction is pillar-3(b) material — a creative
composition using the existing Hankin machinery (no published-provenance
claim). Provenance is the Hankin outward-ray construction and the
Kaplan pairing machinery; the spaced-grid composition is the card's
contribution.

Honest limits: certification is finite-patch (`k = 3`/`4`, 64–81×81
sampling), not an infinite-plane proof; boundary θ picks are
boundary-defining (θ*−0.1°) and sliver-prone; the δ>0 family is largely
unexplored; 12-decimal candidate storage caps exact checks at ~5e-13.
Symmetry is declared as the honest P1 placeholder for this row (the Rust prototype did not battery-measure mirror closure). See also: [docs/families/islamic.md](../families/islamic.md).
