# Spaced Dodecagon Hankin Gap-Grid, Centred-Square (θ=40°, δ=0)

`hankin-dod-gap-grid-centred` · family [Islamic](../families/islamic.md) (`islamic`) · Experimental-primary · wallpaper group `p4m` · square lattice

Spaced regular dodecagons (side 1) on the centred-square lattice with vertex gap 0.6 (half-step s = 3.156315, basis (2s,0),(0,2s), two templates at (0,0) and (s,s)), outward-only Hankin rays at θ = 40° from the outward normal, δ = 0 (24 orbit faces per cell: two dodecagons 24-gon 11.196152, two 8-gons 3.038383, eight 8-gons 0.806910, four 8-gons 0.532588, eight squares 0.349323; Σ = |det| = 39.849294392926076). Built with the additive outward gap-grid entry, closing at k = 3. Symmetry measured p4m including the (s,s) centring translation; Experimental-primary, unproven pending visual evaluation.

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
