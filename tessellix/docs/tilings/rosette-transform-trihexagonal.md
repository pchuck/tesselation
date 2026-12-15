# Rosette Transform (Trihexagonal)

`rosette-transform-trihexagonal` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

Kaplan rosette transform (diss. §3.8) on the periodic trihexagonal 3.6.3.6 substrate — the periodic sibling of the quasiperiodic Penrose P3 and Ammann–Beenker A5 rosette-transform cards; both Kaplan rules fire (hexagon → rule 1 regular geometry, triangles → rule 2 truncated perpendicular bisectors), 13 faces per ⟨(2,0),(1,√3)⟩ cell, Σ = 2√3 = |det| exact over Q(√3) with all vertices on the (p+q√3)/12 grid, 0 T-junctions, the full engine output pinned as an exact integer table

## Construction

The substrate is the registered 3.6.3.6 table (TILE_0 = the side-1 up
hexagon centred at the origin, TILE_1/TILE_2 = the two orbit triangles)
on the hexagonal lattice ⟨(2,0),(1,√3)⟩; the card copies the substrate
cells verbatim (seeds 0/1/2) and runs each through the islamic rosette
engine (`families/islamic/rosette_transform.rs`):

- **Hexagon (rule 1, regular geometry).** n = 6 ≥ 5 and CCW, so the
  engine computes the regular rosette directly: an inner hexagon rotated
  30° at radius √3/3 plus 6 pentagons; the Kaplan spoke length is
  s′/2 = √3/6 (half the inner side). 7 faces per hexagon, 0
  bisector-pair intersections, no cluster.
- **Triangles (rule 2, bisector map).** n = 3 < 5, so each triangle
  goes through `bisector_map`: all 3 bisector-pair intersections concur
  at the centroid (one cluster; triangle 3→1 — Kaplan's cluster
  heuristic), and the truncation yields 3 kites per triangle, each of
  area √3/12, around the centroid cluster.

## Exact geometry

- 13 faces per ⟨(2,0),(1,√3)⟩ cell: 1 inner hexagon (area √3/2) +
  6 pentagons (√3/6 each) + 6 kites (√3/12 each);
  Σ = √3/2 + 6·√3/6 + 6·√3/12 = 2√3 = |det| exactly over Q(√3).
- All vertices lie on the (p + q√3)/12 grid (the least common
  denominator of the rosette radii and the kite centroids); x-coordinates
  are all rational (q ≡ 0) because the substrate is mirror-symmetric
  about the y-axis through the hexagon centre.
- Conformal partition: 0 T-junctions; parity census {2: 702, 1: 96};
  378 interior vertices each summing exactly 2π; coverage 400/400 on the
  premise grid; ±2-lattice patch 325 faces = 13/cell × 25
  (premise battery: `.scratch/rosette-next/premise_check.py`, output
  checkpointed beside it).
- Faces are engine-canonical (snapped, CCW, min-vertex-first, sorted);
  output order is the substrate-tile order with seeds inherited from the
  parent tile. The whole /12-grid face table is machine-emitted and
  pinned exactly in the module tests (`EXPECTED_FACES`).

## Status

Experimental-primary from birth (M371 lane, fleet job
rosette-transform-next): an unproven staging card pending user
evaluation — the family claim (Islamic) is unchanged, the gallery tab is
Experimental. The construction is a direct application of published
Kaplan machinery (no Hankin inference, no contact-angle search), so its
provenance is the §3.8 rules themselves; the composition — running both
rules on the periodic 3.6.3.6 substrate and pinning the 13-face exact
table — is the card's contribution.

## See also

- Family doc (catalog table + build arc): [docs/families/islamic.md](../families/islamic.md)
- Quasiperiodic siblings: [rosette-transform-penrose](rosette-transform-penrose.md) · [rosette-transform-ammann-beenker](rosette-transform-ammann-beenker.md)
- Substrate: [pic-3-6-3-6](pic-3-6-3-6.md) (the same 3.6.3.6 substrate under Hankin PIC)
- Render it: `cargo run -p tess-tui -- export --tiling rosette-transform-trihexagonal --mode proto --out rosette-transform-trihexagonal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*