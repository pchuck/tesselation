# Rosette Transform (Ammann–Beenker)

`rosette-transform-ammann-beenker` · family [Islamic](../families/islamic.md) (`islamic`)

quasiperiodic; Kaplan rosette transform (rule 2) on the Ammann–Beenker A5 substrate, 8-fold local symmetry, aperiodic

## Algorithm

**Rosette Transform (Ammann–Beenker)** (`rosette_transform_ammann_beenker.rs`) —
the Kaplan rosette transform (diss. §3.8, rule 2 — truncated perpendicular
bisectors, Fig. 3.31; SURVEY §22 residual, Fig. 3.42d) applied per
substrate tile to the Ammann–Beenker (4-D lattice) patch: squares and
45° rhombi under the silver-mean substitution λ = 1+√2, grown from the
8-rhombus star with region culling at every deflation, then half-squares
paired back into squares across shared hypotenuses. The substrate emits
three tile shapes — the unit square, the 45°/135° rhombus, and the lone
boundary half-square (a 45-45-90 triangle emitted when a hypotenuse stays
unpaired at the patch frontier) — and all three route to rule 2
(`transform_tile` takes its `regular_map` branch only for n ≥ 5).

Each substrate tile is transformed independently into its rosette faces
(every derivation below measured on the engine, none imported from the
Penrose sibling):

* **45° rhombus** (4 vertices) → 3 faces {4,4,8}: the diagonal-frame axis
  ratio is cot 22.5° = 1+√2 > √3 (the "thin" regime), so only the two
  long-axis tips land in tile — at exactly distance sin 22.5° from the
  centre (`intersections = 2`, `clusters = 2`, `clustered = false`; the
  short-axis points fall outside at radius cos 22.5°). The two **vertex
  quads sit at the 45° acute corners** and are convex, area (√2−1)/4
  each; the central **octagon holds the two 135° obtuse corners**, area
  exactly ½, and is **non-convex** — each tip is a reflex vertex, because
  it sits closer to the centre (radius sin 22.5° < ½) than the adjacent
  edge midpoints (radius ½). The P3 octagons are convex; this
  non-convergence is the honest A5 geometry.
* **Unit square** (4 vertices) → 4 faces {4,4,4,4}: all four
  perpendicular bisectors concur at the centre (`intersections = 4`,
  `clusters = 1`, `clustered = true`; opposite-side pairs are parallel),
  and the square splits into its four quadrant squares of side s/2, one
  per original vertex. (The 4.8.8 periodic card pins the same shape; this
  card re-derives it on the A5 substrate's own square tile.)
* **Lone boundary half-square** (3 vertices) → 4 faces {3,3,3,3}: the
  45-45-90 triangle's circumcentre is its hypotenuse midpoint, which lies
  *on* the tile boundary; the two ray pairs meeting there do so at
  parameter 0 of the hypotenuse bisector, so the engine's `RAY_TOL`
  rejects them (`intersections = 1`, `clusters = 1`, `clustered = false`),
  and the hypotenuse bisector takes the boundary-exit fallback, running
  midpoint-to-right-angle-vertex. The arrangement (6 vertices, 9 edges)
  splits the triangle into four 45-45-90 triangles similar to the parent
  at ratio ½, area ⅛ each, one original vertex per face. This differs
  from the Penrose A-triangle ({4,4,4}, clustered) because the A5
  boundary triangle is right-angled with its circumcentre on an edge.

Area closure is exact per tile (Σ face areas = Σ substrate tile areas to
1e-9 relative), every face vertex lies inside its parent tile (the A5
tiles are convex), and the emitted patch is the exact union of the
per-substrate transforms modulo the per-face AABB cull (measured: the
emitted area equals the surviving transform-face area with difference
0.0). Faces carry `FamilyTag::None`, inherit the substrate tile's seed
(0 = square / lone half-square, 1 = rhombus) and level, and are culled
per face AABB ∩ query region, so each substrate tile renders monochrome
in Pattern mode with its rosette bisector strokes as internal borders.
Proto = contained + 1 (contained = 1 for every vertex quad, quadrant
square and quarter-triangle; 2 for the rhombus octagon), keeping protos
off 0 so `legacy_metatile_class` cannot mis-bucket them.

Unlike the Penrose substrate, the A5 patch is **conformal** under the
rule-2 map: the substrate is edge-to-edge and every unit-length edge
(square side, rhombus side, triangle leg) is subdivided at exactly its
midpoint, so neighbouring tiles always agree on the seam subdivision —
and the lone triangle's √2 hypotenuse only ever lies at the patch
frontier, unpaired. Pinned census: at the default export window
([-15,15]×[-10,10], scale 1.0) 2628 faces / 3733 vertices / 6360 edges,
Σ deg = 12720 = 2E, **0 T-junctions**, degree histogram {2:1062, 3:416,
4:2068, 5:108, 6:44, 7:8, 8:27}; at the [-6,6]² window 680 faces / 1025
vertices / 1704 edges, Σ deg = 3408 = 2E, 0 T-junctions, degree histogram
{2:344, 3:100, 4:536, 5:16, 6:16, 7:4, 8:9}. (The Penrose card's 572
T-junctions are pinned for P3 only and are deliberately not imported.)

Verified by the shipped battery: unit-tile face structure for all three
substrate shapes (face multisets, area closure, intersection/cluster
counts, convexity/reflexness, tip and midpoint radii to 1e-9), the
multiset bijection between output faces and the per-substrate transforms
(culled faces absent, surviving faces present, duplicate identities
fail), uniform-scale invariance, parent containment + per-tile area
closure over the whole patch, inherited seed/level/proto pins for
interior tiles and for the frontier half-squares, region coverage +
determinism on two windows, the pinned face-graph census at two windows,
substrate-refusal propagation, and the strapwork δ=60 gate (Outline
passes; Fill refuses the non-Eulerian wall map — 2344 odd-degree
vertices — and Interlace refuses the open strands — 3096 open wall ends;
honest `DecorationError` either way).

## See also

- Substrate: [Ammann-Beenker (A5)](ammann-beenker.md)
- The 5-D-lattice sibling: [Rosette Transform (Penrose P3)](rosette-transform-penrose.md)
- The periodic sibling: [Hankin rosette-transform khatam (4.8.8)](hankin-4-8-8-rosette-transform.md)
- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Render it: `cargo run -p tess-tui -- export --tiling rosette-transform-ammann-beenker --mode pattern --out rosette-transform-ammann-beenker.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*