# Rosette Transform (Penrose P3)

`rosette-transform-penrose` · family [Islamic](../families/islamic.md) (`islamic`)

quasiperiodic; Kaplan rosette transform (rule 2) on the Penrose P3 substrate, 5-fold local symmetry, aperiodic

## Algorithm

**Rosette Transform (Penrose P3)** (`rosette_transform_penrose.rs`) — the
Kaplan rosette transform (diss. §3.8, rule 2 — truncated perpendicular
bisectors, Fig. 3.31) applied per substrate tile to the Penrose P3 (rhombs)
patch: the exact Robinson-triangle substitution (`O → 2O + A`, `A → O + A`),
inflation φ, grown from the "sun" seed with region culling at every
deflation, then triangles paired back into thick/thin rhombi. At any finite
scale the pairing is bounded by the 5-D ball, so the substrate is a mix of
rhombi and bare Robinson triangles (boundary tiles).

Each substrate tile is transformed independently into its rosette faces
(Fig. 3.31's truncated-bisector construction):

* **Rhombus** (4 vertices) → 3 faces {4,4,8}: two vertex quads + one central
  octagon (4 of the 6 bisector-pair intersections, one cluster, a/b < √3).
* **Acute (36-72-72) triangle** → 3 faces {4,4,4}: quads
  `[V_i, M(V_i,V_{i+1}), O, M(V_{i-1},V_i)]` around the in-tile circumcenter
  O (all three bisectors concur — Kaplan's cluster heuristic fires;
  R = s/(2 sin 72°) for legs s).
* **Obtuse (36-36-108) triangle** → 4 faces {3,3,4,4}: the two side-bisector
  rays exit the base and cut off two 3-gon caps; the base bisector runs
  midpoint-to-apex exactly (the isosceles axis) and splits the remainder
  into two apex quads. The chord exit is the golden-section point of the
  base: corner-to-exit distance = base/φ².

Faces carry `FamilyTag::None`, inherit the substrate tile's seed
(0 = thick rhombus / obtuse triangle, 1 = thin rhombus / acute triangle) and
level, and are culled per face AABB ∩ query region, so each substrate tile
renders monochrome in Pattern mode with its rosette bisector strokes as
internal borders.

The finite-patch substrate pairing is **not conformal**: a rhombus
subdivides each edge at its midpoint while an adjacent boundary triangle
subdivides the shared edge at its own bisector points (midpoint +
golden-section exits), so the transformed patch carries T-junctions on
rhombus↔triangle seams (vertex degrees up to 11). Pinned census at the
[-6,6]² window (scale 1.0): 1584 faces / 4034 edges / 2171 vertices, 572
T-junctions, degree histogram {2:419, 3:785, 4:643, 5:34, 6:153, 7:14,
8:39, 9:50, 10:19, 11:15}, Σ deg = 2E, no isolated vertices.

Verified by the shipped battery: unit-tile face structure (rhombus and both
triangle classes — face multisets, area closure, cluster/intersection
counts, the golden-section exit to 1e-9), the multiset bijection between
output faces and the per-substrate transforms (missing, orphan and duplicate
faces all fail), uniform-scale invariance, region coverage + determinism on
two windows, the pinned face-graph census, and the strapwork δ=60 gate
(Fill and Interlace refuse the non-Eulerian wall map with the honest
`DecorationError` — 10155 odd-degree vertices, 12383 open wall ends;
Outline passes).

## See also

- Substrate: [Penrose P3 (rhombs)](penrose.md)
- The periodic sibling: [Hankin rosette-transform khatam (4.8.8)](hankin-4-8-8-rosette-transform.md)
- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Render it: `cargo run -p tess-tui -- export --tiling rosette-transform-penrose --mode pattern --out rosette-transform-penrose.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
