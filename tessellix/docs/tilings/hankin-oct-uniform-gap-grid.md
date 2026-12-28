# Uniform Spaced Octagon Hankin Gap-Grid (g=0.5, θ=45°, δ=0)

`hankin-oct-uniform-gap-grid` · family [Islamic](../families/islamic.md) (`islamic`) · Experimental-primary · wallpaper group `p4m` · square lattice

Frontier universal member: spaced regular octagons (side 1, vertices at 22.5°+45°k) on the square centre lattice with pitch P = 1+√2 + g = 2.914214 (g = 0.5), outward-only Hankin rays at θ = 45° from the outward normal, δ = 0 (8 orbit faces per cell: one octagon 16-gon 4.828427, one square 1.457107, four heptagons 0.489277, two diamonds 0.125; Σ = |det| = 8.492640687119284). Built with the additive outward gap-grid entry, closing at k = 3 (168 collinear head-on corridor pairs handled by the colinear-endpoint correction). Symmetry measured p4m; Experimental-primary, unproven pending visual evaluation.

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
See also: [docs/families/islamic.md](../families/islamic.md).
