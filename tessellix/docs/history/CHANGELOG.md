# Milestone changelog

One entry per milestone, appended at integration time (orchestrator
only — see the fleet protocol in `tessellix/AGENTS.md`).

- 2026-11-07 — created; arc "complete the classics" queued
  (M19–M27: 7 Laves duals, Pythagorean, Ammann–Beenker).
- 2026-11-07 — arc complete: M19–M25 Laves duals, M26 Pythagorean,
  M27 Ammann–Beenker all ✅ (28 tilings, 136 tests).
- 2026-11-08 — M28 Penrose Pentagon (5-tile φ-substitution) ✅: five-
  shape set from the exhaustive pentagon pool, strict-0 + 1-hole layers
  (29 tilings, 141 tests).
- 2026-11-08 — M29 Penrose P2 (kites & darts) ✅: glue-labelled
  half-tile substitution, unique labelling found by exhaustive 8192-way
  search, exact Q(φ, s36) verification (30 tilings, 152 tests). Stale
  Hat/tess-core concave-polygon caveat removed.
- 2026-11-09 — M30 Chair tiling (L-tromino) ✅: λ = 2 rep-4
  substitution, rule forced by exhaustive dissection enumeration,
  non-edge-to-edge (inherent T-junctions, refined-edge census
  instead), octave-anchored integer-grid generation (31 tilings,
  162 tests).
- 2026-11-09 — gui shading fix ✅: the triangulation cache keyed on
  (proto, vertex count) mis-applied one orientation's ear-clip to all
  four chair classes (chair colors bled across tile walls through the
  concave notches). Cache now keys on a vertex-layout fingerprint;
  chair emission made rotation-aligned so all four classes share one
  valid triangulation (165 tests).
- 2026-11-09 — M32 Sphinx tiling (pentagonal hexiamond) ✅: λ = 2
  rep-4 substitution on the triangular lattice, fully machine-derived
  (hexiamond enumeration self-check → rep-4 census → unique dissection
  → 12-class conjugation rule → doubly stochastic substitution matrix
  → unique 2×3-rhombus seed of 2 sphinxes → g0–g4 growth battery with
  refined edge census), non-edge-to-edge with T-junction counts
  0/2/16/78/344, octave-anchored integer-grid generation (32 tilings,
  176 tests).
- 2026-11-09 — M33 quaquaversal ❌ removed from the 2D queue: it is a
  3-space tiling (triangular prisms, orientations dense in SO(3)); the
  2D dense-orientation analogue already exists (pinwheel).
- 2026-11-09 — M34 Hat tiling (aperiodic monotile) ✅: the SMKG
  einstein as H/T/P/F metatile substitution (paper Fig 2.6 rules,
  cross-validated against hatviz and einstein-tiling), exact Eisenstein
  placements, H-lineage count tables 4→25→169→1156→7921→54289, 0
  matching-rule violations, exact nesting; iterated outlines drift by
  design (φ² only in the limit); per-view seeded lineage blobs
  (96-grid anchor + (1,−1) wedge offsets, depth escalation 3→6, exact
  clipped-area acceptance) because one lineage leaves permanent
  interstitial fjords near its seed — filled in the plane tiling by
  neighboring supertile hierarchies (Extension Theorem); NOT
  edge-to-edge (565 midpoint T-junctions at depth 3) (33 tilings,
  190 tests).
- 2026-11-09 — M18 redo — girih star-and-cross ✅: the static 41-tile
  patch (valid tiles, wrong arrangement) replaced by the genuine
  Darb-i Imam 3-prototile substitution (Lu & Steinhardt 2007; DEC/HEX/
  BOW, IF = 2(2+√5) = 2φ³, edge-marker seam rule), all tables derived
  by exact BFS in K = Q(2cos18°) and cross-checked against Egan's
  reference doubles to ≤ 1.1e-14; marker↔interior-edge bijection
  proven (gen 2: 55 080 = 55 080, 0 duplicates); full structural
  battery (unit edges, matched edges, 0 T-junctions, legal fans,
  χ = 2, exact 10-fold symmetry) green in both Python and Rust;
  frozen core P₂ = P₃ to radius 79; S-box window cascade proven equal
  to the full lineage (gens 2–3); covered growth ι₂ = 111.3,
  ι₃ = 910 (8.18×/gen); TUI render now the correct 10-fold rosette
  (33 tilings, 197 tests).
- 2026-11-10 — M31 Penrose P1 (pentagon/star/boat/diamond) ✅: the
  classic P1 set by exact φ² deflation with cross-boundary short-edge
  merges (`penrose_p1.rs`, feature `penrose_p1`; G+G→D, CORE+2G→B,
  S2C+2G→S, S1C+G→S); single-seed pentagonal-gasket window with five
  5-fold notch channels, clean disk radius R/φ² guaranteed to cover
  the view; area-conserving substitutions verified exactly (34
  tilings, 204 tests).
- 2026-11-10 — M37 Turtle ("hats in turtles", einstein family) ✅:
  turtle (area 10√3) + hat (8√3) on Kaplan's exact hex lattice,
  9-label 8+1 key-point substitution transcribed verbatim from
  spectre.js with per-level chirality flip; homochiral, edge-to-edge,
  ratio → 4+√15; per-view rigid depth-d Delta patches behind an
  inscribed-disk anchor grid (`turtle.rs`, feature `turtle`);
  pose-identity to the reference verified at every depth, census χ = 1
  (35 tilings, 214 tests).
- 2026-11-10 — M38 Spectre (chiral einstein Tile(1,1)) ✅: the
  equal-edge single-prototile member of the family, aperiodic without
  reflections; exact Q(√3) surd geometry, D12 frames, same nine-label
  machinery (Mystic = two spectres) (`spectre.rs`, feature `spectre`);
  vertex-set multisets match spectre.js through depth 5
  (34649/34649), census χ = 1, all emitted tiles unreflected (36
  tilings, 224 tests).
- 2026-11-11 — M35 Girih star-and-cross, 10-fold periodic (measured)
  ✅: the classical periodic star-and-cross strapwork as a measured
  data-table `LatticeTiling` (`girih_sc.rs`, feature `girih_sc`) —
  reference panel decoded at 1 px/unit, cell [-38.5,38.5]×[-45,45] on
  the (77,45)/(0,90) oblique lattice, group pmm; 545-tile cell (99
  white ground faces + 446 ink strap pieces) measured by band fitting
  (ridge-snapped centrelines, duplicate merging, cap trimming) + raster
  clipping + medial-skeleton partition of the ink + conformalization;
  cell verified exactly on the shipped data (area sum 3.9e-16 rel.,
  edge parity 0 violations, all 1822 interior vertex angle sums 360°,
  3×3-patch grid covered exactly once); TUI export matches the
  reference cell-for-cell (37 tilings, 227 tests).
- 2026-11-11 — M36 Khatam girih decomposition (8-point) ✅: the classical
  kissing khatam ({8/3} star-and-cross, M15 at T = 1/2) decomposed into
  its prototile kitab (`khatam_girih.rs`, feature `khatam_girih`) —
  each star into 8 rhombi (45°/135°, side √(4−2√2)/4), each interstice
  cross into a central square (side (2−√2)/2) + 4 pentagons
  (135/90/90/112.5/112.5); 13 tiles per unit cell, areas summing to 1
  exactly, edge-to-edge across the plane with vertex figures 4⁸ /
  90.135.135 / 45.45.135.135 / 45.90.112.5.112.5 (p4m). Verified
  exactly before porting (637-tile patch battery: shapes, edge parity,
  vertex figures, exact-once coverage, p4m invariance); standard trio +
  culling list green. TUI export matches M15's undecomposed silhouette
  (38 tilings, 230 tests).
- 2026-11-12 — M45 Stampfli 12-fold dodecagonal ✅: the dodecagonal
  quasiperiodic tiling by squares + equilateral triangles + 30° rhombi
  (Stampfli & Schaad, Bridges 2021) as a patch substitution with
  inflation 2+√3, rule transcribed from the Bielefeld encyclopedia
  figure; straddling unit children (one vertex outside the parent,
  shared by two parents) deduped by exact sorted vertex set; 12-rhombus
  seed star at scale λ^n deflated to unit pieces with per-step culling,
  all anchors exact in Z[√3]/4 (`stampfli.rs`, feature `stampfli`).
  Verified exact before porting: per-parent cover-exactly-once + edge
  partition 1:√3/2:√3/2:1; gen 1–4 battery zero overlaps, zero
  T-junctions, exact 12-fold symmetry, PF area law; star census rows
  S′=S+2R, R′=12S+3R+6T with Perron λ²=7+4√3 (PF vector
  (1, 3+2√3, 4+10√3/3)); Python↔Rust table diff exact; standard trio
  green (39 tilings, 246 tests).
- 2026-11-12 — M47 P-pentomino tiling (rep-4 reptile) ✅: λ = 2 rep-4
  substitution (`p_pentomino.rs`, feature `reptiles`). Exhaustive
  enumeration of the inflated 20-cell P found exactly two dissections
  (class multisets {0,1,4,6} and {3,4,4,5}); the canonical {0,1,4,6}
  is used. The P is chiral, so the rule necessarily mixes chiralities —
  8 orientation classes with a doubly stochastic substitution matrix
  (rows and columns sum to 4); non-edge-to-edge (5 T-junctions per
  parent, verified on maximal segments); 5×8 seed block with one tile
  per class (62 such tilings of the rectangle exist); octave-anchored
  integer-grid generation like chair. The T-tetromino sibling was
  dropped, proven **not** rep-4: exhaustive search finds 0 tilings of
  the inflated 16-cell T by four T's (the corner cell forces a
  bar + stem placement that isolates its neighbour) (40 tilings,
  258 tests).
- 2026-11-12 — M43 Periodic pinwheel arrangement ("windmill", p4) ✅:
  Conway's periodic "spin" of the pinwheel motif as a 5-tile
  data-table `LatticeTiling` (`windmill.rs`, feature `windmill`) on
  the (3,0)/(0,3) square lattice — four 1–2–√5 right triangles
  (seeds 1–4, the four orientation classes) pinwheeling around one
  square (seed 0, the largest tile); all coordinates exact integers,
  no surds, areas 4·1 + 5 = 9 = |det|; non-edge-to-edge (mid-side
  T-junctions): vertex figures 90⁴ at the lattice points (3i, 3j) and
  180·90·arctan(1/2)·arctan(2) at the four T-junction classes
  {(0,1),(0,2),(1,0),(2,0)} mod 3, all pinned by test; homochiral
  (every triangle one chirality sign), so p4 rather than p4g —
  4-folds at the motif centres (3i+1.5, 3j+1.5) *and* the lattice
  points, 2-folds at all four centre classes mod 3, no mirrors or
  glides (both directions pinned by a restricted symmetry probe over
  a 180-tile window, 14 positive + 24 negative candidates); naming
  waiver per AGENTS.md step 4 (no canonical published name exists:
  Wikipedia has no "Windmill tiling", pinwheel literature is
  aperiodic-only, Grünbaum's 1977 "windmill blades" quilt is a
  different edge-to-edge design), approved by the repo owner
  2026-11-12 (41 tilings, 263 tests).
- 2026-11-12 — M39 Basketweave paver bond (2:1 dominoes) ✅: the
  classical basketweave as a `LatticeTiling` data table
  (`basketweave.rs`, feature `pavers`) — 45°-rotated square lattice
  ⟨(2,2),(2,−2)⟩ (area 8), 2 H + 2 V split dominoes per cell; each
  long side split into two unit edges (mid-side vertex), so vertex
  figures carry 180° at the split midpoints (`2.4.4`) and 4.4.4.4 at
  the even-even block corners. Verified exactly before porting
  (Python spike over a bounded patch: area sum = |det|, edge parity,
  vertex figures, exact-once coverage, rigorous coset symmetry check);
  group **p4g** (not the naive p4m guess): 4-folds at every even-even
  point, mirrors at the odd axes only — offset from the 4-fold
  centers, no diagonal mirrors — and six glide families, with the
  odd-axis vertical/horizontal glides absent (T(2,0)/T(0,2) are not
  tiling translations). Standard trio + brute-force culling cross-check
  + in-module exact group probe. TUI SVG export sanity-checked
(42 tilings, 267 tests).
- 2026-11-12 — M40 Herringbone paver bond (2:1 dominoes) ✅: the
  chiral single-direction herringbone as a `LatticeTiling` data table
  (`herringbone.rs`, feature `pavers`) — L-pairs `H(a,b) + V(a+2,b)`
  at every point of the oblique lattice ⟨(1,3),(2,2)⟩ (area 4), one
  2-domino cell; each long side split into two unit edges (mid-side
  vertex), so vertex figures carry 180° at the split midpoints
  (`2.4.4`). Verified exactly before porting (Python spike over a
  bounded patch: area sum = |det|, edge parity, vertex figures,
  exact-once coverage, rigorous coset symmetry check); group **pgg**
  as expected for the generic 2:1 case: chiral (no mirrors, no
  4-folds), 16 2-fold centers per 4×4 period, two perpendicular glide
  families — diagonal axes `y = x + c` (reps `(y+1,x+1)`,
  `(y,x+2)`, `(y−1,x+3)`, `(y−2,x+4)`) and anti-diagonal axes
  `y = −x + c` (reps `(1−y,−x)`, `(−1−y,−x−2)`) — with the off-family
  glides `(1−y,1−x)`, `(−x,y+1)`, `(x+1,−y)` absent. Standard trio +
  brute-force culling cross-check + in-module exact group probe.
TUI SVG export sanity-checked (43 tilings, 271 tests).
- 2026-11-13 — M41 Running bond paver bond (2:1 dominoes) ✅: the
  stretcher (running) bond as a `LatticeTiling` data table
  (`running_bond.rs`, feature `pavers`) — rows of 2:1 dominoes offset
  by half a brick, rectangular lattice ⟨(2,0),(0,2)⟩, 2 split
  dominoes per cell (long sides split into two unit edges, 180°
  vertex figures at the split midpoints, `2.4.4`). Verified exactly
  before porting (Python spike over a bounded patch: area sum = |det|,
  edge parity, vertex figures, exact-once coverage, rigorous coset
  symmetry check); group **cmm** as expected: mirrors at every
  integer `x = k` axis and at the half-integer `y = l + 1/2` axes,
  2-folds at `(k, l+1/2)` (on the mirrors) and `(k+1/2, l)` (between
  the rows), two glide families per direction (reps `(x+1,−y)`,
  `(x+1,4−y)`, `(1−x,y+1)`, `(3−x,y+1)`), no diagonal mirrors, no
  4-folds, off-axis glides `(x+1,1−y)`, `(−x,y+1)` absent. Standard
  trio + brute-force culling cross-check + in-module exact group
  probe. TUI SVG export sanity-checked. Paver trio complete
  (44 tilings, 275 tests).
- 2026-11-13 — M42 Hexagram-and-hexagon-and-hexagon ({6/2} star-and-cross) ✅: the
   PROPOSED.md #2 entry as a one-parameter family on the hexagonal
   lattice (`hexagram.rs`, feature `hexagram`) — {6/2} six-pointed
   stars at the lattice points, tip radius T ∈ [0.05, 1/2]
   (default 1/2 = the kissing hexagram-and-hexagon tiling); the
   interstice is one 16-vertex polygon for T < 1/2 and splits into two
   regular hexagons H(C1), H(C2) per cell (area √3/8 each, touching at
   the cell center) at the kissing radius; per-cell area identity exact
   (√3·T² + √3/2 − √3·T² = √3/2); T = 1/3 (tips on the Voronoi ring)
   is the only critical value and does not change the 16-gon
   combinatorics; p6m group probe on the star layer (the interstice is
   its complement); kissing vertex figures 60.120.60.120 /
   60.60.120.120; sweep covers gapped + critical + kissing radii
   (45 tilings, 280 tests).
- 2026-11-13 — M44 2-uniform tiling (3⁶; 3².6², p6m) ✅: first entry
  of the 2-uniform arc (`kuniform-p6m` in `kuniform.rs`, feature
  `kuniform`) — the "1/3-dissected" honeycomb (Wikipedia `2-uniform
  n10`, t = 2, e = 3): the honeycomb with every third hexagon (the
  index-3 sublattice m ≡ n mod 3 of the center lattice
  span{(3/2,√3/2),(0,√3)}) cut into a six-triangle fan; exact Q(√3)
  table on the index-3 translation lattice (3,0),(3/2,3√3/2), two
  hexagons + six triangles per cell (area 9√3/2 = |det|). Verified
  exactly in the Python spike before porting (±3 patch: edge parity
  681 shared × 2 + 108 boundary, 398 vertices / 290 interior with
  figures 3⁶ (49, 1 orbit) and 3².6² (241, 6 translation orbits),
  fine irrational-offset grid exact-once, exact cell-set probes for
  R60/R120 + both mirrors); standard trio + vertex-figure + cell-set
  symmetry tests + culling list green (46 tilings, 285 tests).
- 2026-11-13 — M48 2-uniform tiling (3.6.3.6; 3².6², pmm) ✅: second
  entry of the 2-uniform arc (`kuniform-pmm` in `kuniform.rs`, same
  `kuniform` feature) — the "rows of triangles between rows of
  hexagons" tiling (Wikipedia `2-uniform n11`, t = 2, e = 3):
  flat-top hexagons on the rectangular lattice span{(2,0),(0,√3)}
  sharing full horizontal edges, gaps filled by one down-pointing
  triangle (apex (1,0)) and one up-pointing triangle (apex (1,√3))
  per cell; exact Q(√3) table, one hexagon + two triangles per cell
  (area 2√3 = |det|). Verified exactly in the Python spike before
  porting (±3 patch: edge parity 260 shared × 2 + 68 boundary,
  182 vertices / 114 interior with figures 3.6.3.6 (36, 1 orbit) and
  3².6² (78, 2 translation orbits), fine irrational-offset grid
  exact-once, exact cell-set probes for the three mirrors + two
  half-turns, 9 negative rotation probes R60/R90/R120 about
  (0,0)/(1,0)/(1,√3/2)); standard trio + vertex-figure + cell-set
  symmetry tests + culling list green (47 tilings, 290 tests).
- 2026-11-13 — M49 Pentagon type 13 (Rice) ✅: the canonical
  A = 120° instance of Rice's type-13 pentagon (d = 2a = 2e,
  B = E = 90°) as an exact-Q(√3) 8-tile data table
  (`pentagon13.rs`, feature `pentagon13`) — rectangular lattice
  T1 = (3s, 3s), T2 = (s, −s), s = (9+√3)/13, all 48 vertices on the
  (p + q√3)/26 grid; long side split into two collinear a-edges;
  2-isohedral chiral pair as seeds 0/1; group p2 (pgg with the chiral
  pair distinguished); C2 center at the prototile's d-midpoint.
  Verified exactly before porting (648-tile block: zero overlaps,
  exactly-once coverage, edge parity, 360° vertex figures, pgg/p2
  glide probe); standard trio + unit structure + chirality + C2
  invariance tests, culling cross-check (48 tilings, 297 tests).
- 2026-11-13 — M52 12-pointed girih star interlace panel (W85), p6 ✅:
  the Wichmann data18/W85 panel (Alhambra, Mexuar patio; SPA 1914 / Wade,
  Lee's Kharraqan 1067–8, Bonner's Uljaytu, Topkapı scroll) as an
  **exact-Q(√3)** line-grid data table (`girih_w85.rs`, feature
  `girih_ext`) — hexagonal lattice a1 = (283.92, 0), a2 = rot60(a1),
  strap width 9; six band families at 30°·k with a regular-vertex
  12-pointed star at every lattice point; 42 tiles per cell (star 1,
  kite 12, pentagon 6, triangle 2, rectangle 3, sheared quad 6, reflex
  ink hexagon 12), all vertices on the (p + q√3)/50 grid. Wichmann
  classifies the motif as *632 (p6m), but the drawn over/under interlace
  is **chiral**: the exact Q(√3) symmetry probe confirms rot60 at the
  stars + rot180 at the three lattice-edge midpoints + rot120 at
  (a1+a2)/3 and hold while all six mirror axes and both 30° rotations
  fail — so the drawn face-to-face tiling is **p6** (the only proper
  overgroup of p6 is p6m, ruled out). Verified exactly in the Python
  spike before porting (Fraction-Q(√3) cell areas sum to |det| = 0 error,
  150×150 exactly-once coverage, 1775/1775 side-by-side edge test; ground
  faces alone are p6m 167/167 but ink pieces never mirror-match 0/177);
  standard trio + unit structure + p6 symmetry tests + culling list
  green (49 tilings, 314 tests).
- 2026-11-13 — M53 Hankin polygons-in-contact fourfold khatam (4.8.8
  substrate), p4m ✅: the generative strapwork engine's first deliverable
  (`pic_4_8_8.rs`, feature `hankin_ext`) — Hankin polygons-in-contact at
  contact angle δ = 45° (median opening) on the truncated-square 4.8.8
  substrate. **Tiling mode** (design decision, PROPOSED #14): the
  strapwork region partition is a face-to-face periodic tiling in its own
  right, so it registers directly (M35 precedent) rather than as a render
  layer; layer mode stays the documented follow-up. At δ = 45° every ray
  runs edge-midpoint to edge-midpoint, so the walls are exactly the
  opposite-midpoint chords — the {8/2} two-square octagram (Rub el Hizb)
  inside each octagon, the four midpoint chords inside each substrate
  square — head-to-head at shared midpoints (angle census {45°, 90°,
  135°}, no T-junctions). 14 faces per square `A·Z²` cell (A = 1+√2):
  1 regular octagon (area 1+√2), 1 small square [±√2/4]² (1/2), 4 house
  pentagons (1/8+√2/4), 8 star-tip triangles (1/8), Σ = 3+2√2 = |det|
  **exactly over Q(√2)**; every vertex on the (p+q√2)/4 grid. Exact Q(√2)
  spike before porting (Fraction arithmetic: areas sum to |det| with 0
  error, 90×90 exactly-once coverage, interior-edge pairing, full
  symmetry probe set); group **p4m** verified position-aware (positive:
  rot90 about the square centre and octagon centre, rot180 about both
  edge-contact classes, mirrors y=0/x=0/y=A/2/y=±x; negative: rot90@(A/4,
  A/4), rot180@(A/4,0) and the glide all fail). Standard trio + unit
  structure + p4m symmetry + symmetry-metadata tests, culling cross-check
  green (50 tilings, 320 tests).
- 2026-11-13 — M50 Pentagon type 14 (Stein 1985) ✅: the completely
  determined type-14 prototile (2a = 2c = d = e, b = βa, A = 90°,
  2B + C = 360°, C + E = 180°) as an exact-surds 6-tile data table
  (`pentagon14.rs`, feature `pentagon14`) — coordinates in
  Q(√57, β, p, bq) with β = √((11√57−25)/8), βp = (43−√57)/16
  exact in Q(√57); oblique lattice w1 = (2pq, −(13+9√57)/16),
  w2 = (−(β+2p), −(√57−1)/2), |det| = 6 × tile area; long sides
  split into two collinear unit fine edges (7/5/6-vertex cells);
  3-isohedral classes as seeds 0/1/2; group p2 (2222), C2 center
  O = (β + p/2, q/2). Verified exactly before porting (21600-point
  exactly-once overlay over a ±5×±6 lattice window; surd
  identities to ≤2.2e-16); standard trio + unit structure +
  isohedral-class + C2 invariance tests, culling cross-check
  (51 tilings, 332 tests).
- 2026-11-13 — M54 Hankin polygons-in-contact sixfold khatam (3.6.3.6
  substrate), p6m ✅: the sixfold engine of the same strapwork generator
  (`pic_3_6_3_6.rs`, feature `hankin_ext`) — Hankin polygons-in-contact at
  contact angle **δ = 60°** on the trihexagonal 3.6.3.6 substrate, the
  hexagonal twin of M53. δ is not a free choice here: the ray from a unit
  edge's other end meets this edge's midline at depth ½·tan(90°−δ), and the
  next midpoint's ray closes onto exactly that point only at depth √3/4,
  i.e. only at δ = 60°, where the chord spans two midpoint steps. At δ = 30°
  the chords span four steps (the same lines run backwards, the triangle
  walls never arrive) and at δ = 90° the rays run through the substrate
  vertices (T-junctions). So the walls are exactly the **{6/2} hexagram** —
  `M_i → M_{i+2}` chords in each hexagon — plus the **three midsegments** in
  each triangle, head-to-head on shared midpoints (angle census {60°, 120°}
  and nothing else). Closure, proved exactly: that network *is* a
  trihexagonal tiling of edge ½, so a cell of the substrate's own lattice
  Λ = ⟨(2,0),(1,√3)⟩ (one substrate hexagon per cell) holds **12 faces in
  three seeds** — 4 regular hexagons of side ½ (the hexagram core on the
  hexagon centre plus three closing on the hexagon–hexagon contacts, area
  3√3/8), 6 hexagram tip triangles riding the six midpoints M₀…M₅ (√3/16)
  and 2 midsegment triangles in the two substrate triangles (√3/16);
  Σ = 4·(3√3/8) + 8·(√3/16) = 3√3/2 + √3/2 = **2√3 = |det Λ| exactly over
  Q(√3)**, and all 12 orbit centroids are distinct modulo Λ. Every vertex
  lands on the (p+q√3)/4 grid — in fact on x ∈ Z/4, y ∈ (√3/4)·Z — so the
  table is 12 rows of integer quadruples with no decimal anywhere. Exact
  Fraction-Q(√3) spike before porting (VERDICT: ALL GOOD): exact segment
  splitting at exact intersections, 169+288 interior faces with every
  interior edge shared exactly twice, 32 300 fine-grid probes all covered
  exactly once, corner angles only 60°/120° with all 50 core vertices
  summing to 360°, Σ areas = 2√3 as a field identity with 0 error. A second
  exact script re-checked the shipped table against the spike's face set
  both ways (972 lattice faces, no duplicates, 0 missing, 0 extra). Group
  **p6m** verified position-aware (positive: rot60 at the hexagon centre and
  at a hexagon–hexagon contact, rot120 at a substrate triangle centre,
  rot180 at a midline point, mirrors y=0, x=0, y=√3, x=2 and the 60° mirror
  through O; negative: rot90@O, rot60 at the triangle centre, rot180 at
  (3/8, √3/8) and the mirror y=√3/4 all fail). Standard trio + unit
  structure + p6m symmetry + symmetry-metadata tests, culling cross-check
  green; SVG export parse (text only, never rendered) confirms 2251 tiles in
  exactly two area classes 3√3/8 and √3/16 with 6-gon ⇔ hexagon and
  3-gon ⇔ triangle and 0 of 2816 probes off exactly-once coverage
  (52 tilings, 332 tests).
- 2026-11-13 — M56 Hankin polygons-in-contact twelvefold khatam (3.12.12
  substrate), p6m ✅: the twelvefold engine of the same strapwork generator
  (`pic_3_12_12.rs`, feature `hankin_ext`) — Hankin polygons-in-contact at
  contact angle **δ = 60°** on the truncated-hexagonal 3.12.12 substrate, the
  third member of the PIC family after M53 (fourfold) and M54 (sixfold). δ is
  *derived*, not chosen: the midpoints of a regular n-gon lie on its incircle
  360°/n apart, and a ray that leaves a midpoint at angle δ to the edge leaves
  it at angle δ to the tangent, so by the tangent-chord theorem it cuts that
  circle again after a central angle of exactly 2δ — it arrives head-on at
  another midpoint iff δ = 180°·k/n. The dodecagon allows
  {15°, 30°, 45°, 60°, 75°, 90°}, the triangle only 60°: **δ = 60° is the one
  contact angle that closes both** (δ = 90°, which the dodecagon would accept,
  drives the triangle rays along their normals through the substrate vertices
  — the M54 T-junction lesson). The walls are therefore the 12 chords
  `M_i → M_{i+4}` per dodecagon — the {12/4} star, four overlaid equilateral
  triangles, the classic twelvefold rosette — plus the three midsegments per
  triangle: 18 walls per cell, collinear through the shared midpoints and
  face-to-face (exact splitting of the 882 walls of a 49-cell patch gives
  V = 2266, E = 4410, F = 2146, Euler characteristic 2, T-junctions 0). A cell
  of the substrate's own lattice Λ = ⟨(3/2+√3, 1+√3/2),(0, 2+√3)⟩ (both
  vectors of length 2+√3, 60° apart; one dodecagon + two triangles) holds
  **45 faces in six seeds** — 1 rosette-core regular dodecagon of side ½ at O
  (3/2 + 3√3/4), 6 vertex pentagons each wrapping one 3.12.12 vertex
  (3/8 + 3√3/16), 12 band quadrilaterals (1/8 + √3/12), the 2 midsegment medial
  triangles of the substrate triangles (√3/16), 12 inner quadrilaterals
  (1/16 + √3/48) and 12 star-notch triangles (√3/48); Σ = **6 + 7√3/2 =
  |det Λ| exactly over Q(√3)**. The decomposition is the classical one: the
  midsegments quarter every substrate triangle into four √3/16 pieces — the
  medial one is a face, the three corner ones are pentagon tips — and each
  pentagon is exactly one such quarter plus two dodecagon corner pieces of
  (3+√3)/16, so each dodecagon holds the core, twelve each of seeds 2/4/5 and
  twelve half-pentagon corners = 6 + 3√3, its own area. Every vertex lands on
  the (p+q√3)/24 grid (the exact common denominator of the spike's denominator
  survey) and the corner census is 30°/60°/90°/120°/150° only
  (1176/2058/2232/1878/1176), summing to 360° at every interior vertex. Exact
  Fraction-Q(√3) spike before porting (VERDICT: ALL GOOD): interior edges
  shared exactly twice (4110 interior, 300 patch border), 2500 fine-grid probes
  all covered exactly once, Σ areas = |det| with 0 error. Group **p6m**
  verified position-aware (positive: rot60/rot120/rot180 at the dodecagon
  centre, rot120 at a substrate triangle centre, rot180 at a
  dodecagon–dodecagon midpoint, mirrors y=0, x=0 and the 30° line through O;
  negative: rot30@O, rot90@O, rot60 at the triangle centre, rot180 at the
  dodecagon–triangle midpoint, rot180 at a substrate vertex, and the mirrors
  y=√3/2 and x=1 all fail). Standard trio + unit structure + p6m symmetry +
  symmetry-metadata tests, culling cross-check green; SVG export parse (text
  only, never rendered) confirms 2289 tiles in exactly the six table area
  classes (2.79904 = 3/2+3√3/4 core … 0.03608 = √3/48 notch), vertex histogram
  {12: 49, 5: 320, 4: 1246, 3: 674} in the 1 : 6 : 24 : 14 orbit ratio, and
  all 9194 exported vertices coincident with a table vertex plus an exact
  lattice translation (worst 7e-5 — the SVG's own rounding — and 0 off).
  Deviation from the milestone brief: the 3.12.12 substrate has **no squares**
  (dodecagons and triangles only), so M53's square fills have no counterpart;
  the vertex pentagons and the medial triangles take that role.
  (53 tilings, 338 tests).
- 2026-11-13 — M57 PIC layer-mode strapwork engine ✅: the general
  polygons-in-contact engine behind M53/M54/M56, decoupled from any one
  substrate — `tess_core::strapwork::walls(tiles, δ)` (tess-core, no
  feature gate; layer mode is infrastructure) lays the wall network over
  an **arbitrary** host tiling as a pure f64 function: at every edge
  midpoint two rays enter each adjacent tile at contact angle δ to the
  edge, symmetric about the inward normal; the adjacent tile fires the
  point-reflected pair at the shared midpoint, so walls are continuous
  across edges, straight through at M. Inside a tile each ray runs to
  the boundary exit and is **split at every crossing** with the tile's
  other rays — first-crossing termination would drop the rosette-core
  edges (the chord segments strictly between two crossings of
  `pic-4-8-8`'s {8/2} and `pic-3-6-3-6`/`pic-3-12-12`'s {6/2}, {12/4}
  stars), and per PROPOSED #14 the registered PIC modules are ground
  truth. Guards: degenerate tiles (< 3 vertices or area) and zero-length
  edges emit nothing; near-parallel rays (|d₁×d₂| < 1e-9 on unit dirs)
  give no crossing — this covers the collinear strand ends, whose
  duplicate pieces dedupe on the 1e-6 endpoint grid; events within
  1e-8·scale merge, sub-eps pieces drop. Output is ordered + deduped
  through a BTreeMap: deterministic, no RNG. **Verification anchors:**
  three cross-check tests (`strapwork_layer_mode` in tess-tilings) run
  the engine on the registry substrates and compare the segment set
  against the registered PIC tiling's internal edges (edges shared by
  exactly 2 faces, endpoint-canonical 1e-6 keys): 4.8.8@45° ↔ `pic-4-8-8`
  640 walls, 3.6.3.6@60° ↔ `pic-3-6-3-6` 668, 3.12.12@60° ↔
  `pic-3-12-12` 1030 — zero missing, zero extra, worst endpoint 2e-15
  (≤ 1e-9 bar), length sums equal to 1e-12, both sets invariant under
  window growth. **Rendering:** SVG only this round —
  `export --strapwork <δ>` strokes the walls in the border color at 3×
  the tile-border width (∝ view, round caps); the flag's absence keeps
  the export byte-identical (verified by string diff), overlay `<line>`
  counts 716/1224/1488 on the three substrates vs 0 without. Five
  tess-core engine tests (median-chord census, midpoint crossing,
  no-exit/no-dangle termination, determinism, degenerate skip) + the
  three anchors. **Deferred follow-up:** the TUI/GUI live overlay
  (`App`-level wall stroke) — layer mode is CLI/SVG for now.
  (53 tilings, 346 tests).
- 2026-11-13 — M55 Pentagon type 15 (Mann/McLoud-Mann/Von Derau 2015)
  ✅: the last-discovered convex pentagon type (fixed-shape,
  150°/60°/135°/105°/90°, a = c = e, b = 2a, d = a√2/(√3−1) — the
  dossier's (a+√2)/(√3−1) was a typo, corrected) as an exact-Q(√3)
  12-tile data table (`pentagon15.rs`, feature `pentagon15`) — all
  vertices on the (p+q√3)/2 grid; 12 tiles per rectangular cell
  (four congruent 3-tile blocks); non-edge-to-edge (4 T-split edges
  per cell). Group **pgg** confirmed by an exhaustive exact
  symmetry audit (25 translations + 25 half-turns + 50 glides + 0
  mirrors in a 5×5 window): two perpendicular glide families
  (g1² = w1, g2² = w2), no mirrors, 2-fold centers on the coset
  c0 + (1/2)L, c0 = (√3, −1/2), four per cell; 3-isohedral full-group
  classes (seeds 0/1/2), six p2-subgroup orbits. Verified exactly
  before porting (20400-point exactly-once coverage, 60/60 edge
  gluing, symmetry audit, shipped-template congruence); standard trio
  + unit structure + isohedral-class + pgg-symmetry + window-census
  tests, culling cross-check green (54 tilings, 353 tests).
- 2026-11-14 — M59 Pentagon type 9 (Rice 1977) ✅: a two-parameter
  Rice family (b = c = d = e, 2A + C = D + 2E = 360°) pinned to its
  exact-Q(√3) member A = C = 120°, cos B = 1/7, cos D = 23/98,
  cos E = −11/14, a = 6, b = c = d = e = 14 (area 141√3) as an
  8-tile data table (`pentagon9.rs`, feature `pentagon9`) — all
  vertices on the (Z+Z√3)/7 grid; rectangular cell
  w1 = (−30, 6√3) ⊥ w2 = (−141/7, −235√3/7), det = 1128√3 = 8·area.
  Edge-to-edge at the pentagon level (equal-length quotient census
  a↔a/b↔c/b↔d/c↔c/d↔e/e↔e), vertex stars {A,A,C}, {D,E,E},
  {B,B,C,D}. Group **pgg** confirmed by a gauge-invariant
  automorphism audit of the exact quotient table plus exact
  geometric verification: half-turn c0 = (13, 4√3), glides
  g1 = (M_v, (167/7, −165√3/7)) (axis ∥ w2, g1² = w2) and
  g2 = (M_u, (12, −8√3)) (axis ∥ w1, g2² = −w1), no mirrors (every
  glide-class element shifts half a primitive translation along its
  axis). 2-isohedral (seeds 0/1: {T1,T4,T5,T8} / {T2,T3,T6,T7}).
  Verified exactly before porting (81×71 exactly-once coverage
  sample, complete full-edge gluing + closed vertex stars); standard
  trio + unit structure + edge-gluing census + vertex stars +
  isohedral-class + pgg-symmetry + window-census tests (counts
  61/32/16/4 cross-checked against an independent Python emulation
  of the culling), culling cross-check green (55 tilings, 362 tests).
- 2026-11-15 — M51 Shield tiling (Gähler, dodecagonal 12-fold) ✅: the
  shield hexagon + square + black/white triangle substitution with
  Gähler's R/L matching labels (4 prototiles, 8 labelled kinds;
  inflation θ = (√6+√2)/2, PF Perron θ² = 2+√3) as exact-Q(√2,√3)
  substitution code (`shield.rs`, feature `shield`); children tile
  kinked supertiles (±¼ unit-square notches: shield 6 in, square 4 in,
  black tri 3 out, white tri 2 out + 1 in), 13-tile kinked-shield seed
  (centroid √2/2+√6/3, inradius (1+√3)/2) deflated with per-step
  culling. Verified exactly in Python first: per-kind interior-disjoint
  children + closed unit-edge boundary + area law Σ = θ²·plain ± kinks;
  Perron 2+√3 with x²−4x+1 | char poly; growth 13→31→151→493→1981 and
  the published 10-tile sequence (10, 28, 112, 400, …, 294232);
  dodecagonal frame (12 edge directions, matching window a regular
  dodecagon); honest negative re-confirmed: no local 30° center, so
  12-fold is Bragg/MLD. Python↔Rust rule-table diff ≤ 4e-15 through
  depth 4. 16 shield.rs tests + standard trio + proto census
  (56 tilings, 373 tests).
- 2026-11-15 — M60 Pentagon type 11 (Kershner 1968) ✅: Kershner's
  two-parameter family (2a + c = d = e, A = 90°, 2B + C = 360°,
  C + E = 180°) pinned to the reference construction's B = 156°
  member at c = 1 — the pentagon-census arc's first bounded-precision
  instance (156° is not a surd angle): the prototile is computed at
  runtime from the closed forms r = (2 sin B − cos 2B)/(1 + 2cos 2B − 2 sin B),
  s = −2r cos B − (1 + 2r) sin 2B and shipped as 8 (mirror, anchor,
  rotation) placements (`pentagon11.rs`, feature `pentagon11`);
  a = r = 0.0946641…, b = s = 1.0568030…, d = e = 1 + 2r, closure
  identities pinned to ~1e-12.  Rectangular cell
  w1 = (−2.14330839972…, −1.39188074934…) ⊥
  w2 = (1.62698792605…, −2.50534170388…), det = 7.63429309… =
  8 × area (0.9542866…).  NON-edge-to-edge: every d-side carries one
  c-side + two a-sides (2a + c = d); refined census 1882 full + 210
  split edges (parameters c/d, (c + a)/d up to orientation), vertex
  stars {C,B,B}, {A,A,180°}, {D,D,E}, {C,E,180°} (100 interior
  vertices 24/25/25/26).  Group **pgg** by anchor-pair symmetry
  enumeration on the exact model: half-turns at c0 = (−0.37157…,
  0.76010…) + half-lattice images; glides g1 (axis ∥ w1, g1² = w1)
  and g2 (axis ∥ w2, g2² = −w2), each shifting half a primitive
  period along its axis; no mirrors; g2∘g1 = half-turn about c0.
  2-isohedral (seeds 0/1: {0,2,4,7} / {1,3,5,6}, orbits mixing
  chiralities).  Model re-verified before porting (window counts,
  vertex/edge censuses, symmetry audit — all green); standard trio +
  unit structure + refined-edge census + vertex figures +
  isohedral-class + pgg-symmetry (interior-AABB-filtered exact
  half-turn equality, glide containment with inverses and lattice
  shifts, mirror-absence probes) + window-census tests (counts
  238/213/116 cross-checked against an independent Python emulation
  of the culling), culling cross-check green (57 tilings, 371 tests).

- 2026-11-15 — M62 Pentagon type 12 (Kershner 1968) ✅: Kershner's
  two-parameter family (2a = d = c + e, A = 90°, 2B + C = 360° ⇒
  C = 360 − 2B, D = 270 − B, E = 2B − 180; convex 90° < B < 180°,
  side b the second free parameter) pinned to the B = 150° member
  at c = 1 — a surd angle, so the shipped instance closes to exact
  Q(√3): A = 90°, B = 150°, C = 60°, D = E = 120°, a = 1, b = √3,
  c = 1, d = 2, e = 1 (area 3√3/2); the prototile is runtime-
  computed from the closed forms
  a = (sinB + cos2B)/(2cos2B − 2sinB + 1),
  b = cosB − 2a·cosB − (2a − 1)·sin2B, d = 2a, e = 2a − 1, with
  the surds pinned to 1e-12 (`pentagon12.rs`, feature `pentagon12`).
  8-tile rectangular unit w1 = (−3√3/2, −9/2) ⊥ w2 = (2√3, −2),
  det = 12√3 = 8 × area; 2-isohedral (seeds 0/1: {0,3,4,7} /
  {1,2,5,6}, orbits mixing chiralities). NON-edge-to-edge: every
  d-side splits at its exact midpoint (t = 1/2) into two unit
  halves, all other sides full-side matched (b↔b, c↔c, e↔e);
  refined census over 215 tiles: 620 full + 153 split edges, no
  other T-junctions; vertex figures {90°,90°,180°} 8×,
  {60°,120°,180°} 9×, {120°,120°,120°} 8×, {60°,150°,150°} 10×
  (35 interior vertices). Group **pgg** by exact symmetry audit of
  the quotient table: perpendicular glides g1 = (M1, (0,−3)),
  g1² = w1, g2 = (M2, (−√3,1)), g2² = −w2, g2∘g1 = half-turn about
  c0 = (√3/4, 5/4); no mirrors (22 negative candidates). One
  edge-census pitfall closed: the float64 prototile differs from
  the exact surds by ~1e-15 (sin/cos at runtime), so the census
  window was re-pinned to (−7.45, 13.55) × (−7.6, 11.4) — an exact
  count with minimum boundary gap 0.0888 from any counted midpoint
  (verified in Q(√3)), robust against that float noise. 9
  tess-tilings tests + standard trio (58 tilings, 400 tests).

- 2026-11-16 — M63 Pentagon type 10 (Kershner 1968) ✅: Kershner's
  two-parameter family (a = b = c + e, A = 90°, B + E = 180° ⇒
  C = 180 − B/2, D = 90 + B/2, E = 180 − B; convex 90° < B <
  180°, e/c the second free parameter) pinned to the B = 90° member
  at c = 1: A = B = E = 90°, C = D = 135°, a = b = 2, c = e = 1,
  d = √2 (d² = c² + e²; area 7/2) — isosceles, so the two
  chiralities coincide as vertex sets. 6-tile oblique unit
  w1 = (5,−2), w2 = (8,1), det = 21 = 6 × area; 3-isohedral (seeds
  0/1/2: {0,2}, {1,3}, {4,5}). NON-edge-to-edge: both length-2 sides
  split at their exact midpoints (integer T-junctions); the c, d, e
  sides full-side matched; refined census over 164 tiles: 518 full +
  76 split edges at t = 1/2, no other T-junctions; vertex figures
  {90°,135°,135°} 71×, {90°,90°,180°} 50×,
  {90°,90°,90°,90°} 13× (134 interior vertices). Group
  **cmm** by exact symmetry audit: point group {I, −I, R1(y=x),
  R2(y=−x)} all four realised (104/104), mirror lines x+y = 3k and
  x−y = 7k, genuine glide g = T(5,−2)∘R2 with g² = (7,−7)
  = 3w1−w2 (axis x+y = 3/2, perpendicular offset (3/4,3/4), no
  pure-reflection conjugate), R90 negative (M90@(1,2) unplaced / D0
  placed). Centered rectangular lattice: L = Z(5,−2)+Z(8,1) =
  {x−8y ≡ 0 mod 21} has no orthogonal Z-basis (min orthogonal
  pair det 42), while the index-2 sublattice L' = Z(3,3)+Z(−7,7)
  (3√2 × 7√2, det 42) has centre (−2,5) ∈ L\L' → cmm,
  not pmm; registered as Oblique since w1·w2 = 38 ≠ 0. The task
  premise "p2" is corrected: the tiling has mirrors and a half-turn.
  9 tess-tilings tests (59 tilings, 409 tests).

- 2026-11-16 — M64 Pentagon type 3 (Reinhardt family 3, 1918) ✅: the
  pinned integral member (a,b,c,d,e) = (2,2,1,4,3), A = B = C =
  D = 120°, E = 60° (a = b, d = c + e, B + E = 180°), exact Q(√3),
  area 5√3 — the arc's first 2-tile unit and first chiral one-orbit
  **p2** cell (prototile + half-turn about the d-midpoint; four
  half-turn classes d/2 + Λ/2; no mirrors or glides, 144 negative
  probes). NON-edge-to-edge: only the d = 4 sides split, at their
  exact midpoints between two length-2 (a/b) partner sides. A
  complete det-15 lattice closure search (0 solutions in 1,735,315
  trials) plus the norm-form x²+3y²=120 insolubility and a parity
  lemma proved the classical three-tile 120° type-3 pinwheel admits
  NO periodic cell for this member — the discovery that resolved the
  task (earlier attempts had also been refuting cells against a wrong
  scratch polygon, voiding those negatives). Refined census: 172
  full + 46 split edges (all d-midpoints exact tiling vertices),
  vertex figures {60°,120°,180°} 46× + {120°,120°,120°} 39×.
  9 tess-tilings tests (60 tilings, 409 tests).

- 2026-11-17 — M65 Pentagon type 2 (Reinhardt family 2, 1918) ✅: the
  c = e, d = b, B + D = 180° family pinned to the exact-Q(√3) member
  a = 1 (A = B = D = 90°, C = 120°, E = 150°, b = d = 1 + √3/2,
  c = e = 1/2; area 1 + √3/2, all vertices in Q(√3)) — the arc's
  edge-to-edge variation and its second pentagon-level edge-to-edge
  (after type 9). **4-tile rectangular unit = two chiral pairs**
  (the prototile is chiral; the tiling uses both chiralities — the
  arc's first two-chiral-pair unit); 1-isohedral (seeds 0,0,0,0; the
  two glide classes identify the chiralities: single orbit
  r = (0 1)(2 3), g1 = (0 2)(1 3), g2 = (0 3)(1 2)). Rectangular
  lattice w1 = (1/2, 1+√3/2) ⊥ w2 = (−2−√3, 1), |w1|² = 2+√3,
  |w2|² = 8+4√3, det = 4 + 2√3 = 4·area. Group **pgg** by exact
  quotient-table audit: perpendicular glides g1² = w1, g2² = −w2
  (along-axis half-period shifts +1/2·w1 and −1/2·w2, so no power
  is a pure reflection), g2∘g1 = half-turn about c0 = (1+√3/2, 0)
  — the prototile's B vertex, not a lattice point; all four
  c0 + Λ/2 half-turn classes realised (×9 lattice shifts); no
  mirrors (22 negative probes). Colouring the two chiralities drops
  the group to **p2** (the classical reference's note).
  EDGE-TO-EDGE: refined census over the 276-tile window: 1182 full
  edges, 0 splits (min midpoint boundary margin 0.00144). Vertex
  figures {90°,120°,150°} 237× + {90°,90°,90°,90°} 118× (355
  interior vertices, star-to-boundary margin 0.067). Window census
  115/165/272/281/17 over five fixed windows, cross-checked against
  the independent Python culling emulation. 9 tess-tilings tests
  (61 tilings, 465 tests).

- 2026-11-17 — M72 Pentagon type 7 (Kershner 1968) ✅: the
  b = c = d = e, B + 2E = 2C + D = 360° family pinned to the
  published E = 106° member (Jaap Scherphuis Tiling Viewer N5-07;
  the applet slider defaults to 110°): A ≈ 58.86°, B = 148°,
  C ≈ 132.86°, D ≈ 94.27°, a ≈ 1.0357942, b = c = d = e = 1/2,
  tile area 0.529540774017982. The instance is not surd-pinnable
  (transcendental closure in E), so the prototile is computed at
  runtime: C the unique root in (120°, 180°) of
  F(t) = sin(E−2t) − sin(t+E) − sin(E−t) − sin(E) (bisection to
  1e-3, then ≤ 200 Newton steps), A = C − B/2. **8-tile rectangular
  unit, four direct + four mirror, 2-isohedral** (seeds
  [0,1,1,0,0,1,1,0]; full-group orbits {0,3,4,7}/{1,2,5,6}; cell
  permutations ht = (0 4)(1 5)(2 6)(3 7), g1 = (0 3)(1 2)(4 7)(5
  6), g2 = (0 7)(1 6)(2 5)(3 4)). Lattice computed from the
  construction, not hardcoded: w1 = cell2.p3 − cell0.p0 =
  (1.4422756957517922, 1.02096015812545), w2 = −(cell5.p3 −
  cell3.p1) = (−1.3851382485043073, 1.9567376994827812);
  rectangular, |det| = 4.236326192143856 = 8 × area (the raw
  construction basis had negative det, so w2 ships negated). Group
  **pgg** by exact audit: perpendicular glides g1² = w1, g2² = −w2
  (half-shifts +|w1|/2 and −|w2|/2, so no power of a glide is a
  reflection), g2∘g1 = half-turn about c0 = (1/4, 0); all four
  c0 + Λ/2 half-turn classes verified at ×9 lattice shifts; 22
  negative mirror probes + 2 quarter-turn probes. **EDGE-TO-EDGE**:
  907-tile census 3770 full / 0 split edges; torus 20 edge orbits,
  side pairs a-a:4 b-b:2 b-e:4 c-d:4 c-e:4 d-d:2, 12 vertex orbits
  (eight 3s, four 4s). Vertex stars 816 = 271 × {106°,106°,148°} +
  266 × {94°,133°,133°} + 279 × {59°,59°,94°,148°}. Window census
  398/369/193/1149 at four fixed windows; 1922-tile big patch for
  tile-image membership. Closes the M58 deferral (the M58 bounded
  negative was a grid-pinning artifact plus two search-phase
  accounting bugs — the published instance is off-grid, so the grid
  search could never have found it). 11 tess-tilings tests (62
  tilings, 476 tests).
- 2026-11-17 — M75 taxonomy metadata fixes (errata) ✅: attributions in
  the earlier entries corrected. M60/M62 labelled types 11/12 "Kershner
  1968" and M63 labelled type 10 "Kershner 1968" — Kershner (1968) found
  types 6–8 only; type 10 was found by James (1975) and types 9, 11, 12,
  13 by Marjorie Rice (1976–77). The card names/descriptions
  (pentagon10/11/12/13.rs), the tables above, and the census narrative are
  corrected accordingly; the dated changelog entries above (M60/M62/M63)
  are retained as historical record. Also: the seven quasiperiodic card
  descriptions now lead "Quasiperiodic" (matching the tab label) instead
  of "Aperiodic"; chair, sphinx and P-pentomino moved from Aperiodic to
  Nonperiodic (each prototile also admits a periodic tiling — 2 sphinxes
  → 2×3 parallelogram, 2 L-trominoes → 2×3, 2 P-pentominoes → 2×5; the
  category.rs rule); the turtle card now states the shipped tiling is the
  chiral hats-in-turtles variant (homochiral, arXiv:2305.17743), as
  distinct from the plain turtle tiling (arXiv:2403.01911), which mixes
  reflected copies; the two girih star-cross cards now self-identify in
  title (periodic vs quasiperiodic). No registry or geometry changes:
  Aperiodic 7→4, Nonperiodic 1→4, 62 tilings, no new tests.
- 2026-11-17 — M76 gallery taxonomy redesign ✅: (1) new
  `LatticeKind::CenteredRectangular` (fifth lattice kind) + legality
  test pinning declared (group, lattice kind) against the 17-group
  table with basis-vector-only lattice measurement (hexagonal →
  orthogonal → centered-rectangular probes, tol 1e-6); re-declares
  pentagon-10 (3,3)/(−2,5), running-bond (2,0)/(1,1) + 1-domino cell
  (√2-degenerate-square exception), girih-shesh-band (p2, centered),
  girih-star-cross (pmm → cmm, centered, (77,45)/(0,90) basis kept —
  a primitive cell of the centered lattice), elongated-triangular,
  prismatic-pentagonal → centered, herringbone basis normalized to
  (2,2)/(1,−1); (2) `Tiling::secondary_categories()` multi-tab
  membership — triangle/square/hexagon also under Laves, nine tilings
  under the new Wallpaper group-catalog tab (9 of 17 groups; shared
  gap note names the 8 absent: p1, pm, pg, cm, pmg, p3, p3m1, p31m);
  the 17th group is pmg, not cmc (Cmc is a 3D space group — the
  misnamed enum variant renamed Cmc → Pmg); (3) `cairo-collinear`
  merged into `cairo-pentagonal` ("Cairo Pentagonal (V3.3.4.3.4)" +
  collinear-variant sentence) — 62 → 61 tilings; (4) browse gallery
  restructured to ten tabs (Uniform 11, Two-Uniform 2, Laves 11,
  Wallpaper 9, Pentagon Types 10, Islamic 9, Arrangements 5,
  Quasiperiodic 8, Aperiodic 4, Nonperiodic 4; 73 memberships),
  pinned in both UIs with word-boundary 2-line card titles, number
  keys 1–9/0, `section_key(tab_category, card)`, and the headless
  no-clipping geometry test at three window sizes (mutation-checked).
- 2026-11-17 — M77 Pentagon type 8 (Kershner 1968) ✅: the
  b = c = d = e, 2B + C = D + 2E = 360° family pinned to the exact
  Q(√3) member B = C = 120°: tan A = 3√3 (A ≈ 79.11°),
  cos D = 1/7 (D ≈ 81.79°), tan E = −√3/2 (E ≈ 139.11°),
  A = E − 60°, a = 6√7, b = c = d = e = 14, tile area 189√3.
  **8-tile rectangular unit, four direct + four mirror,
  2-isohedral** (seeds [0,1,1,0,0,1,1,0]; full-group orbits
  {0,3,4,7}/{1,2,5,6}, each orbit mixing both chiralities; cell
  permutations ht = [3,2,1,0,7,6,5,4], g1 = [4,5,6,7,0,1,2,3],
  g2 = [7,6,5,4,3,2,1,0]). Lattice w1 = (36, 24√3),
  w2 = (−36, 18√3), exactly perpendicular, |det| = 1512√3 =
  8 × area. Group **pgg** by exact audit: perpendicular glides
  g1² = w1, g2² = −w2 (axis shifts +|w1|/2 and −|w2|/2 exactly;
  perpendicular parts (−4, 2√3) and (39, 26√3) nonzero — no power
  of a glide is a reflection); g1 maps T1 exactly onto T5, g2 maps
  T1 exactly onto T8; half-turn centre c0 = (−1/2, 25√3/2)
  (lattice coords (7/24, 11/36)); 22 negative mirror probes +
  2 quarter-turn probes. **EDGE-TO-EDGE**: 79-tile census
  395 full / 0 split edges, 290 interior directed edges each
  paired with its reverse, 148 vertices, no T-junctions; torus
  20 edge orbits, side pairs a-a:4 b-c:4 b-d:4 c-c:2 d-e:4 e-e:2
  (all reverse-glued), 12 vertex orbits (eight 3s, four 4s).
  Vertex stars 91 = 30 × {A,A,C,D} + 36 × {B,B,C} + 25 × {D,E,E},
  every star 360°. Window census 79/42/20/5 at four fixed
  windows. The exact-Q(√3) member of the oldest Kershner family
  lands the second Kershner after type 7. 11 tess-tilings tests
  (62 tilings, 485 tests).
- 2026-11-17 — M74 Pentagon type 6 (Kershner 1968) ✅: the
  a = d = e, b = c, A = 2C, C + E = 180° family pinned to its
  unique 30°-grid member (A = B = D = E = 120°, C = 60°,
  a = d = e = 1, b = c = 2, tile area 7√3/4; exact Q(√3) pin
  (0,0), (1,0), (2,√3), (0,√3), (−1/2,√3/2)). **4-tile oblique
  unit, 2-isohedral** (seeds [0,0,1,1]; full-group orbits
  {T0,T1}/{T2,T3}; half-turns permute cells 0 ↔ 1, 2 ↔ 3).
  Lattice w1 = (1, 2√3), w2 = (−3, √3), |det| = 7√3 = 4 × area
  (|w1|² = 13, |w2|² = 12, w1·w2 = 3). Group **p2** by structure +
  complete mirror search: half-turns one coset c0 + Λ/2 with
  c0 = (1/2, 0); 22-ray enumeration 0 genuine, the six
  edge-direction mirror candidates and R60/R90/R120 all fail to
  normalize Λ (a block-image check alone admits four spurious
  subset maps, so the normalizer condition is load-bearing).
  **EDGE-TO-EDGE**: all 20 stored sides reverse-glued exactly once
  (involution with λ′ = −λ; 4 in-unit pairs + 6 pairs across
  ±w1, ±w2, ±(w1−w2)); side pairs a-a:1 a-d:2 b-b:1 b-c:2 c-c:1
  d-e:2 e-e:1; 20 directed sides → 18 torus classes, one
  double-covered arc (2,√3)→(0,√3) ≡ (3,0). 787-tile census:
  3935 directed full edges all unique, 3424 interior directed
  edges each paired, 1286 vertices, 1022 interior; vertex stars
  1022 = 340 × {60°,60°,120°,120°} + 682 × {120°,120°,120°} (torus
  6 orbits, sizes 3,3,3,3,4,4). Window census 3268/864/112/20 at
  four fixed windows. Achiral prototile, congruent to the
  floret-pentagonal tile — one pentagon, two tilings (p2 2-iso vs
  the floret's p6 1-iso). 12 tess-tilings tests (63 tilings,
  497 tests).
- 2026-11-17 — M78 Stepped hexominoes (p1) ✅: the asymmetric
  2-step staircase hexomino (unit squares (0,0),(0,1),(1,1),(1,2),
  (2,1),(2,2)) tiled by its own translation lattice Λ = ⟨(3,1),
  (0,2)⟩ — det 6 = area, 1 tile per cell, 1-isohedral,
  edge-to-edge under the collinear-vertex convention (180° at the
  four interior corners) — the catalog's first **p1** realizer
  (10 of the 17 groups now represented). Bravais kind
  **centered-rectangular**, declared on the *primitive* cell (same
  convention as girih-star-cross): the centered cell
  ⟨(0,2),(−6,0)⟩ is a 6×2 rectangle (area 12 = 2·det) whose center
  (−3,1) = −w1 + w2 is a lattice point. The early "oblique" guess
  was wrong — `measured_kind`'s stage-3 probe (|u×v| = 2|det|,
  u ⊥ v, (u+v)/2 ∈ L) returns CenteredRectangular and the legality
  test pins the declaration; the Python `bravais_kind` used during
  search had the centered test inverted (it asked for |u×v| =
  |det|/2 instead of 2|det| — impossible for u, v ∈ L) and so
  mislabeled the winners as oblique. Group **p1** by exact probe:
  the normalizer of Λ is {I, R180, Mx, My} and the asymmetric
  staircase shape-breaks all three non-identity members (R180/Mx/My
  map the hexomino onto a different shape — exact vertex-set
  test), R90/R270/Md/Ma do not normalize Λ, all seven coset
  candidates False, and an independent 12-tile patch carries no
  non-identity symmetry. Structural note: the columns x ≡ 2 (mod 3)
  are complete vertical tile-boundary lines (the tiling decomposes
  into width-3 bands) — (3,0) ∉ Λ, so no two bands are congruent
  and p1 is unaffected. The brief's det-3 L-triomino candidate is
  flawed at the partition level: the three candidate anchor values
  k, k−1, k+2 ≡ k, k−1, k−1 (mod 3) hit only two residue classes —
  k=1 cells double-covered, k=2 cells uncovered (verified:
  coverage census {0: 192, 1: 192, 2: 192} over [−12,12)²); the
  complete det-3/6/9/12/18 triomino sweeps (det-3: 4 lattices × 5
  orientations, none e2e-p1 — the only e2e det-3 triomino tiling is
  straight-I on (3,0),(0,1), which is p2mm) and the det-5
  pentomino sweep (0 p1) leave this area-6 staircase as the minimal
  single-orbit p1 — found in the full area 4–8 hexomino search
  (72 p1 winners = 2 essentially distinct tilings × 4 normalizer
  variants; the shipped one is winner 2, its T-B sibling sits on
  (1,3),(0,6)). 4 tess-tilings tests (standard trio + exact p1
  probe). Also fixed the stale Gallery-taxonomy block, which
  pre-dated M74/M77/M78 (9 Wallpaper / 10 Pentagon Types / 73
  memberships / 61 tilings) — updated to the at-commit census
  (10 / 12 / 76 / 64). 64 tilings, 501 tests at the commit.
- 2026-11-17 — M79 Trapezoid courses (pm) ✅: two courses of
  trapezoids per 2×1 cell on the rectangular lattice
  Λ = ⟨(2,0),(0,1)⟩ (det 2 = area) — four tiles, two incongruent
  trapezoid classes (areas 6/10 and 4/10, slant slope ±1/5,
  intercept 3/10) each with its mirror in x = 1 — the catalog's
  first **pm** realizer (11 of the 17 groups now represented).
  Group pm by exact probe: the mirror lines are exactly the
  vertical lines x = k (x = 1 pairs P ↔ mP, P' ↔ mP' within one
  cell); no horizontal mirror or half-turn — the y = 1/2 + n
  centers are area-impossible (6/10 → 4/10 course) and the
  y = 1 + n centers map a trapezoid to a slant-reversed copy that
  is not a tile — the incongruent prototile classes (c = 3/10 ≠
  (1 − m)/2 = 2/5 with slope m = 1/5) are the structural killer,
  which is what keeps this out of pmm. Edge-to-edge (every edge
  paired exactly twice, no T-junctions, W = 2/3/5); vertex stars
  {78.6901° × 2, 101.3099° × 2} and {90° × 4}, all summing to
  360°. 4 tess-tilings tests (standard trio + exact pm probe,
  15 positive / 53 negative candidates mirroring m79_verify.py).
  Census: 64 → 65 tilings, 76 → 77 memberships, Wallpaper tab
  10 → 11, gap table 7 → 6 (pm drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names six
  groups). 65 tilings, 505 tests at the commit.
- 2026-11-17 — M80 Glide hexagon strips (pg) ✅: two horizontal
  hexagon strips per 1×2 cell on the rectangular lattice
  Λ = ⟨(1,0),(0,2)⟩ (det 2 = area) — four tiles, two shape classes
  (fat, convex, area 29/40 and waist, 2 reflex vertices, area 11/40;
  A ≅ T and B ≅ U chiral twins, all four sharing the squared-edge
  multiset {1/4, 1/4, 1/5, 2/5, 5/16, 5/16}) — strip 1 the glide
  image of strip 0 under g(x,y) = (x+1/2, −y), g² = (1,0) — the
  catalog's first **pg** realizer (12 of the 17 groups now
  represented). Group pg by exact probe: the only non-translation
  symmetries are horizontal glides of one family (glide 1/2) on two
  parallel orbits, y ∈ 2ℤ and y = 1+2ℤ (Φ = T_{(−1,2)}∘g = g∘(−1,−2)
  is the y = 1 glide, Φ² = (−1,0)); no horizontal mirror or other
  glide (the half-glide s ≡ 1/2, 2c ≡ 1 is the only survivor of the
  finger-tip case split and is killed by the elbow (−1/4,1/2) ↦
  (1/4,1/2) not being a vertex), no vertical mirrors (the
  half-unit edge pattern on y ∈ ℤ forces 2c ∈ (1/2)ℤ while the
  finger tip forces 2c ≡ 7/5 (mod 1)), no half-turns (both center
  classes b ≡ 0 and b ≡ 1/2 (mod 1) force 2a ≡ 9/10 (mod 1) from
  the finger tip landing on level 3/5, vertices only at x ≡ 1/5 + ℤ,
  against 2a ∈ (1/2)ℤ), diagonal and 90°/270°/120°/240° parts
  do not normalize Λ. Edge-to-edge (396-tile window census: 352
  interior edges each paired twice, 868 vertices, no T-junctions,
  clipped coverage 72 = 72); five edge directions mod 180° (0°,
  arctan 2, arctan 3, 180°−arctan 2, 180°−arctan 3), no verticals;
  265 interior vertex figures all sum to 360°. 4 tess-tilings tests
  (standard trio + exact pg probe, mirroring m80_verify.py: 74
  positive / 62 exact-coset negative + 6 non-normalizing parts).
  Census: 65 → 66 tilings, 77 → 78 memberships, Wallpaper tab
  11 → 12, gap table 6 → 5 (pg drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names five
  groups). 66 tilings, 509 tests at the commit.
- 2026-11-17 — M81 Shifted trapezoid courses (pmg) ✅: the §29
  (M79) trapezoid-course row stacked in rows of height 1 — row 0
  (y ∈ [0,1]) is the M79 pm row, row 1 (y ∈ [1,2]) its mirror
  F(x,y) = (x, 2−y) shifted by (1,0) — eight tiles per 2×2 cell on
  the rectangular lattice Λ = ⟨(2,0),(0,2)⟩ (det 4 = area), two
  congruence classes (P-class {P,mP,R0,R2} doubled area 120,
  squared edges {25,49,100,104}; P'-class {P',mP',R1,R3} doubled
  area 80, squared edges {9,25,100,104}) — the catalog's first
  **pmg** realizer (13 of the 17 groups now represented). Group
  pmg by exact 128-coset probe: exactly 4 positive cosets — the
  identity lattice, vertical mirrors x = k (x = 1 pairs P ↔ mP,
  P' ↔ mP' with no translate), the horizontal glide family
  g(x,y) = (x+1, −y) on two Λ-orbits (y ∈ 2ℤ and y = 1+2ℤ; glide
  1, g² = (2,0) ∈ Λ; the y = 2 glide maps row 0 → row 1 exactly),
  and half-turns about every center (m+1/2, n) for all m,n ∈ ℤ
  (two Λ-orbits, even-y and odd-y, exchanged by mirror x = 1); no
  horizontal mirrors (F(P) = R0+(−1,0) is half a period off Λ —
  what keeps it pmg and not pmm), and the rot90/rot270/diag/anti
  diagonal parts all fail to normalize Λ (square-metric lattice),
  so no p4/p4m/p4g/cmm upgrade. Edge-to-edge (window [−4,4]²: 188
  interior edges each paired exactly twice, no T-junctions among
  448 vertices, clipped coverage 6400 = 6400, no overlaps among
  180 clipped tiles; slants at the 0.3/0.5 and 1.5/1.7 levels pair
  within rows, flat-flat seams at y ∈ ℤ pair row 1's bottoms with
  row 0's tops across the cell boundary). Vertex stars {78.6901°
  × 2, 101.3099° × 2} (56 slant-endpoint vertices, 4 orbits mod 2)
  and {90° × 4} (49 seam vertices), all 105 interior figures
  summing to 360°. 4 tess-tilings tests (standard trio + exact pmg
  probe mirroring m81_verify.py: 128 coset checks, 4 positive /
  124 negative). Census: 66 → 67 tilings, 78 → 79 memberships,
  Wallpaper tab 12 → 13, gap table 5 → 4 (pmg drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names four
  groups). 67 tilings, 513 tests at the commit.
- 2026-11-17 — M82 Wavy courses (cm) ✅: zigzag courses of height 4/3
  between phase-shifted period-2 waves (slopes ±1/3, peaks 1/3 above
  the valleys; Z(t−1) + 1 = 4/3 − Z(t) stacks the courses exactly),
  each column-course quadrilateral cut by a diagonal seam alternating
  slope ±1 with column-course parity (the alternation is what makes
  the vertical mirrors symmetries — the M82 brief's original
  all-slope-+1 seam construction had no mirror at all and was
  re-derived before landing) — 4 tiles per primitive cell of
  Λ = ⟨(1,1),(2,0)⟩ (det 2 = the x+y-even lattice of ℤ², also
  square-metric — the declared centered-rectangular kind is admitted
  by the degenerate-realization clause), two incongruent congruence
  classes (C1 = {T_low, T_low'} ×3 doubled area 6, squared edges
  {4,10,18} ×9; C2 = {T_high, T_high'} doubled area 12 ×3,
  {10,16,18} ×9 — class mixing impossible by area). The catalog's
  first **cm** realizer (14 of the 17 groups now represented). Group
  cm by exact 144-coset probe: exactly two positive cosets — the
  identity lattice and the single mirror/glide coset (vertical mirrors
  x = integer, all of them, together with the vertical glides
  (2j+1−x, y+1) on the half-integer axes, glide (0,1), g² = (0,2) ∈ Λ
  — (1,1) ∈ Λ puts the glide and mirror representatives in one
  coset); no half-turns, no horizontal mirrors or glides, no
  rot90/270 or diagonal/anti-diagonal parts (edge directions ±1 and
  ±1/3 close under s ↦ −s but not s ↦ 1/s), and the translation
  subgroup is exactly Λ. Edge-to-edge (window [−4,4]²: 124 interior
  edges each paired exactly twice, no T-junctions among 121
  vertices, clipped coverage 576 = 576, no overlaps among 200 clipped
  tiles, 0 gaps on a 48×48 fine grid). Vertex stars {45° × 4,
  arctan(1/2) × 2, arctan(2) × 2} (25 eight-tile stars, integer-y
  vertices) and {90° ± arctan(1/3), each × 2} (28 four-tile stars,
  third-y vertices), all 53 interior figures summing to 360°. 4
  tess-tilings tests (standard trio + exact cm probe mirroring
  m82_verify.py: 144 coset checks, 2 positive / 142 negative).
  Census: 67 → 68 tilings, 79 → 80 memberships, Wallpaper tab
  13 → 14, gap table 4 → 3 (cm drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names three
  groups). 68 tilings, 517 tests at the commit.
- 2026-11-18 — M83 Chiral-cut honeycomb (p3) ✅: a chiral 3-armed Y
  carved into a side-2 regular hexagon from the alternating
  vertices V0, V2, V4 — each arm V_i → W_i stops at
  W_i = mid(V_i, O) + delta (delta = (−1/8, −1/10), rotated 120°
  with each arm) and the inner seams W_i → O close the Y — 3
  congruent hexagonal tiles per hexagonal primitive cell
  Λ = ⟨(2√3,0),(√3,3)⟩ (det 6√3 = 3 × area 2√3), one chiral
  congruence class (tile1 = R120(tile0), tile2 = R240(tile0)
  exactly), construction transcribed from the HX-STUDY handoff
  `hx_p3_cell.json` (PROPOSED §21) via the scratch emitter (no
  hand-typed coords). The catalog's first **p3** realizer (15 of
  the 17 groups now represented). Group p3 by exact ×320-integer
  probe: the only positive cosets of the 11 D6 linear parts are
  the zero coset for R120 and R240 (candidate census 27/18/18/
  27/18 and 30 × 6), rot60/180/300 and all six reflection
  families negative, 25/25 lattice translations + 0/6
  off-lattice, and the rot120 centres form exactly three orbits
  c(i,j) = (√3·i, i+2j) (reps (0,0), (√3,1), (2√3,2);
  c − R120·c ∈ Λ). Edge-to-edge (450 interior edge pairs, 0
  unpaired, 0 T-junctions; clipped coverage 4096 = 4096, 0
  overlaps, 0 gaps). Vertex stars: 170 figures (25 hexagon
  centres + 35 odd corners {120° × 3} × 60, even corners
  {≈58.8079° × 3, ≈61.1921° × 3} × 35, arm tips {≈177.1677°,
  ≈182.8323°} × 75), all summing to 360°. 4 tess-tilings tests
  (standard trio + exact p3 probe mirroring m83_verify.py: the
  11-part candidate census, R120/R240 positive in the zero coset
  only, 25/25 translations, 0/6 off-lattice, the three centre
  orbits, the structural R120/R240 tile cycling, and the cell
  arithmetic). Census: 68 → 69 tilings, 80 → 81 memberships,
  Wallpaper tab 14 → 15, gap table 3 → 2 (p3 drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names two
  groups). 69 tilings, 521 tests at the commit.
- 2026-11-18 — M84 Split-triangle grid (p31m) ✅: a side-2 triangular
  grid in which every small equilateral triangle is split by its
  orbit triangle (a generic Q(√3) point P0 near a vertex, rotated
  120° about the triangle's centroid to P1, P2) into an inner
  equilateral triangle + 3 corner quads; the cell's down-triangle
  takes the mirror image of the same construction — 8 tiles per
  hexagonal primitive cell Λ = ⟨(2,0),(1,√3)⟩ (det 2√3 = 2 × area
  √3), two congruence classes (inner triangles achiral seed 0,
  corner quads chiral seed 1), construction transcribed from the
  HX-STUDY handoff `hx_p31m_cell.json` (PROPOSED §21) via the
  scratch emitter (no hand-typed coords). The catalog's first
  **p31m** realizer (16 of the 17 groups now represented). Group
  p31m by exact ×240-integer probe: the only positive cosets of the
  11 D6 linear parts are the zero cosets of rot120, rot240, refl0,
  refl60, refl120 (candidate census 43 × 5 / 28 × 6), rot60/180/
  300 and the 30°/90°/150° reflection families negative, 25/25
  lattice translations + 0/5 off-lattice, the rot120 centres form
  exactly three orbits c(i,j) ×240 = (240i, 0, 0, 80(i+2j)) (reps
  (0,0), (1,√3/3), (2,2√3/3); c − R120·c ∈ Λ), and the on-mirror
  incidence separates p31m from p3m1 (grid-vertex orbit on mirrors,
  both centroid orbits off — [true,false,false]). Edge-to-edge (750
  interior edge pairs, 0 unpaired, 0 T-junctions; clipped coverage
  4096 = 4096, 0 overlaps, 0 gaps). Vertex stars: 186 figures (grid-
  vertex stars ≈18.9442°×6 + ≈41.0558°×6, inner-triangle-vertex
  stars 60°, ≈126.0665°, ≈173.9335°), all summing to 360°. 4
  tess-tilings tests (standard trio + exact p31m probe mirroring
  m84_verify.py: the 11-part candidate census, five positive parts
  positive in the zero coset only, 25/25 translations, 0/5
  off-lattice, the three centre orbits + incidence, and the cell
  arithmetic). Census: 69 → 70 tilings, 81 → 82 memberships,
  Wallpaper tab 15 → 16, gap table 2 → 1 (p31m drops out of
  `WALLPAPER_GROUP_GAPS`; the shared gap note now names one group,
  p3m1). 70 tilings, 525 tests at the commit.
 - 2026-11-18 — M85 Alcove-cut grid (p3m1) ✅: a side-2 triangular
  grid on the index-3 sublattice Λ = ⟨(3,−√3),(3,√3)⟩ (det 6√3) in
  which every grid triangle is cut from its alcove point — the orbit
  of the generic Q(√3) junction P0 = (8/7, 4√3/9) under the
  edge-line reflections of the up-triangle (six alcove points per
  cell) — to its three vertices: 18 tiles per hexagonal primitive
  cell, three congruence classes (six tiles each — the three piece
  shapes, each realized in up- and down-triangle orientations; each
  class mirror-closed, achiral as a set), construction transcribed
  from the HX-STUDY handoff `hx_p3m1_cell.json` (PROPOSED §21) via
  the scratch emitter (no hand-typed coords). The catalog's first
  **p3m1** realizer (all 17 of the 17 groups now represented). Group
  p3m1 by exact ×126-integer probe: the only positive cosets of the
  11 D6 linear parts are the zero cosets of rot120, rot240, refl0,
  refl60, refl120 (candidate census 69 × 5 / 42 × 6), rot60/180/
  300 and the 30°/90°/150° reflection families negative, 25/25
  lattice translations + 0/5 off-lattice, the rot120 centres form
  exactly three orbits c(i,j) ×126 = (126(2i+j), 0, 0, 126j) (reps
  (0,0), (2,0), (4,0); c − R120·c ∈ Λ), and the on-mirror incidence
  is the *333 fingerprint that separates p3m1 from p31m (all three
  centre orbits on mirrors — [true,true,true], versus M84's
  [true,false,false]). Edge-to-edge (1350 interior edge pairs, 0
  unpaired, 0 T-junctions; clipped coverage 4096 = 4096, 0
  overlaps, 0 gaps). Vertex stars: 245 figures (alcove junctions
  ≈104.110°, ≈115.519°, ≈140.372°; grid-vertex stars one type per
  centre orbit: ≈26.037°×6+≈33.963°×6, ≈18.073°×6+≈41.927°×6,
  ≈21.555°×6+≈38.444°×6), all summing to 360°. 4 tess-tilings tests
  (standard trio + exact p3m1 probe mirroring m85_emit.py: the
  11-part candidate census, five positive parts positive in the zero
  coset only, 25/25 translations, 0/5 off-lattice, the three centre
  orbits + incidence [T,T,T], and the cell arithmetic). Census:
  70 → 71 tilings, 82 → 83 memberships, Wallpaper tab 16 → 17, gap
  table 1 → 0 (`WALLPAPER_GROUP_GAPS` is now empty; the shared note
  reports the completed catalog). 71 tilings, 529 tests at the
  commit.
- 2026-11-18 — M86 Taylor–Socolar striped hexagons ✅: aperiodic
  decorated-hexagon monotile, the paper's forced 529-hexagon patch
  (arXiv:1008.3103 Fig. 18) as a verbatim state table, each hexagon
  partitioned into 13 convex pieces preserving the edge-midpoint
  handoff exactly (handoff battery R1 0/2992, R2 0/2816, R3 0/2904
  re-derived in tests); no-period probe over 2790 translations to
  hex-radius 30 finds no period; 4 tess-tilings tests (72 tilings,
  538 tests at the commit). (Changelog entry added belatedly with
  the M87 batch — the M86 commit updated §36 but not this list.
  **Decoration superseded** by the 2026-11-19 M86-fix entry below: the
  13-piece stripe/corner-band drawing is gone, the state table is not.)
- 2026-11-18 — M87 2-uniform (3⁶; 3².4.3.4, p6m) ✅: first of the
  three-entry p6m batch of the closed 2-uniform list (`kuniform-n18`
  in `kuniform.rs`, feature `kuniform`) — squares + two triangle
  orbits, the 3⁶ vertices as the lattice origin (a genuine 6-fold
  center); 60° hexagonal basis |b1| = |b2| = 1+√3, |det| = 3+2√3
  (left-handed basis, handled by the generator); 11 tiles per cell
  (3 squares seed 0, 6 triangles seed 1, 2 triangles seed 2), area
  3+2√3 = |det| exact in Q(√3). Python-first verification (±3×±3 =
  49-cell window): edge-to-edge 834 interior pairs / 0 unpaired / 0
  T-junctions, vertex stars 333333 (36 vertices, 1 orbit) + 33434
  (260, 6 orbits), 19600-point grid 9800 exactly-once / 336
  on-boundary / max count 2, R60..R300 invariance 5/5 (group
  determination p6m *632 — an earlier probe's false R60 failure was
  a 30°-vs-60° bug in the probe, not the tiling). 4 tess-tilings
  tests (standard trio + two-orbit vertex-figure test pinning the
  battery's counts and orbit representatives). Census: 72 → 73
  tilings, 84 → 85 memberships, 538 → 542 tests (commit pending the
  coordinator).
- 2026-11-18 — M88 2-uniform (3.4.6.4; 3².4.3.4, p6m) ✅: second
  entry of the p6m batch (`kuniform-n9`) — hexagons ringed by six
  squares with triangle fills; origin a hexagon face center
  (genuine 6-fold rotation center, not a vertex); 60° hexagonal
  basis |b1| = |b2| = 2+√3, |det| = 6+7√3/2 (left-handed); 15 tiles
  per cell (1 hexagon seed 0, 6 squares seed 1, 6 triangles seed 2,
  2 triangles seed 3); 3-fold centers at the golden-triangle
  centroids, 2-fold centers at the triangle–triangle edge
  midpoints. Battery: edge-to-edge 1255/0/0, stars 33434 (234, 6
  orbits) + 3464 (287, 6 orbits), 25600-point grid 14256
  exactly-once / 144 on-boundary / max 2, p6m group determination
  (R60..R300 + six mirrors, 0 color changes). 4 tess-tilings
  tests. Census: 73 → 74 tilings, 85 → 86 memberships, 542 → 546
  tests (landed on main).
- 2026-11-18 — M89 2-uniform (3.4.6.4; 3³.4², p6m) ✅: third entry
  of the p6m batch (`kuniform-n8`) — the second p6m form of
  3.4.6.4 (one square–square edge per cell; 2-folds at the
  square–square edge midpoints, cf. M88's triangle–triangle); same
  basis class as M88 (|b1| = |b2| = 2+√3, |det| = 6+7√3/2,
  left-handed), 15 tiles per cell, origin a hexagon center.
  Battery: edge-to-edge 1261/0/0, stars 33344 (260, 6 orbits) +
  3464 (267, 6 orbits), 25600-point grid 14256 exactly-once / 168
  on-boundary / max 2, p6m group determination. 4 tess-tilings
  tests. Census: 74 → 75 tilings, 86 → 87 memberships, 546 → 550
  tests (landed on main). All three batch entries
  leave the full bar green: cargo check + clippy (both target
  sets) with zero warnings, cargo test --workspace 550/550.
- 2026-11-19 — M90 2-uniform (3.4.6.4; 3.4².6, p6m) ✅: fourth
  entry of the p6m batch (`kuniform-n5`) — hexagons ringed by
  squares, two square orbits + one triangle orbit (t = 5, e = 5);
  18 tiles per cell (3 hex, 9 sq, 6 tri); origin a hexagon center,
  the 6-fold center c the cell's minority-hexagon center (not O);
  60° hexagonal basis |b1| = |b2| = 3+√3, |det| = 9+6√3 — the
  batch's first right-handed basis. Battery: edge-to-edge
  1681/0/0, stars 3446 (266) + 3464 (267) + 3644 (267 — the chiral
  split of the 3.4².6 orbit), 25600-point grid 18492 exactly-once
  / 0 on-boundary / max 1, p6m group determination. 4 tess-tilings
  tests. Census: 75 → 76 tilings, 87 → 88 memberships, 550 → 554
  tests (landed on main).
- 2026-11-19 — M91 2-uniform 3-4-6-12 (4.6.12; 3.4.6.4, p6m) ✅:
  fifth entry of the p6m batch (`kuniform-n1`) — the first tiling
  in the module with dodecagons; 12 tiles per cell (1 doz, 3 hex,
  6 sq, 2 tri); origin a hexagon center, 6-fold center c the
  cell's dodecagon center (not O); 60° hexagonal basis |b1| = |b2|
  = 2+2√3, |det| = 12+8√3 (right-handed). Battery: edge-to-edge
  1386/0/0, stars 4126 (266) + 4612 (266 — the chiral 4.6.12
  orbit, ring labels 1246/1264) + 3464 (267), 25600-point grid
  19044 exactly-once / 0 on-boundary / max 1, p6m group
  determination. 4 tess-tilings tests. Census: 76 → 77 tilings,
  88 → 89 memberships, 554 → 558 tests (commit pending the
  coordinator).
- 2026-11-19 — M92 2-uniform (3⁶; 3².4.12, p6m) ✅: sixth entry of
  the p6m batch (`kuniform-n13`) — dodecagons ringed by squares
  and two triangle orbits around 3⁶ vertices; 16 tiles per cell
  (1 doz, 3 sq, 12 tri, the two triangle orbits tied 6/6 →
  first-appearance seed order); origin a 3⁶ vertex, 6-fold center
  c the cell's dodecagon center (off-ring, float only); 60°
  hexagonal basis |b1| = |b2| = 3+√3, |det| = 9+6√3
  (right-handed). Battery: edge-to-edge 1346/0/0, stars 33412
  (241) + 33124 (240 — the chiral 3².4.12 orbit, ring labels
  12334/12433) + 333333 (84, the 6-fold vertices), 28800-point
  grid 16674 exactly-once / 326 on-boundary / max 2 (grid lines
  coincide with tile edges — expected), p6m group determination.
  4 tess-tilings tests. Census: 77 → 78 tilings, 89 → 90
  memberships, 558 → 562 tests (landed on main).
  All three batch entries leave the full bar green: cargo check +
  clippy (both target sets) with zero warnings, cargo test
  --workspace 562/562 — the six-entry p6m block of the closed list
  is complete (8 of the 20 entries landed, 12 remain).

- 2026-11-19 — M93 Jeandel–Rao 11-tile aperiodic Wang tiling ✅:
  the smallest known aperiodic set of Wang tiles (11 edge-coloured
  unit squares, no rotations/reflections; Jeandel & Rao, arXiv:
  1506.06492) as a **finite-patch data-table port** — the author's
  canonical 100×100 patch (`patch_author_100x100` in the AP-STUDY
  handoff `ap_jr_patch.json`), machine-transcribed by `m93_emit.py`
  (zero hand-copied numbers; the emitter re-checks both batteries,
  the frequency table, the no-period probe and the partition
  geometry against the JSON before emitting). Frame: grid (x, y)
  x-col-right / y-row-down, cell centre `(x − 49.5, 49.5 − y)`, so
  the patch spans [−50, 50]² (10 000 tiles, 50 000 pieces). Edge
  colours are encoded geometrically: each unit cell is partitioned
  into 5 non-overlapping convex pieces — 4 edge bands of width
  W = 0.08 (one documented scale) + the interior — with each W×W
  corner square split by its 45° miter between the adjacent bands;
  band area 46/625, interior 441/625, summing to 1 exactly in Q.
  The 9 distinct edge colours map onto the fixed 8-colour
  tess-core palette by nearest colour (white→0, blue→1, red→2,
  green→3, yellow→4, magenta→5, cyan→6, orange→7; magenta and pink
  merge to 5, and white shares 0 with the interior base — the
  exact 9-colour ids in `TILE_COLORS` keep the batteries merge-
  immune). Batteries re-derived in tests: H 0/9900 and V 0/9900
  edge-color mismatches on the exact ids; tile frequencies match
  the handoff table (sum 10000); no grid translation period
  |t| ≤ 30 (2820 probes, none invariant over an overlap of ≥ 3
  cells); partition areas sum to 1 per cell; coverage trio incl. a
  0.6-scale / 25°-rotated window (both exact-once, 4400 samples);
  empty output beyond the patch. 9 tess-tilings tests. Census:
  78 → 79 tilings, 90 → 91 memberships, Aperiodic 5 → 6, 562 → 571
  tests (landed on the post-M90-M92 base). Full bar green:
  cargo check + clippy (both target sets) with zero warnings,
  cargo test --workspace 559/559 on its fork base. **Scope honesty:** aperiodicity
  and minimality are **cited** (arXiv:1506.06492, machine-verified
  by the authors), not re-proved here; **no generator is ported** —
  the study's independent DFS-grown 24×24 has 0 edge mismatches but
  no 25×25 extension (exhaustive DFS, 27 nodes) while the author's
  24×24 does (226 nodes), so the study's `patch` is a proven dead
  end and the author's 100×100 is the only renderable artifact;
  the band width W = 0.08 is a porting choice for the edge
  encoding, not a claim of the paper. Details in §43.

- 2026-11-19 — M86-fix Taylor–Socolar decoration rework ✅: the owner
  rejected the M86 render against Resnikoff's figures
  (arXiv:1504.06823) — the bands must form **complete closed triangles**
  and the band colouring must be regular — so the invented 13-piece
  stripe/corner-band decoration is replaced by the canonical chord +
  split-axis decoration on the same, unchanged 529-site state table:
  with `kappa = (a + 3·sdt) mod 6` each hexagon carries the chord
  `V_{kappa+1}—V_{kappa−1}` as a straight band of width `W = 0.2·R`,
  plus the diameter `V_kappa—V_{kappa+3}` split at the centre into a red
  half (toward vertex `t = a + 3·(1 − rbt)`) and a blue half. 8 convex
  pieces per hexagon, 12 templates indexed `kappa * 2 + (rbt != sdt)`,
  area sum `3√3/2` exact in Q(√3), 0 overlaps, strict convexity. The
  chord rule is unique in the sense that matters: of the 1296 affine
  rules `kappa = (p·a + q·rbt + r·sdt + s) mod 6`, 125 pair every
  interior chord end (0 of 1058 unpaired), and only `a + 3·sdt` closes
  any ring at all (the other 124 close 0), and the network **closes**
  — 505 interior degree-2 junctions (264 straight-through, 241 at 60°
  corners) + 48 boundary ends, face census 172 cycles whose 74 closed
  rings are all equilateral triangles (60 of side √3, 12 of side 3√3,
  2 of side 7√3 — three nested scales) seen from both sides plus 24
  zero-area boundary chains. The
  Processing sketch's stripe + perpendicular-stub reading was
  **disproved** as closure-incapable (under R1–R3 its chains only ever
  continue straight and stubs are collinear dead ends), so the shipped
  decoration follows the reference chord figures instead — documented as
  a deviation in the module docs and §36, together with the `W/R = 0.2`
  compromise between the two reference images (≈0.19–0.21 vs ≈0.12).
  Tests: the stripe-continuity test is replaced by chord-closure +
  triangle-census tests and the area test by a partition-exactness test
  (convexity, hexagon containment, 0 overlaps, whole-patch 529 × 8
  signature match); the reference test now checks the four emitted
  template placements vertex-exact to 1e−12. Module 9 → 10 tests.
  Census: 79
  tilings and 91 memberships **unchanged**, 571 → 572 tests (landed on the
  post-M93 base). Bar green:
  cargo check + clippy (both target sets) 0 warnings, cargo test
  --workspace 551/551; R1 0/2992 / R2 0/2816 / R3 0/2904 and the
  radius-30 no-period probe untouched and still passing.
- 2026-11-19 — M94 Hankin motif-inference tilings ✅ (§44): the
  inference half of Hankin's PIC method (Kaplan §3.4) — contact-ray
  growth + greedy min-length pairing + planar arrangement to bounded
  faces — as first-class tilings, f64 port of a 40-dps mpmath
  prototype with measured margins and proven greedy tie
  order-invariance; three configurations on three template families:
  `hankin-4-8-8-rosette` (4.8.8, θK = 67.5°, p4m), `hankin-4-6-12`
  (4.6.12, θK = 60°, p6m), `hankin-hex-two-point` (6³, θK = 45°,
  δ = 0.5 two-point, p6m — Kaplan Fig 3.6 row 1 col c). Battery per
  config: pairing complete + tie-invariant, partition exact,
  400-point coverage exact, single-cell torus fold (valences +
  strand closure), group determination on the torus multiset.
  19 tess-tilings tests. Census: 75 → 78 tilings, 87 → 90
  memberships, 550 → 569 tests (landed on main).
- 2026-11-19 — M98 p6m 2-uniform duals (first batch) ✅: the
  face-centroid duals of the first four p6m 2-uniform primals —
  `kuniform-dual-p6m`, `kuniform-dual-n18`, `kuniform-dual-n9`,
  `kuniform-dual-n8` — constructed at runtime by the new `dual()`
  helper (`tess-tilings/src/dual.rs`, research area 2 landed): one
  dual vertex per primal face centroid, one dual edge per primal
  edge, one dual face per primal vertex (surrounding centroids,
  CCW), shared primal lattice, orbit reps taken from the stored
  table vertices (1e6 grid for grouping only). Oracle gate:
  `dual()` on all 7 Archimedean primals reproduces the 7 hand-built
  Laves tables exactly (same lattice, same cell count, bijection up
  to lattice translation + polygon vertex rotation/reversal, max
  vertex residual 0.0). The four duals: p6m → 1 regular hexagon +
  6 congruent quads (Σ = 9√3/2 = |det|); n18 → 1 regular hexagon +
  6 congruent pentagons (Σ = 3+2√3); n9 → 6 congruent quads + 6
  pentagons congruent to the n18-dual pentagons (Σ = 6+7√3/2);
  n8 → 6 quads (same shape as n9) + 6 congruent pentagons, equal
  area but different shape than the n18/n9-dual pentagons (Σ =
  6+7√3/2). All four p6m (R60–R300 + the six mirrors through the
  origin all hold, R30 negative; 6-fold center at the origin),
  edge-to-edge (0 unpaired, 0 T-junctions), convex + CCW per face,
  per-cell Σ face areas = |det| to 1e-9, fine-grid exactly-once
  coverage, proper coloring (seeds < 8). Laves primary,
  `secondary: &[]` (the brief's "Two-Uniform secondary" prose is
  inconsistent with its own census — no secondary). 19 new
  tess-tilings tests incl. the oracle. Census: 79 → 83 tilings,
  91 → 95 memberships, Laves 11 → 15, 571 → 590 tests (commit
  pending the coordinator). Full bar green: cargo check + clippy
  (both target sets) with zero warnings, cargo test --workspace
  590/590. Details in §48.
- 2026-11-19 — M96 2-uniform (3⁶; 3⁴.6, p6) ✅: the two-uniform
  family's first chiral (p6) entry (`kuniform-n20`) — flower form:
  the unit triangular lattice with the 6-face flower at each point
  of an index-13 sublattice L13 = ⟨(1,3),(−3,4)⟩ dissected into a
  regular unit hexagon; 21 tiles/cell (1 hex + 20 tri), 26 lattice
  faces minus the 6-flower; 60° hexagonal basis |b1| = |b2| = √13,
  |det| = 13√3/2 (right-handed); origin a hexagon center = 6-fold
  point. Exact modular arithmetic (kernel k = 4X+3Y mod 13) pins
  A:B = 6:6 = 1:1, two vertex orbits, t = 5. Battery: R60..R300
  about center PASS 5791/5791, all six mirror probes FAIL (73.8%,
  no mirror) + A/B-point mirror probes FAIL → p6; torus census
  V−E+F = 12−33+21 = 0; triangle orbits {6,6,6,2}, edge orbits
  {6,6,6,6,6,3} → **e = 6**, correcting the wiki parenthetical's
  e = 7 (unreliable: also lists e = 1 for the snub hexagonal);
  wiki figure's 4 triangle colors reproduce {6,6,6,2}, 31/38 full
  rings. Vertex-figure test 333333 (266, 6 reps) + 33336 (240, 6
  reps), Python replica m96b_rust_expect.py matches bit-exact. 4
  tess-tilings tests. Census: 78 → 79 tilings, 90 → 91
  memberships, 562 → 566 tests (landed on main).
  Full bar green: cargo check + clippy (both target sets) zero
  warnings, cargo test --workspace 566/566. 9 of the 20 closed-list
  entries landed, 11 remain.
- 2026-11-19 — M97 2-uniform (3².6²; 3⁴.6, cmm) ✅: the two-uniform
  family's first cmm entry (`kuniform-n12`) — rows of edge-sharing
  regular hexagons (consecutive centers √3 apart) with unit-triangle
  bands between the rows; 5 tiles/cell (1 hex + 4 tri), the M97
  spike's 2-hex + 8-tri centered cell recovered exactly as
  S ⊎ (S + c) mod ℤb1 + ℤb2; centered-rectangular lattice declared
  on the primitive basis ⟨(√3,0), (√3/2,5/2)⟩ (the centering vector
  is a basis vector; witness pair (√3,0), (0,5) cross 5√3 = 2|det|
  with center c ∈ Λ), |det| = 5√3/2 (right-handed); origin a hexagon
  center = 2-fold point. Probes on the emitted table: 8 translation
  probes PASS + six 2-fold probes PASS (two translation classes of
  2-fold centers) while the valley 2-folds FAIL (245/245 off) +
  both mirror families PASS (6) + R60/R90/R120 FAIL at every mirror
  intersection → cmm, no 3/4/6-fold; torus census V−E+F = 4−9+5 = 0;
  all triangles ONE orbit (origin 2-fold swaps the visual A/B pairs
  mod Λ) → **t = 2**, edge orbits by adjacency + corner classes
  {hh, ht, tt|346-346, tt|3366-346} → **e = 4** — both match the
  wiki parenthetical (2,4). Vertex-figure test 3366 (78, 2 reps) +
  33336 (84, 2 reps), Python replica m97_rust_expect.py matches
  bit-exact first try; battery 406 edge pairs / 0 interior unpaired
  / 0 T-junctions, fine grid 8000/8000 exactly-once. 4 tess-tilings
  tests. Census: 87 → 88 tilings, 99 → 100 memberships, 618 → 622
  tests (landed on main). Full bar green: cargo
  check + clippy (both target sets) zero warnings, cargo test
  --workspace 622/622. 10 of the 20 closed-list entries landed,
  10 remain.
- 2026-11-19 — M95 2-uniform (3⁶; 3⁴.6)₁ (n19, p6m) ✅: the t = 3
  member of the two-vertex-orbit 3⁴.6 pair (`kuniform-n19`, §50) —
  flower form on the index-9 sublattice L9 = ⟨(3,0),(0,3)⟩ of the
  unit triangular lattice (center spacing 3, one-unit gaps along
  center lines); 13 tiles/cell (1 hex + 6 petals + 6 gap triangles),
  60° hexagonal basis |b1| = |b2| = 3, |det| = 9√3/2 (right-handed),
  origin a hexagon center = 6-fold point; torus V−E+F = 8−21+13 = 0;
  2-uniformity pinned by v mod 3 (kernel L9): 3⁶ = petal-tip classes
  {(1,1),(2,2)} (R60 2-cycle), 3⁴.6 = the six hexagon-corner classes
  (R60 6-cycle), A:B = 1:3; triangle orbits {6,6} + hex → t = 3.
  **The wiki table's p6 label under-states the symmetry:** both
  mirror classes pass exactly (x-axis and 30° mirrors normalize L9
  and map all 13 table tiles to table positions, torus-exact; window
  probes at axes 0°/30°/60°/90° PASS 181/181, mid-axes FAIL 0/181);
  under the full D6 point group the edge orbits are {6,12,3} → e = 3
  (the mirror merges the two C6 petal-edge orbits 6+6 → 12; under p6
  alone e would be 4) — matching the wiki parenthetical; only n20
  (t = 5) is genuinely chiral p6. Battery: edge-to-edge 941 interior
  pairs / 0 unpaired re-pairing at ±4 / 0 T-junctions, fine grid
  1600/1600 exactly-once, vertex figures exact per class (A 3⁶, B
  3⁴.6), translation scan over all 64 Λ candidates norm² ≤ 20 finds
  exactly ±(3,0), ±(0,3), ±(3,−3) (min period norm² 9). Vertex-figure
  test 333333 (72, 2 reps) + 33336 (241, 6 reps), Python replica
  m95x_rust_expect.py matches bit-exact. 4 tess-tilings tests.
  Census (cumulative on main, after M97): 88 → 89 tilings,
  100 → 101 memberships, TwoUniform 10 → 11, 622 → 626 tests
  (landed on main). Full bar green:
  cargo check + clippy (both target sets) zero warnings, cargo test
  --workspace --all-features 626/626. 11 of the 20 closed-list
  entries landed, 9 remain. Details in §50.


- 2026-11-19 — new proposed-queue group "Islamic star-pattern
  extensions (Kaplan dissertation Ch. 3)": eight sub-items 22a–22h
  extracted from reference/kaplan_diss_full_print.pdf §3.4–3.11
  (design elements, Najm template-tiling generator, rosette
  transform, parquet deformations, quasiperiodic substrates +
  (n,c)-monsters + Kepler Aa, absolute-geometry patterns,
  decoration styles, Moroccan/optimization/strange stars), each with
  the chapter's formulas transcribed and the existing M53–M57/M94
  coverage audited. Dossier: PROPOSED.md §22.
- 2026-11-19 — M99 Hankin twelvefold khatam (3.12.12) ✅ (§53): the
  fourth configuration of the M94 inference engine — `hankin-3-12-12`
  (θK = 45°, δ = 0) on the truncated hexagonal 3.12.12 substrate:
  shining twelve-pointed star in each dodecagon (24-gon core + 12
  petals, 13 faces) plus a 4-pointed star with a hexagon tip in each
  triangle orbit (4 faces each); 21 cells, 4 seed orbits, per cell
  ⟨(3/2+√3, 1+√3/2),(0, 2+√3)⟩, det 6+7√3/2 exact in Q(√3). All
  three of θK ∈ {30°, 45°, 60°} pair completely on every tile
  class; 45° chosen as the mid-"shine" choice (90° tips / 150°
  notches; seed-1 core minimum interior angle 90.0° vs 120.0° /
  60.0° at 30° / 60°). No 40-dps Python prototype for this
  substrate: expected-face constants machine-emitted from the Rust
  engine itself (self-consistency pin, documented as a deviation in
  the module header). p6m verified on a ±4-lattice window face
  multiset (1701 faces, all 12 D6 elements, 0 key mismatches at
  1e-6 quantization). 6 new tests (1 engine self-consistency + 5
  registry). Census: 89 → 90 tilings, 101 → 102 memberships,
  Islamic 12 → 13, 626 → 632 tests (landed on main). Full bar
  green: cargo check + clippy (both target sets) zero warnings,
  cargo test --workspace --all-features 632/632. Details in §53.
- 2026-11-19 — M99 Hankin two-point square weave (4.4.4.4) ✅ (§54):
  a fifth configuration of the M94 inference engine —
  `hankin-square-two-point` (θK = 45°, δ = 0.5 two-point) on the
  square 4.4.4.4 substrate: a decagonal star per unit square — four
  corner triangles, two pentagonal petals, one 10-gon core — 7
  cells, 3 seed orbits, per cell ⟨(1,0),(0,1)⟩ det 1. All three of
  θK ∈ {30°, 45°, 60°} pair completely (8 rays, 4 pairs); 45°
  chosen as the mid-"shine" choice (10-gon core, 90° tips; 30°
  flat 8-gon limit, 60° spiky 60° tips), symmetric θK = θE. Two
  honest deviations: no 40-dps Python prototype (expected-face
  constants machine-emitted from the Rust engine, self-consistency
  pin — documented in the module header) and the substrate is
  `square::spec` (Uniform), not the Archimedean family. cmm (2*22)
  verified: the p4m 4-fold hypothesis is falsified (4-fold probes
  at corner / edge-midpoint / cell-center all fail, axis-parallel
  mirrors fail); the two diagonal mirror families x∓y=k pass on two
  instances each, 2-folds on-mirror at (0,0),(0.5,0.5) and
  off-mirror at (0.5,0),(0,0.5); 10-element battery on radius-4
  invariant disks, 0 unexpected outcomes, 1e-6 quantization. 6 new
  tests (1 engine self-consistency + 5 registry). Census: 90 → 91
  tilings, 102 → 103 memberships, Islamic 13 → 14, 632 → 638 tests
  (landed on main). Full bar green: cargo check + clippy (both
  target sets) zero warnings, cargo test --workspace --all-features
  638/638. Details in §54.
- 2026-11-19 — M99: rosette transform (Kaplan diss. §3.8) lands as the
  first registry entry of the §22 arc — `rosette_transform.rs`
  (hankin_ext) + `hankin-4-8-8-rosette-transform` (4.8.8 substrate,
  θK = θE = 45°, δ = 0): 93-tile transformed table (16 triangles, 36
  quads, 32 pentagons, 8 hexagons, one 16-gon per cell), edge-to-edge,
  area census |det|, p4m-exact to 6.5e-16; queue item 22c marked
  landed, §55; 91 → 92 tilings, 103 → 104 memberships,
  Islamic 14 → 15, 651 tests.
- 2026-11-19 — M99 Najm template-tiling generator (roadmap 22b) ✅
  (§56): new module `najm.rs` (feature `najm`, in defaults) —
  notation `([p,q]; m_A o_A, m_B o_B, m_C o_C; inflation)` →
  circumradii via the absolute-trig extent equations (case-3 diad
  closed form, case-4 ABC by monotone bisection, cases 1/2 as a
  sequential min-constraint list; m_B = 1 rejected, every nonzero
  polygon sized exactly once) → substrate cell tables, all
  coordinates derived from the solved radii. Two Islamic entries:
  `najm-63-2e-0-3e-ac` (p6m; dodecagons + enneagons sharing equal
  chords x = 2/(cot 15° + cot 20°) + equilateral bowties {70°×4,
  220°×2}; 6 tiles/cell, areas closing 3√3/2 = |det| to 1e-50; the
  two enneagon orbits carry phases 190°/250° — rot180(B0) witness)
  and `najm-44-3e-0-0-a` (p4m; dodecagons √6−√2 on 2Z² sharing
  chords across odd grid lines + equilateral 4-pointed stars, side
  4−2√3; exact Q(√2,√3), 24−12√3 + 12√3−20 = 4 = |det|). Documented
  deviation: the extracted diss. case-3 formula `T(l) = T(x)/sin(π/n)`
  is missing a factor ½ (l = x/sin(π/n) exceeds the circumradius;
  Fig. 3.21 cannot close) — re-derived l = x/(2 sin), x/(2 tan),
  verified by exact chord coincidence at 60 digits. Spike
  `t22b_spike.py` (mpmath-60 + sympy): both tilings edge-to-edge
  588/588 + 192/192, exactly-once 130²/140² grids, solver fidelity on
  two extra diss. examples. 11 Rust tests (covers/rotated/
  deterministic ×2, radii 1e-14 vs emitted constants, shape/angle
  multisets, area census, primitive-lattice witness). Census:
  92 → 94 tilings, 104 → 106 memberships, Islamic 15 → 17,
  651 → 662 tests (landed on main after the rosette-transform
  landing; the fork's step numbers were on its own base). Full bar
  green on main: cargo check + clippy (both target sets) zero
  warnings, cargo test --workspace --all-features 662/662.
- 2026-11-19 — M100 Hankin sixfold hexagram (3.6.3.6) ✅ (§57): the
  sixth configuration of the M94 inference engine — `hankin-3-6-3-6`
  (θK = 60°, δ = 0) on the trihexagonal 3.6.3.6 substrate: a
  regular {6/2} hexagram per hexagon (12-gon core with 60° tips
  and 240° notches, vertices alternating on circles of radius 1/2
  and √3/2, numerically verified; plus six 60°-lozenge rhombi —
  7 faces); the two equilateral triangle tiles pair with nothing
  (6 rays, 0 pairs) and stay single-face — 9 faces per lattice
  cell ⟨(2,0),(1,√3)⟩, det 2√3 exact in Q(√3). θK = 60° chosen
  over 30°/45° (no star: core tips 120°/90°), 67.5° (sharper star
  variant, probed), and 90° (degenerate: the star core collapses,
  hexagon splits into 6 quads + central triangle); largest minimum
  interior angle (60°) among the star candidates, no slivers. The
  §22a star heuristic does not formally fire at n = 6 (n > 6
  required); the hexagon star first appears at the critical angle
  60° = 2π/6, whose regular endpoint is this configuration. No
  40-dps Python prototype: expected-face constants machine-emitted
  from the Rust engine (self-consistency pin — documented in the
  module header). p6m verified on a ±5-lattice window (1089 faces;
  radius-8 interior disk = 517 faces; all 12 D6 elements; 0 key
  mismatches at 1e-6 quantization). Distinct from
  `pic-3-6-3-6` — same substrate, different construction (greedy
  inference vs. δ = 60° reflection-chord strapwork). 6 new tests
  (1 engine self-consistency + 5 registry). Census: 94 → 95
  tilings, 106 → 107 memberships, Islamic 17 → 18, 662 → 668
  tests (landed on main after the najm landing; the fork's step
  numbers were on its own base). Full bar green: cargo check +
  clippy (both target sets) zero warnings, cargo test
  --workspace --all-features 668/668. Details in §57.
- 2026-11-19 — M100 Hankin sixfold rhombitrihex motif (3.4.6.4) ✅
  (§58): a seventh configuration of the M94 inference engine —
  `hankin-3-4-6-4` (θK = 60°, δ = 0) on the rhombitrihexagonal
  3.4.6.4 substrate: a regular {6/2} hexagram per hexagon (12-gon
  core with 60° tips / 240° notches plus six 60°-lozenge rhombi —
  7 faces); the three unit squares pair with nothing (0 pairs, 1
  face each); each equilateral triangle tile sits in the side-1/2
  4-subdivision limit (its star tips reach the edge midpoints
  exactly — 4 faces each) — 18 faces per lattice cell
  ⟨(1.5+√3/2, √3/2+1/2),(0,1+√3)⟩, det 4√3/2+3 exact in Q(√3).
  θK = 60° chosen over 30° (30° slivers — the hexagon splits into
  six thin triangles), 45° (no hexagon star: a truncated 12-gon
  with 90° tips; the two triangle instances break congruence under
  the greedy tie-break), 67.5° (sharper star, 45° tips), and 90°
  (star collapse): largest minimum interior angle (60°) among the
  star candidates and the only probed angle whose all-motif
  configuration is orientation-invariant (D6-compatible). No 40-dps
  Python prototype: expected-face constants machine-emitted from
  the Rust engine (self-consistency pin — documented in the module
  header). p6m verified on a ±5-lattice window (2178 faces;
  radius-8 interior disk = 553 faces, 319 at R = 6; all 12 D6
  elements, 0 key mismatches at 1e-6 quantization). 6 new tests
  (1 engine self-consistency + 5 registry). Census: 95 → 96
  tilings, 107 → 108 memberships, Islamic 18 → 19, 668 → 674
  tests (landed on main after the hexagram landing; the fork's
  step numbers were on its own base). Full bar green: cargo
  check + clippy (both target sets) zero warnings, cargo test
  --workspace --all-features 674/674. Details in §58.
- 2026-11-19 — M102 k-uniform duals batch 2 (n5/n1/n13/n20) ✅
  (§59): the M98 `dual()` helper dualizes the remaining p6-family
  2-uniform primals — `kuniform-n5`, `kuniform-n1`,
  `kuniform-n13`, `kuniform-n20` — four new face-centroid duals,
  all constructed at runtime, no hand-transcribed geometry. Per cell:
  n5 18 faces (6 + 12 quadrilaterals — two congruence classes of
  the same arity, so the shared face-class census now matches by
  (vertex count, count in cell)); n1 18 (12 30°/60°/90° triangles +
  6 quadrilaterals); n13 14 (2 regular hexagons + 12 quadrilaterals);
  n20 12 (6 regular hexagons + 6 pentagons) — per-class per-face
  areas exact in Q(√3), per-cell Σ = |det| in every case.
  Symmetry measured, not assumed: n5/n1/n13 are p6m with their
  6-fold centers off the origin ((3+√3, 2+2√3) /
  (3(1+√3)/2, (3+√3)/2) / (5(1+√3)/2, 5(3+√3)/2) — R60 about
  the origin fails there), and n20 is chiral p6 (all six mirrors
  fail, matching the primal). The symmetry test was generalized to
  per-case centers — `duals_match_measured_groups`, with the
  lattice-preservation check applied to the map's linear part
  g(x) − g(0). 12 new tests (the per-dual trio); the shared battery
  now covers all 8 duals. Census: 96 → 100 tilings, 108 → 112
  memberships, Laves 15 → 19, 674 → 686 tests (landed on main
  after the hankin-3-4-6-4 landing; the fork's step numbers were on
  its own base). Full bar green: cargo check + clippy (both target
  sets) zero warnings, cargo test --workspace --all-features 686/686.
  Details in §59 (renumbered from the fork's provisional §60 by
  landing order).
- 2026-11-19 — M101 pentagon census coverage audit ✅: docs + 4
  condition tests, 0 new tilings, 686 → 690 tests
  (fork-local on 339e57f)
- 2026-11-19 — M103 2-uniform n4 + n14 (kuniform-n4 cmm,
  kuniform-n14 pmm) ✅ (§60): two more closed-list 2-uniform entries.
  `kuniform-n4` = `[4⁴; 3³.4²]₁ (t=2, e=4)`, cmm: staggered
  two-square-tall bands + alternating-triangle one-row bands, basis
  ⟨(1,0), (1/2, 2+√3/2)⟩, det 2+√3/2, 4 tiles/cell; centered
  rectangular lattice (orthogonal index-2 pair (1,0), (0, 4+√3)).
  `kuniform-n14` = `[3⁶; 3³.4²]₁ (t=3, e=4)`, pmm: square rows +
  double triangle strips, primitive basis ⟨(1,0), (0, 1+√3)⟩,
  det 1+√3, 5 tiles/cell in 3 orbits (wiki-figure colors confirm the
  orbit pairing). Both solved exactly in the tku3 Q(√3) spike
  (coverage 1.0, edge-to-edge, torus orbits reproduce the wiki
  parentheticals (2,4)/(3,4) exactly; full scans give cmm/pmm
  respectively — R180 + both mirror classes, nothing else). The
  brief's stale row labels were corrected against the current wiki
  table before porting (filename↔caption mapping quoted in §60).
  n16 (p4g) stretch: lattice extracted
  (⟨((3+√3)/2, ±(3+√3)/2)⟩, area 6+3√3, noise-tolerant probe) but
  construction not derived — stays open. 8 new tests (4 per entry,
  incl. vertex_figures pinned by the bit-exact rust_expect replica).
  Census: 100 → 102 tilings, 112 → 114 memberships, TwoUniform
  11 → 13, 690 → 698 tests (landed on main after the M101/M102
  landings; the fork's step numbers were on its own base). Full bar
  green: cargo check + clippy (both target sets) zero warnings,
  cargo test --workspace --all-features 698/698. Details in §60.
- 2026-11-19 — M106 k-uniform duals batch 3 (pmm/n12/n19) ✅
  (§61 — renumbered from the fork's provisional §64 by landing
  order): the M98
  `dual()` helper dualizes the remaining non-square 2-uniform
  primals — `kuniform-pmm` (pmm), `kuniform-n12` (cmm),
  `kuniform-n19` (p6m) — the first pmm- and cmm-duals of the family
  and the first to leave the hexagonal 60° basis. Per cell: pmm 3
  faces (1 rhombus + 2 congruent quadrilaterals, all area 2√3/3);
  n12 4 (2 quadrilaterals, area 2√3/3, + 2 pentagons, area 7√3/12);
  n19 8 (6 pentagons, area 7√3/12, + 2 regular hexagons, area √3/2)
  — per-class per-face areas exact in Q(√3), per-cell Σ = |det| in
  every case. The primals' vertex orbits split into more translation
  classes than full-group orbits (3/4/8 per cell), so each dual cell
  carries 3/4/8 faces. Symmetry measured, not assumed: pmm keeps pmm
  (four 2-fold centers, all mirror intersections, mirrors
  horizontal/vertical); cmm keeps cmm (two on-mirror 2-folds, two
  off-mirror glide-only 2-folds at (√3/4,5/4) and (3√3/4,5/4)); p6m
  keeps p6m with the 6-fold center at the origin (the primal's flower
  center). The symmetry test was generalized to non-hexagonal
  lattices: `Case` gained `lattice_kind` and `mirror_dirs`;
  `duals_match_measured_groups` now branches on group — P6m/P6 keep
  the C6 + six-mirror probes; Pmm/Cmm probe R180 about the measured
  2-fold center, negative R30/R60/R90/R120, the two axis-parallel
  mirrors positive, the 45° bisector negative, off-center R180
  negative. 9 new tests (the per-dual trio); the shared battery now
  covers all 11 duals. Census: 102 → 105 tilings, 114 → 117
  memberships, Laves 19 → 22 (19 primary + 3 self-dual secondaries;
  11 machine-dualized k-uniform duals across M98 + M102 + M106),
  698 → 707 tests (landed on main after the M103 landing; the fork's
  step numbers were on its own base). Full bar green: cargo check +
  clippy (both target sets) zero warnings, cargo test --workspace
  --all-features 707/707. Details in §61.
- 2026-11-20 — M108 2-uniform n3 + n15 (kuniform-n3 cmm,
  kuniform-n15 cmm) ✅ (§62): the two sibling forms of the M103 pair.
  `kuniform-n3` = `[4⁴; 3³.4²]₂ (t=3, e=5)`, cmm: staggered
  three-square-tall bands + alternating-triangle one-row bands, basis
  ⟨(1,0), (1/2, 3+√3/2)⟩, det 3+√3/2, 5 tiles/cell; centered
  rectangular lattice (orthogonal index-2 pair (1,0), (0, 6+√3)).
  `kuniform-n15` = `[3⁶; 3³.4²]₂ (t=4, e=5)`, cmm: square rows +
  triple triangle strips (every horizontal edge shared back-to-back,
  one flanker orbit on the square-row lines), basis ⟨(1,0), (1/2,
  1+3√3/2)⟩, det 1+3√3/2, 7 tiles/cell in orbits {square}, {flanker
  pair}, {yellow pair}, {cyan pair} — the wiki figure's four colors
  confirmed as exact orbit classes. Stale brief row indices corrected
  against the saved wiki page before porting (caption-cell mapping in
  §62; the wiki set has no n17). New pitfall solved: the 2×2-cell
  torus orbit quotient splits staggered cells by parity (spurious
  t = 8 on n15) — replaced with the exact affine action on
  lattice-orbit classes; both t/e then match the wiki
  parentheticals (3,5)/(4,5) exactly. One winding fix at port time
  (n3 t_dn, caught by the vertex-figure walk). p4g stretch dropped
  with blocker note: its brief row is the wiki n16 entry, excluded by
  the batch brief; §60's open construction stands. 8 new tests
  (4 per entry, incl. vertex_figures pinned by the bit-exact
  rust_expect replica). Census: 105 → 107 tilings, 117 → 119
  memberships, TwoUniform 13 → 15, 707 → 715 tests (landed on main
  after the M106 landing; the fork's step numbers were on its own
  base). Full bar green: cargo check + clippy (both target sets)
  zero warnings, cargo test --workspace --all-features 715/715.
  Details in §62.
- 2026-11-20 — M107 Hankin elongated-triangular motif (3.3.3.4.4) ✅
  (§63): the eighth configuration of the M94 inference engine —
  `hankin-3-3-3-4-4` (θK = 60°, δ = 0) on the elongated-triangular
  3.3.3.4.4 substrate (cmm, cell ⟨(1,0),(1/2,1+√3/2)⟩, det
  1+√3/2): both triangle tiles in the side-1/2 4-subdivision limit
  (six rays, 3 pairs, four equilateral faces each), the square as a
  four-corner-quadrilateral + central-octagon motif (8 rays, 4
  pairs, 5 faces) — 13 faces per lattice cell, exact Q(√3) (all
  vertices on the a/24 + b√3/96 grid, Σ = 1+√3/2 = det). θK = 60°
  chosen over 30° (30° slivers), 45°/67.5° (sharper 45° minimum
  interior angle), 90° (triangle pairing degenerates — the 3 spokes
  meet at the incenter, 2 pairs / 2 faces; the square star
  collapses to 4 faces); the CW down-triangle and CW square never
  pair (outward rays, 0 pairs at every probed angle) — the all-CCW
  in-cell table is the one that produces a paired motif. No 40-dps
  Python prototype: expected-face constants machine-emitted from the
  Rust engine (self-consistency pin — documented in the module
  header). cmm verified exactly over Q(√3) on a 551-face disk about
  the square center C = (1, H+1/2) (adaptive R² =
  24882743452934203698152347053/10²⁶ — two face centroids at
  exactly distance 5; strict midpoint radius; faces re-canonicalized
  to CCW / minimum-vertex before keying): all 20 cmm elements
  0-mismatch (translations ⟨a1, a2⟩; 2-fold orbits
  {C+L} ∪ {C+a1+L} ∪ {(1/2,H+1/2)+L} ∪ {(±1/4,H/2)+L} ∪
  {(1/4,H/2+1+H)}; mirrors x=k/2 and y=−1/2+k(1+H); glides
  y=H/2+k(1+H) shift a1/2); negative controls fail (rot90 about C,
  rot30/60 about the triangle centroids, off-orbit mirror y = H/2,
  off-orbit glides). 6 new tests (1 engine self-consistency + 5
  registry). Census: 107 → 108 tilings, 119 → 120 memberships,
  Islamic 19 → 20, 715 → 721 tests (landed on main after the M108
  landing; the fork's step numbers were on its own base). Full bar
  green: cargo check + clippy (both target sets) zero warnings,
  cargo test --workspace --all-features 721/721. Details in §63
  (renumbered from the fork's provisional §65 by landing order).
- 2026-11-20 — M104 Golden bee / Ammann chair (A2, inflation √φ) ✅
  (§64 — renumbered
  from the fork's provisional §62 by landing order): the registry's first irreptile — the
  concave chair hexagon (five right angles + one reflex; edges
  {1, s, s⁻¹, s⁻², s⁻³, s⁻⁴}, s = √φ; area s − s⁻⁷) dissecting into two
  similar copies of unequal size (scales φ^−1/2 and φ^−1; area law
  s⁻² + s⁻⁴ = 1). √φ-inflation substitution over 8 orientation classes
  (A0…A3 rotations, B0…B3 mirror family); all 8 rules pinned exact in
  Q(√φ) (integer 4-tuples, s⁴ = s² + 1 — the girih-quasiperiodic
  fixed-point trick): 8/8 two-piece dissections verified slab-exact
  (open-slab even-odd sweeps), growth census d0…d5 (2^d tiles, class
  parities, size histograms, Σ s^−2e = 1 exact) and the intrinsic
  T-junction census 13 (depth 3) / 64 (depth 5), every junction at
  exactly the s⁻⁴ edge fraction (1 − s⁻⁴ = s⁻²), all asserted as exact
  K equalities. Finite covered patch (seed chair = domain;
  Taylor–Socolar precedent) recentered on the patch bbox center (fixed
  float (−1/2, −s/2), 1/2 ∉ Z[√φ] documented), pinwheel-convention
  view-anchored depth (nested views bit-identical within one φ-octave,
  pinned). Category Quasiperiodic — Vince (AMM 121, 2014) proves the
  canonical sequence quasiperiodic (the module implements exactly that
  sequence); DSV (DCG 63, 2020) classifies A2 tilings; the battery
  verifies substitution mechanics, not the diffraction limit (module
  header says so; chair precedent for the declared-strongest
  category). 8 module tests (exact-field battery, two-piece
  dissections, growth census, junction census, nested-view
  bit-identity, standard trio). Census: 108 → 109 tilings, 120 → 121
  memberships, Quasiperiodic 8 → 9, 721 → 729 tests (landed on main
  after the M107 landing; the fork's step numbers were on its own
  base 91dd843). Full bar green: cargo check + clippy (both target
  sets) zero warnings, cargo test --workspace --all-features
  729/729. Details in §64.
- 2026-11-20 — M111 Hankin snub-square motif (3.3.4.3.4) ✅
  (§66, fork-local provisional numbering — renumbered at
  integration by landing order): the ninth configuration of the M94
  inference engine — `hankin-3-3-4-3-4` (θK = 60°, δ = 0) on the
  snub-square 3.3.4.3.4 substrate (p4g, cell ⟨(1+√3,0),(0,1+√3)⟩,
  det (1+√3)² = 4+2√3): each of the four square tiles in its
  five-face motif (four corner quadrilaterals + central octagon —
  8 rays, 4 pairs), each of the eight triangle tiles in the
  side-1/2 4-subdivision limit (6 rays, 3 pairs, four equilateral
  faces each) — 52 faces per lattice cell. Tiles and lattice live
  in Q(√3) with all face vertices in (ℤ+ℤ√3)/4: the exact
  Q(√2,√3) coefficient audit finds the √2 and √6 coefficients
  identically zero (denominator max 4) — √2 enters only as the
  direction of the 45° glide rays, no face coordinate carries it.
  θK = 60° chosen over 30° (30° slivers), 45°/67.5° (sharper 45°
  minimum interior angle), and 90° (triangle pairing degenerates —
  the 3 spokes meet at the incenter, 2 pairs / 2 faces,
  incomplete; the square star collapses to 4 faces); all twelve CW
  rows never pair (outward rays, 0 pairs at every probed angle) —
  the all-CCW in-cell table is the one that produces a paired
  motif. No 40-dps Python prototype: expected-face constants
  machine-emitted from a faithful f64 port of the Rust engine,
  cross-audited exactly in the Q(√2,√3) coefficient ring
  (self-consistency pin — documented in the module header). p4g
  verified exactly over the full field Q(√2,√3) on a 121-cell
  window of 6292 faces (all distinct; each candidate censused
  0-mismatch on its interior square S(c, 2L); faces
  re-canonicalized to CCW / minimum-vertex before keying): the
  face-set translation lattice is the CENTERED lattice
  Λ′ = ⟨(L/2,L/2),(L/2,−L/2)⟩ with L = 1+√3 — translations
  (L,0)/(0,L) and the centered (L/2,±L/2) pass 788/788 while the
  square-lattice half-steps (L/2,0)/(0,L/2) fail 788/788;
  4-fold centers {(L/4, L/4+1/2), (L/4, 3L/4+1/2), (3L/4,
  L/4+1/2), (3L/4, 3L/4+1/2)} (769 faces each), 2-folds = those ∪
  {(0,1/2), (0,(L+1)/2), (L/2,1/2), (L/2,(L+1)/2)} (800 faces
  each); glides measured off the L/8 grid — 45° lines y−x ≡
  L/4+1/2, 3L/4+1/2 (mod L) of shift ±(L/4, L/4) and 135° lines
  y+x ≡ L/4+1/2, 3L/4+1/2 of shift ±(L/4, −L/4) (785 faces each,
  0 mismatch); full-disk census about (5L/4, 5L/4) — 2615 faces,
  adaptive exact R² = 377/6 + 98√3/3 ≈ 119.413660. Negative
  controls fail: no mirror line in either family (all 18 t = 0
  controls, 772–800 faces tested — p4g has glides, no mirrors),
  the half-period shifts ±(L/2, ±L/2) on the off-grid lines,
  rot45 about a 4-fold center, and the off-orbit L/8 mirrors and
  glides. 6 new tests (1 engine self-consistency + 5 registry).
  Census: 109 → 110 tilings, 121 → 122 memberships, Islamic 20 →
  21, 729 → 735 tests (fork-local numbers on the hankin-snub fork;
  renumbered at integration). Full bar green: cargo check +
  clippy (both target sets) zero warnings, cargo test --workspace
  --all-features 735/735. Details in §66.

- 2026-11-20 — M110 Fractalizing 3.12.12 (fractalizing-3-12-12) ✅
  (§65 — renumbered from the fork's provisional §64 by
  landing order; landed after M104): Chavey's limit-periodic dodecagon-dense fractalizing family
  over the uniform 3.12.12 (Symmetry 25(3) 2014; Wikipedia
  fractalizing-k-uniform entries), fully reverse-engineered from
  `Planar Fractalizing Truncated Hexagonal Tiling II.svg` — the
  handoff's σ-patch substitution model was disproven against the
  figure (its per-ring patches cannot close edge-to-edge), so the
  entry lands as the same-plane nesting it actually is: level d at
  child edge (2+√3)^{1−d}, level d+1 = level d shrunk by 1/(2+√3)
  about the origin flower; a new period per level (limit-periodic),
  every level 6-fold periodic — Quasiperiodic on the Stampfli
  rationale, nuance declared in header/meta/docs. Level ≥ 1 =
  hexagonal orbit of a 57-tile flower (44 T + 12 S + 1 H after
  60°-rotation dedupe + 2 seam triangles) + 12 dodecagon classes per
  cell at exact reduced coordinates DM3 ∈ (Z[√3]/3)² — 69 tiles per
  cell, cell 84 + 48.5√3, the census forced by the exact area
  identity; level 0 = uniform 3.12.12 at edge 2+√3 whose cell area
  equals the level-1 flower cell exactly. All level-1 vertices on
  the exact (m + n√3)/6 grid: integer tables, Z[√3] anchors, dodecagon
  centers (m+n)(36+21√3)/18 × (m−n)(21+12√3)/18, one float multiply
  per vertex last. Depth d = 1 + floor(log_p(6/diag)), cap 16 with a
  fail message. Exact Q(√3) acceptance battery (Python 40-dp, mirrored
  in Rust i128): 5×5-cell block 1725 tiles — 0 interior overlaps,
  edges ≤ 2, 0 T-junctions, 2500 exact rational samples single-covered,
  per-cell census 44/12/1/12 × 9 cells, all D edges squared-length 1.
  Rust: `fractalizing.rs` mirrors `stampfli.rs` (Piece-free direct
  orbit emission, similarity-map params, STEP_CAP), 6 module tests
  (i128 exact battery, winding/area table census, cell-span p-law +
  nested count invariance, nested-view identity
  render(d+1, scale p, V) == render(d, scale 1, V) to 1e-9, level-0
  seed structure) + the 3 registry tests. Census: 109 → 110 tilings,
  121 → 122 memberships, Quasiperiodic 9 → 10, 729 → 738 tests
  (landed on main after the M104 golden-bee landing; the fork's step
  numbers were on its own base 419c63a). Full bar green: cargo check
  + clippy (both target sets) zero warnings, cargo test --workspace
  --all-features 738/738. Details in §65.
- 2026-11-20 — M112 seed-class coloring for uniform-seed cards (UI
  audit) ✅: fixed the "plain outlines on gray" finding — tilings whose
  every tile carried seed 0 painted one flat PALETTE[0] color in
  Pattern mode. New `SeedPattern::Rows` (seed parity alternates with
  the lattice row index j — alternate courses for paver bonds);
  per-tiling declarations: pentagon-2 seeds track chirality (the same
  coloring that drops the group to p2), pentagon-3 / stepped-
  hexominoes / chiral-cut-honeycomb / girih-shesh-band decorative
  checkers, running-bond Rows (course parity). No geometry, lattice,
  group, or description numbers changed; census untouched. Six new
  seed-variation tests; full bar green.
- 2026-11-20 — M113 naming and typography audit (UI audit) ✅: titles
  aligned to the family scheme with ids/geometry/censuses unchanged —
  the duplicate two-uniform pair resolved by subscripts (n20 →
  "(3⁶; 3⁴.6)₁" chiral p6 index-13 flowers; n19 → "(3⁶; 3⁴.6)₂"
  achiral p6m index-9 flowers, mirrors confirmed), najm titles
  simplified ("Najm template (6,3)" / "(4,4)"), Penrose titles
  disambiguated (P3 (rhombs) / P2 (kite and dart) / pentagons (5-tile
  φ-substitution)), all eleven dual names brought to the Laves style
  "Dual of 2-uniform (V<config>)" with V-markers on both members
  (also fixing the n19/n20 duals' duplicate title via ₁/₂
  subscripts). Registry-wide name uniqueness re-verified (temporary
  test, since removed); 745 tests green at the commit.
- 2026-11-20 — M114 Stack bond tiling (2:1 dominoes) ✅: new
  `LatticeTiling` (id `stack-bond`, Arrangements) — rows of 2:1
  dominoes stacked directly on top of one another, the running bond
  without its half-brick offset; lattice ⟨(2,0),(0,1)⟩ (area 2), one
  split horizontal domino per cell ([0,2]×[0,1], long sides split
  into two collinear unit edges — 180° figures at the split
  midpoints); measured pmm (mirrors x = k and y = n/2, 2-folds at
  (k, n/2), no glides; coset probe 128-per-coset exact,
  ROT4/ROT4_270/DIAG/ANTI never); figures 4.4.4.4 at even-x points,
  2.2 at odd-x split midpoints. Census: Arrangements 5 → 6,
  112 built-ins, 124 memberships.
- 2026-11-20 — M115 Herringbone 45° tiling (2:1 dominoes) ✅: the M40
  herringbone bond in its 45°-laid canonical frame (`herringbone-45`,
  Arrangements) — exact radical geometry via std::f64::consts::SQRT_2;
  lattice ⟨(0,2√2),(√2,0)⟩ (area 4), two split 45° dominoes per cell
  (the L-pair); measured pgg — 2-folds at (√2/4 + k√2/2, 3√2/4 + ℓ√2),
  vertical glides x = k√2/2 (glide √2), horizontal glides
  y = ℓ√2 + √2/4 (glide √2/2), descended from M40's diagonal/
  anti-diagonal glides under the 45° rotation; verified in integer
  P-coords (world = (√2/2)·P): cell area sum 8 = |det|, 3906-point
  fine grid covered once, 192 interior unit edges each shared by
  exactly 2, all 113 interior vertex figures 2.4.4, coset probe via
  the new shape-set helper `shape_set_is_sym` (rotated cells break
  the axis-aligned bbox probe) + the independently measured M40 group
  conjugated by the rotation reproducing all 8 candidate matrices.
  Census: Arrangements 7, 113 built-ins, 125 memberships.
- 2026-11-20 — M116 Basketweave three-brick tiling (2:1 dominoes) ✅
  (`basketweave-3`, Arrangements): the triple-basketweave paver bond —
  three courses of horizontal 2:1 dominoes stacked without offset,
  then one course of vertical dominoes, repeating with vertical
  period 5; lattice ⟨(6,0),(0,5)⟩ (area 30) an index-3 superlattice
  of the true ⟨(2,0),(0,5)⟩, kept for the whole-cluster cell
  convention (cf. M39); 15 split dominoes per cell (9 horizontal +
  6 vertical, long sides split into collinear unit edges); measured
  pmm (mirrors x = k and y = 2.5k + 1.5, 2-folds at (k, 2.5k′ + 1.5),
  no 4-folds, no essential glides); verified exactly in Python
  (stdlib) before porting: cell area sum 30 = |det|, fine shifted
  grid covered exactly once (6474 points), 296 interior unit edges
  each shared by exactly 2, vertex figures sum to 360.
  Census: Arrangements 8, 114 built-ins, 126 memberships.
- 2026-11-20 — M117 Pentagon type 1 tiling (Reinhardt type 1) ✅
  (`pentagon-1`): the regular-hexagon member — a side-2 hexagon cut
  by the segment joining the midpoints of two opposite edges (cut
  unique up to the hexagon's symmetry; (A,B,C,D,E) = (120°,120°,
  120°,90°,90°), sides (2,2,1,2√3,1), tile area 3√3, all in Q(√3));
  1-isohedral, 2 tiles per centered-rectangular cell (60°-rhombus
  basis, det 6√3 = 2 × area; the legality test now documents the
  a² = 3b² hexagonal-metric special realization); edge-to-edge,
  vertex stars {120°,120°,120°} / {90°,90°,90°,90°}; measured cmm
  overriding the brief's p2 pin (achiral prototile — a −120° rotation
  about the hexagon centre maps it onto its y-mirror; two
  perpendicular mirror families + glides between them; four
  half-turn classes, two off every mirror — ruling out pmm — plus
  orientation-reversing isometries ruling out p2); type-1 exclusive
  under all 10 dihedral relabellings; distinct from the shipped
  prismatic-pentagonal (also type 1, different pentagon). Python
  audit 31/31 before porting; 9-test in-module suite.
  Census: PentagonTypes 12 → 13, 112 built-ins, 124 memberships.
- 2026-11-20 — M118 2-uniform (3.12.12; 3.4.3.12) tiling ✅
  (`kuniform-n2`): the 3-4-3-12 tiling — dodecagons kissing
  flat-edge-to-flat-edge on a square lattice with 1 unit square (at
  the origin) + 4 unit edge triangles (apex = dodecagon corner)
  filling each four-dodecagon hole; square basis ⟨(2+√3,0),
  (0,2+√3)⟩, det 7+4√3 exact; 6 tiles/cell; p4m measured by coset
  audit (order 8 mod L, point group D4, no true glides); torus
  orbits t = 3 tiles / 2 vertex classes / 3 edges — matching the
  Wikipedia parenthetical exactly. Python exact battery (Q(√3)
  arithmetic) before porting. Census: TwoUniform 15 → 16,
  112 built-ins, 124 memberships.
- 2026-11-20 — M119 2-uniform (3³.4²; 3².4.3.4) tiling ✅
  (`kuniform-n16`): variant 1 of the wiki's 33344-33434 tiling
  (variant 2 = n17, pgg, remains open) — staggered square rows and
  triangle bands in the snub-square-related form; 45°-rotated square
  basis ⟨(h,−h),(h,h)⟩, h = (3+√3)/2, det 6+3√3; 18 tiles/cell
  (6 squares + 12 triangles; 4 vertex classes of 3³.4² and 8 of
  3².4.3.4); p4g measured by coset audit — axis-reflection cosets
  pure, both diagonal cosets true glides (axial shift 3/4 of a
  diagonal lattice period, no integral shift cancels); torus census
  4 tile orbits (8+4+4+2) + 5 edge orbits = the wiki's
  4-isohedral/5-isotoxal exactly. Census: TwoUniform 16 → 17,
  113 built-ins, 125 memberships.
- 2026-11-20 — M120 Dual of 2-uniform (3.12.12; 3.4.3.12) ✅
  (`kuniform-dual-n2`, Laves tab): face-centroid dual of
  `kuniform-n2` — same square lattice, det 7+4√3 inherited; 8
  faces/cell over the primal's 8 vertex orbits: 4 congruent kites
  (3.4.3.12 orbit; sides (3+√3)/6, (2+√3)/√3, (2+√3)/√3, (3+√3)/6;
  angles 90/120/30/120; area 3/4+5√3/12) + 4 congruent isosceles
  triangles (3.12.12 orbit; sides (2+√3)/√3 ×2 over base 2+√3,
  angles 120/30/30); Σ = 7+4√3 = |det| exact; p4m — every
  orientation-reversing coset a pure reflection (zero glide cosets);
  face/vertex/edge orbits 2/3/3 matching the primal's e = 3; tiled
  dual edge-to-edge. Census: Laves 22 → 23, 114 built-ins,
  126 memberships.
- 2026-11-20 — M121 Dual of 2-uniform (3³.4²; 3².4.3.4) ✅
  (`kuniform-dual-n16`, Laves tab) — the key-lock tiling:
  face-centroid dual of `kuniform-n16` — same 45°-rotated square
  lattice, det 6+3√3 inherited; 12 faces/cell over the primal's 12
  vertex orbits: 8 congruent pentagons (3².4.3.4 orbit; sides
  (3+√3)/6 ×4, 1/√3; angles 120/90/120/120/90) + 4 congruent
  pentagons (3³.4² orbit; sides (3+√3)/6, 1, (3+√3)/6, 1/√3, 1/√3 —
  the unit side crossing two squares' shared edge; angles
  120/90/90/120/120), both exact areas 1/2+√3/4; Σ = 6+3√3 = |det|
  exact; p4g — axis mirrors pure (meeting at the corner-2 point),
  both diagonal cosets true half-period glides, 4-fold centers at
  ((√3−1)/4, (5+√3)/4) + partners with no mirror through any of
  them; new Rust P4g probe arm (Case gained an axis_pt field); tile
  orbits 2 (8+4), vertex orbits 4, edge orbits 5. Census end state:
  Laves 23 → 24, 115 built-ins, 127 memberships.
- 2026-11-20 — M122 classification schema ✅: `TilingClass` +
  per-tiling classification table in tess-core (substitution family,
  inflation, point order, prototile count, reflections), cards
  composed from the schema, declared (measured-lattice) tab sorts —
  Pentagon types sequential 2–15 with cairo = type 4 and floret =
  type 5 joining as typed secondary members (PentagonTypes 12 → 14),
  Two-Uniform by vertex configuration with ₁/₂ pairs adjacent, Laves
  by rank regulars→proper→duals, Wallpaper by the group's
  conventional lattice (p1/p2 oblique … p3*/p6* hexagonal, fixing
  the M76 measured-lattice sections); Ctrl+wheel resizes browse
  cards (width 22–44, height at half, thumbnail cache keyed by size).
  Census: 111/123 → 111/125 at the commit (cairo/floret secondary
  memberships).
- 2026-11-20 — M123 preview-grid resizing everywhere ✅ (owner
  report: "the preview grid doesn't resize on mouse/trackpad or +/-"):
  TUI — the +/- keys (with =/_ variants) resize Browse-mode cards
  (previously only zooming the canvas in Render), shift+wheel joins
  ctrl+wheel as an accepted alias (several terminals swallow or strip
  Ctrl on wheel), Browse status bar advertises "+/- card size"; GUI —
  real card-grid zoom: ctrl+wheel / trackpad pinch (egui's
  zoom_delta, which already diverts ctrl-scroll away from scrolling,
  so the grid never scroll-jumps) and +/- keys scale the card target
  width across [150, 480] px with the preview image scaling along
  (4:3 kept; the fixed 168 px CARD_INNER_H retired for
  card_inner_h/card_total_h of the live image size; stale textures of
  other sizes pruned; the grid fills the window width exactly at
  every zoom level). Tests: TUI key/wheel/search-isolation; GUI
  scaling pins + real headless passes at default and zoomed sizes.
  800 tests at the commit.
- 2026-11-20 — M127 Golden triangle tiling (√−τ reptile
  substitution) ✅ (`golden-triangle`, Quasiperiodic): the right
  triangle (legs 1, √τ; hypotenuse τ) dissected by the altitude from
  its right angle into two similar children (scales τ^−1 and
  τ^−1/2, area law τ^−2 + τ^−1 = 1); complex √(−τ)-inflation
  viewpoint (λ = i√τ, λ² = −τ, λL = L ∪ S, λS = L) in exact
  K = Q(λ), λ⁴ = 1 − λ², embedding (a + bλ + cλ² + dλ³) →
  (a − cτ) + i√τ(b − dτ); uniform rule foot F = P + τ^−2(Q − P)
  (τ^−2 = 2 − τ exact); canonical vertex order carries chirality
  (flips every cut), class = parity of −e with hyp² = τ^(e+2);
  finite covered patch (seed L0), recentred, depth =
  clamp(ceil(−ln(E/τ)/ln τ), 5, 17), scale default 3.5 (chair
  framing); category Quasiperiodic on the Danzer–van Ophuysen 2000
  triangle-pair family (scope note in module docs); classify entry
  substitution / √(−τ) / 2000. Python battery: field axioms,
  prototile identities, exact altitude cuts, d ≤ 6 triangulation
  (2^d tiles, 2^(d−1) per class, exact area conservation, no
  crossings, strict PIP), junction census, chirality flip, exact
  child-rotation multipliers. Census: Quasiperiodic 10 → 11,
  120 built-ins, 134 memberships, 814 tests at the commit.
- 2026-11-20 — M128 Armchair tiling (L-tetromino rep-4) ✅
  (`armchair`, Nonperiodic): the chair-family rep-tile line's next
  member (PROPOSED.md §23d), mirroring the chair machinery — the
  L-tetromino "armchair" (2×3 bbox, area 4); the scale-2 inflated
  armchair has a unique L-tetromino dissection (exhaustive
  exact-integer enumeration: one child of each of the four
  orientations, rule forced); non-edge-to-edge (the canonical side-2
  parent carries a T-junction at (2,2)); limit-periodic (the depth-g
  block's only translation period (2^(g+1), 2^(g+1)), measured on
  the integer grid; Python period lattice (4,4)/(8,8)/(16,16)/(32,32)
  and T-junction counts 32/144/656/2736 per generation); 9 in-module
  tests + the standard trio. Census: Nonperiodic 4 → 5, 120
  built-ins, 134 memberships at the commit.
- 2026-11-20 — M129 Ammann-Beenker rhomb-triangle tiling ✅
  (`ammann-beenker-tri`, Quasiperiodic): Bielefeld's "Ammann-Beenker
  rhomb triangle" entry (PROPOSED.md §23b) — the A5 substitution's
  half-square triangles emitted as their own tile class instead of
  being paired back into squares: 3 prototiles (rhombus 0,
  R-triangle 1, L-triangle 2), same silver-mean deflation as the
  classic entry (hypotenuse-pairing step removed); module mirrors
  ammann_beenker.rs (rule tables, Q(√2) deflation, 8-rhombus star
  seed, STEP_CAP 20). Python battery (exact Q(√2), star depths 1–4):
  per-parent substitution covers, PF-orbit counts (24,16,16) →
  (136,96,96) → (792,560,560) → (4616,3264,3264), edge-to-edge
  growth, no interior overlaps, hypotenuse groups ≤ 2 with R–L
  paired, parity H = 2P + U, H/r → √2. Census: Quasiperiodic 11,
  120 built-ins, 134 memberships, 810 tests at the commit.
  Visual-by-proxy: TUI proto export 1016 tiles (436 rhombi + 580
  triangles, R/L 290/290).
- 2026-11-20 — doc-sync pass (this file): the Implemented census
  heading, tables and changelog brought level with the registry —
  122 tilings / 136 memberships pinned by
  `registry_groups_are_complete_and_canonically_ordered`; the
  paver-bonds table (which had absorbed the two-uniform, dual and
  pentagon rows without section headers) split into Paver bonds /
  Two-uniform / Two-uniform duals / Pentagon types / Paver tilings
  (M78–M85) sections; the 27 rows that had never landed here added
  (hankin-3-6-3-6, hankin-3-4-6-4; stack-bond, herringbone-45,
  basketweave-3; kuniform n2/n16/n3/n4/n14/n15; kuniform-dual
  n2/n16; pentagon-1/2/7; golden-triangle, armchair,
  ammann-beenker-tri). A tess-tilings guard test now fails when any
  registry id is missing from this section or from the README
  catalog table, or when the stated counts drift. Note: the
  M111–M129 tilings each landed with their own census lines on their
  own bases (the M122 schema landed on main before the M114–M121
  batch); the end state is the pinned 122/136 with per-tab
  [11,17,24,17,15,21,8,12,6,5].
- 2026-11-20 — M130: TUI params-strip repaint fix — the render-mode
  arrow branches for the params strip (Left/Right adjusting the
  pointed-at parameter, Up/Down moving the cursor) changed app state
  without setting the render-loop `dirty` flag, so the frame never
  repainted: parameter steps and cursor moves showed no feedback and
  the canvas kept the pre-adjust tiling until some other key
  dirtied the frame (found by visual testing: scale sat at "1" on
  screen while the param set read 1.2). Fix: set `dirty = true` in
  the four branches (the state-changing helpers in Browse —
  `move_cursor`, `walk`, `scroll_by`, `resize_cards` — already set
  it internally). Verified live on X11: scale 1 → 2 via 20 Right
  steps repaints each step (Penrose P3 tile count 130 → 53 with
  visibly larger rhombs), rotation 0° → 30° via Down + 6 Rights
  repaints rotated output (53 → 92 tiles); tess-tui suite 27/27,
  workspace 848/848.
- 2026-11-21 — M131: Girih bowtie tiling (72.72.216) ✅: the classical
  concave girih hexagon (papillon; unit edges on the 36° girih frame,
  interior angles 216°,72°,72° ×2) tessellates the plane alone —
  single-tile cmm CenteredRectangular lattice table, det(t1,t2) =
  area(tile) ≈ 1.314328 exact over K = Q(2cos π/10); interior vertex
  figure 72/72/216. 7×7-patch battery: shoelace area == det < 1e-15,
  interior edge occurrences shared exactly 2 (6-digit keys), vertex
  wedges closed-or-boundary, irrational-offset grid coverage.
  Registry 122 → 123 built-ins, memberships 136 → 137, per-tab
  [11,17,24,17,15,22,8,12,6,5].
- 2026-11-21 — M132: Girih rhombus tiling (72.72.108.108) ✅: the
  classical thin girih rhombus (72°/108°, unit edges on the 36°
  frame) tessellates the plane alone — single-tile cmm
  CenteredRectangular lattice table ⟨(1,0),(cos72°,sin72°)⟩,
  |det| = sin72° = tile area exact over K = Q(2cos π/10).
  7×7-patch battery: 84 interior / 28 boundary edge occurrences of
  196 (shared exactly 2), wedges closed-or-boundary, coverage once
  per sample. Registry 124 built-ins, memberships 138, per-tab
  [11,17,24,17,15,23,8,12,6,5].
- 2026-11-21 — M133: Girih decagon tiling (10.6.10) ✅: the classical
  regular girih decagon cannot close a figure alone (144° reflex
  pairing needs 144+72+144 = 360) — cell = 1 DEC + 1 BOW on a cmm
  CenteredRectangular lattice ⟨(0,−(1+√5)·S72), (5/4+3√5/4, √5·S72)⟩,
  det = 2a³−5a/2 ≈ 9.008536623 = DEC+BOW areas, exact over
  K = Q(2cos 18°); tile-level wallpaper probe (mirrors on both
  centered-rectangle axes, interleaved glides, rot180 off mirrors) →
  cmm. 7×7-patch battery: 313 interior / 158 boundary of 784 edge
  occurrences, wedges closed-or-boundary, 1600 irrational-offset
  samples covered exactly once. Assembly cross-check (exact-K):
  classic rosette DEC + 10 PENT — 0 overlaps, all 10 decagon
  vertices close at exactly 360° (144+108+108); DEC-cell DEC+BOW
  shares exactly 1 edge. Registry 125 built-ins, memberships 139,
  per-tab [11,17,24,17,15,24,8,12,6,5].
- 2026-11-21 — M134: Girih pentagon tiling (5.5.4.4) ✅: the classical
  regular girih pentagon leaves 36° gaps alone (108°×5) — cell = 2
  PENT (paired on a shared edge) + 2 HEX (shesh-band hexagons) + 3
  RHOMB on a cm CenteredRectangular lattice ⟨(−C36, −2·S72−S36),
  (2+√5, 0)⟩, det ≈ 10.547378392 = 2·PENT + 2·HEX + 3·RHOMB exact
  over K (exact-field tuple identity as the area certificate;
  float det within 1e-14 = 2 ulp); exactly one mirror family
  (72°, pentagon-pair axis) with interleaved glides, no rotations →
  cm. 7×7-patch battery: 765 interior / 136 boundary of 1666 edge
  occurrences (reconfirmed on the shipped tables with exact-K and
  6-digit keys), 1600 irrational-offset samples covered exactly
  once. Cross-table congruence: rhombus-table tile ≅ PENT-cell
  rhombi, DEC-cell bowtie ≅ bowtie-table tile. Registry 126
  built-ins, memberships 140, per-tab [11,17,24,17,15,25,8,12,6,5].
  Girih-primitive cluster complete (M131–M134): all five classical
  primitives now ship as periodic tables beside the quasiperiodic
  girih-qc entry.
- 2026-11-21 — M135: Half-hex tiling (limit-periodic substitution) ✅:
  Socolar's half-hexagon substitution (Bielefeld "half-hex"; cited
  Fre02 cut-and-project, GS87 Ex. 10.1.3) — one achiral prototile P1
  (trapezoid half of a unit hexagon, edges {2,1,1,1}), six rotation
  classes and no reflection class (mirror = translated rotation);
  λ = 2 into 4 children (orientation offsets {0,2,3,4}), substitution
  matrix S[j][i] = 1 iff (j−i) mod 6 ∈ {0,2,3,4}, PF eigenvalue
  4 = λ², char poly (x−4)(x−2)(x−1)²(x+1)² pinned by an exact
  720-permutation i128 expansion — which caught and fixed a real
  next_perm off-by-one (scan from i=4 visited 48/720;
  regression-guarded). Exact √3-field (u,v) integer-pair arithmetic
  end to end, f64 only at the emission boundary; depth d = 5..8
  picked by the view diagonal (4⁸ = 65 536 ≤ MAX_TILES), patch
  recentered by the presentation shift (2^d, 2^{d−2}). Battery: rule
  line green in all 6 orientations; depth counts 4^g with vectors
  [1,0,1,1,1,0]/[4,2,3,2,3,2]/[12,9,12,10,12,9]/[46,40,45,40,45,40];
  0 overlaps over 12/116/653/3017 tested nearby pairs; fine-grid
  coverage 52/200/784/3104 exact; nested d = 7 views bit-identical on
  intersections (containments B5⊂B1, B1⊂B2, B4⊂B2). Limit-periodicity
  measured: minimal x-period p = (3/2)·2^g = 6, 12, 24, 48, 96 at
  g = 2..6, strictly doubling per level (offset from the naive
  2^{g+1} by the depth-0 atomic tiling's pure-x period 3/2).
  Registry 126 → 127 built-ins, memberships 140 → 141, per-tab
  [11,17,24,17,15,25,8,12,7,5]; aperiodic family 5 → 6. Not a lattice
  table — no culling line.
- 2026-11-21 — M136: Pregnant chair tiling (rep-tile) ✅: the
  √3-inflation two-prototile rep-tile from the Bielefeld substitution
  index (E. Amezcua; rule salvage-pinned against the recovered
  pc_rule/pc_battery/pc_seed battery, C1 = x-mirror of the published
  figure) — large chair [0,3]×[0,2√3]∪[3,6]×[√3,2√3], small chair
  [0,2]×[0,√3]∪[0,1]×[√3,2√3]; the inflated large chair tiles as
  1 large + 6 small, the inflated small chair is exactly one large
  (area-conservative: 3√3·small = 9 = large). Exact-integer Z[√3]
  (i,j)-pair arithmetic throughout, floats only at render.
  Finite-depth approximant: two-chair seed blocks on the base period
  lattice, refined depth times; per-step culling by the proven
  orientation-agnostic superset box (√3^r·shape, half-extents
  6√3^r / 2√3^r); depth = octave quantization of the view extent, so
  panning/zooming keeps bit-identical overlapping tiles. Battery:
  seed-block exact cover, depth-4 block = 266 leaves (area law
  9nL+3nS = 18·3^d), depth-1 block = 14 tiles with 11 exact-zcmp
  T-junctions, single-seed d4 = 133 leaves = 55L+78S (area 729),
  chiral orientation census {0,2,6,7} (4 of 8 dihedral classes);
  12 exact module tests green. Nonperiodic tab 5 → 6, reptiles
  family 4 → 5. Registry 127 → 128 built-ins, memberships 141 → 142,
  per-tab [11,17,24,17,15,25,8,12,7,6]. Not a lattice table.
- 2026-11-21 — M137: Cyclotomic field layer — K₇ exact core
  (fields.rs) ✅: first landing of the §23e/§23i gate (design doc
  docs/cyclotomic-field-layer.md §7 step 1) — a generic degree-D
  exact-field layer (kmul convolution+reduction fold in i128 with
  loud overflow; knorm via fraction-free Bareiss Sylvester; ksign
  exact sign/order via interval-Horner bisection over a
  Sturm-certified dyadic isolating interval of b, steered by the
  EXACT sign of m(mid) — no floats in the engine) + the concrete
  K₇ = Q(2cos(2π/7)) core: minpoly x³+x²−2x−1, reduction
  b³ = 1+2b−b², b⁴ = −1−b+3b², isolating interval
  [2677868308/2³¹, 2677868309/2³¹] (all derived + certified in the
  scratch spike, re-asserted in Rust), and the P7 oblique frame
  (norm² = A²+B²+A·B·b, sine-free cross-sign, companion rotation
  R = [[0,−1],[1,b]]). 10 tests: minpoly zero-test; interval
  bracketing exact; frame battery (|U(k)|²=1, ΣU(k)=0, R^k
  consistency, float ≤1e−12); {7/1} and {7/3} star walks closing
  exactly with exact shoelaces 4+3b+b² and −8+b+5b²; the 29-element
  sign/order battery vs float; Sylvester norm identities. K₉/K₁₅ +
  the girih ROTM anchor follow (§7 step 2); first consumer family at
  step 3. No census change (registers no tilings; lib.rs gains
  exactly one line). Module carries #![allow(dead_code)] until a
  consumer family lands.
- 2026-11-21 — M138: Domino (table) substitution tiling ✅ (§23d):
  Lançon's limit-periodic domino substitution lands as ONE tiling,
  id `domino` ("Domino (table) substitution") — the Bielefeld entry
  says verbatim "Also known as 'table tiling.'", so "table" is an
  index alias, not a second entry. Pinned rule (entry
  https://tilings.math.uni-bielefeld.de/substitution/domino/): two
  domino prototiles on Z² — A = vertical 1×2, B = horizontal 2×1 —
  λ = 2 orientation-preserving into 4 children; substitution matrix
  S = [[2,2],[2,2]], column sums 4 = λ², PF eigenvalue 4 = λ², char
  poly x²−4x = x(x−4) pinned by exact 2×2 determinants; exact
  integer cell arithmetic on Z² end to end, floats only at the
  emission boundary; finite covered patch = the 2^d × 2^(d+1) block
  recentered on the origin, d = 5..8 picked by the view diagonal,
  nested views bit-identical on their intersection. Limit-periodicity
  measured, not asserted: the depth-g patch carries no proper
  within-patch period — it is itself the fundamental cell of the
  period-(2^g, 2^(g+1)) approximating periodic tiling: (2,4), (4,8),
  (8,16), (16,32), (32,64), (64,128) at g = 1..6, 2× per level
  ("full-block" manifest, kind-different from half-hex's in-patch
  p = (3/2)·2^g hierarchy). NOT cut-and-project / model-set: the
  entry states the dynamical spectrum has a continuous component
  ("Thus it cannot be a cut and project tiling") — Solomyak, ETDS
  17(3) 1997; Robinson, Indag. Math. 10(4) 1999, "On the table and
  the chair" — the PROPOSED §23d cut-and-project claim corrected
  accordingly. Battery: rule line (containment/disjoint/area),
  depth-2 figure blocks reproduced exactly (16 tiles each),
  zero-overlap single coverage (counts 4/16/64/256; ¼-cell grid
  points 128/512/2048/8192), period hierarchy, nested-view bit
  identity, default-view pin, trio
  coverage/rotated-scaled/determinism. Census: aperiodic family
  6 → 7; Aperiodic tab 7 → 8; built-ins 128 → 129; tab memberships
  142 → 143. Not a lattice table — no culling line.
- 2026-11-21 — M139: Cyclotomic field layer — K₉ + K₁₅ + the girih
  ROTM anchor (fields.rs) ✅: §7 step 2 of the design doc, fields.rs
  only (817 → 2123 lines), no census change. K₉ = Q(2cos(2π/9)) core
  (minpoly x³−3x+1; reduction rows per doc §2.1; isolating interval
  at 2⁻³¹; P9 frame; walks {9/1}, {9/4}) and K₁₅ =
  Q(2cos(2π/15)) core (minpoly x⁴−x³−4x²+4x+1; interval at 2⁻²⁶; P15
  frame; walks {15/1}, {15/7}; the exact √5-subfield probe
  b³−3b = 2cos(2π/5) — K₁₅ ⊃ Q(√5) pinned); L₁₀ = the girih quartic
  (a⁴ = 5a²−5, N(a) = 5) with the PERMANENT regression anchor: all
  20 shipped girih ROTM matrices rebuilt through the generic
  kmul::<4>/RED_L10 path at denominator /64 (girih-identical
  %64-assert-then-divide per product) and compared bit-for-bit
  against 80 pasted girih_qc integers — 20/20 exact. Generic layer
  extended (kbasis + koblique_norm2/dot2/cross/rot free fns; P7
  methods → behavior-preserving thin delegates); BISECT_CAP 10 → 4
  with the i128-envelope derivation in the doc comment (deg-4 worst
  case ≈ 2^125.6 < 2^127). All constants derived + Sturm-certified in
  the scratch spike (checkpointed at .scratch/fields-layer-k9-k15/ —
  derive_k9k15l10.py, self-contained, re-runs in ~2 min). Test
  battery: one generic machinery set called per field — 35 fields
  tests (10 K₇ + 10 K₉ + 11 K₁₅ + 4 L₁₀): minpoly zero-tests +
  float ≤1e−12; exact interval bracketing; frame batteries; star-walk
  closure + centered equivariance + exact shoelaces; sign/order
  batteries vs float; norm identities; ROTM anchor. Next: §7 step 3 —
  the first consumer family (GLB generalized binary n = 7, the
  cheapest XL; quasiperiodic-family landing).
- 2026-11-21 — M140: 2-uniform (3³.4²; 3².4.3.4)₂ `kuniform-n17` ✅
  (§2, the 2-uniform 20-list — n17 was the last missing 2-uniform
  sibling on the list alongside n6/n7): variant 2 of the Wikipedia
  33344-33434 two-uniform entry (File:2-uniform n17-1.svg — the −1
  filename-suffix trap pinned; the wiki n-numbers are not row-major,
  the file links are authoritative), the pgg sibling of M119 n16.
  12 tiles/cell (4 unit squares + 8 equilateral triangles in two
  4-orbits, seeds 0/1/2), edge = 1, area 4+2√3 = |det|; exact Q(√3)
  via the family H/S3 consts. Rectangular right-handed lattice
  b1 = (½, 1+√3/2), b2 = (−2−√3, 1) (b1 ⊥ b2 exactly, |b2| = 2|b1|);
  the Python coset audit proves L is the TRUE primitive period
  lattice (0 of 12 square-centroid coset reps and 0 of 1942 short
  shifts qualify as extra periods — no index-2 superlattice, the
  emission cell is the true cell). pgg measured, not declared: 4
  two-fold centers/cell on the half-period grid in exactly 2 group
  orbits with 2(c1−c2) = b1+b2 exact; one glide per axis (g² = T
  axis); 0 reflections (295 of 1097 bisector candidates
  full-checked) — pgg, not cmm. Torus census t = 3 tile orbits
  (4+4+4), e = 6 edge orbits (4+4+4+4+2+2), v = 2 vertex orbits
  (4+4) — matches the wiki's 3-isohedral/6-isotoxal data. Vertex
  figures 33344 (156) + 33434 (136) over the ±3 patch, both
  self-reverse, all 495 patch vertices valency 5; all 8 orbit reps
  pinned in the Rust vertex-figures test. Battery spike6.py (stdlib
  only, 18.6 s, all green) checkpointed at .scratch/kuniform-n17/;
  pin values permanently encoded in the Rust tests. Culling
  genuinely covered: the entry was added to the family
  lattice_tilings() list (the lib.rs extend is per-family), the
  brute-force guard runs n17. Census: TwoUniform tab 17 → 18;
  kuniform family 30 → 31; built-ins 129 → 130; memberships
  143 → 144. Still missing from the closed 20-list: n6, n7.
- 2026-11-21 — M141: Period doubling (2D) `period-doubling` ✅
  (§23d, the marginal-supersubstitution cluster): the 2D product of
  the 1D period-doubling substitution a → ab, b → aa (Bielefeld entry
  pinned live — 1D-only, internal space the 2-adic integers,
  Frettlöh–Sing). σ⊗σ on Z² unit squares: 4 prototile label classes
  (aa/ab/ba/bb, class = 2·w[col] + w[row], seeds 0–3) over ONE square
  prototile; λ = 2 into a 2×2 frame, child (c,r) label =
  (σ(x)_c, σ(y)_r); substitution matrix
  S = [[1,2,2,4],[1,0,2,0],[1,2,0,0],[1,0,0,0]] (column sums all 4 =
  λ²), PF eigenvalue 4, char poly x⁴−x³−12x²−4x+16 (eigenvalues
  {4, 1, −2, −2}) pinned by exact i64 24-permutation determinants
  (permutation count asserted — the M135 certification-guard lesson).
  Limit-periodic via approximating periodic tilings: the depth-g patch
  is the fundamental cell of the period-(2^g, 2^g) approximant,
  measured (2,2) … (64,64) at g = 1..6 — the ratio-1 square manifest
  that distinguishes it from domino's ratio-2 (2^g, 2^(g+1)); no
  proper within-patch period. Exact integer arithmetic on Z² end to
  end; depth rule = octave quantization of the view extent with
  patch-stability (nested-view bit-identity) tested. Battery: stdlib
  spike (substitution consistency g = 1..5, 0-overlap +
  irrational-shift coverage g = 1..4, label censuses S^g·e_aa =
  [1,1,1,1] → [9,3,3,1] → [25,15,15,9] → [121,55,55,25]) + 15/15 Rust
  tests. Classification mirrors domino (Aperiodic tab, method
  substitution, "limit-periodic"); the dispatch brief's draft
  "Nonperiodic" category was wrong — the worker's STOP branch caught
  it against the domino.rs/half_hex.rs precedent before coding. Spike
  checkpointed at .scratch/period-doubling-2d/. Census: Aperiodic tab
  8 → 9; aperiodic family 7 → 8; built-ins 130 → 131; memberships
  144 → 145. Remaining in the cluster: Thue–Morse 2D, period tripling
  (queued); Squiral (parked — rule-image-only source AND an
  infinite-edge prototile).
- 2026-11-21 — M142: Tangram `tangram` ✅ (§23d rep-tile dissection,
  the salvage wave's fourth landing): the classic five-prototile
  tangram (S M L Q P, u²-areas 1/2/4/2/2) as an area-conserving λ=√2
  substitution — S→{M}; M→{L}; L→{M,Q,P,S,S}; Q→{M,S,S}; P→{M,S,S}
  (sum of child areas = parent, no L child); A-matrix
  rows (S,M,L,Q,P): S (0,0,2,2,2), M (1,0,1,1,1), L (0,1,0,0,0),
  Q (0,0,1,0,0), P (0,0,1,0,0). Seed pinned by determinant search:
  two S triangles tile the √2×√2 square (S twist 0 at (0,0), S twist
  4 at (√2,√2), det=2) — the all-5-prototile seed search was negative
  for det ≤ 40; first L at g=4, all five prototiles at g=5.
  Homochiral P+: every substitution row is rotation-only and the seed
  has no P, so the P− mirror class is unreachable from the seed
  (P+ census = c_g[P] at every depth, P− = 0). Non-edge-to-edge with
  inherent T-junctions measured 0,0,0,6,10,18 over g=0..5; growth
  census g=0..19 = 2,2,2,10,18,26,66,138,242,506,1058,2026,4050,8282,
  16386,32586,65714,131258,261602,524458. Coordinates run on exact
  Z[√2] u-pairs end to end (√2·(a,b) = (2b,a)); floats only at
  emission; octave depth quantization from view extent with AABB
  culling sound because children ⊂ parent. Battery: Python spike +
  battery (zero-overlap exact Sutherland–Hodgman, 1521-point period
  spot-check g=2..5, chirality census, dissect-rule table pinned vs
  dump) + 12/12 Rust tests (9 exact-arithmetic module tests incl.
  substitution census over all proto×twist + the standard trio).
  Worktree landed on a stale base (M138: TwoUniform 17, built-ins
  129) — deltas re-derived against current main at integration:
  reptiles family 5 → 6; Nonperiodic tab 6 → 7; built-ins 131 → 132;
  memberships 145 → 146. Category stays Nonperiodic (limit-periodic;
  no Aperiodic evidence). Spike checkpointed at .scratch/tangram/.
- 2026-11-21 — M143: Thue–Morse (2D) `thue-morse` ✅ (§23d, the
  marginal-supersubstitution cluster's second landing): the 2D product
  of the classic 1D Thue–Morse morphism τ: 0 → 01, 1 → 10 (Bielefeld
  entry "Thue Morse" pinned live — 1D-only, 2 prototiles, Thue/
  Prouhet/Morse; the 2D rule pinned against JS99 = Allouche & Shallit,
  *The ubiquitous Prouhet-Thue-Morse sequence*, Springer 1999).
  τ⊗τ on Z² unit squares: 4 prototile label classes (00/01/10/11,
  child (c,r) of parent p = 2x+y gets class 2·(x⊕c) + (y⊕r), seeds
  0–3) over ONE square prototile; λ = 2 into a 2×2 frame. Substitution
  matrix S = the all-ones 4×4 — the Steinhaus property: every parent
  block contains each child class exactly once; column sums all 4 =
  λ², PF eigenvalue 4, char poly x⁴ − 4x³ (eigenvalues {4, 0, 0, 0},
  rank 1) pinned by exact i64 24-permutation determinants at
  x = 0..6 = [0, −3, −16, −27, 0, 125, 432]. THE distinguishing
  signature vs domino (M138, ratio-2 manifest) and period-doubling
  (M141, ratio-1 manifest): aperiodic at every depth — the depth-g
  patch carries NO proper translation period, measured g = 1..6 with
  all (g+1)²−1 proper candidate shifts rejected (3/8/15/24/35/48 per
  depth, 133 cumulative, zero survivors; each killed by the class-0
  (0,0) cell since w[2^k] = 1); singular continuous diffraction (JS99),
  not pure point. Classification: Aperiodic tab, method substitution,
  translational status "aperiodic", source "Allouche & Shallit".
  Exact integer arithmetic on Z² end to end; depth rule = octave
  quantization of the view extent copied from period-doubling;
  nested-view bit-identity tested. Battery: stdlib spike (word
  popcount closed forms g = 0..6, all-ones matrix by enumeration,
  pinned rule tuples, char-poly pins, consistency g = 1..5,
  0-overlap + coverage fine-grid/irrational-offset, no-period
  manifest, band simulation) + 15/15 Rust tests (11 in-module + the
  standard trio). Spike checkpointed at .scratch/thue-morse-2d/.
  Census: Aperiodic tab 9 → 10; aperiodic family 8 → 9; built-ins
  132 → 133; memberships 146 → 147. Remaining in the cluster: period
  tripling (queued — its Bielefeld entry has an empty Info section;
  rule must be reconstructed from the image + literature);
  Squiral (parked).
- 2026-11-22 — M144: Golden rhomboid `golden-rhomboid` ✅ (§23a, the
  Q(√φ) golden family; Andritz cluster; Bielefeld entry
  "golden-rhomboid-triangle" pinned live): the third Andritz-family
  φ-substitution — equilateral triangles side 1 (Y) and side φ (O)
  plus the 60/120 rhombus 1×φ (R); rules Y → O, O → O+Y+R, R → R+2O
  (areas 1 : φ² : 2φ in √3/4 units, all identities exact). Count
  matrix [[1,1,0],[2,1,1],[0,1,0]] in (R,O,Y) order, char poly
  λ³−2λ²−2λ+1, PF eigenvalue φ² pinned as an exact Q(√5) root
  (φ² = (1,1)). Exact 4-tuple Q(√5) arithmetic end to end (x =
  (a₀+a₁φ)/2, y = (b₀+b₁φ)·√3/2, φ·(a₀,a₁) = (a₁,a₀+a₁); floats only
  at emission). 18 anchored orientation classes (Y_k 0–5, O_k 6–11,
  R_A/B_k 12–17) collapsing to 10 unanchored sets under the
  authorized 120°-rotation quotient — used only as dissection
  distinctness keys; SHAPES/RULES stay anchored; live classes
  {0,1,6,7,12,14,15,16} pinned by d4/d12 censuses (13, 17
  unreachable). Single-seed unbounded growth: depth d covers
  φ^d·R₀ exactly, union = the 60° wedge {y ≥ 0, y ≤ √3·x} (views
  outside the wedge are background, no message); MAX_DEPTH 12
  (N₁₂ = 134 209 ≤ 250 000). T-junctions intrinsic to the
  substitution (first at depth 2: 2 points / 5 incidences; every
  T-point closes to exactly π on both sides in π/3 units) — a valid
  gap-free/overlap-free partition, NOT face-to-edge. Battery: stdlib
  spike (18/18 exact rule dissections — area sum, child-in-parent, no
  proper crossing/partial overlap/strict-inside vertex, co-oriented
  sequential boundary edges; depth count vectors (R,O,Y) d0..d12
  pinned; area law (0,4)·φ²ᵈ exact every depth; T-closure d2/d3/d4/
  d12; region-edge boundary partition d4/d12; Bielefeld patch
  cross-check 1525 Y : 4012 O : 2477 R, report-only) + 12/12 Rust
  tests (3-test trio + 9-test battery); battery's durable copy at
  tests/golden_rhomboid_battery_reference.py; spike checkpointed at
  .scratch/golden-rhomboid/. Census: Quasiperiodic tab 12 → 13;
  quasiperiodic family 11 → 12; built-ins 133 → 134; memberships
  147 → 148. Remaining in the Andritz cluster: Bowtie–Hexagon family
  (§23f, 4 entries, unblocked by the M131–M134 girih tables).
- 2026-11-22 — M145: 2-uniform duals n4/n3 `kuniform-dual-n4` +
  `kuniform-dual-n3` ✅ (§23k, the (4⁴; 3³.4²)₁/₂ cmm dual pair — the
  first of the two missing subscripted pairs the audit flagged; the
  (3⁶; 3³.4²)₁/₂ pair n14/n15 queues next): face-centroid duals of
  the in-repo exact primals via the oracle-validated `dual()` helper
  (M98/M102/M106/M120/M121 precedent), Q(√3/2) exact end to end.
  dual-n4: same centered-rectangular lattice ⟨(1,0),(1/2,2+√3/2)⟩ as
  the primal, det 2+√3/2; 3 faces/cell over the primal's 3 vertex
  orbits — 2 congruent pentagons (sides 1/√3 ×2, (3+√3)/6 ×2, 1;
  area 1/2+√3/4) over the two 3³.4² orbits + 1 unit square over the
  4⁴ orbit; Σ = |det| exact, edge-to-edge. dual-n3: det 3+√3/2; 4
  faces/cell — 2 pentagons (same shape) + 2 unit squares; Σ = |det|
  exact, edge-to-edge. Measured group cmm on BOTH — inherited from
  the registered Cmm primals, pinned by the exact S(g) audit with the
  cmm-vs-pmm discriminator (off-mirror 2-folds at (1/4,·) and
  (3/4,·)) and genuine h/v glide families; the primals' Cmm pins
  independently re-confirmed by the same audit. Spike journey
  documented with 5 programmatic retractions (an interim pmm/Pmm
  verdict was a buggy-lattice-reconstruction artifact — the fixed
  exact audit killed it; a coverage "failure" was an audit-range
  artifact, 0 bad points at the corrected bounds). Battery: stdlib
  spike (face censuses, exact areas, Σ = |det|, side²-class congruence
  with orbit-key margins ~2e-07, group audit run3 EXIT=0,
  coverage diagnostics) + 6 Rust tests (one trio per dual) +
  HARDENING: the shared Pmm/Cmm arm of `duals_match_measured_groups`
  gains a glide-closure probe (R180∘mirror at the cell-center 2-fold)
  — all 4 pmm/cmm cases pass, zero existing-test flips. Seeds [0,2,0]
  (n4) / [0,2,0,2] (n3) pinned by `dual_pattern_mode_is_proper_coloring`.
  Census: Laves tab 24 → 26 (duals are Laves-tab primaries); kuniform
  family 31 → 33; built-ins 134 → 136; memberships 148 → 150.
  Remaining §23k: the (3⁶; 3³.4²)₁/₂ pair (duals of kuniform-n14/
  kuniform-n15) — brief next; n6/n7 primals (the other 20-list gap).
- 2026-11-22 — M146: Period tripling (2D) `period-tripling` ✅ (§23d,
  the marginal-supersubstitution cluster's third landing — completing
  the ratio ladder 1/2/3): the rule was RECONSTRUCTED from the
  Bielefeld rule image ("period-tripling-2d", Info section empty — no
  tags, no references, nothing citable; a two-stage worker job: rule
  reconstruction from the image, then implementation from the pinned
  brief). The reconstruction was proven programmatically: the entry's
  patch image matches the simulated depth-4 tiling at exactly the
  predicted period-lattice offsets (81 offsets on the main diagonal =
  {(Δx,Δy): Δx ≡ Δy mod 81}; the depth-5 tiling at the two predicted
  cosets; the color-swapped reading at zero). Pinned rule: ONE unit-
  square prototile, 2 label classes (A gray, B blue), λ = 3 into 9
  children — A → 3×3 with B on the main diagonal (6A+3B), B → 3×3 all
  A; S = [[6,9],[3,0]], column sums 9 = λ², PF 9 = λ², char poly
  x²−6x−27 = (x−9)(x+3), second eigenvalue −3 = −λ — the MARGINAL
  case, pinned by exact 2-permutation determinant. NOT a σ⊗σ product:
  the 1D shadow σ: A → ABA, B → AAA (matrix [[2,3],[1,0]], char poly
  (x−3)(x+1)) is pulled back along x+y — the 3-adic cousin of
  period-doubling's A → AB, B → AA. Limit-periodic via approximating
  periodic tilings: period lattice exactly ⟨(1,−1), (3^g, 0)⟩
  (measured g = 1..5, sizes 3/9/27/81/243, no other periods) —
  period-1 along (1,−1) at every depth, axis-aligned (3^g, 3^g)
  strictly tripling per level (the ratio-3 signature completing
  domino's ratio-2 and period-doubling's ratio-1); the marginal second
  eigenvalue leaves exactly one ambiguous line — x+y = 0 carries B at
  odd depth / A at even depth, two limit tilings up to translation.
  Closed form: world cell (x,y) is B ⟺ v₃((x+y) mod 3^d) odd
  (v₃(0) := d). d = 5 single depth band (9^5 = 59049 ≤ MAX_TILES);
  emission x0 = c−121, y0 = 121−r; exact Z² arithmetic end to end,
  floats only at emission. Classification: Aperiodic tab (the
  category-trap from M141 pre-empted — all 9 prior family members
  verified Aperiodic before dispatch), method substitution,
  translational status limit-periodic, source None (image-derived).
  Battery: 14/14 Rust tests (10 module + 4 family block — char-poly
  pins x = 0..9, period manifest g = 1..5 strictly 3×, full-lattice
  census g = 1..4, g = 5 1D reduction with transverse period exactly
  243, defect-line parity, preview census A = 84/B = 36 over 120
  cells, nested-view bit-identity 5 windows) + the recon spike's
  measured pins. Census: Aperiodic tab 10 → 11; aperiodic family
  9 → 10; built-ins 136 → 137; memberships 150 → 151. The §23d
  marginal-supersubstitution cluster is now complete except Squiral
  (parked: rule-image-only source AND infinite-edge prototile).
- 2026-11-22 — M147: 2-uniform duals n14/n15 `kuniform-dual-n14` +
  `kuniform-dual-n15` ✅ (§23k COMPLETE — the (3⁶; 3³.4²)₁/₂ pmm/cmm
  pair, the second and final missing subscripted pair; §23k's
  audit-discovered duals all landed with M145+M147): face-centroid
  duals of the in-repo exact primals via the oracle-validated `dual()`
  helper, Q(√3) exact end to end. dual-n14: same primitive rectangular
  lattice ⟨(1,0),(0,1+√3)⟩ as the primal, det 1+√3; 3 faces/cell over
  the primal's 3 vertex orbits — 2 congruent pentagons (sides 1/√3 ×2,
  (3+√3)/6 ×2, 1; area 1/2+√3/4) over the two 3³.4² orbits + 1 regular
  hexagon (side 1/√3, area √3/2) over the 3⁶ orbit; Σ = |det| exact,
  edge-to-edge. Measured group pmm — all four 2-folds ON the mirror
  intersections, no off-mirror 2-folds, no true glides (the pmm
  signature; the new M145 glide-closure probe in
  `duals_match_measured_groups` verifies the negative). dual-n15: same
  centered-rectangular lattice ⟨(1,0),(1/2,1+3√3/2)⟩, det 1+3√3/2; 4
  faces/cell — 2 pentagons (same shape) + 2 regular hexagons; Σ =
  |det| exact, edge-to-edge. Measured group cmm — off-mirror 2-folds
  at (1/4,1+3√3/4) and (3/4,1+3√3/4) (the cmm-vs-pmm discriminator)
  plus genuine h/v glide families. Seeds [0,0,2] (n14) / [0,0,2,2]
  (n15) pinned by `dual_pattern_mode_is_proper_coloring`; case-driven
  batteries (convexity, edge-to-edge, area, primal-vertex-orbit
  correspondence, group matching) auto-cover both new cases. Battery:
  stdlib spike (face censuses, exact areas, Σ = |det|, group audit on
  both, seed search) + 6 Rust tests (one trio per dual). Census:
  Laves tab 26 → 28 (duals are Laves-tab primaries); kuniform family
  33 → 35; built-ins 137 → 139; memberships 151 → 153. §23k is now
  closed; the 2-uniform 20-list gap is down to the n6/n7 primals.
- 2026-11-22 — M148: 2-uniform primals n6/n7 `kuniform-n6` +
  `kuniform-n7` ✅ (the two [3.4².6; 3.6.3.6] forms — the LAST gap in
  the closed 2-uniform 20-list; the list is now COMPLETE in-repo):
  exact Q(√3) LatticeTiling data tables, one cell each, det 2+2√3.
  n6 (the ₂ form, Wikipedia `2-uniform n6`): point-touching flat-top
  unit-hexagon rows alternating with full unit-square rows, each
  inter-hexagon gap holding a counterposed up/down unit-triangle pair
  sharing the hexagon touch point as apex; CENTERED-rectangular
  lattice ⟨(2,0),(1,1+√3)⟩ (conventional cell 2×(2+2√3), centering
  vector (1,1+√3)); 5 tiles/cell (1 hex + 2 squares + 2 triangles,
  seeds 0–4); measured cmm — 2 two-folds/cell, one OFF the mirror
  lines at (0,1/2+√3) (the cmm-vs-pmm discriminator), true glides
  both axes. n7 (the ₁ form): the same 5-tile set with OPPOSITE
  triangle orientations — re-derived from the wiki SVG (a pure x-shift
  of n6 was tried and produced wrong vertex figures — the dead end is
  documented in the scratch NOTES); PRIMITIVE rectangular lattice
  ⟨(2,0),(0,1+√3)⟩, b1 ⊥ b2; measured pmm — 4 two-folds/cell all ON
  the mirror intersections, no true glides. Both forms: vertex figures
  3.6.3.6 (1 class) + 3.4².6 in two cyclic orderings ("3446"/"3644");
  exact enumeration gives 5 tile orbits per form vs the wiki's
  t = 3 (n6) / t = 4 (n7) — reported as a deviation per the n20
  precedent (e = 4 quoted, not re-enumerated). GUARD VALIDATION: the
  first n6 draft declared LatticeKind::Oblique and
  `declared_symmetry_is_legal_and_matches_the_measured_lattice`
  correctly rejected it ("cmm does not permit lattice kind oblique")
  — fixed to CenteredRectangular (n3 precedent); the legality guard
  bites. Battery: stdlib spike (Σ = |det| residual 0.0, edge-parity
  map 855 edges = 90 boundary + 765 shared, fine-grid coverage
  43560/82000 pts exactly once, orbit census 5/form, closure 10/10,
  exact group audit 2.1 s, pinned vertex-figure censuses) + 6 Rust
  tests (one trio per form) + exact Rust-tuple-vs-spike cross-check.
  Both entries landed in the family `lattice_tilings()` list (culling
  genuine). Census: TwoUniform tab 18 → 20 (the latent app_ui pins
  fired as predicted); kuniform family 35 → 37; built-ins 139 → 141;
  memberships 153 → 155. The 2-uniform 20-list is complete: the
  kuniform family's primal arc closes with 20 primals + 17 duals.
- 2026-11-22 — M149: GLB binary n = 7 `glb-binary-n7` ✅ (Pautze's
  generalized binary family at n = 7 — Hibma 2015 arXiv:1509.02053 /
  Pautze 2017 Symmetry 9(2) doi.org/10.3390/sym9020019; Bielefeld
  "generalized_binary"; ROADMAP §23e re-scope landed — the K₇
  cyclotomic layer's FIRST consumer, M137/M139 fields):
  three 7-fold rhombi (acute angles π/7, 2π/7, 3π/7; odd n gives
  (n−1)/2 = 3 prototiles), inflation λ = √(2+2cos(π/7)) =
  2cos(π/14) ≈ 1.9499, non-Pisot. Refinement law: per-parent
  refinement is a TWO-CHOICE pool (shape 1 → {1,6}, 2 → {5,2},
  3 → {3,4}) forced by compatible meshing at depth ≥ 2 — the pools
  are a derivation result beyond the published one-rule scheme, and
  eps-complementarity cascades through arbitrarily long adjacency
  chains, so NO local (shape, class) map drives refinement (probed
  and refuted, d_hier 6/7 key conflicts); certified generator =
  deterministic per-level DFS, all-pairs interior disjointness +
  eps-complementary bend bits on shared parent edges (compat
  ε_A + ε_B = 1), with the unculled parity battery pinning that
  spatial culling of the refinement frontier is UNSOUND. Arithmetic:
  K₇-twist pairs — every vertex (k₁, s₁k₂) ∈ K₇², K₇ = Q(b),
  b = 2cos(2π/7), dyadic denominators D = 2 (depth-stable), float
  emission only, all 6 488 certificate vertices on the even π/7
  class grid (0 odd at the depth-4 certificate); fan-area law: total
  twist area 2λ^{2d} exact per valid assembly; unculled growth
  3/10/35/126/462 (M^d row sums, M = [[2,1,0],[1,2,1],[0,1,3]],
  PF eigenpair λ²·v with v = (1, b²+b−1, b+1)). DEPTH CAP 5 — the
  deepest level constructed AND certified: σ²…σ⁵ pass the full
  staircase boundary certificate (single boundary cycle of 4·2^d
  even unit segments, consecutive pairings, closure on φ^{d−1}(B₀),
  exact area), while at depth 6 the candidate search exhausts — a
  legal patch need not admit a legal refinement. Deviation from the
  brief's depth-9 window policy, evidence-backed: tiles are
  unit-edge at every level over the fixed cell domain B₀ = φ(V)
  (bbox ≈ 3.43 × 1.65 cell units, presented bbox-centered), so depth
  sets fineness only — d = 5 resolves ≈ 13 tiles/cell-unit, finer
  than any view the area pre-guard admits; the cap also cut the
  module suite 5 min → 41 s. σ² census per fan pick: 16 two-choice
  combos, 9 disjoint-only, 4 meshed — disjointness alone NOT
  sufficient, eps-compatibility load-bearing. Tags: finite rotations
  + polytopal rhomb tiles; Pautze notes no Dₙ-symmetric patches; no
  pure-point claim. Pipeline: the rule was CERTIFIED in a prepass
  before implementation (λ = 2cos(π/14), 4-sector fan placement law
  = Pautze eq 78, even rules required for meshing, K₇-twist
  certificate 8816 vertices / 160 patches — the "module ≠ certified
  chain" divergence seen mid-development was a twist→poly conversion
  bug, fixed e-aware; the assembly tree provably branches, 8 valid
  σ³ per σ² set). Hygiene: fields.rs blanket allow(dead_code) → 41
  per-item allows as the module consumes the K₇ slice (fields tests
  35/35 unchanged). Battery: 12 module tests (σ⁵ pins: 462 tiles +
  area law + even grid + e ≤ 1; view bands preview 0.5570 /
  CLI 0.6238 ± 0.02) + standard registration surfaces. Census:
  Quasiperiodic tab 13 → 14; quasiperiodic family 12 → 13; built-ins
  141 → 142; memberships 155 → 156.
- 2026-11-22 — M150: Octiamond reptile `octiamond-reptile` ✅ (Bielefeld
  substitution index entry "Octiamond Reptile" — Folklore, Info section
  empty; rule reconstructed from the rule image and pinned by a UNIQUE
  exhaustive partition of the 3×-inflated 72-cell seed trapezoid TRAP3Q
  into 9 unit octiamonds, cross-confirmed per-component against the
  Bielefeld rule image, scores 0.911–0.991 vs runners-up ≤ 0.892; the
  blue-marked child is I+(2,2)): one trapezoidal 8-triomino prototile Q
  (8 unit triangles) on the triangular lattice, rep-9 with λ = 3,
  substitution matrix [9] → 9^n tiles, PF 9 = λ², all 12 orientation
  classes reachable (12×12 class matrix, rows AND columns sum to 9).
  Non-edge-to-edge — T-junctions INHERENT: measured census **8** (edge,
  foreign-corner) incidences in the rule's own depth-1 dissection
  (16 corner/edge pairs), seed-block ladder 18/226/2202/20286/183974
  over generations 0–4. The recon brief's 0-pin was a VACUOUS-metric
  artifact (unit-step boundary cycle — reads 0 for any patch, sphinx
  gen-1 included), adjudicated at integration with a hand-checked
  counterexample ((4,2) is a corner of R180+(4,2) and I+(4,0) strictly
  interior to I+(2,2)'s bottom edge) and machinery validated by
  reproducing the repo-pinned sphinx ladder 0/2/16/78/344 exactly;
  STOP protocol applied, measured pins landed. 12×6 parallelogram seed
  block = TRAP3Q ∪ R180 image (18 tiles, 144 cells, census-verified
  class multiset {1:2, 2:5, 4:1, 5:1, 6:1, 7:1, 9:5, 10:2}) tiles the
  plane exactly once under ⟨(12,0),(0,6)⟩; L2 nesting verified under
  the λ-scaled framing (0 overlaps, union 648/648, 81 distinct
  grandchildren — the brief's `3·t_j` grandchild formula was an index
  error, corrected to `3·t_i`); the Bielefeld patch's 1142 nine-tiled
  trapezoid panels form 6 table types (frequencies 259/196/186/183/
  162/156, one per conjugacy orbit of 12), all L1+L2-clean — iterable
  substitution structure in the patch. Aperiodic: no lattice period in
  any of the 4 patch crops (recon s25/s25b) →
  `TilingCategory::Nonperiodic`, translational "aperiodic" (NOT
  limit-periodic; the tile set admits periodic tilings, no einstein
  claim). Exact ℤ-lattice arithmetic end to end (H = √3/2 at emission
  only), tri-section-anchored depth quantization (EXTENT_UNIT 5.0,
  band (15,45] → depth 2), MAX_TILES 250_000 with pre/post guards.
  Battery: 11 in-module tests (L1 partition 72/72 max-cov 1 + rule
  uniqueness, L2 audit 81 distinct/0 overlaps, orientation closure 12,
  class matrix doubly-stochastic ×9, conjugation over all 12 parents,
  seed block 144/144 + plane tiling 0 missing/0 dups, T-junction +
  ladder census pins, growth battery) + 3 standard trio tests.
  Verification: cargo check --workspace zero warnings; cargo test
  --workspace 1059 passed / 0 failed. Census: Nonperiodic tab 7 → 8;
  reptiles family 6 → 7; built-ins 142 → 143; memberships 156 → 157.
- 2026-11-22 — M151: Andritz bowtie-and-hexagon `andritz-bowtie-hexagon`
  ✅ (Tilings Encyclopedia "Andritz bowtie and hexagon", Feb 2016 —
  Andritz 2016 fivefold substitution; islamic family, Quasiperiodic
  category): two unit-edge girih prototiles (bow-tie + elongated
  hexagon), inflation φ², substitution matrix [[2,3],[3,5]] with PF =
  φ⁴. Exact ℤ[ζ₅] σ-frame walk: the rule was derived in an exact Python
  prototype against the decoded Bielefeld reference patch (646 tiles,
  1383 ring-exact vertices) and re-verified in Rust — ring-exact unit
  edges and areas, the exact 253-pose inner patch reproduced
  pose-for-pose (both directions), level growth 27 → 168 → 1160, exact
  edge census (every interior edge shared by exactly 2 tiles) out to
  radius 8 at level 1 and 20 at level 2; edge-to-edge at every level.
  generate() runs a region-filtered wavefront BFS whose work stays
  linear in the view area via the inverse-image σ⁻¹ box chain. Battery:
  5 structural module tests + standard trio. Verification: cargo check
  --workspace zero warnings; cargo test --workspace 1068 passed / 0
  failed. Census: Quasiperiodic tab 14 → 15; islamic family 26 → 27;
  built-ins 143 → 144; memberships 157 → 158.
- 2026-11-22 — M152: Andritz 10gon-1 `andritz-bowtie-hexagon-10gon-1`
  ✅ (Tilings Encyclopedia "Andritz bowtie and hexagon 10gon-1", Feb
  2016 — the decagon-bearing member of the bowtie-hexagon fivefold
  family; islamic family, Quasiperiodic category): three unit-edge
  girih prototiles (bow-tie, elongated hexagon, regular decagon),
  inflation φ², substitution matrix [[2,3,0],[2,2,1],[5,0,6]] with PF
  = φ⁴. Exact ℤ[ζ₂₀] σ-frame walk: the rule was derived from the girih
  edge graph of the decoded Bielefeld reference patch (edge-BFS over
  ℤ[ζ₂₀], 3280/3280 shared-edge label agreement, zero conflicts) and
  cross-checked by per-instance tuple equality of every slot offset
  (26/26 bow-tie rows, 10/10 hexagon rows, 16/16 decagon flowers,
  22/22 identical taus). The frame rotates with the parent (ψ_B(r) =
  2r+3+10((r+1)%2), ψ_H(r) = 2r+8+10(r%2)); the decagon row is
  absolute (center + five edge-sharing petals at 2·apothem + five gap
  bow-ties), and decagon children carry no rotation; edge-to-edge at
  every level. Rust ring arithmetic validated against the Python
  Z[ζ₂₀] reference (kmul over t⁰…t¹⁹); the frame fixed point o is a
  walk invariant. Battery: structural module tests (unit edges +
  areas + C₂ symmetry, PF = φ⁴ + row-area identities < 1e-12, walk
  sizes [14, 86, 604], 54-pose decoded inner disk matched as sets both
  directions, exact edge census at levels ≤1 and ≤2, far-view graceful
  failure) + standard trio. Verification: cargo check --workspace
  zero warnings; cargo test --workspace 1077 passed / 0 failed.
  Census: Quasiperiodic tab 15 → 16; islamic family 27 → 28; built-ins
  144 → 145; memberships 158 → 159.
- 2026-11-23 — glb-binary-n7 plane-filling presentation (M149
  follow-up, no new tiling — non-M): `generate()` upgraded from the
  certified single-domain B₀ core (island, ~0.3% default-view
  coverage) to a PLANE-FILLING presentation matching the
  Penrose/Ammann–Beenker class: the parent patch is the seed-rhombus
  lattice (m,n) = V + m·a + n·b (exact `Tw` offsets, cls [0,2,14,16])
  over φ⁻¹(W + C₀) with SAT margin 0.05 float-safety culling (the
  V-lattice tiles the plane, so coverage is structural, not
  probabilistic), then refined d ∈ [3,5] levels by the SAME certified
  per-level DFS over the whole parent set — the eps-complementarity
  cascade meshes the lattice-cell seams, so the patch is ONE mesh, not
  per-cell islands (M149 probed and refuted any local (shape, class)
  map; cross-boundary meshing therefore runs the full compat
  predicate across shared parent edges). Certification: a 6-cascade
  `plane_mesh_audit` refines level-by-level and audits every level —
  edge parity (0 multi-edges), one simple closed rim walk, interior
  vertex links, shared-edge class agreement (0 bend-bit mismatches),
  bucketed all-pairs interior disjointness, and the exact fan-area law
  Σkids = λ²·Σparents (rel ≤ 3.3e-13); every audited patch spans
  multiple lattice cells, so the audit proves gap- and
  overlap-freedom ACROSS seed boundaries. Depth = largest d with
  area·λ^{2(d−1)}/0.75 ≤ VIEW_BUDGET (2500, floored at D_MIN = 3 —
  floor proven in-test); culling at emission only. Coverage census on
  the standard trio + a ±20 world-unit box: 0 holes / 0 multi / 0
  boundary-undecided AND continuous clipped-area identity
  Σarea(tile∩W) = area(W) to ≤ 2.4e-14 rel, all views; emitted tiles
  60–34 520 by view, all ≪ MAX_TILES 250 000; preview flow
  1241→974→982→281 count-stable, CLI pane 796 @ d=4. All 12 M149
  tests survive (10 untouched; default-view bands re-measured and
  re-pinned; `empty_view_outside_patch` → `far_view_covered` — its
  finite-domain premise is gone by design); σ²…σ⁵ staircase intact;
  standard trio bboxes unchanged. Module tests 12 → 15. Diff: the
  module + the quasiperiodic.md row note only; zero census deltas
  (registry id unchanged; family 13, built-ins, memberships untouched).
  Verification: cargo check --workspace zero warnings; cargo test
  --workspace 1080 passed / 0 failed.
- 2026-11-23 — M153: Andritz 10gon-2 `andritz-bowtie-hexagon-10gon-2`
  ✅ (Tilings Encyclopedia "Andritz bowtie and hexagon 10gon-2", Feb
  2016 — third member of the bowtie-hexagon fivefold family; islamic
  family, Quasiperiodic category): σ-frame map z ↦ τ − λz with
  λ = 3 + 2φ, μ = −(3+2φ), τ = (−3,0,20,0,12,0,24,0); three unit-edge
  girih prototiles (bow-tie, elongated hexagon, regular decagon).
  Exact ℤ[ζ₂₀] σ-frame walk with a FITTED per-slot orientation law:
  frames Ψ_D = 1, Ψ_K(r) = 2r + b_K + 10·[(2r mod 5) ≥ 3] (b_B = 5,
  b_H = 0); child r = (r+δ_j) mod 5 for B/H parents, absolute for DEC
  parents, 0 for DEC children; slot tables 27/38/96; D-row
  t⁴-symmetric, B/H trivial stabilizers (checked 1..19). KEY
  STRUCTURAL FINDING (documented, load-bearing): the clusters form a
  SHARED COVERING, not a disjoint inflation — PF(M) = 43.151 ≠ λ² =
  38.889, row areas exceed λ²·A by 7–17 %, 13 % of walk tiles
  double-claimed consistently; the module/tests therefore treat M as
  verified frame-claim tables (census rows [[11,14,2],[12,22,4],
  [35,35,26]] pinned, growth 41.758 vs PF within 4 %) and MEAN_AREA
  from the empirical patch census (3.0218392). The walk reproduces
  the decoded Bielefeld reference patch pose-for-pose both
  directions; edge census 50 @ r<4.5 / 187 @ r<8, every edge used
  exactly twice; coverage radii measured by ray-fire 3.2 / 20.15 /
  57.9 → COVERED = [3,20,57,160,460], MAX_LEVEL 4; region-filtered
  chain stays axis-aligned (μ real). One landing-2 template fix: the
  prototile ring test asserted e·ē = 1 but the canon rings here store
  doubled rings 2·(v−c), so unit edges have norm 4 — corrected to 4
  with the reasoning documented (the doubling is intentional and
  matches verts_exact/kv2 emission). Battery: 10 module tests +
  standard trio. Verification: cargo check --workspace zero warnings;
  cargo test --workspace 1090 passed / 0 failed. Census:
  Quasiperiodic tab 16 → 17; islamic family 28 → 29; built-ins
  145 → 146; memberships 159 → 160.
- 2026-11-23 — M154: Fibonacci × Fibonacci
  `fibonacci-fibonacci` ✅ (Bielefeld "fibonacci-fibonacci" entry —
  the LAST §23 salvage item; siblings pregnant-chairs M136, tangram
  M142, golden-rhomboid M144; quasiperiodic family): the 1-D Fibonacci
  substitution taken as a product with itself — 4 orientation classes
  (LL, LS, SL, SS) on 3 prototile shapes (φ×φ square, φ×1/1×φ
  rectangle, unit square; LS/SL one shape at two rotations). Linear
  inflation λ = τ² = φ²; module rule = TWO product steps (children
  tile the INFLATED parent, anchors scaled by λ — the naive sum
  misplaces every non-origin parent, spike-caught). Count matrix
  B = A₄² = [[4,2,2,1],[2,2,1,1],[2,1,2,1],[1,1,1,1]], the square of
  the 1-D product matrix A₄ = [[1,1,1,1],[1,0,1,0],[1,1,0,0],[1,0,0,0]]
  pinned from the entry's rule figure; char poly
  (x−1)²(x²−7x+1), PF eigenvalue τ⁴ = λ²; per-parent area laws
  (5,8),(3,5),(3,5),(2,3) = area·τ⁴ exact; exact dissection verified
  for BOTH the figure rule (φ) and the module rule (φ²). Battery:
  strict PIP + proper-crossing + T-junction checks at every growth
  step (none at any depth); growth totals F_{2d+2}² = 1, 9, 64, 441,
  3025 (d = 0..4), 20 736 (d 5), 142 129 (d 6) ≤ MAX_TILES 250 000
  (d 7 would exceed); exact patch bbox [0, φ^{2d+1}]²; Python↔Rust
  table diff: all 8 parent rows of both rule tables decode
  ordered-identical to the product derivation; tr(B^k) = 9, 49, 324,
  2209 exact (Newton). Exact Q(√5) integer pairs end to end, floats
  at emission only; finite patch recentered −φ⁷/2 (RECENTRE pin
  −14.517220926874318); depth cap 6; 4-fold point symmetry (LL rule
  verified 90°-symmetric); diffraction cited, not proven
  (golden-family convention). Presentation: scale default 1.0 (NOT
  the pre-spike 0.5 — at 0.5 the CLI pane exceeds the depth-3 patch
  and side-bands the background; pin_view.py f64 mirror produced all
  pins): probe ±10 → d = 3, 225 tiles; preview 143 tiles; CLI pane
  ±13.333×±10 → 315 tiles, check_coverage passing; rotated
  ±0.6 @ 0.6/25° → 9 tiles. Battery: 12 module tests + standard
  trio. Verification: cargo check --workspace zero warnings; cargo
  test --workspace measured at integration. Census: Quasiperiodic tab
  17 → 18; quasiperiodic family 13 → 14; built-ins 146 → 147;
  memberships 160 → 161. Orchestrator pin updates folded in (lib.rs
  census comment + per-tab vec + registry/membership asserts, tess-tui
  tab pins, README count/tabs/prose/catalog row, INDEX family size,
  CHANGELOG entry).
- 2026-11-23 — M155: Pentiamond AC factor-2
  `pentiamond-ac-factor-2` ✅ (Bielefeld substitution index entry
  "Pentiamond AC factor 2", folklore, rule image sole source; reptiles
  family, Nonperiodic category): λ = 2 two-prototile reptile on the
  triangular lattice — A → 3A + 1C, C → 2A + 2C with the achiral C
  double-labeled; M = [[3,2],[1,2]], char poly (x−1)(x−4), PF 4 = λ²,
  primitive index 1, per-A-seed closed form A_d = (2·4^d+1)/3; 3×5
  rectangular seed block (4 A poses + 2 C poses), whole-block
  homothety on the block lattice; limit-periodic construction with
  aperiodic limit — zero exact periods in the unit tiling (|v| ≤ 16,
  top near-miss 0.6953); chiral A balanced 1:1 at every depth;
  folkloric 9945-tile patch reproduced exactly by the pinned rule.
  Implementation notes: mirror dissections T1 = 8·T0 + (0,6) under
  pose pairs {g, g∘8}; canonical pin = table 0 for all poses (frame
  probe 108/108 + label invariance 24/24). One module root-cause fix
  during the battery: lam_scaled_keys must POSE each unit cell first
  (per-cell lex-min-vertex pose correction is kind-dependent) before
  scaling posed anchors — raw linear images of unit-cell anchors don't
  share a common translation frame (port-validated in Python against
  the spike ground truth before touching Rust: 168/168 key equality,
  120/120 pose equivalence). BRIEF DEVIATION (documented, load-bearing):
  brief item 6's cross-depth nesting claim ("each depth-(d−1) tile is
  the exact union of λ² depth-d tiles") is unsatisfiable and
  contradicted by the brief's own recon table (2→3 no-merges GENUINE);
  the rewritten `refinement_property` pins the true substitution
  refinement (per-tile λ² exact partition) plus the measured
  cross-depth census {62 disjoint, 34 bit-identical} @ d2/d3.
  Battery: 16 module tests incl. 3-test family trio.
  Verification: cargo check --workspace zero warnings; cargo test
  --workspace measured at integration. Census: Nonperiodic tab
  8 → 9; reptiles family 7 → 8; built-ins 147 → 148; memberships
  161 → 162.
- 2026-11-23 — M156: Pentiamond AC factor-3
  `pentiamond-ac-factor-3` ✅ (Bielefeld substitution index entry
  "Pentiamond AC factor 3", folklore, rule image sole source; reptiles
  family, Nonperiodic category): λ = 3 reptile — A → 6A + 3C,
  C → 5A + 4C (achiral C double-labeled, mirror pair via (8, (0,9)));
  A/C block [[6,5],[3,4]], char poly (x−9)(x−1), PF 9 = λ², primitive
  index 1, per-A-seed closed form A_d = (5·9^d+3)/8; 2×5 seed block
  (block charge −2 — the folklore patch's P2-heavy 617:1899 depth-2
  census, decaying to 1:1 in the limit, measured 0.9999 by d = 20);
  whole-block homothety on the block lattice; limit-periodic
  construction, aperiodic limit — zero exact periods (|v| ≤ 12, top
  near-miss 0.5712); folkloric 4024-tile patch reproduced exactly.
  D-ROW BLOCKER (flagged, never guessed): the entry header says 3
  prototiles but the D rule row is absent from the rule image AND the
  patch — implemented as A + C (2 prototiles), flagged in module
  header/description/registry classification/doc row; the A/C block
  is closed and the seed D-free, so the limit tiling is D-free at
  every depth regardless of the missing row (no sum-9 D column makes
  the 3×3 primitive — 55-candidate scan). Micro-deviation: λ = 3
  depth cap .min(37) (3⁴⁰ overflows i64), commented in code. Shares
  the M155 root-cause fix (posed-then-scaled lam_scaled_keys) and the
  documented refinement_property deviation (measured cross-depth
  census {235, 89} @ d2/d3); per-entry spike pins recalibrated
  108/108/972 (the prepass CHECK-5 numbers were cumulative).
  Battery: 16 module tests incl. 3-test family trio.
  Verification: cargo check --workspace zero warnings; guard subset
  green at integration. Census: Nonperiodic tab 9 → 10; reptiles
  family 8 → 9; built-ins 148 → 149; memberships 162 → 163.
- 2026-11-23 — M157: Pentiamond AD factor-2
  `pentiamond-ad-factor-2` ✅ (Bielefeld substitution index entry
  "Pentiamond AD factor 2", folklore, rule image sole source; reptiles
  family, Nonperiodic category): λ = 2 reptile — A → 2A + 2D,
  D → 2A + 2D (D dissection SELF-MIRROR — single table under both
  achiral labels); M = [[2,2],[2,2]] = rank-1 (x²−4x), PF 4 = λ²,
  primitive index 1, per-seed (2·4^{d−1}, 2·4^{d−1}); UNIQUE 1×5 seed
  block (2 D tiles, poses 2 and 8); whole-block homothety on the block
  lattice; limit-periodic construction, aperiodic limit — zero exact
  periods (|v| ≤ 10, top near-miss 0.6270); A balanced 1:1 at every
  depth; folkloric 9969-tile patch reproduced exactly (recon E PASS,
  coverage 1.0; the entry is depth-3 nested — the only one of the
  three, so its refinement_property carries the genuine cross-depth
  partition). Shares the M155 root-cause fix (posed-then-scaled
  lam_scaled_keys; measured cross-depth census {32, 0} @ d2/d3,
  {128, 0} @ d3/d4 — clean structure, never a split).
  Battery: 16 module tests incl. 3-test family trio.
  Verification: cargo check --workspace zero warnings; guard subset
  green at integration. Census: Nonperiodic tab 10 → 11; reptiles
  family 9 → 10; built-ins 149 → 150; memberships 163 → 164.
- 2026-11-23 — M158: WIS 12-fold (Watanabe–Ito–Soma)
  `wis-12-fold` ✅ (Bielefeld substitution index entry "WIS 12-fold",
  Watanabe, Ito & Soma, Acta Cryst. A 51:936, 1995; quasiperiodic
  family, Quasiperiodic category): equilateral triangle + square +
  30°/150° rhombus, dodecagonal symmetry, inflation λ = 2+√3
  (λ² = 7+4√3). Ships the ENTRY FIGURE's published rules (WSI95
  Fig. 2(iii) — the entry's non-unique ruleset), NOT the Bielefeld
  patch's undocumented ruleset: the figure's clusters have zero
  occurrences in the 792 k-node patch (tri 0/150 certified leaves, rho
  topologically distinct, sq 0 in the crop) and the patch is
  non-generic (no census oracle); the "correct set" attributed to
  Musesti–Paolini (2023) has no machine-readable record. Exact
  ℤ[√3] 4-tuple points (x = H(P+Q√3), y = H(R+S√3), H = s/2), edge
  vectors in the index-4 sublattice, floats only at emission.
  Non-conformal same-scale rules: children are prototiles at edge 2H
  (same size as the parent) in a jagged cluster whose union has area
  λ²·parent and CONTAINS the parent; the rho rule is a 3-piece
  disconnected cluster (9+2+2 tiles) with fitted lattice-snap piece
  offsets island (−2,−1,−3,−2) / pendant (2,1,1,0) — inter-piece gaps
  artist-chosen in the figure (fit residuals 0.0465/0.0378 H vs
  0.0928/0.0967 H as drawn; pendant offset a rhombus edge direction;
  the 13-tile rho supertile never occurs in the patch, so no patch
  census constrains the fit) — pieces share no edges and touch at
  exactly two pinches, each a 4-tile vertex with corner sum 8 (120°
  gap; pinch geometry figure-determined and certified).
  Certified level-1 (exact battery, spikes w10/w10b/w11/w12, ported
  in-module): every dissection one closed simple boundary per piece
  with all interior edges paired; 2-area identities
  (24,14)/(56,32)/(28,16) = λ² × parent; parent ⊆ union (exact Q⁴);
  angle census pinned (tri 16 = 1+15, sq 29 = 9+20, rho 20 = 2+18+2
  pinch, S(v) == want(v) everywhere); D2 non-composition pinned
  (drift guard: tri seed 155 tiles/770 overlap pairs, sq 358/3660,
  rho 179/1023, same-parent 0) — the rules do NOT compose at
  depth ≥ 2, so emission is the depth-1 single-parent square
  supertile (26 tiles, simply connected) as a finite patch, views
  outside are background (fibonacci_fib.rs precedent).
  Battery: 10 module tests (3-test family trio + 7 exact battery).
  Verification: cargo check --workspace zero warnings; full suite
  green at integration. Census: Quasiperiodic tab 18 → 19;
  quasiperiodic family 14 → 15; built-ins 150 → 151; memberships
  164 → 165.
- 2026-11-24 — M159: Girih-inspired 14-fold (Pautze)
  `girih-14-fold` ✅ (Bielefeld "Girih 14-fold" entry, Pautze,
  Symmetry 9(2):19, 2017; quasiperiodic family, Quasiperiodic
  category): 11 prototiles (R2/R3 rhombi, H26/H44/H45 hexagons,
  concave O29 + convex O36 octagons, concave D2 + D46/D56 decagons,
  regular 14-gon G14), inflation λ = 2b²+3b ≈ 6.850855
  (b = 2cos(2π/7), exact K₇ triple (0,3,2), Norm(λ) = −7),
  λ² ≈ 46.934215 = (8,20,9). Exact 1/2 ℤ[ζ₁₄] twist-pair geometry
  (dyadic K₇ pairs, sin(π/7) folded into shared exponents); certified
  rule tables (11 classes, 763 rule entries); corner-14-gon +
  edge-decagon + interior-kid panels (849 kids per full round);
  exact vertex-set dedup for straddling kids; G14 convex-fit seed
  generation with pad-expanded culling and MAX_TILES budget guards.
  Errata pinned in the per-tiling doc: the Bielefeld unit claim is
  false (Norm(λ) = −7); Pau2017 Table 7's λ = 5.801939 is
  contradicted by its own Figs 7.4/7.5 (measured 6.8507).
  Certified battery (9 items, ported in-module): rule-JSON rebuild of
  all 849 kid rings pinned entry-by-entry against the const tables;
  exact K₇ area law on all 11 effective-N′ rows; PF eigenvalue = λ²;
  module (dyadic exp ≤ 1) + 14-class edge-direction census; two-level
  R2@λ² patch (19 level-1 kids, 1813 pre-dedup → 1691 placements,
  emission histogram {1:1597, 2:76, 3:10, 4:6, 5:2}, 6474 AABB
  candidate pairs, zero overlapping pairs, dedup idempotence); O36
  rare-class coverage; λ measured on all 11 panels within 1e-3;
  panel render counts [19,17,26,45,43,51,66,67,87,105,323];
  budget/guard discipline ([0,60]² default → 1355 tiles).
  Battery: 12 module tests (3-test family trio + 9-item battery).
  Verification: cargo check --workspace zero warnings; full suite
  green at integration. Census: Quasiperiodic tab 19 → 20;
  quasiperiodic family 15 → 16; built-ins 151 → 152; memberships
  165 → 166.
- 2026-11-24 — M160: Andritz 10gon-3
  `andritz-bowtie-hexagon-10gon-3` ✅ (Tilings Encyclopedia "Andritz
  bowtie and hexagon 10gon-3", Feb 2016 — fourth member of the
  bowtie-hexagon fivefold family; islamic family, Quasiperiodic
  category): σ-frame map z ↦ μz + τ with μ = φ⁴·e^{72°i}; three
  unit-edge girih prototiles (bow-tie, elongated hexagon, regular
  decagon). Exact ℤ[ζ₂₀] σ-frame walk with frames Ψ_HEX = (8 − 8r)
  and Ψ_BOW = (4 − 8r) mod 20 from a 21-tile seed core; cluster
  census [[19,19,7],[26,29,9],[60,45,31]] mined from the decoded
  957-tile patch by unanimous union votes, then hardening pipeline
  (the landing's KEY FIX): raw union-vote slot tables (462/340/238)
  contained long-reach slots (|w|/2 up to 29.7) whose child claims
  land outside σ(parent) and decoded as accidental support — fired
  from far parents they became overlapping phantoms. Fix chain:
  region filter (child in σ(parent): |w|/2 ≤ φ⁴·circ(kind)) →
  45/66/136 rows, still 957/957 decoded at L2; then two
  configuration kills at zero decoded cost — H slot
  (13,0,-1,0,7,0,-9,0) (cleared the module test boxes, 233+46 → 0
  pairs) and far-field H (6,0,6,0,7,0,2,0), attributed as the source
  of all 12 remaining far-field H-in-D pairs against load-bearing
  D slot (-2,0,0,0,-2,0,1,0) (killing the D slot would lose 5
  decoded tiles) → final tables B 45 / H 64 / D 136; the frame law
  itself was certified optimal (Ψ optimal for 953/957 decoded, zero
  in-window violations for all 957).
  Shared covering again (42.7 % of walk tiles multi-claimed), so
  generation is by the verified walk. Battery (on the 1.76M-tile L3
  walk, all programmatic): decoded 957/957 reproduced with 0
  overlaps; walk r ≤ 16/30 → 0 pairs; window 683/683 exact decoded;
  all 3 module boxes exact clipped area (diff 0.0000, 0 gaps, 0
  overlaps); edge census exactly-2 to radius 13.1; conservative
  covered radii 3.4/23.4/164.2 → COVERED = [3,23,160,900]; 30-box
  far sweep at radii 45–450 → 0 phantom pairs (raw tables: 12 in
  region2, 279 in rkill5). Includes covers_distant_views and
  rotated_scaled (both failed on the stale tables — the fix's
  motivation). Battery: 11 module tests (3-test family trio + 8-item
  battery). Verification: cargo check --workspace zero warnings;
  full suite green at integration. Census: Quasiperiodic tab 20 →
  21; islamic family 29 → 30; built-ins 152 → 153; memberships
  166 → 167.
- 2026-11-24 — M161: Girih decagon patch
  `girih-decagon-patch` ✅ (ROADMAP "Full girih decagon patch" —
  the classic two-level girih figure of LS07; islamic family,
  Islamic category): a finite patch data table assembling one large
  level-1 decagon plus its 10 edge-adjacent large bow-ties, each
  large tile replaced by its closed Darb-i Imam cluster read from
  `girih_qc`'s certified tables (real children + the edge-marker
  trio on every unique large-tile edge — children-only leaves notch
  gaps). 611 small tiles = 270 bobbin + 220 bow-tie + 121 decagon
  (431 cluster children + 60 unique C-edges × 3 trios), 0 duplicate
  keys. Certification (Python spike + 15-test in-module mirror, all
  exact over Q(2cos 18°)): every tile edge unit; 4150 directed edges,
  1810 interior pairs shared exactly 2, 530 boundary, 0 T-junctions;
  1730 legal vertex fans; Euler χ = 2 (topological disk); exact
  10-fold symmetry; per-tile shoelace == table area (< 1e-12), patch
  total 1794.340677298660; DEC outline == IF²·A_DEC within 1e-9;
  coverage 33976 samples each exactly once; 61625-sample bbox sweep
  0 overlaps / 0 gaps; 467/611 tiles in the g2 lineage. Straps NOT
  shipped (stretch goal): strap chords cross the seed decagon's
  {10/3} star and planarizing the weave breaks the exact-partition
  contract — reported per brief. Not a LatticeTiling → no culling
  lines. islamic family 30 → 31; Islamic tab 25 → 26; built-ins
  153 → 154; memberships 167 → 168.
- 2026-11-24 — M162: isohedral (IH) type family — generator + five
  showcase instances
  `ih1-p1-hexagon`, `ih6-pgg-hexagon`, `ih7-p3-hexagon`,
  `ih27-pgg-pentagon`, `ih29-p4g-pentagon` ✅ (PROPOSED §13 — the
  Escher arc; isohedral family, Laves primary / PentagonTypes
  secondary on the two pentagons): a Kaplan/Tactile incidence-symbol
  engine over the 11 Laves topologies — vertex/translation/aspect
  linear forms as engine data, per-edge (fl, ro) orientation flags,
  adjacency symbol derived by exact geometric edge matching
  (BFS-closure verified in the spike, never hand-written); placement
  T_{a,i,j} = translate(i·t1 + j·t2) ∘ aspects[a] — a search-free
  (i,j)-box × aspects emission. All geometry in an exact Q(√3) field
  (canonical re + sq·√3, const-gcd i128 rationals): equal exact
  values are equal (re, sq) pairs, so one canonical f64 rounding per
  emitted coordinate makes every shared edge bit-identical; float
  params quantize to the 2⁻²⁰ grid and are handled exactly there.
  Five instances: IH1 p1 (3×J), IH6 pgg (2×U + 2×J), IH7 p3 (3×J —
  the Q(√3) record) hexagons on the 6³ net; IH27 pgg, IH29 p4g
  pentagons on the Cairo net (IH29's Klein-mixed straight edge;
  D-census asserts ROT 2 + ROFL 2 literally). Batteries per instance:
  coverage trio + irrational-offset exactly-once grid + shared-edge
  f64 bit-identity over a ±2 window (every (aspect, edge) pairing
  covered: 112 / 522 / 374 / 442 / 622 pairings) + exact pairing-D
  census + aspect-symmetry + transcription spot-checks vs the Python
  spike to 1e-9. The arc's hard-won fix (design doc §9.1): the engine
  initially read Tactile's 2×3 aspect matrix transposed — p1/pgg's
  symmetric linear parts hide a transposition (IH1/6/27 pass either
  way); p3/p4g rotations exposed it (IH7/29 failed coverage,
  aspect-symmetry, D-census, shared-edge); fixed against
  spike2.build_exact + tiling.cpp, first surfaced by the
  irrational-offset grid. Deviations: IH21 dropped (irreducible
  decimal coefficients — cannot pin exactly); pentagon_type
  cross-reference left None (classical 1–15 mapping unverified
  offline); `isohedral: Some(1)` = one isohedral class (classify.rs
  semantics), the IH type number lives in `method` text. The pinned
  17-card Wallpaper catalog untouched — the category rule held.
  isohedral family 0 → 5; Laves 28 → 33; Pentagon Types 15 → 17;
  built-ins 154 → 159; memberships 168 → 175.

- 2026-11-24 — M163: Kaplan §3.5 design-element motif library + three
  showcase instances
  `hankin-4-8-8-motifs`, `hankin-hex-motifs`, `najm-63-motifs` ✅
  (ROADMAP 22a; islamic family): `hankin_motifs.rs` — three
  parameterized d_n-symmetric design elements generated per substrate
  tile plus the per-tile motif-assignment entry point
  (`build_cells_with_motifs`, `None` keeps a tile plain). `Motif::Star`
  (n, s, θ) — one arm per edge contact, d_n both chiralities, cut at
  crossings, first s subpaths kept; `Motif::Rosette` (n, s, θ, h, φ) —
  knee at signed height h·(1−sin(π/n))·|A−M|, Lee's ideal at
  (π/n, 1, 0) pinned to 1e-13 (mpmath 40-dps reference 1.7e-16);
  `ExtendedStar`/`ExtendedRosette` — the §3.5.4 extension operator with
  the dissertation's θ/2 erratum corrected to θ′ = θ − π/n,
  r′ = r·cos θ/cos(π/n − θ) (battery-pinned across n = 5..12 × 3
  angles × star/rosette: F-identity 0.0, landings ≤ 9e-16). Merged
  figures are spurs ∪ post-knee rays — collinear-overlap-free for
  `arrangement_faces` (the collinearity parity check
  40Δ + (σ₁−σ₂)θ ≡ 0 (mod 180) killed θ = 40° on the enneagon).
  Additive non-breaking hooks in `hankin.rs`
  (`build_cells_with_segments` / `tile_faces_with_segments`, shared
  tail extracted as `assemble_cells`): regression proof dumps all ten
  engine-built hankin tilings' cell tables byte-identical before/after
  (292 lines, zero diff). Instances: octagon Rosette 22.5° + diamond
  ExtendedRosette 67.5° on the 4.8.8 substrate (14 cells, p4m); hex
  Rosette 30° + ExtendedStar 60° on 6³ (14 cells, pmm — the 2-colour
  assignment drops the substrate group, torus fold-test proven);
  dodecagon Rosette 15° + enneagon Star 35° on najm-63 (36 cells, p6m).
  Offset-tile spur-landing test (centre-relative, not origin-relative —
  real bug caught). Islamic 26 → 29; built-ins 159 → 162; memberships
  180 → 183.
- 2026-11-24 — **M164: Kaplan §3.7 decoration styles over the strapwork engine (22g).** The four ornamentation styles of diss. §3.7 land on the M57 walls layer, audit-first: **fill** (bipartite 2-colouring of the wall-map faces — the even-degree precondition audited across 24 substrates × 8 contact angles, 12/192 rows qualify, every classic δ among them), **outline** (equidistant-offset bands with mitered joins, l = d/sin(θ/2) derived from first principles and spike-pinned at 1e-9; clamp policy for near-degenerate θ), **interlace** (over-under at every crossing via strand-parity alternation, with the hard obligation proven: parity assignments are invariant under host-lattice translations, verified by ±2-cell torus folds on every classic-δ substrate — χ=0, one-over-per-crossing, no odd closures), and **outline-interlace composition**. Precondition gates are region-based (a covered patch cannot have an unshared host edge strictly inside the view — replaces the bbox margin that false-errored on sheared patches) with honest per-style errors at generic δ. Engine additions in `strapwork.rs` (planar map, strand walks, parity, faces, mitres, break gaps — incl. a real walk_one orbit-closure fix found by the audit), `render_svg_decorated` layered z-order in `svg.rs`, `--decoration/--band-w` CLI in tess-tui. Registered-module cross-check: wall segments ≡ partition internal edges (640/668/1030, 0 missing/extra) and wall-map faces ≡ registered cells face-for-face (301/301, 301/301, 491/491, area gap ≤ 5.3e-15); fill colour classes translation-invariant (1518 lattice-image comparisons, 0 failures). Plain render path byte-identical. No registry movement (162 built-ins / 183 memberships); tests 1273 → 1286.
- 2026-11-24 — **M164 fix (non-M): NaN band rings in the decoration modes.** Outline/interlace/outline-interlace emitted `<path>` data containing literal `NaN` at straight-through strand vertices (anti-parallel legs, θ = π): the join angle derived via `acos` loses precision near −1 (cos measured −0.9999999999999998 → θ = π − 2.1e-8, defeating the 1e-12 no-op test), the exact-mitre branch then divided by ~0 on the coincident offset parallels. Each affected vertex was independently poisoned — 10 824 NaN tokens in the single square@45/outline repro, ~10.6k outline / ~31.7k interlace-family cells across the 12-row matrix; per SVG grammar each corrupted ring rendered nothing. Fix: geometric straight-through detection (`|u·x| < 1e-6 && cos < 0` → plain offset feet, no mitre), hairpin/bevel clamp path unchanged; defense-in-depth emission guards (rings with any non-finite point dropped; over-lines skip non-finite segments). New `decoration_finiteness_battery` (tess-tilings): all 12 classic-δ rows × 4 styles assert zero non-finite coordinates and ≥1 decoration layer — the gap that let this through M164's battery (which checked layer counts and z-order, both NaN-blind). Post-fix: 48/48 matrix files NaN-free, ring counts unchanged, all landed pins green. Tests 1286 → 1287.
- 2026-11-24 — **M165: Islamic parquet deformations — per-contact-point δ over the strapwork engine (22d, diss. §3.4.1).** The contact angle becomes a function of the contact point's location: `walls_with_delta(tiles, f)` evaluates f at every edge midpoint (both tiles sharing the midpoint ⇒ the point-reflection ray-pair identity survives by construction — the per-point change is exactly hoisting the sin_cos into the edge loop); `walls()` remains byte-identical as the const-f wrapper. Three deterministic profiles (Linear/Radial/Sine, analytic, no RNG) exposed via `--deform` CLI (fixed-arity numeric params, honest parse/resolve errors, mutually exclusive with `--strapwork`). **Phase-A audit finding:** the closure envelope is a DISCRETE point set per substrate, not an interval — square (4.4.4.4) and truncated-square (4.8.8) close at exactly {45°, 90°}, trihexagonal (3.6.3.6) at {60°, 90°}, truncated-hexagonal (3.12.12) at {60°} only — derived by 1° + 0.1° fine sweeps, single-tile probes (4 walls at 45°/90° vs 40 walls at 46°) and an interior-exit probe (784/968 degree-1 exits are interior — genuine open-strand geometry, not window artefacts). Policy consequence: "clamp to the envelope" = snap-to-nearest-closed-angle (`snap_to_envelope`, ties→lower; NaN/empty→None), with `envelope_for(substrate)` + `validity_stats` exposed in tess-tilings (`envelope.rs`) for the 24h explorer. Geometry finding pinned by the battery: the §3.4.1 continuity identity is RAY-PAIR-level; wall-level piece equivalence does not survive varying f (mixed-angle seam tiles are genuine mixed-angle geometry — census-reported honestly, not special-cased). Fig. 3.7 reproduction shipped as the canonical smoke test (square, 1600×400 strip, two runs byte-identical). No registry movement (162/183); tests 1287 → 1300 (the worker's base predated the M164-fix finiteness test; re-derived at integration).
- 2026-11-24 — **M166: CAP tiling — the Baake–Gähler–Sadun cut-and-project tiling (aperiodic 11 → 12).** First instance of the projection (cut-and-project) generator class. The CAP tiling (arXiv:2305.05639) is the D-map deformation of the hat metatile lineage read as a TRUE cut-and-project scheme: shape vector (A, B, X, F, L) = (3φ, 3φ, 1, φ+ξ, 2φ), a φ² left eigenvector of σ̃₁ ⇒ limit-periodic structure (LIDS). Construction (paper §3): per view, a 96-grid anchor + wedge-seed probe, displacement-padded prune window, depth escalation 3..=6, deterministic-anchor BFS deformation map, full mark-ring emission, Sutherland–Hodgman region clipping (all four prototiles verified convex), exact clipped-area acceptance. Exact integer abcd arithmetic throughout — floats only at emission. Hat-lineage machinery duplicated verbatim (turtle.rs precedent, cross-referenced). Verification: walk tables close and match hat.rs `BOUNDARY` exactly; ring areas exact vs (√3/4)(15+27φ, 9+9φ, 14+22φ, 15+23φ) with corner counts 6/3/4/5 for all 24 orientations; depth-3 blob (442 metatiles, census (147, 22, 105, 168)) deforms conflict-free with the shape law exact in i64; pairwise convex-clip overlap census < 1e-9 with exact area sum and 210 complementary shared segments; blob nesting; census 10/64/442/3025/20737/142129; all 24 orientations occur; render smoke (39 tiles, 4 proto classes) consistent with the paper's frequencies f (F≈.38 > H≈.33 > P≈.24 ≫ T≈.06); Python batteries: BFS conflicts 0 at depths 1–3, emission clipped-area rel exactly 0.0. New: `families/aperiodic/cap.rs`, `docs/tilings/cap.md`, `docs/cap-cut-project-design.md`. Tests 1300 → 1311.
- 2026-11-25 — **M167: medallion interface — design doc + exact catalog re-derivations (24a, PROPOSED §24).** The description language for self-contained ornament modules (the medallion program's first sprint): a planar map on a declared convex hull + boundary contact points + ray exit angles + internal figure, all in exact fields, geometry-agnostic (absolute-geometry instances plug in later, 22f). Deliverables: `docs/medallion-interface-design.md` (§0 summary; §1 schema + normalization + the cos²-only angle convention + contact/exit semantics; §2 hole-primary placement + invariance lemma; §3 the three absorption obligations — (a) exact substrate landing, (b) inference obligation, (c) exact path absorption; §4 the five catalog records; §5 geometry-agnosticism flags; §6 spike numbers; §7 module shape; §8 deviations) and `crates/tess-tilings/src/medallion/` (mod.rs: Field/Contact/Absorption + the `Medallion` trait, `Zq` exact sign engine, `Qp` quadratic-field ops, the rot30 kernel, strictly-CCW/normalized-frame checks, exact `first_hit` with fraction-pair t; five instance files + host312.rs). Data + tests only — no engine, no `Tiling` impl, no registry change (163/184 unchanged). The five catalog re-derivations, each in its exact field with ray-exit cos² censuses: M53 khatam pic-4-8-8 (Q(√2), {8/2} chord octagon, 16 rays, absorption (a) exact — hull = landed truncated-square octagon at 1e-9); M56 pic-3-12-12 core (Q(√3), {12/4} chords, 24 rays, (a) exact — hull = landed truncated-hexagonal dodecagon); M161 girih decagon panel (level-10 cyclotomic, den 64, {10/3} strap, R² = a²−1 exact, strap closure exact, hull = landed DEC_V exact, path (b) verification deferred to 24b by design); {6/2} hexagram at T = 1/2 (Q(√3), tip triangles, exact chord-line landing + tangency); M158 WIS 12-star (raw Z[√3] 4-tuples, absorption (c) exact — rot30⁴ + V₀↦w₀ absorbs all 24 outline edges, every first hit on a dodecagon vertex). Spike battery (stdlib Python): schema 88/88, ray tables 5/5 instances, landing identities 0 misses over 16+24 rays; Rust 37 tests. Final-session root causes: the khatam substrate octagon lattice needed the half-cell offset ((2i+1)A/2, (2j+1)A/2) — the buggy placement produced 405 overlapping midpoints and a spurious t = 1−√2/2 hit class (Python-verified both ways); WIS tip-frame search needed a cyclic-polygon-order guard; girih R² pin corrected to a²−1; Zq::sgn discriminant typo. Doc-numeric audit: every design-doc number re-derived against the batteries (M53 hull 2+2√2, M161 hull area (5/2)a³−5a, strap face areas with the census verified to sum exactly to the decagon area). 24b consumes first: host312 + the WIS record (bind → shoot 24 rays → first-hit certificate = the absorption-engine template). Tests 1311 → 1348.
- 2026-11-25 — **M168: taylor-socolar plane-filling presentation — the CHT closed form (aperiodic, no census movement).** User directive "where applicable, fill the plane": `taylor-socolar` upgrades from the shipped forced 529-hexagon patch (M86, Fig. 18 of Socolar–Taylor) to the paper's actual plane-filling tiling — the CHT (centered hexagonal tiling), the specific LI-class member containing Fig. 18. Per-site O(1) state from the paper's §5 closed form: mirror frame `w = (v−1,u)`, level/key = min v2 of the frame coordinates, the 3-entry axis table `Ta: (0,1)→1, (1,0)→2, (1,1)→0`, panel decomposition (n ∈ {1,2,3}) with signed `div_euclid` floor division (truncating division is WRONG for i < 0), pBS/pRB via Q(n) = 2^{v2(n)}, parity p = pBS^pRB (Thm 5), and the 12-ray paper-folding free-bit table (Pfold ≡ A014577) with the census-pinned (b,c) constants (winner q-pattern 101011110000 — unique zero-census choice of 16384 at R=6, surviving R=14). Center c = (0,1) at state (0,0,1) — the unique cstate with R1 = R2 = 0 (the other 11 are test-only). Geometry untouched: same 8 convex pieces per hexagon, same decoration; `SITES` becomes test-only; the island contract test flips to a beyond-patch coverage test (clipped-area equality 1e-6 at a view well outside the old rhombus). Certification (all programmatic, pinned numbers reproduced exactly): closed form vs shipped table 529/529; off-spoke Thm-5 + per-bit identities 440/440; Pfold ≡ A014577 64/64; hex-window R1/R2/R3 zero-censuses at R=6/8/10/14 (0/684·0/612·0/648, 0/1200·0/1104·0/1152, 0/1860·0/1740·0/1800, 0/3612·0/3444·0/3528); the 12-cstate sweep (R3 = 0/3528 for all — Thm 3). Also verified: the citation miscite (arXiv:1008.3103 → **1003.4279**, JCTA 118 (2011) 2207–2231 — verified against arXiv directly; the local paper extract was right); the module's six 1008.3103 sites themselves were missed at the time and are fixed by the follow-up citation chore (git -S shows no commit ever added 1003.4279 to the module before it). The module header's stale 57.6% inflation-fit admission is resolved: the study's convention search missed the corner center + mirror frame; with the pinned construction the off-spoke closed form is exact. Tests 1348 → 1353.
- 2026-11-25 — **M169: (n,c)-monster medallion catalog entries (24c, medallion program — no census movement).** Kaplan's monsters (diss. §3.10: "the union of a pair of regular n-gons arranged so that exactly c full edges of each polygon lie inside the other", n > 6, 2 ≤ c ≤ ⌈n/2⌉−2) become exact catalog entries in the 24a medallion interface — six records: (8,2), (10,2), (10,3), (12,2), (12,3), (12,4), each as the **parallel representative pair**: one convex n-gon Medallion record placed twice (A = U, B = U + P), because the union is non-convex (24a's schema requires a strictly convex hull) and a half-turn about the centers' midpoint swaps A/B for any displacement, making the "c of each" definition automatic. **Findings recorded, not forced:** (i) a float census of rotated placements finds NO equal-count windows — every catalogued placement is a parallel pair, and the contact angle d·π/n is realized by the records' {n/d} star figure, not by a rotation; other contact angles (e.g. 45°/75° at (12,2)) need cos Δ ∉ Q(√3) — a shipped-field gap, documented; (ii) the displacement is pinned at the unique crossing-midpoint coincidence (P = M_i − M_j; t(ρ) strictly monotone through 1/2 exactly at the pin — battery-asserted), which for five of six entries is the midpoint of the certified c-count window; (iii) (12,2) forces d = 6 — the 90° {12/6} figure where the two exit rays at each contact coincide (cos² = 0), recorded honestly; M163's extension-operator guard excludes θ = 90° from extension while the standalone star emits the perpendicular arms. **M163 consistency:** Motif::Star's segment lines match the records' exit lines for all six records (a mismatch would have been a STOP). Windows certified by an exact vertex-on-edge-line event census; union outline = one exact cycle of 2(n−c−1)+2 nodes, overlap lens = 2c+4. n = 9/11 blocked on unshipped cubic/degree-5 fields; {8,12}/{9,12} strange-star sets deferred (separate placement technique, out of base scope); the Bonner/Castéra menagerie overlap-motif drawings are not recoverable from the text source — geometry is pinned, motifs never guessed from pictures (24b/24e target). Data + tests only (no Tiling, no registry entry): 17 new tests, all exact-field (Zq tuples (a+b√d)/den; L10 basis for n=10; f64 only in consumer views and the M163 cross-check). Tests 1356 → 1373.
- 2026-11-25 — **M170: PIC explorer — deterministic δ/θ sweep with programmatic scoring (24h; no census movement).** The generate-and-filter stage the pipeline lacked: `tess-tilings/src/sweep.rs` sweeps a host tiling's contact angle and scores every candidate programmatically. **δ axis:** multiples of 5° from 5°..85° per lattice substrate (112 ids) plus envelope-member refinement points for the 4 `envelope_for` substrates. **θ axis (islamic-gated):** per-class single offsets from {−15,−10,−5,0,+5,+10,+15}° on the two classic hankin substrates (4.8.8, 3.12.12). **Per-candidate feature vector:** validity (core vertices/exit/corner/bad/straight2/joint), wall map (degree histogram, strand count, face count, min face area), geometry (total wall length, strap density, crossings, min crossing angle), symmetry (translation/mirror/rotation invariance), feasibility, documented score (weights stated in-module), rank — honest named refusals, never silent gaps. Deterministic leaderboard (JSON+CSV, documented sort; two-run byte-identity test) and a top-K SVG gallery via the M164 decoration API. **CLI:** `tess-tui explore --tiling <id> [--out|--csv|--gallery|--top-k]` — pure-parse arm, honest named errors, 6 parse tests. **Sweep results:** 112 substrates, 1921 rows, 0 refusals, 0 closure violations. Leaderboard head: truncated-square δ=90° (p4m, score 0.686), square δ=90° and δ=45°, trihexagonal δ=90° — all envelope members, all validity zeros, full symmetry invariance; hankin-4-8-8-motifs θ offsets −5…+15° all partition completely (err 0.0). **Findings recorded:** the hankin-4-8-8 δ axis is honestly poor — the substrate's `tiles` are the 14-cell face partition, not the canonical octagon+diamond substrate, so θ is the meaningful axis for hankin substrates; the 3.12.12 classic motif assignment (Rosette(12, 15°, s=3) + Rosette(3, 60°, s=3)) is the worker's documented Kaplan-reading choice, feasible at all 7 offsets, pending a canonical landed assignment. tess-core strapwork +141 lines (the varying-f ray-pair continuity test + sweep-facing API); lib.rs gains `pub mod sweep` and drops an unused `Tiling` import from the M164 finiteness battery (test-module imports sit outside plain `cargo check`'s view — the gate now runs `--all-targets`, next entry). Winners are CANDIDATES, not entries — exact-pin registry follow-ups queued; the freedom-set records feed 24e. Sweep 12 + explore 6 + core 1 new tests: 1373 → 1392.
- 2026-11-25 — **M171: (9,c)-monster catalog records — exact cubic-field placements via the rotated family (extends M169/24c; no census movement).** The M169 note "n = 9 blocked on unshipped cubic fields" was half-stale: K₉ = Q(2cos(π/9)) shipped at M137/M139 — what was missing was the machinery. Building it surfaced a structural theorem before any code: **the parallel family is provably pinless at odd n** (T1 parity: no axis-parallel midpoint pin exists; the off-axis parallel pins Δ ≡ 2,7 carry TWO contact angles, 80°/40° — not shippable). The ship instead uses the **rotated π/9 family** — the odd-n half-turn family (−U₀ = R_{π/n}U₀ as vertex sets), so the M169 pinning architecture carries over intact with pin rule P = M_i − R·M_j. Two records: **(9,2) = Monster93 {9/3}** (θ = 60°, d = 3, cos² = 1/4 exact `Some((1,0,0,4))`, pin t = s = 1/2 exact midpoint) and **(9,3) = Monster91 {9/1}** (θ = 20° = π/n, d = 1, cos² = (2+b)/4 is cubic → `None`, pinned `cos293` exactly on the extension-guard boundary — the {12,2}-at-π/2 precedent; its window pin is NOT the midpoint, documented). (9,3) **exists**, overturning the earlier floor-band claim, which only saw parallel pins. Coordinates are exact `Nq = (u + v·w)/den` over K₉ (w = 2sin20°, w² = 2−b ∉ K₉, gcd-reduced, exact sign) — one additive `Field::K9` variant in the medallion hub (zero consumers outside n9, grep-verified); no decimal literals in record data. Band test corrected to ⌈n/2⌉−2 as `(n+1)/2 − 2` (identical for even n). Structure: union 2(n−c−1)+2 = 14/12 nodes, lens 2c+4 = 8/10, exposed n−c−1 per side — the M169 formulas hold for n = 9, hub `outlines()` cross-check green (the interim "cannot be reused" claim was wrong). **Certification hole found and fixed en route:** `verify_pair9`'s "out of Xk" crossing-adjacency assert was unreachable dead code (X nodes hit `continue` first); `certify` rewritten as a `(here, next)` pair-match so both half-edge pieces at every crossing are exact-tested. M163 exit-ray cross-check extended to **all eight catalog records** — both nonagons pass (18/18 exit-ray lines each). Hub docs rewritten: catalog table with Nq notation legend, d-forcing rule d ≡ 2(i−j)−1 (mod n), window certification (both exact σ-windows + probe behavior; exact probe battery settled (9,3) below-window as (2,2)-with-six, not (3,3)), and a new {9/1} novelty section. 7 new tests: 1392 → **1399**.
- 2026-11-25 — **M172: composition family — dodecagon-hexagram-honeycomb (24d instance 1, REDUCED SCOPE; Islamic 34 -> 35, built-ins 163 -> 164, memberships 184 -> 185).** First composition-family registry instance on a periodic net: honeycomb [6,3] host R = 1, lattice a1 = (sqrt3, 0), a2 = (sqrt3/2, 3/2), Hexagonal, group p6m, seeds 0/1/2. 9 tiles/cell = 1 dodecagon medallion (R = 1/2, vertices 30k deg) + 2 kissing {6/2} hexagrams (T = 1/2, tips = hexagram_62::tips_natural() rotated 30 deg, notches sqrt3/6) + 6 reflex interstice hexagons (2 dodecagon + 4 star edges, area sqrt3/6 - 1/8). Sigma areas = 3sqrt3/2 = |det| EXACT over Q(sqrt3); every shared vertex emitted as an integer (p + r*sqrt3, q + s*sqrt3)/12 tuple, so tile boundaries meet bit-identically. **Reduced scope per the brief's own Gate-2 clause** (24b still in flight): the DUAL-NET fill reading shipped — 0 seams, the circumcentric dual passes vertex-to-vertex through the partition (net-edge midpoints = dual-edge midpoints; each interstice hexagon has two opposite vertices on a dual line, glue sites documented); the INFERENCE-fill reading is explicitly DEFERRED to 24b — the contact figures + dual-line glue sites ship as the 24b feed (per-tiling doc "Fill reading" section + family arc 82 + module header). No STOP: contact geometry uniquely determined, every quantity in the shipped field. Name proposed-descriptive ("Dodecagon-Hexagram Composition (Honeycomb)") — no canonical literature name found (two web searches), id collision-checked. Verification (all programmatic): python authority batteries in .scratch/composition-24d/ (441 tiles over +-3x+-3: interior-area sum == boundary-walk area; 1628 edges shared exactly twice, 272 boundary, none >2; 0 vertices with angle sum != 360 — figures (120,240)x520, (150,210)x294, (60,75,75,150)x260, (60,60,120,120)x114; 5029-point fine grid at an irrational offset: 0 uncovered/0 double-covered; p6m probes rot60 31/31 + mirror-x 31/31 with rot30/rot90/mirror-15 negatives rejected; exact-tuple battery: cell area^2 (0,432)/144, dodecagon (216,0), star (0,72), interstice hexagon (-36,48), all 5 contact/kiss identities True, the 36 interstice hexagon edges land dodecagon:12/starA:12/starB:12 uniquely mod the lattice, rot30(tips_natural) == TIP set exactly). Rust: standard trio + 8 exact-battery tests (11 total); two bring-up bugs caught and fixed by the batteries (interstice hexagon area pin z(-3,4,12); the notch chord identity is CENTER-relative — 2(mid - c) = 3(notch - c) — the origin-relative form fails because the star is not origin-centered). Guards green including lattice_culling_matches_brute_force with the new family lattice_tilings() entry (no lib.rs culling line needed). Tests 1399 -> 1410.
- 2026-11-25 — **M173: Ammann A4 — the rectilinear chair set as an exact substitution tiling (Quasiperiodic 16 -> 17, built-ins 164 -> 165, memberships 185 -> 186).** The third rung of the owner's A1–A4 request (A2 = golden bee M104, A1 parked: no substitution structure), landed by the worker tier from the ammann-a3-a4 brief. Two prototiles in 10 oriented states — a chair (S_c^2 square, S_c = 2+sqrt2, minus two opposite unit corner notches) and a half-chair (S_c x lambda rectangle, tall or wide, minus one sqrt2 x 1 corner notch) — inflated by lambda = 1+sqrt2 (silver mean, same ring as Ammann–Beenker A5, which is why the Quasiperiodic family is the consistent home: A5 is registered there). All vertices and child anchors exact Z[sqrt2] pairs (m + n sqrt2); floats only at emission. The 10 rule tables (children + anchors) pinned verbatim from an independent Python certificate and re-asserted in-module: state shapes axis-aligned with exact areas A1 = 4+4sqrt2 (chair), A2 = 2+sqrt2 (HC), bbox + notch corner + dims, R90/Mx closure; D3b achirality (R90(rule_0) == Mx(rule_0) == rule_1 exactly); per-rule diagonal covariance; Sigma child areas = lambda^2 * A_parent EXACT for every rule. Count matrix [[3,4],[2,3]] (rows chair/HC, columns parent chair/HC), Perron lambda^2, Perron ratio 1:sqrt2. Non-edge-to-edge — T-junctions intrinsic to the rule frames (8 per chair rule, 5 per HC rule, 56 at level 2). Single-chair seed, inradius 1.0*scale. Honesty note pinned in the card: the 8-fold symmetric model-set claim is CITED (mld to Ammann–Beenker per the Bielefeld encyclopedia), not proven — model-set/diffraction FLC scope note; the Bielefeld finite patch ratio N_chair ~ 2014 : N_HC ~ 2798 deviates 1.78% from the Perron sqrt2 (finite-size effect, not a rule error). Wired via families/quasiperiodic.rs (register/classify/IDS/family census 16 -> 17; not a lattice tiling — no culling lines); family doc heading + catalog row + per-tiling link; new card docs/tilings/ammann-a4.md (H1 = registry name). Integration: lib.rs census comment M173 note + pins (tab vec index 8 21 -> 22, 164 -> 165, 185 -> 186); README census sentence/tab prose/family-table/eleven-families; INDEX quasiperiodic row 17/15 (no build arc — the family is already non-1:1 at 16/15); tess-tui app_ui.rs pins (membership literal + comment, tab vec, tab-bar count); PROPOSED A4 status + ROADMAP Ammann-sets line; CHANGELOG M173 entry. Landed pre-outage as e3fc839 on the worker's lagging base (fb027ed); cherry-picked clean onto post-M172 main (no conflicts), census re-derived at integration (worker's message claimed 153 -> 154 on its base — the deltas are the same +/-1 pattern).
- 2026-11-25 — **M174: 24b sprint 1 — hole-bearing substrates + the boundary-matched inference engine (medallion layer; NO registry change).** The core novel algorithm of the medallion program, landed by the frontier tier from docs/briefs/hole-inference.md. Four files, all inside medallion/ (1608 insertions): hostwis.rs (438 lines) — the WIS hole-bearing substrate fixture: a 20-edge CCW blob hole (exact 2-area (56,32), 8 reflex vertices), the hull-reading convention (24 ray exits → 20 strictly-inside instances), 596/656 substrate segments, 126/134 ray lines, the anatomy∩closure vertex set (40/56), H[k] = rot^4(H0) symmetry, SHIP_COS2 cos² 13-class table, the shipped census [16 TRI, 4 SQ, 6 RHO] pinned as ground truth with SQ_SUP as the declared (circularity-documented) answer key, 9 pinned tests including guided-walk reachability 26/26 at 4 configs; infer.rs (1079 lines) — the engine consuming ONLY the hole polygon + HULL_TBL/NOTCH_TBL/CENTRE_TBL: ray-line construction, substrate segments, deterministic backtracking jigsaw (frontier = first uncovered boundary edge CCW else minimal open edge; candidates [TRI, SQ, RHO30, RHO150]; constraints C1 boundary-exact / C2 level / C3 edge-to-edge + rule-3 T-junction kill + disjointness + hole closure + wedge / C4 exact 2-area + area identity), self-contained Z[sqrt3] exact arithmetic (i128 sgn3), all iteration over total orders (BTreeMap/BTreeSet, sorted-pair EK keys — order-invariant), and the freedom Report{by_census, fps, seq_hash, exhausted, invalid} making inference freedom a FIRST-CLASS output (the 24e feed, as designed); holes.rs (88) — the fixture module. Verification (all programmatic, exact arithmetic): exhaustive Segment-K20 battery 6480/6480 fills, 0 invalid, census fingerprint {(16,0,14):324, (16,1,12):1377, (16,2,10):2268, (16,3,8):1782, (16,4,6):648 <- shipped, (16,5,4):81} with the shipped census IN the fingerprint set; RayLineVset-K20 exhaustive: identical fill set across two independent constraint systems; RayLine capped run aborted >500 solutions, 0 invalid, tri=16 AND 2*sq+rho=14 in every class (freedom documented, never forced); determinism byte-identical re-run; field membership/finiteness legal-lattice checks. Ground-truth bar: M158 WIS reproduced from the general path; M161 Darb-i Imam STAGED behind a clean documented gap — the 14-fold field Q(2cos(pi/10)) is degree-4 and needs a new exact order/sign kernel + re-derived candidate generator (transfers: frontier rule, C1-C4, rule-3 kill, freedom output, determinism skeleton — the kernel is the degree-field-doc queue item). Un-gates 24d's inference-fill addendum + 24e. NO registry/census change (built-ins/memberships unchanged); tests 1422 -> 1431 (9 hostwis tests; also corrects the M173-era test literals, which were off by one — the M173 suite line quoted "1288 passed" from the pre-edit run, but the true M173 base was lib 1289 / total 1422, since A4 carried 12 tests, not the 11 quoted at M173). Delivery note: the fleet-outage crash zero-filled this job's untracked files mid-flight; the work was recovered BYTE-EXACTLY from the session DB (write payloads + all 10 edit calls replayed in order, every edit a unique match, cross-checked against the harness's own unified-diff patches) and re-verified (zero warnings on a fresh private target dir). The 6 lib-test warnings reported on the delivery base (b7c3e60-era) do not exist on current main (verified: named sites are doc-comments/cfg attrs; check --all-targets + test-build grep both clean).
- 2026-11-25 — **M175: 24h exact-pin follow-up #2 — the canonical 3.12.12 motif assignment settled against Kaplan's saved Taprats design; sweep θ-axis classic assignment replaced (no census movement).** The M170 open finding ("3.12.12 classic motif assignment is a documented Kaplan-reading choice pending a canonical landed assignment") is settled by the strongest available evidence class: Kaplan's OWN saved design. A census over all 24 official Taprats Example Designs finds exactly one 3.12² design — `Water Rings.tap` — parsed with a strict spec-compliant Java-serialization parser (exact consumption 0xd46/0xd46 bytes, 69 objects; the same parser consumes all 24 example files exactly, so the read is structural, not heuristic). Extracted assignment: dodecagon feature → Star(n=12, d=3, s=1), the classic [12/3] single-strap star, whose chords leave each edge-midpoint contact at exactly 45° (measured 45.000000000000°); triangle feature → ExplicitFigure (6 verts/6 edges) ≡ Star(3, 45°, 1) — vertices match to 4.3e-15 with identical edge multisets. Both classes MISMATCH the interim landed rosette reading (Rosette(12, 15°, s=3) / Rosette(3, 60°, s=3)); decisive corroboration: Taprats' own default rule is Rosette(n, 0, 3) for n>4, so Kaplan saving a star for the 12-gon is a deliberate authored override, not a default artifact. External agreement: the fixed θ=0 row partitions with 21 cells = the M99 registered hankin-3-12-12 face count (error 0, p6m), and all 7 offsets (30–60°) partition completely. Change: `sweep.rs` only (+28/−15) — `classic_motifs_3_12_12()` → Star{12,45,1}/Star{3,45,1}/Star{3,45,1} + provenance doc + test pin; the REGISTERED hankin-3-12-12 / pic-3-12-12 tilings are untouched (their geometry is its own verified work; the θ-axis overlay is the explorer's motif assignment the M170 finding was about). Verification: cargo check --workspace --all-targets 0 warnings; lib suite green on the folded tree (1298); full workspace suite green incl. both explore byte-determinism tests. Census: no movement (165 built-ins, 186 memberships, islamic 35); tests 1431 → 1431 (test pin edited, none added). Delivered by the strong tier; parsers/verifiers banked at .scratch/hankin-31212-canon/.
- 2026-11-25 — **M176: 24h exact-pin follow-up #3 — the hankin-4-8-8 θ-axis host verified canonical; M170's "substrate tiles are the 14-cell face partition" premise corrected (no census movement).** The follow-up-#3 brief premise — that the sweep's θ-axis substrate for `hankin-4-8-8-motifs` is the panel's 14-face RESULT partition — is FALSE: `sweep::theta_axis_tiles` serves `hankin_4_8_8::tiles()`, which IS the registered `truncated-square` (canonical octagon+diamond host; bit-identical f64 vertices, same A·Z² lattice). Host identity pinned in Rust (vertex multisets equal mod lattice; areas diamond 1 + octagon 2(1+√2), Σ = 3+2√2 exact; envelope {45, 90}) — a dedicated host id or θ row would be a byte-identical duplicate of the M163 offset-0 row, so the honest delivery is pins + docs. Both registered readings certified exactly on the one host. Bar A: θ=0 with the M163 motifs reproduces the registered `hankin-4-8-8-motifs` partition BYTE-IDENTICALLY (to_bits, every vertex); 14 faces, lens [4×4, 6×8, 8, 32]. Bar B: the δ=45° wall network on the host is exactly 28 fragments/cell (8 octagram chords × 3 + 4 diamond chords) and the fragment set EQUALS the registered `pic-4-8-8` edge-orbit set (56 directed -> 28 orbits mod lattice); an independent Python full-network certificate (5×5 patch -> 300 chords -> 700 fragments -> 322 bounded faces) matches every face to registered pic cells by exact vertex-set, 14/14 orbits per cell, Σ exact — the cert caught and fixed a real Q(√2) numeric-sort bug (tuple ordering ≠ numeric ordering in the field). Headline negative: θ=0 (the M163 rosette reading) and δ=45° (the pic reading) do NOT unify — two distinct 14-face partitions of the one host, 0/14 shared face areas at 1e-9 (pic areas exact at 1e-12: 1/8, 1/8+√2/4, 1/2, 1+√2). Change: `sweep.rs` only (+292 — module-doc section, 5 tests, 3 helpers); no production code, no pub-surface change. Verification: cargo check --workspace --all-targets 0 warnings; full workspace suite 1431 -> 1436 green on the delivery base (lib 1298 -> 1303, +5 = exactly the new pins; 1440 expected on the folded tree with the GUI-cache tests). Census: no movement (built-ins 165, memberships 186, islamic 35). Status flips: ROADMAP 24h follow-up #3 (worker-proposed wording) + the stale "Remaining candidate: 3.12.12" line settled to M175; PROPOSED 24h follow-up #3 block; lib.rs census M-list M176 note. Delivered by the strong tier; certs/report banked at .scratch/hankin-488-canon/.
- 2026-11-25 — **24d inference addendum: the deferred hole-inference fill reading on dodecagon-hexagram-honeycomb is NOT APPLICABLE (certified; no code change, no census movement).** The 24b engine (infer.rs: unit-kind-fixed tile areas :252; one-30°-pencil candidate generator :315; exact unit-area completion identity :717; WIS-record substrate :413) consumes only holes whose boundary is unit edges of one 30° pencil with a WIS hull reading and a unit-semiring area. The composition interstice (2 dodecagon + 4 star edges; interior angles exactly 210/75/120/120/120/75; 2-area (−36,48)) fails all three premises, provably and empirically: (1) its boundary edges lie in two disjoint 12-ray pencils offset 15° (star 0+30k, dodecagon 105+30k; separation cos² = (2−√3)/4 exact) while one engine run reaches one pencil only; (2) the two 75° corners admit no sum of tile corners (every cover sum ∈ 30°ℤ); (3) the C4 Diophantine identity has no nonnegative integer solution at any engine scale (at the star-edge unit scale k = 8 forces rational remainder −3/2 < 0; the same solver admits the shipped WIS blob census [16 TRI, 4 SQ, 6 RHO] with area (56,32), confirming the setup is the engine's own C4). Engine probe: 0 instances derived from this boundary (K20 = K24 = 0), 0 solutions with exhausted = true at Plain/RayLineVset/Segment × K20/K24 — complete searches. Resolution: the dual-net reading is this instance's only fill reading; a 75°-bearing prototile alphabet would be a new engine, not an extension. Certificate + probe banked at .scratch/24d-infer-addendum/. Delivered by the strong tier as a STOP (no commit from the worker); status flips in the card, module header, ROADMAP, PROPOSED.
- 2026-11-25 — **24b sprint-2 gap reclassified: the degree-4 girih field kernel already exists (L10, M139); PROPOSED's "14-fold field Q(2cos π/10)" was a label error; the real gap is engine-side (docs-only; no census movement).** The fields-doc job returned a STOP with the premise already-true: fields.rs ships L10 = Q(a), a = 2cos(π/10) = 2cos18°, minpoly x⁴−5x²+5 (ML10 :1071, RED_L10 a⁴=5a²−5 :1077, Sturm-certified ISO_L10 :1090, exact zero/mul/sign/norm via the const-deg engine, anchor battery incl. the bit-for-bit rebuild of the 20 shipped girih ROTM at /64) — landed 2026-11-21 as M139, four days BEFORE the M174 STOP that framed the kernel as missing. It is consumed at the medallion interface: Field::L10 (mod.rs), the M161 catalog record runs on crate::fields::L10 with the Kq rational wrapper + isolating-interval sign engine, cos² = (5−a²)/4 pinned exactly; docs/cyclotomic-field-layer.md is the shipped deg-3/4 design doc (L10 rule bit-verified), and medallion-interface-design.md states verbatim "L10 (degree 4, shipped) covers the girih decagon". Label resolution: girih-14 (M159) lives over K₇, degree 3; Darb-i Imam (M161) is 10-fold decagonal over L10 — PROPOSED's "the 14-fold field Q(2cos π/10)" conflated the two numerals; the field statement itself was correct. Real sprint-2 gap: infer.rs's input contract is hardwired to the landed M158 record tables + the 12-fold alphabet [TRI, SQ, RHO30, RHO150] over raw ℤ[√3]; what's needed is engine generalization onto the shipped L10//64 girih coordinates + a girih-alphabet candidate generator + an M161 substrate fixture, then the 611-tile (270 bobbin + 220 bow-tie + 121 decagon) cell-table reproduction from the general path. Kernel-adjacent residuals flagged: no L10 check_sign_order parity battery (K₇/K₉/K₁₅ have one) and Kq::mul's unreduced denominator growth (→ adopt the /64-closed convention). Status flips: PROPOSED 24b sprint-1 entry + ROADMAP 24b. Delivered by the strong tier as a STOP; re-issued as the sprint-2 engine-generalization job. Cert chain: .scratch/m161-fields-doc/STOP-REPORT.md.
- 2026-11-26 — **M177: 24e underdetermined-θ search — deterministic (θ, contact) search over documented freedom sets with ranked, byte-deterministic leaderboard emission (no census movement).** The search half of the 24h objective layer (PROPOSED 1995-1999): consume the freedom the landed engines already document, score every point against an explicit aesthetic objective, rank, emit top-k. Three independent axes (`theta_search.rs`, +1369): contact (24b-fill-freedom check ids square/truncated-square × `sweep::delta_grid` 18 rows = 36; refusals kept as honest rank-0 rows with reason strings); two-point (hankin-square/hex-two-point × θₑ 30–60° × δ_frac 0.0–0.5 = 84); motif-θ (4-8-8 5² + 3-12-12 5³ = 150); default check run 270 rows. Objective (lower better): band balance B = 1 − population CV of face widths (w = 2|area|/perimeter) at 100× weight, crossing density D = validity_stats(walls, region).joint/400 tie-breaks perfectly-balanced rows; hankin axes score B alone. Ranking scored-ascending with (B, crossings, δ) tie-breaks; emission `theta-search-leaderboard/v1` byte-deterministic (BTreeMap/BTreeSet orders, no RNG/time/hidden state; two-run byte-identity pinned). Validation: an independent Python mirror of the strapwork pipeline reproduces ALL 36 contact-row Joint counts exactly (square and ts full δ tables) + closed forms (sq-90 400 = 20×20 centers, D=1; sq-45 840 = 21×20+20×21 midpoints, D=2.1, faces 685 = 361+324; ts-90 145 = 64 octagon + 81 diamond centers, faces 224 tetrakis triangles of width exactly 1/2, multiset-equal to the registered tetrakis_square; ts-45 912 = 512+144+256, faces 849 = 512 tri + 224 pent + 49 sq + 64 oct, B = 0.2767532525240787 at 2.5e-16). Two documented discoveries: face census counts faces fully inside region.padding(-1e-9) — the square's integer lattice excludes 76 exact-boundary ring diamonds (685, not 761) while ts (irrational pitch) has none; and the hand-model "δ=90 tops both substrates" is FALSIFIED for the square — at δ=45 two rows tie at B=1 and the density tie-break ranks 840 (D=2.1) over 400 (D=1) — reported honestly, never tuned (ts δ=90 does top via the balance decade; 3-12-12 classic B=−0.593 is legitimate under the documented objective). Scope: theta_search.rs new; sweep.rs visibility-only (5 items → pub(crate): params_at_default, bbox_area, delta_grid, panic_payload_message, classic_motifs_3_12_12); lib.rs one module line. Bonner-corrections validation leg stays blocked (24g book-gated). Verification: cargo check --workspace --all-targets 0 warnings; full workspace suite run TWICE on the delivery tree (1439 = 1431+8; lib 1298→1306); on the folded tree tess-tilings 1307→1315, total 1460→1468. Census: no movement (built-ins 165, memberships 186). Delivered by the frontier tier; battery + PROGRESS.md banked at .scratch/theta-search-24e/.
- 2026-11-26 — **M178 (design): degree-5 cyclotomic field layer — K₁₁ = Q(2cos(2π/11)) with the N₁₁ sine extension designed and spike-validated (docs-only; no census movement).** The design doc unblocking 24c n=11 and the M171 degree-5 stall: docs/cyclotomic-field-degree5.md (+486), delivered by the frontier tier from the degree5-fields-design brief. Certified constants (exact int/Fraction spike, stdlib-only, 48/48 checks green; banked .scratch/degree5-fields-design/): m₁₁ = y⁵+y⁴−4y³−3y²+3y+1 derived two independent ways (exact Laurent identity x⁵·m(x+x⁻¹) = Φ₁₁; Newton power sums p₁..p₅ = −1, 9, −4, 25, −16), irreducibility certified (Eisenstein-at-11 on Φ₁₁(x+1) + mod-2 + separability); conjugates 2cos(2πk/11) k=1..5 summing −1; disc = 11⁴ ⇒ Z[α] is the maximal order (denominator-free D=1 core; degree 5 prime ⇒ no subfields — the K₁₅⊃Q(√5) complication absent); RED11 multiplication tower (b⁵..b⁸ low→high) + exact tower-wrap certificates C_k = C₁₁₋ₖ, C₁₁ = 2; ISO11 = [112911137, 112911138]/2²⁶ strictly increasing on the bracket (exact integer-sign bracket, Sturm-isolated; corrects the hand estimate 112921137 from the earlier plan); N₁₁ = K₁₁(w), w = 2sin(π/11), w² = 2−α, N(2−α) = m₁₁(2) = 11 prime ⇒ w ∉ K₁₁ (genuine quadratic extension, [Q(ζ₄₄)⁺:K₁₁] = 2); battery 55 elements (18 raw /64 + 14 pins + 23 strap/exit shapes): exact sign == float sign, all distinct (min gap 0.0559), exact total order == float order, 0 bisections across all 1485 pairwise comparator differences, Horner peaks 112/113 bits at s=26 (i64-impossible, i128-safe, 3 certified bisection rounds); N₁₁ geometry at /64: hull walk closes exactly, all 11 edges unit as exact N₁₁ elements, companion rotation about the exact centroid, worked pin example P = M₃ − R_{π/11}M₇, d-rule 2(i−j)−1 ≡ 2. n=13 probe pre-derived (m₁₃ = y⁶+y⁵−5y⁴−4y³+6y²+3y−1, disc = 13⁵, ISO13 = [118843896, 118843897]/2²⁶; D=6 envelope flag: sa = 5·26 exceeds i128 ⇒ s₀ drop or gcd-normalize needed — feeds the odd-n extension design job). FINDING flagged for a separate code job: shipped n9::Nq::sgn's mixed-sign arm (n9.rs:156–171) returns sgn(u) unconditionally (then_with returns self unless Equal), contradicting its own doc-comment product rule exactly on mixed-sign elements with u² < s·v² (worked counterexample u=1, v=−2 ⇒ 1−2w₉ ≈ −0.368 < 0 but the arm returns Greater); latent — the n9 battery never exercises that subset. Integration: INDEX + ROADMAP + PROPOSED pointer lines applied at pick; M178 assigned by landing order (A3 shifts to M179). Verification: cargo check --workspace --all-targets 0 warnings; census no movement (built-ins 165, memberships 186); tests 1475 = 78+37+1318+42 (docs-only, zero code movement). Delivered by the frontier tier; spike + log banked at .scratch/degree5-fields-design/.
- 2026-11-26 — **M179 (design): odd-n cyclotomic field layer extension — n = 13 (K₁₃ degree-6 class) + the general prime-n shape, spike-validated (docs-only; no census movement).** Successor to M178, delivered by the frontier tier from the odd-n-fields-design brief: docs/cyclotomic-field-odd-n.md (+843; replaces M178 §7's n=13 stub and CORRECTS its subfield claim — errata line added there at integration). Certified constants (exact int/Fraction spike, stdlib-only, 93/93 checks green, rc = 0; banked .scratch/odd-n-fields-design/): m₁₃ = y⁶+y⁵−5y⁴−4y³+6y²+3y−1 derived two independent ways (exact Laurent identity x⁶·m₁₃(x+x⁻¹) = Φ₁₃ + Newton power sums p₁..p₆ = −1,11,−4,31,−16,98), irreducibility via Rabin witnesses 5/3/7-class tests; disc = 13⁵ = 371293 (Bareiss) ⇒ Z[α] maximal — the prime-n lemma disc = p^((p−3)/2) re-verified at n = 11 AND 13 plus p ∈ {3,5,7,17,19,23}. SUBFIELD CORRECTION (M178 §7's "degree 6 prime ⇒ still no subfields" is false): Gal(K₁₃) ≅ Z/6 — unique quadratic Q(√13) (η = [5,−4,−8,2,2,0], η² = 13 exact) and unique cubic F₃ (h₃ = y³+y²−4y+1, disc 13²); K₁₃ = F₃·Q(√13), disc chain 13⁴·13 = 13⁵ consistent. RED13 rows b⁶..b¹⁰ (fold amplification 20/25/111/152/491) + tower wrap C_k = C₁₃₋ₖ, C₁₃ = 2. D = 6 i128-envelope RESOLVED with evidence: s = 26 is structurally impossible (the primitive α⁵ monomial alone overflows at 135 bits; gcd cannot help); resolution = the pre-registered s₀-drop to s = 20 (R1 battery single-pass decisiveness, R2 the m₁₃-side poly_sign_at mid-eval wall through BISECT_CAP = 4 — the binding gate, element-height-independent; R3 largest qualifying s): ISO13 = [1856935, 1856936]/2²⁰ Sturm-isolated, m₁₃′ strictly increasing; measured: battery acc peaks 113/127 bits, mid-eval walls 110/114/110/125 (all four bisection rounds certified — one more than K₁₁'s three), L1 ceiling 7.706×10⁶ vs battery max 20480 (377× margin), μ min 2332 / median 2.861×10⁵; gcd-normalize adopted SECONDARY in the N₁₃ mixed-sign arm only (median 12 / max 14 bits saved — cannot touch the monomial wall); i256 rejected (2× kernel cost for a wall the drop removes). Key methodological finding: the naive all-elements round-gate and the naive width-form "21.1-bit precision wall" are both wrong (per-pair μ ≥ 99.9 measured). N₁₃ sine extension: w = 2sin(π/13), w² = 2−α, N(2−α) = m₁₃(2) = 13 — genuine quadratic; the spike PROVES the general degree theorem w_n ∉ K_n for every odd n (2−α = −ζ⁻¹(1−ζ)² order argument; norm certificate = p at prime/prime-power n; Rabin witnesses 5/3/7 at n = 9/11/13; structural finding: n = 15/21 have NO witness at any prime — Gal(Q(w_n)) = (Z/4n)*/±1 exponent < φ(n) — irreducible over Q yet reducible mod every prime; the degree theorem there rests on the order argument). /64 hull geometry mirrors K₁₁ (closure, 13 unit edges exact with worst canonical coefficient 1, centroid-then-rotate companion rotation, pin P = M₃ − R_{π/13}M₇, d-rule → {13/4}); star-walk shoelace factors {13/1..13/6} exact. BATTERY_K13: 59 elements (62 constructed, 3 exact duplicates dropped — the battery is a set), 1711 comparator pairs, min gap 0.01199, heights to 4096, 0-bisection single-pass everywhere; N₁₃ battery 67 elements with 4 mandated wrong-shortcut mixed-sign regressions ((1,−3),(2,−5),(3,−7),(−1,3) — the n9 sgn lesson; (1,±2) become boundary controls since 1−2w > 0 at n = 13) and 4 exact-zero elements (zero-awareness). General prime-n recipe uniform in n; applicability now 7/9/11/13/15/17/21 at design level; composite discs MEASURED (n=9: 81 = 9², n=15: 1125 = 5·15², n=21: 453789 = 3³·7⁵ — the pre-spike guesses 225/1029 were wrong; conductor-discriminant formula verified); s_max(D) = 58/38/28/22/18/15 for D = 3..8 — D = 7 never arises (φ(n) = 14 unsolvable, brute-forced n ≤ 2000), next real wall D = 8 (K₁₇). Named n = 13 consumers: the 24c monster rung (the entry's "n ≤ 12" scope line flagged for extension in PROPOSED), 11/13-pointed-star hankin instances (PROPOSED M99 remainder), Harriss #18 n-fold @13; Say-awen 21-fold shares the D = 6 depth class. Consumer contract pre-specified: K13 fields.rs block (mirrors L10), Field::K13 additive tag, monster/n13.rs N13 with FieldEl, /64 convention per the M161 Kq catalog pattern, contact_cos2 = None. Integration: INDEX + ROADMAP + PROPOSED pointer lines applied at pick; M179 assigned by landing order (A3 shifts to M180). Verification: cargo check --workspace --all-targets 0 warnings; census no movement (built-ins 165, memberships 186); docs-only — zero code movement (tests 1498 = 78+40+1326+54 at the pick, per-crate counts live-verified). Delivered by the frontier tier; spike + log banked at .scratch/odd-n-fields-design/.
- 2026-11-26 — **M180: girih inference engine (24b sprint-2) — Plain-level generalization of the WIS substitution engine onto the girih family, S2/S3 exact (medallion layer only; no census movement).** Delivered by the strong tier (base 46b1658, cherry-picked onto c2bca4b): new `medallion/girih_infer.rs` (1245 lines — frontier/candidate machinery, self-contained exact-sign descent sgnL10 for K10 heights, conservative CELL=2.0 spatial cell-grid prefilters over hole edges/vertices and placed tiles, backtracker recursion) + `medallion/hostgirih.rs` (#![cfg(test)], 719 lines, 5-test battery) + mod.rs +2. Zero-touch guarantee: infer.rs/hostwis.rs/fields/families/registry untouched — WIS behavior byte-identical by construction, all existing WIS tests green unmodified. The 0/1810 finding (restated per ruling): 0 of 1810 landed interior edges lie on any carried exit-ray/{10/3}-chord line of the M161 record ⇒ C2 anatomy has no girih counterpart (the girih substitution absorbs its strapwork); the girih engine runs the Plain-equivalent stack C1+C3+C4 and the WIS anatomy levels (RayLine/Vset/Segment) stay WIS-substrate-only. Battery (live, 5 passed): sgnl10_matches_float (the Python prototype's exact-sign descent dropped the 5× factor on the √5 cross term — found and fixed pre-Rust, exhaustively checked over 330,321 elements: old wrong on 6,347, corrected wrong on 0); girih_decagon_hole_exhaustive_census (exhausted, 11 solutions, 11 distinct fingerprints, census {[0,0,1]:1, [3,1,0]:10}, two runs byte-identical); m161_rebuild_exact_identities (611 tiles, census 270/220/121, 4150 directed/2340 undirected unit edges, single 530-edge CCW hole, exact area identity boundary-shoelace = tile-sum = (0,−93440,0,59200)/64, Euler disk χ=2 over V=1730, corner cos² classes {(−16,0,16,0):2730, (64,0,−16,0):1420}, candidates = 7 on every hole edge); m161_guided_walk_general_path (611/611 steps through the engine's own frontier/candidate/C1–C4 machinery, zero patch data inside the engine); m161_freedom_set_capped_deterministic (cap hit, nodes == max+1, two runs byte-identical incl. seq_hash; the capped 530-edge run executes on a 512 MB scoped-thread stack — results stack-independent). S3 comparison: the shipped Darb-i Imam 611-tile cell table is reached as a member of the engine's freedom set with ZERO divergences — ground-truth bar (M158 + M161) now met in full. En-route fix: GirihTile::new seeded bbox as [INFINITY; 4] so bbox_disjoint never fired (pairwise phase consulted every placed tile; the prefilter was inert, never unsound — pinned assertions unchanged across the fix; girih suite 476 s → 40 s with the cell grids). Verification: full cargo test --workspace green at the pick base (1458 live incl. the +5 battery); CARGO_INCREMENTAL=0 cargo check --workspace --all-targets zero warnings; census no movement (built-ins 165, memberships 186); integrated onto c2bca4b with battery 5 green + census-pin suite green, totals 1517 = 78+40+1331+68 (live-verified at integration).
- 2026-11-26 — **M181 (design): 24c odd-n engine-side design — the (n,c) monster rungs at n = 11, 13 over the designed field layers, spike-validated (docs-only; no census movement).** Third in the cyclotomic design arc (M178 → M179 → this), delivered by the frontier tier: docs/medallion-24c-odd-n-design.md (+433). Per-record engine-side designs for SEVEN rotated-family rungs — (11,2), (11,3), (11,4), (13,2), (13,3), (13,4), (13,5) — deviation D1: the Kaplan band (p. 123) admits the Δ=1 rungs (11,4)/(13,5) beyond the brief's five, and the census settles them clean (also fixes (13,2)'s contact figure: raw d=7, canonical fold 6). All constants machine-settled exactly (stdlib Fraction spike, 226 checks / 0 failures, banked .scratch/24c-oddn-engine-design/): both crossings at t = s = 1/2 for every record, split slots, cos² tuples FULL-degree over K_n for all seven ⇒ contact_cos2 = None everywhere (pure-K records; the N-layer two-level rule stays mandated for the field batteries, not the geometry), |P|² tuples, exact windows (event counts 123/121/123 at n=11, 175/175/173/173 at n=13), t/s linearity with t₀∈{0,1} Δ-specific (V₂ lies on the π/n ray at every n; Δ≥3 gets genuine K t₀), window-pin verdict splits on Δ — Δ≥2 pins at the exact window midpoint, Δ=1 does not, matching the shipped (9,2)/(9,3) pair; the Δ=1 rung shares its σ_hi with the same-n Δ=2 rung. T1 parity theorem extended to prime n, proof COMPLETE (parallel pin-map injectivity on all n(n−1) ordered pairs, zero axis-parallel midpoint pins, two-distinct-angles census over 54/88/130 clean parallel pins) PLUS correction D2: the ROTATED pin map is 2-to-1 — P(i,j) = P(j+h+1, i+h) is the κ A/B-swap relabeling of one configuration (distinct pins (n²+n)/2 = 45/66/91); records canonicalize at the (Δ,0) labeling; the n=9 census5 orbit re-confirmed (O_A-rotation by 2πs/9 maps config(2,0) onto config(2+s,s) as vertex sets). D4: outside-convex-polygon classification is mixed-signs = outside (the all-negative reading is wrong — caught by the n9 oracle before any 11/13 claim). Field-consumption map: Field::K11/K13 tags, Kq over ISO11@s=26 / ISO13@s₀=20 exactly as contracted, /64 convention, M163 cross-check θ = d_canon·180/n; engine gaps mapped (n9::Nq width-3 hardcoding → genericize over D rather than triplicate; ISO-bracket plumbing per field); headroom measured — max bit height 22 < 2⁵⁰ (M164 bound), kmul peak 25 bits < 127, 0 bisections across 1.24M ksgn calls on the full census+record workload. 14-mandate verification-gate spec per record (doc §8), incl. field-level wrong-shortcut mixed-sign regressions (the n9 sgn lesson, mandated so the implementation cannot skip them) and a new n²-enumeration census regression as oracle pin. Integration: 24c scope line extended n ≤ 12 → n ≤ 13; PROPOSED closing note superseded (the "n = 11 blocked"/"13-rung" remarks retired); field docs' §5.3 consumer bullets added; ROADMAP status flip. Implementation job (7 catalog rows + N-layer genericization + batteries) queued: effort M, tier strong, after the K₁₁/K₁₃ fields land. Verification: cargo check --workspace --all-targets 0 warnings; census no movement (built-ins 165, memberships 186); docs-only — zero code movement. Delivered by the frontier tier; spike + green log + record constants banked at .scratch/24c-oddn-engine-design/.
- 2026-11-26 — **M182: odd-n prime cyclotomic K-layers land — `Field::K11` + `Field::K13` additive fields.rs blocks + sign-engine envelope erratum + peak-bit wrap guard (no census movement).** K₁₁ per M178, K₁₃ per M179: certified minpolys (exact Laurent identity, in-test F₂ Rabin irreducibility, disc 11⁴/13⁵ via knorm Sylvester), RED towers b⁵..b⁸ / b⁶..b¹⁰ with exact wrap certificates (N(b) = −1 both), ISO brackets ISO11 = [112911137, 112911138]/2²⁶ and ISO13 = [1856935, 1856936]/2²⁰ (M179 R-rule s₀), batteries BATTERY_K11 55 / BATTERY_K13 59 elements (3 exact dups dropped: (−17,9,0,0,0,0)×2, (−7,4,0,0,0,0)) — single-pass decisive with **0 bisections** across all 1485/1711 comparator pairs (interval-Horner peaks 113 bits), exact sign/order == float; medallion `Field` gains K11/K13 tags (declaration-only, M171-K9 shape). **Envelope erratum (M178 §2.2/§8-Q2, M179 §2.2, applied):** the binding i128 wall of `poly_sign_at` near a root is the Horner **intermediate** — step `A₁·num = 2^{deg·s′}·(m(y)−m₀)` ≈ |m₀|·2^{deg·s′}, wall **deg·s′+1** — not the final-value bits the design docs tabulated (K₁₁ walls 112/115/118/124, K₁₃ 110/114/110/125 reproduce exactly as final bits, asserted by `k11_k13_sign_engine_envelope`). Exact audit: ISO11@26 endpoints need 131 bits, CAP=4 rounds 136/141/146/151; ISO13@20 endpoints 121, rounds 127/133/139/145 (only round 1 i128-executable); shipped fields all fit (K₇/K₉ 94, K₁₅/L₁₀ 105/107). **Landing = option C:** constants stand (M178/M181 citations intact); bracket endpoint certification runs through an exact test-only 192-bit Horner (`poly_scan_192` in `check_iso_bracket`) with i128 parity wherever the envelope fits — every field keeps engine evidence; full-contract grids (deg 5 → s = 21, deg 6 → s = 16) documented, not shipped. **Hardening:** `poly_sign_at` Horner steps are now checked ops — past-envelope evaluation panics loudly in every profile (silent release wrap retired); non-firing live-proven on all certified workloads (brackets, batteries, full 1344-test tilings suite incl. census/monster paths). Integration: cherry-picked onto c4e30fa (M181), hunks disjoint, merged clean; M-number by landing order; STOP-gate (d) process on record (.scratch/oddn-fields-impl/GATE_REPORT.md — live A/B/C option audit before the pick). Next queued: the 24c rung implementation (7 catalog rows + N-layer genericization over D) — now unblocked. Verification: cargo check --workspace --all-targets 0 warnings; cargo test --workspace 1530 passed / 0 failed / 0 ignored (core 78, gui 40, tilings 1344, tui 68 — base 1517 + 13); census no movement (built-ins 165, memberships 186). Fresh verify_impl + envelope audits banked .scratch/oddn-fields-impl/. Delivered by the strong tier.
- 2026-11-26 — **M183 (design): §23i new-field tiers — Say-awen 17/21-fold field design; the D = 8 wall verdict (NON-QUALIFICATION) + K₂₁ verbatim transfer + the p = 43 square-class extension certificate (docs-only; no census movement).** Fourth in the cyclotomic design arc (M178 → M179 → M181 → this), delivered by the frontier tier: docs/cyclotomic-field-17-21-design.md (+587). **K₁₇ (degree 8):** constants fully certified (disc 17⁷ via the prime-n lemma — 17⁷ = 410,338,673 verified; mod-3 Rabin irreducibility; norm 17 prime — the M179 certificate transfers) but the D = 8 envelope stress test returns **NON-QUALIFICATION**: measured True-flag walls s = 11→111, 12→111, 13→126, 14→133 (R2 kill), 15→140 (R2 kill); R1 undecided pairs 4/2/2/1/1 kill {11,12,13}; structural worst-pair mu = 0.2559 < 1 at s = 13 (representation-robust: both c₈ = 0); α⁸ monomial 128 bits at the s = 15 ceiling — the partition over [11, 15] is complete: **no s qualifies**. This is the ladder's structural limit under the 127-bit i128 engine (the corrected deg·s′+1 intermediate law from M182 applies); Say-awen 17-fold is blocked on an engine decision (accumulator width vs non-consecutive isolation scheme vs reduced battery envelope) — the spike is the reusable stress harness for any such change. **K₂₁ (degree 6, composite 3·7):** transfers K₁₃'s depth class verbatim — s₀ = 21 (R2 wall exactly at the 127-bit boundary), battery 71/2485 single-pass green, acc peaks 118/118, disc 453789 verified. **Extension certificate:** the M179 prime-n norm route is VACUOUS at n = 21 (m₂₁(2) = Φ₂₁(1) = 1, a square; Φ₂₁(2) = 2359 is the full-field norm) and the Rabin route on m₂₁(2−y²) is structurally impossible (Gal(Q(ζ₈₄)⁺) exponent 6 < 12; DDF census exactly the pre-registered {5,11,17,19:{6:12}, 13,43:{2:12}}; inert-prime F_{p⁶} route vacuous) — replaced by a **p = 43 square-class witness**: roots [11,12,13,23,33,38], (2−α)²¹ ≡ −1 per-root and in F₄₃[x]/(m₂₁) ⟹ s non-square ⟹ [K₂₁(w₂₁):K₂₁] = 2. **Corrected §23i applicability table** (supersedes M179 §7.3's K₁₇/K₂₁ rows + fixes the stale "degree-3/4" claim): Tier 1 field shipped (Danzer 7-fold, Goodman-Strauss 7-fold rhomb, Nischke–Danzer deltoids — K₇; Harriss 9-fold — K₉+Nq; CAST 10-fold — L₁₀); Tier 2 shipped/designed (K₁₁/K₁₃ shipped M182; Say-awen 21-fold implementation-ready at the field layer); Tier 3 engine-blocked (Say-awen 17-fold). Corrections ledger (doc §8): sine-monotonicity INCREASING both fields; edge constant [4096]+[0]* = 64² numerator units; w₂₁ = 2cos(19π/42); α₂₁ ≈ 1.91115; H n=10 cosine-fold bug; two latent spike bugs fixed en route (pquo in DDF; %10-vs-abs fold). Spike: stdlib Fraction, 97/97 checks green rc = 0 (banked .scratch/sayawen-17-21-design/ with run1-3 baselines). Integration: PROPOSED §23i replaced verbatim per doc §6.2 (with the post-M182 shipped-status corrections the frontier's draft could not know); M179 §7.3 table updated (K₁₁/K₁₃ → shipped M182; K₁₇ → engine-blocked; K₂₁ → implementation-ready); ROADMAP status lines + M183 bullet; INDEX bullet. Open questions (doc §7): the D = 8 engine decision (the only 17-fold blocker); Say-awen 21 substitution-table work (the XL remainder); the K₂₁ tie-arm unreachability assert must cite the square-class certificate, not a norm value. Verification: cargo check --workspace --all-targets 0 warnings; census no movement (built-ins 165, memberships 186); docs-only — zero code movement. Delivered by the frontier tier; spike + green log + baselines banked at .scratch/sayawen-17-21-design/.
- 2026-11-26 — **M184: per-tiling `depth` parameter on glb-binary-n7 — retires the e01fc76 scale override, closes the TUI-thumb depth-4 gap (no census movement).** Fast-tier production landing (first pass post-recovery — the borderline-sizing watch verdict: NO rework, the class stays fast). glb_binary_n7.rs: `depth` Int param APPENDED at the END of the spec list (bounds 0..=5, default 0, step 1 — fingerprint-order safe); depth 0 → the budget rule byte-identical (D_MIN 3 / D_MAX 5 / VIEW_BUDGET 2500); 1..=5 → pinned exactly; out-of-range → named refusal (never a silent snap); +3 tests. tess-gui/ui.rs: GLB_BINARY_N7_PREVIEW_SCALE (e01fc76's scale=1.0 card override) retired → GLB_BINARY_N7_PREVIEW_DEPTH = 3 via the param; probe/window derivation unchanged. tess-tui/thumb.rs: the TUI-thumb depth-4 gap closed via the same param semantics; cache key from effective params. Byte-identity triple (worker-verified live, release): glb export default byte-identical (13046 tiles, 2249892 B; depth=3 pinned == default byte-identical — the budget rule already lands on 3), Penrose control byte-identical (2936), explore rows byte-identical (17). Depth ladder: 2 → 3816 tiles (0.198 s); 4 → 46423 (37.7 s); 5 → 169116 (2m9.7 s); 6/−1/x → refusals exit 1. Intentional card change (documented): GUI card 285 ms / 289 tiles at world scale 2.75 (was 134 ms / 2028 at scale 1.0); TUI thumb 275 ms / 274 (was 1.375 s / 915). Integration fix (orchestrator, anticipated by both briefs): the e5dc356 param-surface lock test simulated appending a hypothetical `depth` spec — the real landed spec collides by design; premise updated (real tail `,depth=0` pinned appended-not-spliced; generic append-detectability preserved via `future_param`). Verification: 0 warnings; suite on the tip 1548 = 84+40+1356+68, 0 failed; census no movement (165/186). Evidence: .scratch/depthparam-api-recon/ (REPORT + IMPL).
- 2026-11-26 — **M185 (docs-only): stale parameter-surface claims fixed — README third-param enumeration (9 tilings) + the nonexistent Choice-kind clause (no census movement).** The two stale claims the e5dc356 pins discovered and reported-not-fixed, now fixed by the same tier: README's "three families add a third" enumeration (named 3; actually 9 — star-and-cross, hexagram, Pythagorean, penrose_p2 + the isohedral family ih1/6/7/27/29 with shaped offsets declared before scale/rotation) rewritten accurately with the pinned scale/rotation paragraph byte-unchanged and the three named third-param anchors kept single-match; the lib.rs test comment asserting a Choice variant with a variant list replaced by the honest statement (ParamKind = Float/Int/Bool/Angle only; DESIGN.md already accurate, untouched). Verification: 0 warnings; census pins 76/76 live; 9/9 param-surface pins; docs-only. The pin-then-fix loop working as designed.
- 2026-11-26 — **M186: Ammann A3 non-edge-to-edge substitution lands — `ammann-a3` registry entry from the banked exact Z[φ] derivation (Quasiperiodic 17 → 18, built-ins 165 → 166, memberships 186 → 187).** Third rung of the owner's A1–A4 arc (A2 = golden bee M104, A4 = M173; A1 parked, no substitution structure). Delivered by the worker tier on recovery dispatch 1, zero STOPs: ammann_a3.rs (1610 lines) implements the three rectilinear Z-chairs (W1 = (15,23), H1 = (8,15) in Z[φ]; areas 402+641φ / 641+1043φ (= φ·A1) / 478+804φ) with 12 oriented states, substitution rows certified at the T-junction census pins 9/4 · 13/5 · 9/4 (levels 1–3 full-edge vs T-locations; level-2 = 6/9/7 tiles, 9/13/9 full-edge, 4/5/4 T, 0 split), count matrix N = [[1,1,0],[3,0,1],[2,0,1]] with N·A = φ²·A verified, non-edge-to-edge emission with T-junctions documented never hidden (the A4/M173 family precedent), single P2 body-centred seed, inradius (1+7φ)/2, declared_symmetry None. Derivation-vs-live: derive_a3.py + dump_a3_tables.py re-run green — 12/12 SHAPE + 12/12 RULE byte-match vs the banked certificate; the three en-route fixes were test-code only (Z[φ] conjugate N(3−2φ) = −1; count_rule column order; odd-parent frame swap) — production geometry/tables unchanged vs certificate. Wiring: family file only (register, classification arm, IDS, family census 17→18; nonperiodic — no lattice-culling line); census pins across lib.rs (per-tab vec 22→23, 165→166, 186→187, INDEX files anchor, metadata-token census), tess-tui + tess-gui registry-size pins (orchestrator-only crates per AGENTS.md — flipped under the M173 precedent, flagged); docs: README/INDEX/TAXONOMY/DESIGN/aperiodic/quasiperiodic + the per-tiling doc ammann-a3.md; the stale README/DESIGN "currently N tests" line set live (re-set to the true total at this amend — the count moved under it twice). Integration: cherry-pick conflict on the census-comment line resolved (M182 M-list entry preserved + A3's numbers + the M186 M-list entry); PROPOSED §23b A3 status flip; ROADMAP Ammann-sets line; CHANGELOG M184/M185/M186 entries appended (M184/M185 had been integrated without entries — repaired here). Verification: 0 warnings; battery 11/11 + census pins green in-tree and re-verified at the pick (tilings 1367 = 1356 + 11, tui 68, gui 40, core 84 live); insurance suite at the pick (hold until green). Delivered by the worker tier; spec + scripts + IMPL.md banked at .scratch/ammann-a3/.
- 2026-11-26 — **M187: 24c odd-n monster rungs implemented — rotodd.rs generic engine + seven (n,c) catalog rows at n = 11, 13 over the landed K11/K13 fields (no registry movement).** Delivered by the strong tier (base e5dc356, WIP milestones squashed at integration; live spike re-verified every banked M181 constant before the engine landed — all 7 pins x/y/|P|², all 7 cos² = (2+C_d(b))/4 exact, all 14 window endpoints exact, event counts 123/121/123 (n=11) and 175/175/173/173 (n=13), persistent = [], no STOP gate triggered). **N-layer genericization:** medallion/monster/rotodd.rs introduces the `Core` trait + two-level `Nq<F>` coordinates over K9/K11/K13 (rotations, hull_odd/pin_rot/cheb/conj, RotSpec + verify_pair_rot, RotGeom σ-census); n9.rs slimmed to the K9 instance with the full suite (1353 at the surgery commit, before n11/n13 existed) holding byte-identity; hub catalog extended to 15 rows. En-route engine bug found+fixed: RotGeom::new rv = rot_half(a[q]) (rotated vertex, per the spike's RV), was wrongly the rotated direction. **Batteries:** n11.rs 16 + n13.rs 7 tests — all 14 §8 mandates × 7 records ((11,2..4), (13,2..5)): pin exactness, crossings at t = s = 1/2, eAB/eBA, the d-rule with the (13,2) 7→6 fold, full-degree cos² orbits ⇒ contact_cos2 = None ×7, exact-K window census (midpoint verdicts, shared σ_hi at the Δ=1 rungs, below/above states), outline formulas + simplicity, κ maps, dirty = 0, purity mixed() == 0, M163 θ-checks ×15, n² 2-to-1 pin census (66/91 distinct pins, collinear fixed locus). K11 product-rule regression: 1−2w < 0 with flipped set exactly {(1,−2),(1,−3),(−1,2),(−1,3)}; K13: 4 mandated wrong-shortcut elements + (1,±2) boundary controls + sweep burden 24. §12 resolutions: N-layer = trait-over-core-field; §8.14 census ships as a release test; catalog ρ = σ = 1; D4 = mixed-signs-outside. fields.rs: all 14 K11/K13 #[allow(dead_code)] dropped (fully consumed); medallion/mod.rs Field::K11/K13 de-staled; monster module docs (family wiring n ∈ {8..13}, census-pin ladder + partner map, window table, {11/1}/{13/1} precedent). lib.rs untouched by the tier — M-list entry + this entry added at integration. Verification: 0 warnings; tess-tilings 1381 (1367 + 14), census filter 81 (77 + 4), tess-core 84 live on the squashed tree; squashed-tree-vs-delivered-tree diff empty on medallion/fields paths; insurance suite at integration (hold until green). Census: built-ins 166, memberships 187 — no registry movement (rungs are medallion-layer records, not registry tilings).
- 2026-11-26 — **M188: medallion third-layer composition design — absorbing the medallion layer into the strapwork weave (design doc, no code).** Delivered by the strong tier (Job 2 of the 24c dispatch, `docs/medallion-third-layer-design.md`, 411 lines). The design answers "how do the intermediate/interstitial layers, straps, and boundaries compose": the medallion figure (chords + marched exit rays of placed records) is absorbed at the wall stage into the same `Vec<Wall>` as the host strapwork *before* `build_map` — one Eulerian/two-strand map, so all four Kaplan decoration styles decide honesty on the fused map, not on separate layers. Suppression without clipping: PIC rays never cross tile interiors ⟹ suppression is by seed, no geometric clipper. Continuity law: at a contact, `θ_record = d·180/n = δ` — free via the M163 identity when δ matches, a named gate error otherwise (honest failure, never silent). Boundary surface: two default-empty `Tiling` hooks (`extra_walls`, `suppressed_seeds`), `walls_layered`, two `Medallion` f64 views, one error variant; `tess-core` names no medallion concept. Certification anchors: WIS/3.12.12 interstitial closure, khatam {8/2}@45° segment-multiset identity, M172 honeycomb δ=60 pass/δ=30 named fail; the M164 wall-stage reading cited. Nested medallions + field tower held as §10 backlog variations. Integration: PROPOSED §24 header pointer, ROADMAP 24b line, INDEX design-doc bullet added. No code, no registry movement, no test-count change.
- 2026-11-26 — **M189: living-docs drift audit + permanent de-staling of the hardcoded test counts (docs only, fast tier).** Delivered by the fast tier (audit script + findings banked at .scratch/docs-drift-audit/). Five files fixed: README.md:195 and docs/DESIGN.md:135 drop the hardcoded "currently 1559 tests" clause (staled 3× in one day: 1528→1559→1574 — the number is gone, so it can never stale again; "all green, zero warnings" retained); PATTERNS.MD:10 re-pinned 163→166 implemented tilings; AGENTS.md:12 dropped the stale "(848 tests)"; docs/families/aperiodic.md M168 status line now ends "166 tilings, 187 memberships, all current" (166/187 remain guard-pinned by census_surface_docs_match_registry; the test-count clause is explicitly unpinned). Report-only findings (orchestrator-owned, no action forced): TAXONOMY.md L3 M76 historical note (live counts at L10-11 match); docs/families/*.md M34..M146 frozen historical status lines; REVIEW.md pre-repo-era; PROPOSED/ROADMAP sprint-allocation test counts; M-token orphans — ROADMAP: M61 (parked wheel tiling, git de53cce, correctly headerless); PROPOSED: M61 (as above), M1/M2 (math glide labels, false positives), M15 (star-cross, pre-changelog, body-referenced in M36), M58 (pentagon type 7 bounded-negative, 7b409f1, deferred never recorded), M66–M71 (UI rework cbd9b23, landed+pushed, no headers), M73 (type-8 integer cell, never recorded). README (1 token) + INDEX (6 tokens) all match headers. CHANGELOG covers M18..M186 headers, 148 headers/159 lines. Bonus: per-tab specs [22,40,81,34,38,25,62,17,48,24,22] live registry-only (no doc claims them); per-tab counts in README/INDEX/TAXONOMY all match live and are guard-pinned. Verification at pick: census 81/81, param_surface 9/9, doc-sync targeted 9/9, tess-core 84, zero warnings. One self-caught hazard fixed en route: the aperiodic reword initially broke the guard's `number_before_suffix(" memberships,")` parse; reworded to "memberships, all current" and the guard passed.
- 2026-11-26 — **M190: user-review text/relabel batch — wallpaper-note cleanup, nonperiodic substitution vocabulary, pinwheel recategorized Aperiodic → Nonperiodic (fast tier, registry metadata move, built-ins 166 unchanged).** Delivered by the fast tier (commit 8b5123c on base 7dcb9f2) in response to the 2026-11-26 user app review; README/category.rs/pinwheel.md consequences applied at integration by the orchestrator (fast-tier guard had README edit-forbidden). **E1 (wallpaper dev-note):** browse.rs card strings no longer say "registered realizer" / "M85 closed the p3m1 gap" — the complete-catalog branch now reads "complete catalog: all 17 wallpaper groups represented", gaps read "not yet represented: …"; the browse.rs guard test pin reworded to match; internal M85/p3m1 comments elsewhere in the codebase intentionally untouched (not card strings). **E2 (substitution vocabulary):** the five limit-periodic substitution cards (domino, half-hex, period-doubling, Thue–Morse, period-tripling) drop the "Monotile" label (its emitter was the shared `prototiles: Some(1)` classification arm — removed in those five arms only; the four legitimate monotiles hat/turtle/spectre/Taylor–Socolar keep it) and drop `aperiodic_status` (tile-set aperiodicity is distinct from long-range order); card text now leads with "non-periodic substitution tiling" and states the tiles admit periodic tilings while the substitution forces nonperiodic order; "limit-periodic" retained strictly as the long-range-order tag. **E3 (pinwheel move):** the pinwheel's bare triangle tiles periodically — it is a nonperiodic substitution tiling, not an aperiodic tile set; declared category Aperiodic → Nonperiodic, arrangements.rs classification family list updated, card text "Non-periodic Pythagorean-triangle tiling (Conway–Radin pinwheel); homochiral; tiles in infinitely many orientations" (homochiral kept — meaningful for the scalene triangle). Census re-derived live: per-tab vec [11, 20, 33, 17, 17, 5, 30, 8, 23, **11, 12**] (Aperiodic 12→11, Nonperiodic 11→12); built-ins 166, memberships 187 unchanged (a move). **Integration additions:** README per-tab prose re-pinned (Aperiodic 11, pinwheel dropped from its member list; Nonperiodic 12, pinwheel added), category.rs doc comments de-staled (pinwheel moved to the Nonperiodic note), docs/tilings/pinwheel.md descriptor "aperiodic Pythagorean" → "non-periodic Pythagorean", M-list entry + this entry. Verification: cargo check --workspace --all-targets 0 warnings; tess-core 84/84; census filter 81/81; --lib tests:: tier green including readme_matches_registry and registry_groups_are_complete_and_canonically_ordered post-move; full insurance suite at integration (hold until green). **Insurance-suite repair:** the workspace run caught two tess-tui pins carrying the pre-move tab counts (`registry_tabs_classify_every_tiling_once` per-tab vec and the `tab_bar_shows_all_ten_categories_with_counts` Aperiodic/Nonperiodic literals) — re-pinned to [.., 11, 12] at integration; tess-tui 83/83 + tess-gui 40/40 green post-repair; full suite then GREEN 1588/0 (84+40+1381+83).
- 2026-11-27 — **M191: IH27/IH29 reclassified as isohedral variants — Pentagon Types tab drops to the 15 true types (fast tier, registry metadata move; built-ins 166 unchanged, memberships 187 → 185).** Delivered by the fast tier (commit a51bce2 on base 800d138), implementing the user review's finding that IH27/IH29 are not additional pentagon types — their edges are curved/notched deliberate deformations. Recon established the two entries were ALREADY Isohedral-primary (category.rs: "the pentagon interlocks also under Pentagon Types"); the defect was the Pentagon Types secondary cross-listing, so the fix drops the Pentagon secondary (secondary &[Laves, PentagonTypes] → &[Laves]) rather than moving the primary. **Census re-derived live from the failing guards:** per-tab vec [11, 20, 33, 17, **15**, 5, 30, 8, 23, 11, 12] (Pentagon 17→15, all others unchanged); memberships 187→**185** (extra secondaries 21→**19**). **Card changes:** names "IH27 pentagon (pgg)"→"IH27 (pgg)", "IH29 pentagon (p4g)"→"IH29 (p4g)"; both descriptions gain "Isohedral variant — deliberate edge deformation (curved/notched), not a pentagon type."; symmetry_notes gain the deliberate-deformation clause (ih27 keeps "1 U + 2 J edge orbits"; ih29 keeps the Klein-paired base edge). Classification arms moved off PentagonTypes in isohedral.rs. **Pins updated live:** lib.rs per-tab vec + memberships 185 (pin tests only, M-list untouched by the tier); tess-tui registry_tabs total 185 + counts vec, tab-bar Pentagon 15, pentagon_tab_orders_types_sequentially now expects exactly types 1..=15 (the two untyped-interlock padding entries dropped); README census sentence 185 + per-tab prose (Pentagon 15 without the interlocks clause; Isohedral prose states the two Cairo-net templates are isohedral variants); TAXONOMY.md Pentagon 15 + 185/19; docs/families/aperiodic.md M168 line 185; docs/families/isohedral.md table + prose; docs/tilings/ih27-pgg-pentagon.md + ih29-p4g-pentagon.md h1 + classification prose. **Integration additions (orchestrator):** TAXONOMY.md Aperiodic/Nonperiodic figures trued to M190's move (11/12 — stale since M190, no guard pins them), category.rs Isohedral doc comment de-staled ("the IH27/IH29 Cairo-net variants also under Laves"), M-list entry + this entry. Report-only: docs/isohedral-generator-design.md is a frozen M162-era design doc describing the old intent — historical, left untouched. Verification: 0 warnings; census 81; --lib tests:: 1381; tess-core 84; tess-tui 83; tess-gui 40 (all in the worktree); full insurance suite at integration (hold until green).
- 2026-11-27 — **M192: three mechanical coloring modes — Shape, Role, Metatile (fast tier, production; mode count 5 → 8; registry unchanged, built-ins 166, memberships 185).** Delivered by the fast tier (commit 8717837 on base 800d138), implementing the recon's mechanical batch from the 2026-11-26 user review's coloring asks. **Shape** (`shape_class(poly)` = vertex count clamped to 0..=7, triangle→…→10+-gon) colors by polygon shape class — the chord-based interpretation (bowtie = concave 6-vertex → bucket 3), documented as such. **Role** decodes the islamic shape-role signal already carried in seed (`seed % 8` into a dedicated 8-entry warm/earth ROLE_PALETTE, byte-pinned); per-family role-carrying verified (girih decagon/bowtie, Andritz seeds = proto, dodecagon honeycomb 0/1/2; single-orbit families girih_bowtie/girih_sc/girih_w85/hankin_* are Uniform by construction — documented, uniform under this mode). **Metatile** colors aperiodic cluster labels: hat cluster roles bucket to H/T/P/F (1..=4→H, 5→T, 6..=7→P, 8..=9→F); CAP reads through the proto-class fallback via a deliberate (proto, seed) pair exclusion; METATILE_PALETTE 9 entries byte-pinned. **Documented signature collisions (Tile carries no family identity):** hat/spectre/turtle-turtle share proto=0/seed 1..=9; reptiles (seed = orientation+1), pinwheel (seed 1..=5) and isohedral (seed = aspect index) share the same signature and take the same buckets; turtle hat-companion (proto=1) falls to the fallback — all structural limits of the no-Tile-change guard, in the metatile_class doc comment + report. **Plumbing:** ColorMode enum ALL 5→8 (Shape/Role/Metatile appended; existing 5-mode prefix untouched), next/parse/label/preview_mode coherent; BOTH decision sites synced (paint.rs tile_rgb + raster.rs color_index); tess-gui selector gains 3 modes with the RenderKey/cache_key UNTOUCHED — canvas_cache_recolors_without_regeneration passes unchanged (paint-time state stays out of the cache key); tess-tui palette256_role/palette256_metatile fields + selection arms; export --mode list + docs/USAGE.md row + docs/DESIGN.md color-modes section + README mode count. **Pins updated live:** color_mode_all_len_is_five → color_mode_all_len_is_eight; 8-step cycle test rewritten; USAGE export-contract pin 5→8 values; PATTERN_GRAY_PALETTE byte-pin and Gray/Proto index-space equivalence pins untouched and green; TUI/GUI byte-identity pins (card cache, thumbs, exports) all green. **Verification:** 0 warnings; tess-core 94 (84 + 10 new paint tests); tess-gui 40; tess-tui 83 (+16 thumb, +18 doc-pins); census 81; existing-mode byte-identity confirmed. Insurance suite at integration (hold until green).
- 2026-11-27 — **M193: tab display renames — Arrangements → "Bonds & dissections", Laves (Catalan duals) → "Duals & variants" (fast tier; label strings only; counts unchanged, built-ins 166, memberships 185).** Delivered by the fast tier (commit a15f29e on the M191 tip, picked cleanly onto the M192 tip), implementing the user review's naming items: "Arrangements is vague — 'Bonds & dissections' would say more" and "Catalan duals borrows a term for polyhedra — either rename it 'Duals & variants' or split it into sections". The orchestrator chose the rename slice; the 3-way Laves split (Laves 11 / 2-uniform duals 20 / IH → Isohedral) is deferred pending a composition recon and strong's A-batch freeing the family files. **Surfaces:** tess-core/src/category.rs label() (the single source of truth for both tab bars — enum variant names TilingCategory::Arrangements/::Laves UNCHANGED); tess-tui tab-bar pin labels (counts 33/8 unchanged); tess-tilings lib.rs README census-guard alias array + live comment (M-list untouched by the tier); tess-core/src/app.rs search_matches_category_label search term "laves" → "duals" (the one out-of-brief file the rename forces — flagged by the tier, accepted at integration: the test searches by display label); README eleven-tab prose; docs/TAXONOMY.md eleven-tab enumeration. **Verified non-coupling:** no export/parse format reads label() output (checked by the tier; no serialization keys off display strings); docs/INDEX.md, USAGE.md, DESIGN.md, docs/tilings/*.md, docs/2D_Tilings_Reference.md carry family-name references only — untouched. **Deferred (same review item):** within-tab ordering (stack→running→herringbone→basketweave; quasiperiodic symmetry grouping; aperiodic/nonperiodic sections) and the Laves tab 3-way split — the ordering slices touch family files strong currently owns; queued behind its A-batch. Verification: 0 warnings; tess-core 94, tess-tui 83, census 81, --lib tests:: 1381, tess-gui 40; census guards green with new aliases (166/185/vec unchanged); insurance suite at integration (hold until green).
- 2026-11-27 — **M194: isohedral card-text restructure — the incidence symbol is now the surfaced identifier on all five IH cards (fast tier; text/render surfacing only; registry unchanged).** Delivered by the fast tier (commit ab5dc87), implementing the user review's Isohedral items: "Every description truncates before the incidence symbol, the one piece unique to that type. Put the symbol on its own line and move the Tactile credit to an About panel." **Card change (all five: IH1/IH6/IH7/IH27/IH29):** the summary line is now exactly `vertex symbol · IHn incidence symbol` (e.g. "V3.3.3.3.3.3 · IH1 incidence symbol") — the symbol is the `method` segment, the card's unique identifier; each description also leads with the symbol on its own line; the GUI fits it inside the existing truncation window (205/202px vs ~230px inner — NO clamp change, NO ui.rs edit), the TUI wraps it fully. **Tactile credit disposition:** all three card-text references (method/source/notes) removed; the credit now lives in docs/families/isohedral.md's new "Data attribution" paragraph — the About panel is an F-bucket GUI feature, deferred. Kaplan authorship retained in descriptions + family/per-tiling docs. **Dropped from summary lines (call-out, all preserved in docs, none test-pinned):** dual partner, isohedral degree ("1-isohedral" now documented in the family doc), monotile, cell content, source — giving the cards the fixed pattern the review asked for. The `laves_members_declare_ranks` guard stays green via explicit `dual_of: None` overrides on the arms (the helper lives in forbidden classify.rs). **Verification:** 0 warnings; census 81; --lib tests:: 1381; tess-core 94; tess-gui 40; no tess-tui changes (validated at integration); per-tab vec [11,20,33,17,15,5,30,8,23,11,12], built-ins 166, memberships 185 unchanged. Insurance suite at integration (hold until green).
- 2026-11-27 — **M195: Jeandel–Rao Wang tiles redrawn — each square becomes 4 corner-to-centre triangles colored by its outer edge's Wang label (fast tier, production; D5; registry unchanged).** Delivered by the fast tier (commit b8f9c24), implementing the user review's Aperiodic item: "Wang tiles don't read as Wang tiles. Draw each square as four colored triangles so edge matching is obvious." **Recon verdict:** the edge-label data is in-module (`TILES` — 11 × (N,E,S,W) palette indices 0..7, plus the exact-color test tables `TILE_COLORS`/`PALETTE_OF` with the pre-existing `jr_handoff_battery` asserting palette ids agree with exact colors) — no labels invented. **Geometry:** `local_pieces()` (5 sub-polygons: 4 edge bands width 0.08 + interior) replaced by `local_triangles()` — 4 CCW triangles joining the cell centroid to one full outer edge each (protos 1=N/2=E/3=S/4=W); `generate()` emits 4 protos per cell seeded `[n,e,s,w]` from `TILES[t]`. **Seam preservation:** each triangle's two outer vertices are the same two square corners the neighboring cell's triangle uses, computed by identical float expressions — shared edges byte-identical; the only new vertex (the centroid) is strictly interior, so no gaps on any shared edge; all four triangles CCW, area 0.25 each, per-cell sum exactly 1 (Python area/CCW pre-check + pinned area-sum test). **Palette:** the unchanged fixed 8-colour tess-core palette indexed by outer-edge label (documented merges: white→0, magenta/pink→5), so touching edges of adjacent tiles show the same color — the edge-matching rule becomes visible. **Pins updated live (no weakening):** `jr_partition_areas_sum_to_cell` SIZE·SIZE·5→·4 (40,000 triangles), seed 5-tuple→4-tuple, ×4-factor comment; `check_ref` signature [(u8,u32,[f64;8]);5]→[(u8,u32,[f64;6]);4]; REF0/REF1 re-derived for 4-triangle geometry; module doc/`description()` rewritten; docs/tilings/jeandel-rao.md + the docs/families/aperiodic.md jeandel-rao row (the partition-count line) re-synced. Registry identity unchanged (same id/name/category; built-ins 166, memberships 185, per-tab vec [11,20,33,17,15,5,30,8,23,11,12]; census 81 green in the worktree). **Verification:** 0 warnings; wang module 9/9; census 81; --lib tests:: 1381; tess-core 94; tess-tui 83; tess-gui 40 (worktree); insurance suite at integration (hold until green).
- 2026-11-27 — **M196: Orientation coloring mode — 4 undirected-axis buckets (fast tier, production; mode count 8 → 9; registry unchanged).** Delivered by the fast tier (commit 9499976 on the M192 tip, picked cleanly onto the M195 tip), implementing the user review's arrangements item: "In both basketweaves and herringbone, color by orientation consistently." **Decision function:** `orientation_axis_deg()` — every polygon edge's direction folded into the undirected [0,180) axis, edge-length-weighted at 0.2° resolution, argmax wins; quantized to 4 buckets at 45° spacing (0=horizontal, 1=diagonal, 2=vertical, 3=anti-diagonal). Vertex-order- and collinear-mid-side-invariant (2:1 dominoes with split long sides — e.g. `herringbone_45`'s 6-vertex polygons — still read their long-side direction); squares (no orientation) resolve to the higher axis; seed/proto never leak into the bucket. **Ramp:** `ORIENTATION_PALETTE` 4 entries (teal/pink/yellow/violet), byte-pinned, distinct from all other palettes. **Separation evidence (new focused integration test `tess-tilings/tests/orientation_separation.rs`, public API, region ±4):** basketweave → {0,2}, herringbone → {0,2}, herringbone-45 → {1,3} — the axis-aligned pair separates cleanly from the 45°-rotated pair; that is the mode's reason to exist. **Plumbing:** ColorMode ALL 8→9 (`Orientation` appended last; parse/label/next/preview coherent — preview_mode = self like the other structure modes); BOTH decision sites synced (paint tile_rgb + raster color_index); tess-gui selector +1 with RenderKey/cache_key untouched (recolor-without-regeneration invariant held); tess-tui palette256_orientation + selection arm; README "nine", USAGE --mode row 9 values, DESIGN.md color-modes section, main.rs expected_modes. **Documented limit:** rotation-seeded reptile shapes (4 rotations of one shape) collapse onto the two axis-aligned buckets (0°/180° and 90°/270° are the same undirected axis) — pattern mode still separates all four seeds. **Pins updated live:** color_mode_all_len_is_nine (renamed), cycle chain Metatile→Orientation→Single, USAGE export-contract 8→9, TUI selector list. Existing 8 modes byte-identical. **Verification:** 0 warnings; tess-core 98 (+4 orientation tests); tess-gui 40; tess-tui 83; tess-tilings lib 1381 + 1 separation test; registry unchanged (166/185). Insurance suite at integration (hold until green).
- 2026-11-27 — **M197: user-review math/correctness batch A — all twelve review items verdicted with programmatic evidence (strong tier, production; three new duals → built-ins 169; one real rendering bug fixed).** Delivered by the strong tier across three commits (ac97008 → 8ff8825 → 66bc6c9), rebased onto the M196 tip by the orchestrator with union census re-derivation. **Per-item verdicts:** **A1** (24c monster integral member) VERIFIED-AS-WAS — (2,2,1,4,3) shown hexagonal-lattice-obstructed via the norm form x²+3y²=120, pinned. **A2** FIXED — Rice dates for pentagon types 9/11/12 corrected to 1976 (only type 13 = 1977); new pinned discriminators `pentagon_13_uncolored_pattern_is_pgg` and `pentagon_14_lattice_rules_out_pg_glide_groups` (pgg vs p2 lattice math). **A3** FIXED/IMPLEMENTED — the last three 2-uniform duals (kuniform-dual-n7/n6/n17, (3.4².6; 3.6.3.6)₁/₂ and (3³.4²; 3².4.3.4)₂) built as face-centroid duals; measured symmetry groups pmm/cmm/pgg computed via the new `duals_match_measured_groups` pgg arm; checker seeds exhaustively searched and pinned; 9 coverage trios; **Laves 33 → 36, built-ins 166 → 169**; three new docs/tilings/kuniform-dual-{n7,n6,n17}.md. **A4** VERIFIED-AS-WAS — star-and-cross is the {8/3} octagram by construction; new pinned discriminator test on the emitted tile (notches on skip-3 tip chords ≤1e-12, off skip-2 ≥0.1r; notch/tip ratio 0.541196 = √((2−√2)/2) vs {8/2}'s 0.765368; apex π/4); the {8/2} two-square figure lives in pic-4-8-8 — user decision queued whether to keep {8/3}. **A5** FIXED — bogus `point_order: Some(6)` dropped from golden-rhomboid. **A6** VERIFIED-AS-WAS — basketweave-3 = triple-basketweave course bond (period 5); the 15-per-cell figure double-pinned (group battery enumeration + area identity 15·2=30=|det|). **A7** VERIFIED-AS-WAS — hankin-hex-motifs pmm measured from geometry (the two hexagons carry different motif classes: 24-seg rosette vs 12-seg extended star); single-construction relatives keep p6m; statements added in module + docs. **A8** FIXED (the review's Pregnant Chairs holes — a real bug): per-block refinement proven exact (every block, depths 1–3, area identity exact), ancestry trace pinned the failing chain — `cover_box` for small chairs used half-extent 2·√3ʳ while portrait dihedral classes (m∈{2,6}) span 2√3 ≈ 3.46, √3 wider, so left-reaching leaves were wrongly culled; fix 2√3ʳ⁺¹; 32-region sweep 23 bad → 0; permanent regression `pregnant_chair_left_edge_covers`. **A9** FIXED — ₁ subscript restored on the n16 dual label. **A10** VERIFIED-AS-WAS — stepped-hexomino card token = measured lattice kind (CenteredRectangular, pinned by legality test); tab "oblique" = p1's `conventional_lattice` display convention (browse::section_key/symmetry.rs both cite this tiling); reconciliation paragraphs added. **A11** FIXED — homochiral→chiral relabels per computed orientation census. **A12** FIXED — girih-decagon-patch recategorized Islamic → Nonperiodic (**Islamic 30 → 29, Nonperiodic 12 → 13**; "p1 · none" contradiction resolved as a finite patch — the A12 rider). **Union census (orchestrator, live-derived):** strong's base-relative 190 memberships predated M191's two dropped IH pentagon secondaries — the true union is **188 memberships = 169 primaries + 19 secondaries**; per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 11, 13]; tess-tui registry_tabs + tab-bar counts, laves-sort 36, tess-gui card-sweep 169, README (incl. the auto-merged Nonperiodic 12→13 the conflict hunks missed), TAXONOMY, docs/families/{kuniform,aperiodic,pentagons}.md, docs/{INDEX,DESIGN,TAXONOMY}.md — all re-derived from failing guards. **Verification:** 0 warnings; tess-tilings 1394 (1393 + the fixed README guard; +9 A3 trios, +1 A4 discriminator, +1 A8 regression over the pre-A base); tess-core 94 (base-relative; 98 on main with M196); tess-tui 83; tess-gui 40 (41 post-M-about-panel pick); full workspace insurance suite at integration (hold until green).
- 2026-11-27 — **M198: user-review text batch — E10 herringbone-45 rotation note + E4 Ammann–Beenker glyph fix (fast tier + orchestrator; text only; registry unchanged, built-ins 169, memberships 188).** **E10** (fast tier, commit cc64eb3): the herringbone-45 card description gains "Same tiling as herringbone rotated 45° — same lattice, see herringbone." — the review's "same tiling rotated" observation answered with a note, not a dedupe (orchestrator decision: both entries stay); docs synced bidirectionally (docs/tilings/herringbone-45.md blockquote + herringbone.md See-also cross-reference). No guard pinned the description (grep-verified). **E4** (held at threshold by the fast tier with an exact blocker, completed by the orchestrator): the tofu-rendering U+2192 (`→`) in the two Ammann–Beenker cards' cut-project text ("R⁴ → R², octagonal window") is replaced with the font-safe wording "R4 plus R2, octagonal window" — two classification arms in families/quasiperiodic.rs (66/77), the tess-tui attr-lines pin (app_ui.rs:1896, the one file outside the tier's brief), and the tess-core classify.rs doc comment quoting the string. Docs never quoted the string (grep-verified). **Verification:** 0 warnings; census 81; tui 83; core 98; gui 41. Insurance suite at integration.
- 2026-11-27 — **M199: tess-gui About panel (fast tier, production; F4 tail — the M194 disposition's promised home for the Tactile credit).** Commit 7405ae1 (crates/tess-gui/src/ui.rs only, +141). Toggle: the free `H` key (guarded by `wants_keyboard_input()` so typing H in the Browse search field keeps its character) plus a title-bar "About" button (render-bar `right_to_left` idiom). Content: "tessellix" + CARGO_PKG_VERSION (no app.rs plumbing needed — workspace 0.1.0), a "Data attributions" section carrying only credits rendered content actually draws on — Kaplan/Tactile incidence-symbol data (the five shipped IH instances; docs/families/isohedral.md) and the Jeandel–Rao 11-tile Wang set (arXiv:1506.06492; docs/tilings/jeandel-rao.md) — plus the pointer "Per-tiling sources: docs/tilings/*.md". Bonner deliberately excluded: it appears only in source-gated/non-content-bearing comments (theta_search validation leg, medallion no-guessing note, girih W85 provenance comment whose rendered panel draws on Glezer/Wichmann data18) — not an attribution. The panel is a centered, non-resizable, non-modal egui Window, pure overlay — no cache key, no RenderKey change. **Test:** `about_panel_attribution_text_toggles` (headless, new `painted_text` helper for full un-elided galley text, 4 passes per state like `headless_grid_at` — a window's first pass is an invisible sizing pass): closed paints no attribution text, open paints every line. **Verification:** 0 warnings; tess-gui 41 (40 + 1); tess-core 98; tess-tui 83 untouched. Insurance suite at integration.
- 2026-11-27 — **M200: user-review text batch — E6 pentagon card titles + E12 stack-bond fill (fast tier, production; registry unchanged, built-ins 169, memberships 188).** Commit 7771c1d (4 files, +12/−5), orchestrator doc syncs on top. **E6:** the two Laves-family pentagon duals carry the review's naming as their registry card titles — `cairo-pentagonal` name → "Type 4 · Cairo" and `floret-pentagonal` name → "Type 5 · Floret" (ids, classifications, and census unchanged; both are Laves entries with `pentagon_type` 4/5 by id in classify.rs, not pentagons-family members, so no families/pentagons.rs change was needed and no tab-order guard moves). Doc syncs (orchestrator, guard-required): the `tiling_docs_match_registry` H1 contract forces docs/tilings/cairo-pentagonal.md → `# Type 4 · Cairo` and floret-pentagonal.md → `# Type 5 · Floret`, each keeping its old title as a historical parenthetical in the body; laves.md's face-config table cell (now the config `V3.3.4.3.4`, matching the column's semantics), both per-tiling-doc list entries, and the TAXONOMY Cairo-merge note updated; README's mention uses ids and needed no change. The tess-tui cairo attr-lines pin re-derived (the name no longer echoes the face config in summary line2). **E12:** stack bond's `seed_pattern` Uniform → Rows (row-parity fill, the running-bond sibling convention M41 uses) — the card rendered all-white because every tile shared one proto+seed → a single palette index under every mode; module doc comment documents the row-parity fill. Not a B2 palette declaration (no per-family palette machinery involved). Stale unpinned prose in the lib.rs census comment fixed in passing ("166 built-ins — 63 before" → 169; per-tab prose PentagonTypes 17 → 15, Aperiodic/Nonperiodic 12/12 → 11/13, comment order matched to `TilingCategory::ALL`). Historical CHANGELOG quotes (M76 era) intentionally untouched. **Verification:** 0 warnings; census 81; tess-tilings lib guards green post-sync; tess-core 98; tess-tui 83; tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M201: color mode 10 `Level` — substitution-hierarchy coloring (strong tier, production; E16/C3 follow-up; registry unchanged, built-ins 169, memberships 188; mode count 9 → 10).** Commit 146b3f3 (69 files, +444/−96 branch-side; orchestrator pick onto the M200 tip resolved the duplicate README Nonperiodic hunk as the pre-arranged no-op — main's e9a9daf already carried it). **Design (orchestrator decision, per the coloring recon's STOP flag):** a real `Tile.level: u8` field — substitution level tracked by the engine at tile emission, 0 = non-hierarchical — NOT seed/proto overloading (those already carry per-family signals). Uniform per view in congruent-child engines (level = the patch's position in the hierarchy, so the view's substitution octave reads as color — the E16 visibility mechanism), genuine per-tile lineage in the mixed-size irreptiles. **Threading:** 75 construction sites — 36 carry real depth across 31 engines (reptiles ≤40, pinwheel + penrose p1/p2/pentagon via new iteration counters capped at 24, ammann a3/a4/beenker/shield/stampfli 16–20, glb/golden-rhomboid/fibonacci/domino-family ≤12, girih seed-level N, wis fixed-1, turtle/spectre ≤5, fractalizing ≤16 view-monotone; golden bee/triangle emit **per-tile lineage exponents**, bee pinned to the 5..=10 window at the default view), 39 neutral `level: 0` (hat, cap, Taylor-Socolar, islamic, isohedral, pentagons, uniform/lattice/sweep). **Palette + class:** byte-pinned 9-entry `LEVEL_PALETTE` (neutral lavender-gray + chartreuse→mint→teal→sky→indigo→purple→magenta→rose), distinctness-tested against all six other ramps; `level_class` cycles 8 steps rather than clamping (clamp would collapse levels ≥8; aliasing needs levels 8 hierarchy steps apart in one view — never adjacent). Both decision sites synced (paint.rs tile_rgb + raster.rs color_index); `preview_mode` = self. **Separation tests** (tests/level_separation.rs, 3): golden-bee/golden-triangle ≥3 non-neutral buckets in one view (bee's raw levels pinned to exactly 5..=10); square/hexagon/basketweave exactly `{0}`; fractalizing strictly-increasing level across 5 shrinking views (the E16 zoom mechanism). **STOP documented:** no shipped uniform engine emits mixed depth within one view (one expansion depth per `generate`), so the ≥3-bucket claim rests on the irreptile lineage engines; uniform-engine hierarchy visibility is pinned through the fractalizing zoom series. **Plumbing:** gui selector +1 (RenderKey/cache_key untouched — recolor invariant holds), tui `palette256_level` both constructors + selection arm, main.rs expected_modes, README "ten", USAGE `--mode` + selector rows, DESIGN.md color-modes section. **Verification (branch battery + integration gates):** 0 warnings; tess-core 102 (+4 level tests); tess-tui 83; tess-gui 41; tess-tilings 1394 lib + 4 integration (3 new level_separation + orientation_separation). Insurance suite at integration.
- 2026-11-27 — **M202: user-review text batch — E13 quasiperiodic line-2 fit + E14 Hirschhorn rosette framing (fast tier, production; registry unchanged, built-ins 169, memberships 188).** Commit 9fd059c (3 files, +20/−29), picked onto the M201 tip cleanly. **E13:** the quasiperiodic cards' summary line 2 now fits the ~35-char gui truncation window — line 2 keeps `method + inflation factor` (and `prototiles` where it fits); `cut_project`/`tile_set`/`reflections`/`source`/`year` segments are dropped from the 11 arms whose windows were violated (never the factor or the count — the review's actual requirement); all 18 in-scope arms verified against a live window measurement; the tess-tui attr-lines pin re-derived ("substitution · 1+√2"). **Documented exceptions (queued, out of scope):** golden-rhomboid's name echoes all segments (browse.rs name-echo fallback — forbidden file), girih-14-fold sits at 39 chars (would need factor/count shortening — forbidden), 5 islamic.rs cards over-window (family not in scope), classify.rs:125 doc comment quotes a retired string (same accepted M194 pattern). **E14:** root-caused — the tiling was never off-center; SVG-text measurement shows it C6-symmetric about the origin (tile span ±16.9×±11.8, centered). The rosette's smallness was a **scale** problem: new `HIRSCHHORN_PARAMS` (scale default 2.5, rotation spec identical to `SIMILARITY_PARAMS`) frames the central rosette at ~66% of gui half-height (was ~25%). SVG export untouched (CLI forces scale 1.0); card previews are scale-invariant; the 8 hirschhorn tests pin explicit scales and pass unchanged; documented trade-off: the tui's 8 px/unit default shows the central slice — the user dials scale via the params strip. **Verification:** 0 warnings; census 81; tess-core 102; tess-tui 83; tess-gui 41; hirschhorn 8. Insurance suite at integration.
- 2026-11-27 — **M203: user-review text batch — E8 uniform-tab vertex-config notation + E11 pavers color-fill notes (fast tier, production; registry unchanged, built-ins 169, memberships 188).** Commit 70db355 (22 files, +65/−57), picked onto the M202 tip cleanly; one orchestrator one-liner on top (browse.rs:183 doc-comment echo example synced). **E8:** the three regular tilings are retitled with vertex symbols — "Square grid (4⁴)", "Triangular (3⁶)", "Hexagonal (6³)" — and four Archimedean configs compacted to the Two-Uniform convention: 4.8.8 → 4.8², 3.12.12 → 3.12², 3.3.3.3.6 → 3⁴.6, 3.3.3.4.4 → 3³.4² (names + descriptions + the classification `vertex_config` fields compacted together, so the summary-line skip logic — "a segment is skipped when the card name already says it" — stays coherent; compacting names alone would have re-echoed raw configs). Non-repetitive figures (3.6.3.6, 3.4.6.4, 4.6.12, 3.3.4.3.4) unchanged. The tess-tui square line-2 pin re-derived ("{4,4} · regular · self-dual" — the config now lives in the name). **Elongated-triangular:** the review offered "{3,6}:e or 'no standard operation'" — the tier rejected {3,6}:e on evidence (the card's classification arm carries no Schläfli symbol, unlike the other ten; uniform.md marks it non-Wythoffian; its construction comment describes alternating rows of triangles and squares directly) and shipped "No standard Wythoff operation — built directly as alternating rows of equilateral triangles and unit squares (Conway's isosnub quadrille)." **E11:** the four Bonds & dissections cards state their fill rules explicitly — basketweave + herringbone color by tile **orientation class** (cell seed stores 0 = horizontal / 1 = vertical → the M196 axis-aligned buckets {0,2}, never 45°/135°); running bond + stack bond color by **row parity** (`SeedPattern::Rows`; stack bond cites M200, which gave it the Rows seed) — the running-bond note pins why every horizontal stretcher sits in the 0° Orientation bucket: different rule, not a different lattice. Card notes mirrored as docs/tilings/*.md blockquotes (M198 precedent); pavers.md's table notes column deliberately untouched (doesn't quote description text). **Verification:** 0 warnings; census 81 (incl. ledger test); tess-tilings lib 1394; tess-core 102; tess-tui 83; tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M205: user-review C3 — supertile highlight toggle (worker tier, export-side; registry unchanged, built-ins 169, memberships 188).** Commit 52f6527 (3 files, +581/−26), picked onto the E5-record tip cleanly. The review asked for a "highlight supertiles" toggle + heavier supertile outlines + color by level-1/2 — the toggle ships on the **export-side SVG path**, where the outline machinery lives: `render_svg_with_walls_highlight` splits the outline pass into a level-0 base group and a `level > 0` heavy group at `SUPERTILE_STROKE_FACTOR = 2.0` (heavy painted last so it wins shared edges; empty groups skipped; the off-state executes the legacy single uniform group **verbatim**). `render_svg_with_walls` keeps its signature and delegates with `false`, so the forbidden `sweep.rs` call sites are untouched. CLI: `--highlight-supertiles` (default off) in tess-tui's `ExportArgs` with a named error when combined with `--decoration`; USAGE.md deliberately untouched (its doc-pin tests compare a hardcoded flag list, not the parser — reported for the next docs pass). **Evidence (all programmatic, parsed SVG text):** off-state full-string golden test (exact markup, attribute order, stroke 0.0120) asserted equal for both entry points; flat tilings on==off byte-identical (unit + CLI e2e over square/hexagon/fractalizing-3.12.12 — the last is uniformly level 0 at the default view, independently confirming M201's STOP); mixed-level split shows exactly one base + one heavy group with exactly the right per-group path `d`-sets, base before heavy, wall group last; uniform supertile views reduce to `on == off.replace("0.0800","0.1600")` with one outline path per non-degenerate tile (chair 252, ammann-beenker 826, sphinx 280, golden-bee 32). **Raster/gui coloring emphasis deferred by design:** a new `ColorMode` variant or palette edit was forbidden (mode count stays 10; M201's Level mode already covers level coloring), and `draw_canvas`'s single fixed-stroke outline loop is documented as the precise missing piece for gui-side weights — a scoped follow-up, not built here. **Verification:** 0 warnings; census 81; tess-tilings lib 1394 + 2 new integration tests; tess-core 108 (was 102); tess-tui 85 (was 83); tess-gui 41 untouched. Insurance suite at integration.
- 2026-11-27 — **M206: medallion third layer — record geometry fused into the strapwork wall map (strong tier; registry unchanged, built-ins 169, memberships 188).** Commit 30e0b92 (17 files, +1749/−22) per docs/medallion-third-layer-design.md, picked onto the M205 tip with one trivial conflict resolved in main.rs (both new CLI arms kept). **Mechanism:** the third rendering layer — per-composition medallion-record geometry (suppressed rims + figure/exit-ray chords) is ABSORBED into the strapwork wall map rather than stacked as a separate SVG group: `walls_layered(extra)` feeds the extra segments through the same `SegKey` 1e-6 grid dedup and `VKind` classification as the generic midpoint walls, so the decoration gates (fill Eulerian, interlace two-strand) and all four decoration styles run on the FUSED network exactly as before. `fuse_layers` gained an exact bbox-cell candidate index (naive O(n²) measured 1043 s → 7 s, byte-identical output pinned). Layer isolation: tess-core never names a medallion record or field — the layer crosses as `f64` `Wall`s plus two opaque `&'static str` labels (design fact F7 held), and `walls()` delegates with an empty layer bit-identically (pinned on 3 substrates × 5 δ via `to_bits`). **M172 instance:** suppression {0, 1} (dodecagon + hexagram hull footprint), 333 suppressed rims, 2628 raw chords — dodecagon {12/4} midpoint chords (`rosette_m56`) and hexagram {6/2} tip triangles (`hexagram_62`) derived from the *emitted* polygons (similarity-covariant); chord analyticity pinned exactly (120°-subtension `len = r·√3`; class lengths `√3/2·{1, cos 15°}` at 1e-9; even contact parity). The A2 spikes proved the coincidence regime: {8/2}@45 on 4.8.8 and {12/4}@60 on 3.12.12 fuse to the full generic map with *exact* segment-multiset equality; the historical ±L/3 chord extensions were measured to fire spurious out-of-tile splits and were rejected. **CLI:** `--medallion-weave` (requires `--strapwork`, mutually exclusive with `--deform`, both validated exit 1); off-state byte-identity verified through real `cmp` on a non-carrier. **Honest deviations (design doc §12, with measurements):** §7's A3 expectation ("δ=60 must pass the closure gates") is false for the generic composition — dodecagon chords demand θ=60° while star tip chords cross at 90°, no single δ matches; shipped as an honest named failure at both classic angles with counts pinned. §7's A1 expectation ("closes, four styles gate") is false for a hull-suppressed patch — rays end on unsuppressed neighbour dodecagon vertices (24 degree-1 exits); closure needs §10 nested medallions (explicitly out of scope). Both gates' truth is pinned; the named errors are semantically correct. **Test families:** medallion_offstate (3, tess-core), medallion_m172 (6, tess-tilings), medallion_coexact (3), medallion_host312 (3) — the A1 exact-certificate agreement (`{1+√3:12, 2+√3:12}` f64 multiset at 1e-9 against `bind_and_absorb`, 24 distinct dodecagon-vertex landings, topology {1:24, 2:12}) closes the loop with the M158/Interstitial naming. **Verification:** 0 warnings; census 81; tess-tilings lib 1394 + 3 new integration files; tess-core 108 lib + 3 integration (111); tess-tui 85; tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M207: user-review E9 batch — within-tab orderings + Aperiodic→Nonperiodic move + golden-rhomboid line-2 (fast tier + orchestrator; registry MOVE, built-ins 169, memberships 188 unchanged; per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit 2e04420 (11 files, +312/−25), picked cleanly; orchestrator additions: README per-tab prose re-pinned (M190 pattern) + the families/mod.rs chain-order claim softened. **Orderings (browse.rs id-free stable sorts — the module's "never encodes tiling ids or names" invariant held):** Arrangements sorts paver bonds first (2-bucket rank on `method == "paver bond"`); the review's serialized within-bucket target (stack before running, windmill before pythagorean) is **unachievable id-free** — both paver bonds declare identical keys — so within-bucket order stays registry-stable, matching every other per-tab sort precedent (Wallpaper lattice_rank, TwoUniform vertex_config, Laves laves_rank), documented and guarded. Quasiperiodic sorts by fold-order buckets (4 | 5/10 | 7 | 14 | 12 | 8 | no-point_order-others). Nonperiodic groups polyominoes (armchair/chair/p-pentomino/pregnant-chair) → polyiamonds (octiamond/sphinx/pentiamonds) → rest. Aperiodic orders einstein family → CAP → strongly-aperiodic (Taylor-Socolar, Jeandel-Rao). Five new tess-tui order guards pin each tab's post-sort order exactly. **The move:** the five substitution cards M190 relabeled as non-periodic substitutions of periodically-tiling tiles (domino, half-hex, period-doubling, Thue–Morse, period-tripling) move Aperiodic → Nonperiodic — per-card `category()`, classification family lists, and `translational` tags flipped; family register slices, families/mod.rs chain, and family-doc links all unchanged (M190 precedent); the 6 remaining Aperiodic cards (hat, cap, turtle, spectre, taylor-socolar, jeandel-rao) untouched. Aperiodic 11 → **6**, Nonperiodic 13 → **18**; README's Aperiodic/Nonperiodic prose lines re-pinned with the moved members named; thue-morse.md's descriptor body reworded ("aperiodic product substitution" → "non-periodic"). **Golden-rhomboid (the last E13 exception, resolved):** the card's name echoes every declared schema segment ("φ-substitution", "Andritz"), so `summary_line`'s name-echo rule emptied the segment list and both fallback sites hard-cut the description mid-word at 40 chars. New id-free `description_fragment` helper cuts at the **last word boundary** with an ellipsis (39-char degenerate cap); golden-rhomboid line-2 is now "Bielefeld golden-rhomboid-triangle…" (35c, fits), and the same fix improves period-tripling, hexagram, and kuniform-n1 fallbacks. No existing pins quoted fallback output (grep-verified before/after). **Verification:** 0 warnings; census 81; tess-tilings lib tests:: 1394/1394 incl. readme_matches_registry post-fix; tess-core 108 lib + 3 integration (111 total); tess-tui 90 (85 + 5 guards); tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M208: user-review C6 — mirror-image toggle (fast tier; registry unchanged, built-ins 169, memberships 188).** Commit 9c97edb (3 files, +875/−2), picked cleanly onto the M207 tip. Export-side `--mirror`: `render_svg_core(tiles, bbox, mode, walls, highlight_supertiles, mirror)` reflects every polygon vertex and wall endpoint (x → 2·cx − x about the frame center, y unchanged) **before path stringification** — plain path data, no SVG `transform` attribute, so every downstream pass (fills, outline groups, walls, supertile highlight, strapwork) sees consistently mirrored geometry; same preamble, z-order, and y-axis flip as the off-state. Off-state byte-identity pinned (golden full-string test + `render_svg_with_walls_highlight` delegating with `mirror=false`, callers untouched). On-state proven by a per-vertex/per-line reflection census at exact tolerance (paths' coordinate sets equal the off-state sets reflected about the frame center), across chiral and achiral tilings, with walls (square@45°), supertile-highlight composition (chair), and degenerate tiles covered. `--mirror` conflicts with `--deformation`-style replacement (`--decoration`) with a named error (M206 precedent) and composes with `--strapwork`/`--deform`/`--medallion-weave`/`--highlight-supertiles`. **Chirality census (tier correction of the brief):** among the uniforms only `snub-trihexagonal` (p6) declares `chirality: Some("chiral")`; `snub-square` is explicitly **achiral** (p4g contains mirror axes) — the flag is registry-wide either way, and the chiral e2e case is snub-trihexagonal. **Deferred:** USAGE.md deliberately untouched (its doc-pin tests compare hardcoded flag lists — M205/M206 precedent; the accumulated gap now covers `--highlight-supertiles`, `--medallion-weave`, `--mirror`, queued for the next docs pass); gui wiring needs a mirror bool in `RenderKey`/`cache_key` plus per-vertex x-reflection in `to_screen` (documented, not built). **Verification:** 0 warnings; census 81; tess-core 115 lib (+7) + 3 integration; tess-tui 95 (+5); tess-tilings 1394 lib + 5 new integration; tess-gui 41 untouched. Insurance suite at integration.
- 2026-11-27 — **M209: docs USAGE sync + F-bucket ROADMAP additions (orchestrator docs landing; no code change, registry unchanged, built-ins 169, memberships 188).** Commit e8dfbb9 (pick of fast #2f `1c415fb`, 2 files +60/−1) plus the ROADMAP section in the same landing commit. **USAGE:** the two export flags the M205/M208 landings explicitly deferred get their `docs/USAGE.md` export-table rows — `--highlight-supertiles` (heavier outlines on substitution-depth tiles) and `--mirror` (enantiomorph render, conflicts with `--decoration`); `--medallion-weave` was already documented by M206's own landing, so the accumulated gap closes exactly. The tess-tui pin tests were extended in place: `usage_export_flag_set_matches_code` now carries the anchors + expected tokens + parse cases + mutual-exclusion assertions (both new flags error against `--decoration`), `usage_export_defaults_match_doc` pins both default-off; test count held at 95 by in-place assertions. **ROADMAP:** new "App review backlog (2026-11-26 user review, F-bucket)" section recording F1 (per-card detail view: prototiles, sources, parameter sliders, substitution stepper), F2 (Islamic strapwork mode — bands + over-under interlacing, pairs with B3's restrained palette; cites M206's fused-wall-map precedent), F3 (Islamic parameters θK/δ/section-numbers/sources to the detail view), F4 (isohedral expansion to all 81 IH types grouped by topology = D2; Tactile credit → About panel, which exists since M199; incidence-symbol own-line, partially landed via M194/M202 — verify remainder at dispatch). **Verification:** 0 warnings; census 81; tess-core 115 + 3; tess-tui 95; tess-gui 41 untouched. Insurance suite at integration.
- 2026-11-27 — **M210: user-review E15 frame fill + E16 fractalizing hierarchy note (fast tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit 5508f96 (7 files, +464/−104), picked cleanly onto the M209 tip. **E15 (golden-bee, golden-triangle — CHANGED):** both tilings gain `D_PRESENT 5 → 8` and a `DEPTH_ID` per-tiling depth parameter following the M184 glb-binary-n7 pattern — depth 0 is byte-identical to the old view-anchored auto rule (pinned), 1..=17 are pinned explicit depths, out-of-range values get a named refusal. Golden-bee's default UI window coverage rises **0.2592 → 0.9125** (97 tiles, 8 classes; round fixed point 148→112→113 verified; `patch_nested_view_bit_identical` pinned at depths 8..=16; `default_view_fills_pane` rewritten to assert UI coverage ≥ 0.85, patch-contains-window, and the 256-tile CLI view). Golden-triangle rises **0.1360 → 0.5000** with a documented **intrinsic ceiling**: the unit triangle (legs 1, √τ; hypotenuse τ) has area exactly half its 1×√τ bounding box and the hypotenuse passes through the view center, so no depth or scale within the allowed surface reaches 0.85 — pinned ≥ 0.45 with the proof in the module and per-tiling docs. **E15 (golden-rhomboid, wis-12-fold — honest STOPs, recenter follow-up flagged):** golden-rhomboid's covered domain is the intrinsic 60° wedge {y ≥ 0, y ≤ √3·x} with its vertex at the default origin (UI coverage 0.1958); the tier rejected recentering as pin-breaking and scale as self-canceling (UI preview window ∝ scale). wis-12-fold is a fixed 26-tile depth-1 patch whose rules do not compose at depth ≥ 2 (UI coverage 0.1194) — no depth lever exists. Both STOPs are recorded with exact numbers and flagged for a scoped recenter attempt under the M202 E14 precedent (Hirschhorn SCALE was a view-param change with live pin re-derivation). **E16 (fractalizing-3.12.12):** the hierarchy note lands in the card description and a new "Hierarchy visibility" section in docs/tilings/fractalizing-3-12-12.md — under zoom the hierarchy becomes visible via successive substitution levels (each view refines one substitution octave), and the M201 Level color mode shows the current view's depth uniformity (every tile in one view carries the same level — the M201/M205-established fact). Grep pin `card_note_states_zoom_hierarchy_and_level_mode_uniformity` asserts the note's substrings; the quasiperiodic family doc quotes none of the changed text; no VIEW_BUDGET pins exist for these tilings (only glb-binary-n7 has one, untouched); the lib.rs census-pin module needed no edits. **Verification:** 0 warnings; census 81; tess-tilings lib tests:: 1401 (was 1394; +7 depth-param and note tests) + level_separation 3 (bee raw-level pin 8..=16); tess-core 115 + 3; tess-tui 95; tess-gui 41. Insurance suite at integration (combined with M209).
- 2026-11-27 — **M211: §22e Stage-2 items 1+2 — the K₁₆ field and the (16,3) hexadecagon monster record (strong tier; PROPOSED §22e; no registry change, built-ins 169, memberships 188).** Commit 4c93f9b (4 files, +1132/−8), picked cleanly onto the M210 tip. **Item 1 — `Field::K16`** (fields.rs, +224, additive): K₁₆ = Q(b) with b = 2cos(π/8) ≈ 1.8477590650225735, minpoly x⁴ − 4x² + 2 — a degree-4 **biquadratic** extension (Q ⊂ Q(√2) ⊂ Q(b), Galois group V₄), NOT the degree-8 Q(2cos(π/16)) a naive n=16 guess implies (the Stage-1 recon's §9.10 correction, held). Elements are `[i64; 4]` coefficient tuples in 1, b, b², b³. The structural payoff: the frame trig needs no extension layer — √2 = b²−2 and √(2−√2) = b³−3b both live in the field (contrast the odd-n rungs). Certified constants: MK16 (minpoly), RED16 (reduction rows, verified by mul-fold associativity), ISO16 (isolating bracket to 2⁻²⁶ with the lo²>2 monotone-branch argument), B (N=2), SQRT2 ((b²−2)² = 2 exactly, N=4), DD (d² = 4−b² = 2−√2, N(d)=2, b·d = √2, b²+d² = 4). The sign engine reuses the existing interval-Horner + bisection machinery — no biquadratic wall (the M178 n9 mixed-sign erratum does not arise; `Equal` iff tuple all-zero); b⁻¹ = (4b−b³)/2 pinned ∉ Z[b]. **Item 2 — the (16,3) record** (medallion/monster/n16.rs, new, 824 lines): mid-edge axis with ρ = √2/2 = (b²−2)/2 and the pin at the **exact window midpoint** (2ρ = lo+hi identically — unique among catalog pins, certified by vertex-on-edge-line census); eAB = [7,8,9], eBA = [0,1,15]; 2 transversal crossings at edge midpoints (t = s = ½), P = M₆−M₂; d = 8 ⇒ the {16/8} figure with cos² = 0 and coincident exits — the {12/6} precedent at θ = 90°. Kq16 wrapper: gcd-reduced num/den FieldEl rationals with adjugate inverse (row-major mul-matrix, cyclic Sarrus minor, det = norm). The battery is exact in-field with floats as cross-checks only: 4 window probes (including the corrected b−31/32 probe — the original b−33/32 sat inside the window), the {n/d} schema battery, the M163 standalone-Star cross-check, and M164 finiteness/in-field/canonical checks on ρ, cos², P, crossings, and hull. The AB substrate is re-derived exactly: overlap (9−16b−5b²+6b³)/2 = 0.108325753…, union (7−16b−11b²+10b³)/2 = 1.482973186…, lens 10 = 2c+4 vertices, |B−A|² = 2−√2, displacement direction 112.5° ∝ (−d/2, b/2) — every equality by cross-multiplication. Catalog wiring: the ("(16,3)", 16, 3, 8) row, catalog test length 16 with the documented band exception (n=16 carries c=3 only), and the fifteen→sixteen doc updates. **Deferrals (documented, not shipped):** Stage-2 items 3+4 (decoration plumbing + CLI) are now unblocked by M206's landed fused-network machinery and queue as the next strong job; monster interior motif stays figure-only (outlines are figure-free geometry); the remaining (16,c) rungs c ∈ [2,6] are realized by the same axis-pin census; the vertex-tangency octagon variant (c_strict = 0) is recorded comment-only, never as a record. **Verification:** 0 warnings; census 81; tess-tilings 1401 lib + 9 new (3 field batteries + 6 n16) → 1410, integration files green; tess-core 115 + 3 untouched. Insurance suite at integration.
- 2026-11-27 — **M212: E15 tail honest-stop documentation (docs-only; no code change, registry unchanged, built-ins 169, memberships 188).** Commit 7ff933b (2 files, +8), picked cleanly onto the M211 tip. New Presentation sections in docs/tilings/golden-rhomboid.md and docs/tilings/wis-12-fold.md record why the remaining E15 frame-fill STOPs are intrinsic: golden-rhomboid's covered domain is the 60° wedge {y ≥ 0, y ≤ √3·x} with the default view anchored at the wedge vertex, and wis-12-fold is a fixed 26-tile depth-1 patch whose substitution rules do not compose at depth ≥ 2. The documentation also carries the **verified mechanism statement from the E15 tail verification**: scale *and* rotation are self-canceling for UI coverage (rhomboid 0.1958 across scales 1.0/3.5/0.3/20.0 and rotations −30°/−45°; wis 0.1161 across scales 1.0/3.5/0.3, 0.1125 at 20.0 — correcting M210's quoted 0.1194, same 26 tiles, a sampling difference with the qualitative conclusion unchanged), and all pins referencing both tilings are **patch-geometry-derived** — a view-center recenter would *not* break pins; the actual blocker is that no file in the allowed surface consumes a per-tiling default-view-center constant (the `Tiling` trait has no center hook, `preview_window` is origin-centered, viewports start at zero). The deferred follow-up is named in both docs: a `Tiling::default_view_center()` hook threaded into `preview_window`/`Viewport::new`, queued behind the C2 and color-mode landings (it needs tess-core plus both UIs in one landing). **Verification:** 0 warnings; census 81; doc guard green; tess-tui 95 untouched. Insurance suite at integration.
- 2026-11-27 — **M204: user-review batch — E7 tail (IH1 disposition + wavy-edge notes) + E13 exceptions (fast tier + orchestrator; registry unchanged, built-ins 169, memberships 188).** Commit cda94f1 (7 files, +17/−20), orchestrator dispositions on top. **IH1 all-white — root-caused, honest disposition (the tier's STOP upheld):** `engine.rs` emits tiles as `(poly, aspect_index)` and `data_ih1.rs` sets `NA: usize = 1`, so every IH1 tile ships seed=0 → palette index 0 uniform. A programmatic census over a ±6 window proves the contrast: ih1 seeds {0:150} single-index vs ih6 {0,1,2,3}, ih7 {0,1,2}, ih27/ih29 {0,1,2,3}. Unlike M200's stack bond (where `Rows` matches real stretcher rows), an oblique p1 mono-isohedral honeycomb has exactly one orbit-identical shape and no parity structure — introducing one would assert mathematics the tiling does not have. **Disposition: the uniform fill is the mathematics**; an explanatory note added to the card description and docs/tilings/ih1-p1-hexagon.md ("the even fill is the mathematics, not a rendering gap"). **Wavy-edge notes:** both IH27/IH29 variant cards (descriptions + symmetry notes), the isohedral family doc's variant paragraph, and the two per-tiling docs now state that the curved/notched per-orbit edge polylines are a deliberate deformation of the underlying IH27/IH29 incidence structure, not a pentagon type; IH29's docs add the accurate sub-note that the Klein-paired orbit forces the base edge to stay straight. **E13 exceptions:** girih-14-fold line2 39 → 22 chars (the b-definition parenthetical dropped from the line2 inflation string only — the definition survives in the full description and docs). The five islamic arms dropped their trailing source+year segments (Lu & Steinhardt 2007 / Andritz 2016 — both remain in descriptions and docs); the residual 45–53-char overflows were closed by the orchestrator's method abbreviations on the line2 surface only: "sigma-frame walk substitution" → "σ-frame walk" (four Andritz arms, 64–81 → ~32–36 chars) and "Darb-i Imam substitution" → "Darb-i Imam" (girih-quasiperiodic, 45 → 32; the girih-decagon-patch arm's "(finite patch)" wording intentionally untouched — the finite-patch character is the A12 disposition). Full method terms kept everywhere else (φ is precedent that Greek glyphs render font-safe). No tess-tui pins quoted any changed string (grep-verified). **E5 — Duals & variants title scheme (fast #1d, carried in this landing commit; see the incident note below):** 22 of the tab's 36 cards moved to the one title pattern — the two Laves-family pentagon primaries to "Type 4 · Cairo (V3.3.4.3.4)" / "Type 5 · Floret (V3.3.3.3.6)" (M200's Type-N naming preserved as the leading name; the V-config returns — it had been dropped *from* the pre-M200 name "Cairo Pentagonal (V3.3.4.3.4)") and all 20 machine duals to "2-uniform dual (V-config)" with the ₁/₂ pair-distinguishers kept and the bare vertex configs normalized to the authoritative V-prefixed face configs from the kuniform.rs classification arms (so the browse.rs line-2 skip-logic fires — the same coherence rule M203 applied to the uniform tab); n9/n2 shortened to "2-unif dual (…)" (33c) to fit. All 22 titles measured ≤35c programmatically (max exactly 35: n16/n7/n6/n17). Doc syncs: 22 docs/tilings H1s, laves.md's table quote, TAXONOMY's Cairo-merge quote; tess-tui cairo line-2 pin re-derived ("1-isohedral · dual: snub square" — the face config is now echoed by the name). Deliberately untouched: the 3 regulars (uniform family — E8 already gave them symbols), the 5 IH secondaries, the 6 already-conforming Laves primaries. **Incident note:** fast #1d performed its edits in the orchestrator's main worktree instead of its own (its worktree sat unused at the M203 tip), so this commit swept the E5 batch together with M204; the full M204 insurance suite ran on the combined tree and is green, so the content ships verified; the ledger record (M-list addendum + this paragraph) was written by the orchestrator afterwards. E5 therefore has no separate M-number — it is part of the M204 landing. **Verification:** 0 warnings; census 81; tess-tilings lib 1394; tess-core 102; tess-tui 83; tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M213: user-review C2 dual-overlay export — primal+dual two-group SVG (fast tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit af0224e (4 files, +727/−62), picked cleanly onto the M212 tip. The "Laves/duals: hover/toggle overlaying the original tiling on its dual" review item lands as an export-side flag following the M205/M206/M208 precedents. **svg.rs:** `render_svg_core`'s two-pass body was extracted into private helpers (`svg_scaffold`/`svg_body`/`svg_walls`/`svg_close`) so the plain render is byte-identical **by construction** (pinned by a golden full-string equality test), and the new `render_svg_dual_overlay(primal, dual, bbox, mode, walls, highlight, mirror)` emits two named groups — `<g id="primal">` over the primal tiles, then `<g id="dual">` over the dual (dual on top), shared scaffolding, walls emitted once after both groups; `--mirror` and `--highlight-supertiles` compose per-group. **dual.rs:** additive `dual_primal_for(card_id) -> Option<LatticeTiling>` maps exactly the 31 dualizable Duals & variants cards (8 Laves-family primaries, 20 machine 2-uniform duals, 3 self-dual regulars) to their primal lattices; the 5 IhTiling-based IH secondaries (ih1/ih6/ih7/ih27/ih29) return `None` — `dual()` cannot run on non-`LatticeTiling` cards, and they get a named refusal instead of a silent drop. **tess-tui:** `--dual-overlay` (default off, bare boolean) with named parse/render errors for the `--decoration` conflict (the replaces-render pattern) and the `--medallion-weave` reject; the self-dual regular `square` emits a stderr note (never an error) and still writes the SVG with both groups; the success line gains the `+N dual` count. The M209 usage pins were extended in place (expected-flag set, defaults, `--decoration` exclusion) and `docs/USAGE.md` gained the `--dual-overlay` row. **Tests:** off-state CLI byte-identity (cmp-style) + library-level golden equality; on-state parsed-SVG two-group census with per-group fill/path counts equal to the generator tile counts on kuniform-dual-p6m (machine dual), tetrakis-square (Laves family), and hexagon (regular); ih27 named-refusal e2e (no partial SVG written); mirror composition census (both groups reflect, preamble byte-identical); self-dual note behavior. **Verification:** 0 warnings; census 81; tess-core 115 → 116 + 3; tess-tui 95 → 101; tess-tilings 1412 lib (+2 dual-overlay helper tests in kuniform/dual.rs for dual_primal_for); tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M214: D3 Islamic reorg phases 1+2 — four-section doc catalog + matching register order (fast tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit 2d3061d (2 files, +52/−37), picked cleanly onto the M213 tip. The review's "Islamic reorg data work" item lands in its recon-recommended phasing: **Deliverable A** — docs/families/islamic.md's catalog re-grouped into the review's four sections in order: classic compositions (5: star-cross, hexagram, khatam-girih, dodecagon-hexagram-honeycomb, girih-w85), girih tiles (8: girih-shesh-band, girih-star-cross, the four girih prototiles bowtie/decagon/pentagon/rhombus, plus the two Darb-i Imam cards girih-quasiperiodic/girih-decagon-patch preserved as their 3-column table), Hankin constructions (15), najm templates (3) — with the four Andritz σ-frame-walk cards kept at the tail under their own heading plus one added line noting they are substitution-frame walks outside the four sections. Catalog **row text is byte-identical** (0 diffs across all 35 rows, verified programmatically against a pre-edit backup); H1s, metadata lines, the `## Implemented (35 tilings)` heading, and the per-tiling-documents list are untouched. **Deliverable B** — the `register()` slice in families/islamic.rs reordered to match the same section order (STEP-0 verified first: browse.rs has **no** Islamic sort arm — `section_key()` returns `""` for non-Wallpaper tabs and the GUI renderer mirrors that, so within-tab display order *is* register order). The contentful moves per the recon: girih-shesh-band (previously strapwork-grouped) and the four girih prototiles (previously at the tail after najm) into the contiguous girih block; the same 35 call targets verified by multiset comparison; ids/names/methods/classifications/geometry untouched; `lattice_tilings()`, `const IDS`, and classification arms untouched. **Deliberately deferred:** no new `section_key` field (the Laves-split decision memo — `.scratch/memo-delta-laves/memo2-laves-split.md` — recommends within-tab section *headers* via the Wallpaper section_key mechanism as a separate additive decision for Laves, with the full 3-way tab split still parked), no sub-family split, no cross-family moves. **Verification:** 0 warnings; guards green — family_docs_match_registrations, tiling_docs_match_registry, family_census_matches, readme_matches_registry, registry_groups_are_complete_and_canonically_ordered; tess-tilings 1412 lib; tess-tui 101 (the ("Islamic", 29) primary pin intact); tess-gui 41. Insurance suite at integration.
- 2026-11-27 — **M215: user-reported Shape-mode classification fix + Browse preview color-mode selector (strong tier; registry unchanged, built-ins 169, memberships 188, mode count 10).** Commit 621eb54 (3 files, +1095/−77), picked cleanly onto the M214 tip. The user reported: *"when selecting 'shape' color mode, on some tilings it does not properly distinguish different polygons — e.g. ammann-beenker: all polygons the same shade of blue, squares and diamonds alike"* — and asked for the detail-view modes on the preview tabs. **Item 1 — the Shape key was geometry-blind.** Root cause: `paint::shape_class` was `min(n−3, 7)` — pure vertex count — and both decision sites (`paint::tile_rgb`, `raster::color_index`) route through it, so every quadrilateral (Ammann-Beenker's square *and* its 45° rhombus, Penrose's thick *and* thin rhombi) painted PALETTE[1]. A pre-edit registry census found **42 collapsed tilings** (ammann-beenker 3→2, penrose-pentagon 4→1, glb-binary-n7 3→1, alcove-cut-grid 3→1, girih-14-fold 7→3, girih-star-cross 536→8, …). The fix is a general one-key change: `paint::shape_signature(poly)` computes the canonical representative of the polygon's **similarity class** — duplicate/closing-vertex drop, iterative collinear mid-side merge (1e-9 cross-tolerance; makes herringbone_45's split-long-side dominoes merge with plain ones), reflex-aware interior angles (signed turn × winding from signed area), edge lengths normalized by the post-merge maximum (subdivision-invariant — a raw-edge mean mis-split monohedral pentagon-14 into 3 classes), 1e-6 quantization, lexicographic minimum over all 2n dihedral traversals — invariant to rotation, translation, scale, mirror, and vertex order, so the two Penrose rhombus orientations correctly stay one class. The signature folds into the 8 palette slots via a 48-weight `SHAPE_SLOT_WEIGHTS` vector produced by a walkSAT constraint solve against the registry's 332 co-occurrence pairs — generic hashing is *provably* insufficient (332 pairs ⇒ ~40 expected collisions; measured: FNV-1a collided in 45 tilings, splitmix64 in 19, `star-cross` among them); the solved weights give **0 collisions across all 168 injectable tilings**, with `girih-star-cross` (536 genuine similarity classes from per-instance girih straps) catalogued as the sole over-capacity exception. Result: **42/42 collapsed tilings fixed** — the color-class count equals the distinct geometric class count on *every* tiling, pinned by the new `crates/tess-tilings/tests/shape_separation.rs` (4 tests: real-geometry AB square-vs-rhombus split, rotate/scale/mirror invariance on real tiles, the full-registry injectivity sweep with the closed over-capacity list, and the exact 42-entry (id, old, new) collapsed table). The **M192 invariant held**: the 9 other modes are byte-identical across all 169 built-ins (per-tiling FNV hashes of `tile_rgb` sequences *and* raster pixel buffers, pre vs post — 0 diffs). **Item 2 — preview-tab mode exposure.** New shared-state model: `GuiApp.preview_mode: Option<ColorMode>` (`None` = per-tiling default = historical behavior) with **one funnel** `set_preview_mode` that sets the override, drives `app.color_mode` in lockstep (bidirectional Browse↔Render sync), and clears the card-texture cache on real changes. Both selectors (render detail + browse preview band) draw through one shared `mode_selector_row` — the Browse variant adds a `default` reset label (11 vs 10 options pinned). All GUI selection paths funnel through `select_id_synced`, which re-applies an explicit override after `select_id`'s mode reset. `card_key` gained the effective mode (`id|params|mode|WxH`, the `|WxH` suffix preserved for size pruning). The canvas **RenderKey is deliberately unchanged** — the existing `canvas_cache` pin confirms mode-only changes keep it identical (recolor is live at paint time). Headless evidence: 4 new tess-gui tests including **real egui click injection** (press+release on recorded rects driving shape→role→default with canvas-mode assertions) and a production `card_texture` end-to-end re-key under an override. **TUI gap confirmed report-only:** tess-tui's thumb.rs:156 pins grid thumbnails to `default_color_mode().preview_mode()` with no selector on the browse grid — mirroring the GUI band is queued for when main.rs frees. The orchestrator also refreshed the stale `view.rs` Shape doc-comment (still describing vertex-count classification; flagged by the tier as a forbidden surface). **Verification:** 0 warnings; census 81; tess-core 116 → 122 + 3 (live gate count — the tier's report said 121; the gate census is authoritative); tess-tilings 1412 lib + shape_separation 4; tess-tui 101 unchanged; tess-gui 41 → 45. Insurance suite at integration.
- 2026-11-27 — **M216: user-review C5 wallpaper symmetry overlay — certified symmetry elements drawn over the export render (worker tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit d91a593 (6 files, +2140/−41) — the worker **rebased** its C5 branch onto the M215 tip first (11 conflict hunks: svg.rs ×5 resolved keeping the C2/M213 helper era — `svg_scaffold`/`svg_body`/`svg_walls`/`svg_close` — and main.rs ×6 keeping all three existing export flags' arms), then picked cleanly onto the M215 ledger tip as `261f689`. The review's "wallpaper group overlay" item lands export-side. **`symmetry/overlay.rs` (new, 1107 lines):** `derive_overlay(tiles, group, periodic, region) -> SymmetryOverlay {cell, centers, mirrors, glides, scale}` — the coset-rep authority contract: only the certified interior representative is trusted; lattice translates are drawn WITHOUT re-certification on the rule that *a candidate is a true site iff its whole coset is*; element certification requires ≥4 tested sites in a non-collinear star; a glide is drawn only where the pure-mirror test fails. **svg.rs:** new public entry `render_svg_with_walls_overlay(tiles, bbox, mode, walls, highlight_supertiles, mirror, overlay: Option<&SymmetryOverlay>)` threading the M213 helper era; the overlay renders as `<g data-symmetry-overlay="true">` after the walls — unit cell (gold 0xFFC107), rotation centers (rose 0xF43F5E circles with fold spokes), mirror lines (solid green 0x10B981), glide axes (dashed cyan 0x22D3EE); the two legacy entries keep their exact 5-param signatures and delegate with `(mirror, None)` — the M205 byte-identity contract pinned; the old private `render_svg_core` is retired. **tess-tui:** `--symmetry-overlay` (default off) with a named ×`--decoration` conflict; aperiodic tilings = byte-for-byte no-op; p1 = cell-only; the export dispatch collapsed to one arm calling the new entry, so `--mirror` now composes through it (the old separate mirror arm retired). Deliberate design: **no** `--dual-overlay` × `--symmetry-overlay` named conflict — the overlay is not a parameter of the dual entry (the `--medallion-weave` precedent: named limitations only where flags actually compose). **Docs:** USAGE.md `--symmetry-overlay` row (off default; conflict; aperiodic no-op; p1 cell-only) + the M209 usage pins extended in place (expected token set → 18, new parse case, 4-flag ×decoration loop, defaults block). **Tests:** the overlay certification battery in-crate + the `wallpaper_overlay_export` integration battery (invariants + certification); the two pre-existing C5 TUI tests green against the merged code. **Verification:** 0 warnings; census 81; tess-core 122 → 130; tess-tui 101 → 103; tess-gui 45 untouched. Insurance suite at integration.
- 2026-11-27 — **M217: TUI browse-grid preview-mode selector — c/d cycle/reset in Browse + Render (fast tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18], mode count 10).** Commit c3364b9 (2 files — thumb.rs + app_ui.rs — +315/−43), picked cleanly onto the M216 ledger tip as `1dc7925`. Closes the TUI half of the M215 preview-tab request (the GUI gained the default+10-mode band at M215; the TUI grid stayed pinned to `default_color_mode().preview_mode()` with no selector). **Design:** a TUI-local `Option<ColorMode>` override in the `Tui` struct (`None` = per-tiling default = historical behavior), **never** written to tess-core's `App` (the GUI's override also lives in `GuiApp`). Keybindings in BOTH views: `c` cycles the mode starting from the effective resolved mode, `d` resets to the tiling default; search mode is unaffected (`c` types into the query there; Ctrl+C still quits); `main.rs` is untouched — key dispatch lives entirely in `app_ui.rs::handle_key`. **Interplay verdict — SYNCED:** `Tui::set_preview_mode` drives the override *and* `app.color_mode` in lockstep, transplanting the M215 single-funnel pattern so the grid and the canvas can never disagree; a `select_id_synced` wrapper re-applies the override after `select_id`'s mode reset (used by `open_render` and `walk`); Esc back to Browse keeps the override. **Thumb re-key:** the `CardCache` key gains the resolved mode — `{id}|{params_key}|{mode.label()}|{w}x{h}` — so a real mode change regenerates lazily and a no-op is a pointer-identical hit; no cache clearing, `dirty` set only when the override actually changes. **Status bars** surface the affordance (Browse: `· c/d preview-mode` + `· mode {label}` while overridden; Render: `c/d color cycle/reset`). **Tests:** 5 new app_ui pins + the thumb `card_cache_key_sensitive_to_mode` pin; tess-tui 103 → 109; tess-core/tess-gui untouched. **Doc sync:** the USAGE.md browse-card cache phrase updated to "cached per (id, params, mode, size)" by the orchestrator (stale since M215's card_key change; the :206 symmetry-readout cache is geometry-only and correctly mode-free). **Verification:** 0 warnings; census 81. Insurance suite at integration.
- 2026-11-27 — **M218: Laves tab within-tab section headers — the memo's option (d) (fast tier; registry unchanged, built-ins 169, memberships 188, per-tab vec [11, 20, 36, 17, 15, 5, 29, 8, 23, 6, 18]).** Commit 488f2cb (2 files, +251/−36), picked cleanly onto the M217 ledger tip as `6d381d0`. The decision memo (`.scratch/memo-delta-laves/memo2-laves-split.md`) recommended display-layer section headers over the M193 3-way tab split; this lands it. **browse.rs:** the `section_key` helper extended from Wallpaper-only to Wallpaper + Laves (the Wallpaper arm byte-identical); the new private `laves_section_key` is id-free, derived from DECLARED `TilingClass` fields: rank-1 with `dual_of: None` → "isohedral variants" (exactly the five IH realizations ih1/ih6/ih7/ih27/ih29), rank 0/1 otherwise → "self-dual regulars & Catalan duals" (3 + 8), rank 2 → "2-uniform duals" (20); cards with no declared rank get no header. **A recorded deviation — the memo's draft predicate was wrong:** the draft keyed the IH band on `isohedral: Some(_)`, but live registry facts show `isohedral: Some(1)` is the *k-isohedral class* of the cairo-pentagonal and floret-pentagonal Laves **primaries** — using it would have folded cairo/floret into the variants band and left the real IH cards in the rank-1 band (6 runs, not 3). The shipped predicate `dual_of: None && laves_rank == Some(1)` keys exactly the intended 5/11/20 split; the honest alternative (a new declaration on the 5 IH cards) stays available but is not needed. **Tests:** two new tess-core tests mirroring the Wallpaper section precedents — keys follow the declared classification facts (exact group counts 5/11/20 on a 36-card fixture shaped like the real tab) and keys appear in first-appearance order forming exactly 3 contiguous runs; plus a real-registry probe (run then removed) confirming 3 contiguous runs 11/5/20 over the actual 36 cards. **Rendering:** `tess-gui/ui.rs` needed only doc comments — the browse render path was already generic over `section_key` (`sectionize`), so Laves headers render through the same path as Wallpaper headers with zero new GUI logic. The TUI half is a separate follow-up landing. **Verification:** 0 warnings; census 81; tess-core 130 → 132; tess-tui and tess-gui untouched-green. Insurance suite at integration.
- 2026-11-27 — **M219: user-review A4 — `star-cross-8-2`, the classical {8/2} two-square star-and-cross (strong tier; Islamic 35 → 36, built-ins 169 → 170, memberships 188 → 189, per-tab vec [11, 20, 36, 17, 15, 5, 30, 8, 23, 6, 18]).** Commit dcdca57 (5 files, +766/−6), picked cleanly onto the M218 ledger tip as `0cf3c26`. The user's "implement both" decision ships the **classical {8/2}** star-and-cross as a NEW sibling card in the classic-compositions section directly after `star-cross`, whose {8/3} geometry, module, and docs are COMPLETELY untouched. **Geometry (exact Q(√2), Python stdlib battery over an 8×8 patch / 128 tiles):** per-cell area sum − |det| = **0 exactly** (star 2−√2, cross √2−1, symbolic shoelace equal to the radicals); all 32 prototile edges (√2−1)/2 (edge² = (3−2√2)/4); interior-edge valence exactly 2 (900 interior / 248 patch-boundary, 85 core tiles fully paired); 264 interior vertices all sum 360° with figures **90.90.90.90 (×40) / 90.270 (×64) / 135.225 (×160)**; 24 336 shifted-irrational coverage samples, **0** mismatches. **Root-cause resolution:** the classical edge-to-edge reading is stars at lattice points at kissing radius ½ + crosses contained in each cell (arms reaching the four cell-edge midpoints) — at R = ½ the star tips seal every channel, so the complement is exactly the crosses (the suspected single-connected-complement only holds for R < ½). **Module:** `star_cross_8_2.rs` mirrors `zellige.rs` — a direct `Tiling` impl (p4m/Square, rigid geometry → `SIMILARITY_PARAMS` only; **not** a `LatticeTiling`, so no culling-test line needed), registered directly after `zellige::StarCrossTiling` in the M214 classic-compositions order, classification arm `star_type "{8/2}"` with the explicit measured-ornamental-vs-exact distinction. **Discriminator pinned:** {8/2} notch/tip distance = √(2−√2) = 0.7653668647301796, lying exactly on skip-2 chords (0.07926 off the nearest skip-3) vs {8/3}'s 0.5411961001461969 — plus a side-by-side {8/2}-vs-{8/3} test. **Shape-mode:** the new card is a genuine old-key collapse — the M215 `shape_separation` COLLAPSED census grows 42 → 43 with the `("star-cross-8-2", 1, 2)` row. **Docs:** `docs/tilings/star-cross-8-2.md` (guard-format verified against the lib.rs parsers) + the islamic.md catalog row, per-tiling link, and 36-tiling heading. **Orchestrator re-derivation (the tier's exact 7-item expected-red list, all count pins):** lib.rs `registry_groups` (170/189/vec idx6 30) + metadata-tokens 170, README ×4 (census sentence, Islamic 30, family-table 36, eleven-families sentence), INDEX.md 170 files, TAXONOMY.md 189/170, aperiodic.md 170/189, app_ui.rs (memberships comment+assert, counts vec, ("Islamic", 30) tab-bar pin), gui card-sweep 170 + census comment trailing number. **Verification:** 0 warnings; tess-tilings lib 1412 → 1419 (+7), all 8 integration targets green incl. shape_separation 4/4; core/tui/gui otherwise untouched by the feature. Insurance suite at integration.
- 2026-11-27 — **M220: default viewport center hook + golden-rhomboid / wis-12-fold overrides (fast tier; registry unchanged, built-ins 170, memberships 189).** Commit aa27f6e (8 files, +534/−6), picked cleanly onto the M219 ledger tip as `6e7bc3f`, amended to `5f338ac` (the worker's commit message had guessed M216 — corrected to the landing number). Closes the M212 deferred follow-up (the Presentation sections documented that no allowed file consumed a per-tiling default-view-center constant). **Hook:** `Tiling::default_view_center() -> Option<(f64, f64)>` — a PROVIDED method (default `None`) beside `default_color_mode` in `tiling.rs`; every pre-hook tiling stays byte-identical, `Viewport::new` keeps its zero default, and the hook is **never read at `select_id`** (user pan/zoom preserved). **Consumers:** `App::new` seeds `viewport.center` from `registry.first().default_view_center()`; `reset_view` re-seeds from `self.tiling().default_view_center()` (falling back to `Vec2::ZERO` for non-overriders). **Overrides (own module files only):** `golden-rhomboid` → `Some((5.14, 3.67))` — the preview-scale center along the unbounded 60° wedge (no finite union exists; the M212 invariant that all pins are patch-geometry-derived is what makes recentering safe), honestly re-measured 60×60 point-sampled: UI coverage 0.1958 → 0.4947 (47 → 113 tiles), main view 0.1958/66 → 0.4475/141. `wis-12-fold` → `Some((1.366, 0.00))` — the 26-tile patch-union center (re-emission is impossible at depth ≥ 2), coverage 0.1161 → 0.1189 with all 26 tiles visible; the main view stays 0.0467/26 (the frame is much wider than the patch — stated honestly, not inflated). **Tests:** exact-value + recentered-frame coverage pins in each tiling's own `default_view_center_tests` module (including union-center verification for wis-12-fold); new integration test `crates/tess-tilings/tests/view_center_hook.rs` (registry sweep — every non-overriding tiling keeps `None` — plus headless App-state pins: `App::new` seeding for both real tilings, the origin-centered path for others, `reset_view` re-seed, `select_id` preserving pan/zoom); 4 hook tests in tess-core `app.rs`; GUI headless pin `gui_app_new_seeds_viewport_from_default_view_center_hook` via a `fresh_gui_with(registry)` variant mirroring `fresh_gui()`. **Docs:** both M212 Presentation sections re-worded to landed behavior with the honestly measured coverage; TUI thumbnails documented as deliberately origin-centered (`thumb.rs` untouched by design — `--center` flag semantics unchanged); the `card_texture` doc comment notes the deliberate identity-view divergence. **Counts at tip:** tess-core 132 → 136 (+4 hook tests), tess-gui 45 → 46, tess-tilings lib 1419 → 1424 (+5 family-module tests), integration + `view_center_hook` (5 tests), tess-tui 109 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M221: TUI half of the Laves section-headers item — contract pins (fast tier; registry unchanged).** Commit 2704016 (`app_ui.rs` only, +137/−12), picked cleanly onto the M220 ledger tip as `b53c776`. **STEP-0 outcome (a):** the TUI grid *already* renders section headers generically — `plan_grid_rows` consumes `browse::section_key(tab.category, card)` and emits a `GridRow::Header` row per maximal run of equal non-empty keys (the wallpaper-only catalog note reserved separately); `render_card_grid` paints those as bold rows. No new logic was needed or written; the deliverable is **contract pins + doc comments** (file header, `GridRow`, and `plan_grid_rows` now describe Wallpaper + Laves section runs, with the TUI marked section-key-logic-free). **Tests:** `lves_grid_plan_surfaces_tess_core_section_keys` (plan-level: the Laves plan's header rows equal the distinct non-empty `section_key(Laves, card)` values in first-appearance order, card-row integrity, zero Wallpaper catalog-note leak) and `grid_paints_laves_cards_and_sections` (painted-grid mirror of the Wallpaper precedent: first card name + thumbnails painted, no catalog leak, painted headers across a PgDn scroll-through equal the tess-core keys). **Honesty note:** the worker wrote the pins at base bf19ffa where the Laves keys were still empty — the pin asserted the *contract* (headers == exactly what tess-core reports, zero headers at that base) rather than a conditional/unchecked assertion; at integration (M218 in ancestry) the pins assert the **full 3-run contract 11/5/20** with zero TUI-side changes. M217 preview-band pins re-derived live and green. **Counts:** tess-tui 109 → 111; core/gui untouched. Insurance suite at integration.
- 2026-11-27 — **M222: b2b4-recon hazard verification — raster index-space clamp (fast tier; registry unchanged, built-ins 170, memberships 189).** Commit 7e1d78c (3 files, +246/−6), picked cleanly onto the M221 ledger tip as `457e2ff`. **Hazard 1 CONFIRMED — a real panic, not theoretical:** the GUI card path `ui.rs card_texture` passes the 8-entry identity palette `[0..7]` while `color_index` yields up to **8** for `Metatile` (`proto % 9`) and `Level` (`1 + (level-1) % 8`) — pre-fix panic captured ("index out of bounds: the len is 8 but the index is 8", raster.rs:194). A registry-wide 61 s probe (temp file, since deleted — the durable pin is kept) found **42 tilings** producing Metatile index-8 tiles through the exact card pipeline (snub-trihexagonal, snub-square, pentagon-15, kisrhombille, ten kuniform machines, the kuniform-dual set, alcove-cut-grid, basketweave-3, khatam-girih, dodecagon-hexagram-honeycomb, girih-w85, girih-star-cross, the pic-* set, the whole hankin-* set, najm-63-motifs, hankin-hex-two-point, the rosette/motif/transform cards) plus golden-bee at Level index-8. **Fix (raster.rs only):** a private `palette_slot` clamp helper (`class.min(palette.len() - 1)`) routed at all three palette-index sites (fast path :194, foreground claim :227, majority owner :256) — valid indices untouched; index 8 degrades deterministically to the last slot (documented degradation — deliberately *not* a wrong-color fix). **Pins:** `b2b4_hazard_metatile_index_8_clamps_instead_of_panicking` + `b2b4_hazard_level_index_8_clamps_instead_of_panicking` (color_index == 8, raster ok, every pixel 7-or-BORDER, valid index 7 untouched) and the new tess-tilings integration file `tests/palette_index_reachability.rs` (a small named subset — snub-square, snub-trihexagonal, kuniform-n9, basketweave-3, golden-bee — stable against registry growth). **Hazard 2 CONFIRMED, report-only** (ui.rs production code was forbidden in the verification band): the final per-pixel lookup at ui.rs:1530 is hardcoded `PALETTE[i]` regardless of mode, so card textures are **mode-blind** despite M215/M217's mode-keyed regeneration — proven by test execution (`card_texture_pixels_are_identical_across_same_index_space_modes`: the penrose card is byte-identical RGBA across Pattern/Role/PatternGray, with ≥2 distinct colors so the comparison isn't vacuous; contrast `card_texture_pixel_bytes_differ_across_classification_modes`: Pattern vs Shape differ, proving the drain/comparison is live). The root fix is **routed into the B2+B4 Landing A scope** (per-mode ramp selection before the pixel loop, mirroring `paint::tile_rgb`'s match; either widen the card palette to 9 entries for Metatile/Level or keep the clamp and document). **Counts at tip:** tess-core 136 → 138 (+2 clamp pins), tess-gui 46 → 48 (+2 evidence pins), tess-tilings integration + `palette_index_reachability` (2 tests), tess-tui 111 untouched. Insurance suite at integration.
- 2026-11-27 — **M223: card thumbnails select the mode's own ramp — the hazard-2 root fix pulled forward from Landing A (fast tier; registry unchanged, built-ins 170, memberships 189, mode count 10).** Commit 23f3db7 (2 files — ui.rs + app_ui.rs — +129/−25), picked cleanly onto the M222 ledger tip as `2e84adb` (the worktree's base was the M222 tip). The M222 ledger's "root fix routed to Landing A" note is **superseded** by this landing — Landing A's UI-routing item narrows accordingly. **Widening decision (the M222 open question, now resolved):** pass the true mode-specific ramp as an identity `Vec<u8>` (one entry per ramp slot) instead of letting the M222 `palette_slot` clamp degrade index-8 tiles to slot 7 — 9-entry ramps (`LEVEL_PALETTE`, `METATILE_PALETTE`) now land index-8 tiles on their true slot-8 color; the M222 clamp stays in raster.rs as a harmless safety net, untouched. **GUI:** `card_texture` selects the ramp ONCE per mode before the pixel loop, mirroring `paint::tile_rgb`'s match (the authority): Gray/PatternGray/Role/Metatile/Orientation/Level → their ramps; Single/Pattern/Proto/Shape (+ the Single→Proto preview fallback) → the 8-entry rainbow; identity palette passed to `raster()`, `ramp[i]` lookup in the loop. The **canvas path is untouched** (it already routes through `paint::tile_rgb`; the `canvas_cache_*` pins pass unmodified). **TUI parity:** the browse-card call site (`app_ui.rs` `get_or_generate`) selects `palette256` by the same match as the render canvas; `thumb.rs` needed no change (`generate_for` already takes the palette as a parameter). **Pins re-derived:** `card_texture_pixels_differ_across_same_index_space_modes` (renamed from `..._are_identical_...`): Pattern ≠ Role, Pattern ≠ PatternGray (same `seed % 8` index space, different ramps), Pattern == Single (penrose seed == proto), ≥2-distinct non-vacuity kept; the Shape-contrast pin's assertions unchanged; `card_texture_rekeys_under_preview_mode_override` unmodified; new TUI pin `browse_card_pixels_differ_across_same_index_space_modes` with the same differ/identical/non-vacuous assertions. **Counts:** tess-gui 48 (pin swap, count unchanged), tess-tui 111 → 112; core 138+3, tilings 1424 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M224: tess-tui SVG export honors the tiling's declared default scale — the E14 residual (fast tier; registry unchanged, built-ins 170, memberships 189).** Commit ef30b18 (`crates/tess-tui/src/main.rs` only, +145/−15), picked cleanly onto the M223 ledger tip as `609915a`. **The residual:** the GUI has honored declared per-tiling scale defaults since M202 (`ParamSet::default_for(specs)` at `App::new`/`select_id`), but the export path hardcoded `scale: 1.0` (`ExportArgs.scale: f64`, `SCALE_ID` set unconditionally) — every SVG/CLI export of hirschhorn framed at the wrong scale (central rosette ~28% of frame height instead of filling it). **Fix:** `ExportArgs.scale: Option<f64>` (flag absent = `None`); export resolution falls back through the same `ParamSet::default_for(specs)` machinery the GUI uses (`params.get(SCALE_ID)`), then `world_h = 20.0/scale`. **Precedence: explicit `--scale` > declared default > 1.0** (the 1.0 floor applies only when the tiling declares no SCALE_ID spec at all). **Brief correction (named):** the dispatch brief's "hirschhorn is the ONLY tiling with a non-1.0 declared scale" claim was **false** — reconstructed live: exactly **four** tilings declare non-1.0 defaults (`glb-binary-n7` 2.75, `golden-bee` 3.5, `golden-triangle` 3.5, `hirschhorn` 2.5); the fix is uniform over all four and pinned registry-wide. **Evidence (programmatic):** hirschhorn export frame 26.67×20.00 world units / 440 tiles → 10.67×8.00 / 16 tiles, rosette height fraction 0.284 → 1.157 (rosette fills the frame); off-state md5 byte-identity for square, girih-14-fold, wis-12-fold, golden-rhomboid (declared 1.0); the other three declared-scale tilings differ as intended (glb-binary-n7 tile count 11607 → 796 at its declared 2.75). **M202 contract change named:** the M202 "svg export scale forced 1.0 untouched" contract is deliberately changed by this landing. **Pins:** `usage_export_defaults_match_doc` re-derived (asserts `defaults.scale.is_none()` + `--scale 2.0` records `Some(2.0)`; no longer parses the doc's stale 1.0 cell) and new `usage_scale_resolution_fallback_matches_doc` (the registry-wide four-tiling sorted set + live export assertions: default → 8.0-unit frame, `--scale 1.0` → 20.0 explicit-wins, `--scale 2.5` byte-identical to default, square unaffected); `usage_scale_world_units_claim_matches_export` untouched-green. **USAGE.md:** the stale `--scale` row is folded in this ledger commit (declared-scale default, explicit wins, the world-units claim retained for declared-1.0 tilings). **Counts:** tess-tui 112 → 113 (+1 pin — the worker's worktree base was the pre-M223 tip, where it measured 111+1); gui 48, core 138+3, tilings 1424 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M225: fractalizing-3-12-12 per-tiling depth param — the E16 remainder (fast tier; registry unchanged, built-ins 170, memberships 189, fractalizing stays ONE card).** Commit a05b5b7 (`fractalizing.rs` only, +267/−3), picked cleanly onto the M224 ledger tip as `7329c18`. **Param:** `pub DEPTH_ID: ParamId` + `PARAMS: [ParamSpec; 3]` (scale 1.0 / rotation / depth Int `0..=16` step 1 default 0, appended last — the M184/M210 golden-bee idiom; glb-binary-n7's VIEW_BUDGET is untouched and fractalizing declares no budget const). `generate()`: depth ≠ 0 → validate `1..=16`, else the named refusal `"unsupported depth — must be 0 (auto) or 1..=16"` (17 and −1 pinned verbatim) → `generate_forced`; depth 0 → the unchanged view-anchored auto rule, **byte-identical pinned tile-for-tile** (proto + aabb). **Default stays 0:** fractalizing is plane-filling/unbounded, so unlike golden-bee's bounded patch there is no D_PRESENT floor — the auto rule reads as a legitimate user choice. **Ceiling N = 16** = the module's pre-existing `STEP_CAP`, reused (no new constant): level 16 child edge p⁻¹⁵ ≈ 2.6e-9 plane units (the honest float-horizon); the per-view binding constraint is the **tile budget, not the spec** — at the 4×4 window depths 5–16 exceed MAX_TILES and refuse with the *same* named "too many tiles" pre-guard the auto path uses, never a silent snap. **Per-depth counts (programmatic):** 4×4 window auto/0/1 = 25 tiles (auto lands on depth-1 at diag 5.66 < SPAN0 6.0), 2 = 117, 3 = 1,389, 4 = 18,085 (≈ p² per level), 5+ refusal; 3×3 pin window 21/73/781/10,245; default UI window 187 tiles, coverage 1.000, unchanged. **Tests +7** (`depth_spec_pins_int_appended_last`, `depth_refusal_names_exact_bounds`, `depth_zero_is_default_and_pin_changes_output`, `depth_param_tile_counts_grow_per_level`, `depth_param_pre_guard_refuses_oversized_pins`, `depth_param_ui_window_fills_frame`, `depth_param_nested_view_contains_base_tiles`); the M210 grep pin stays green with its anchor text untouched; `level0_seed_is_uniform_3_12_12`'s lost `#[test]` attribute restored byte-identical to HEAD (module 7 → 14 tests). **Orchestrator folds in the ledger cycle:** the pre-existing `STEP_CAP` comment erratum ("p^-16 ~ 7e-9" → ~7.06e-10, per the module's own p^{1−d} formula — worker-flagged, 1-line commit) and the `docs/tilings/fractalizing-3-12-12.md` §Hierarchy-visibility sentence extended (the hierarchy is now also directly selectable via the depth param — pin the level outright instead of zooming to reveal it). **Counts:** tess-tilings lib 1424 → 1431 (+7); tui 113, gui 48, core 138+3 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M226: 2-uniform export vertex-figure-class orbit dots (`--vertex-orbits`) — the C1 item (worker tier; registry unchanged, built-ins 170, memberships 189).** Commit 47c7c2d (5 files, +1251/−2), picked cleanly onto the M225 ledger tip as `3b62a9d` despite M224's main.rs edits in ancestry (disjoint hunks auto-merged). **Derivation (tess-core, on emitted geometry — the recon's translation-orbits Q5 verdict superseded: translation orbits (7 sites on p6m) are not the review's two figure classes; derivation moved to tess-core, no tess-tilings production change):** `vertex_orbits(&[Tile]) -> Vec<VertexOrbit>` in the new `svg/orbits.rs` — dedup by 1e-6 quantized key (census precedent), one interior wedge per incident tile (interior side from signed area), completeness = wedge spans sum to 2π ± 1e-3 **and** no cyclic gap above 1e-3 (boundary/T-junction vertices honestly excluded), figure key = dihedral lex-smallest rotation of side counts (numeric lex before dot-join, so `4.6.12` stays canonical), BTreeMap lexicographic orbit order, points (x,y)-sorted. **Render (`svg.rs` +345):** `ORBIT_A` 0xEC4899 (pink) / `ORBIT_B` 0xA3E635 (lime); new entry `render_svg_with_walls_orbits` threading the C5 shared helpers, appending `<g data-vertex-orbits="true">` after the symmetry overlay; `orbits = None`/`Some(&[])` byte-identical to the C5 entry (golden-pinned); mirror reflects each dot; 5 new unit tests. **CLI (`main.rs` +214):** `--vertex-orbits` default off, **named conflicts** with `--decoration` and `--dual-overlay` (each error names both flags), composes with `--mirror`/`--highlight-supertiles`/`--symmetry-overlay`, works aperiodically (penrose-p1); 2 M209 usage-pin tests extended in place + 2 new per-flag tests; the USAGE row folded in the feature commit per C2 precedent. **Battery:** new integration file `tests/vertex_orbits_export.rs` — a 20-card Two-Uniform set (family-tag discovery, not `k==2`) with an independent verifier: two classes per card, per-class dot census, positions element-wise at 2e-4 after a 1e-3 coarse sort, both accent fills, off/on byte identity, declared `vertex_config` == derived figures (0 unparseable configs). **Counts at tip:** tess-core 138 → 143 (+5), tess-tui 113 → 115 (+2), tess-tilings lib 1431 unchanged + integration + `vertex_orbits_export`, gui 48 untouched. Insurance suite at integration.
- 2026-11-27 — **M227: Render bottom-panel detail view — four parts + Islamic parameters block (the F1+F3 v1 item, fast tier; registry unchanged, built-ins 170, memberships 189).** Commit 75f182e (`crates/tess-gui/src/ui.rs` only, +431), picked cleanly onto the M226 tip as `de58b1a`. **The panel** is always-on inside the existing params panel (after the metadata block, behind a `ui.separator()`) — no new `RenderKey`, no toggle, no state (the recon's verdict honored). **Part 1** — prototiles / tile set / vertex config from `selected_class()` (flat-maps `self.tabs` to the selected card's `CardMeta::class`), honest emptiness ("not declared"). **Part 2** — `source: … (year)` only when the classification declares it (currently `girih-decagon-patch` only — Lu & Steinhardt, 2007) plus the per-tiling doc path via the single `tiling_doc_path(id)` helper (E13's future one-line surface). **Part 3** — a parameter-count reference when params are declared; the draw_params sliders remain the only edit surface (no parallel control). **Part 4** — the substitution-depth stepper for depth-kind specs: predicate `is_depth_param` = `ParamKind::Int && id == "depth"` (no `ParamKind::Depth` exists in tess-core), −/+ clicks write through `spec.step_by` + `app.set_param_value` — the same funnel as `draw_params`; edge-pinned values return false. Composes with M225's fractalizing `DEPTH_ID` automatically (named "depth", Int kind). **F3 block (Islamic cards only):** the section label from the static `ISLAMIC_SECTION_TABLE` (36 ids → §1 Classic 6 / §2 Girih 8 / §3 Hankin 15 / §4 Najm 3 / Andritz 4 — derived from the M214 doc structure, not runtime-parsed), held honest by `islamic_section_table_covers_the_registry` (partitions the live registry exactly — D3's reconciliation surface when the doc taxonomy changes); `θK/δ` verbatim from `contact_angle` when declared (12 of 36 arms); the family doc is a cross-link, never a duplicate of Part 2. **Pins +8** (known-card parts 1+2 with negative pins; girih-decagon-patch source + Islamic block; part-3 reference; a real headless stepper click advancing the depth param through the shared funnel; golden-bee stepper; pic-4-8-8 θK/δ verbatim; hexagram honest omission; the registry-covering table). **Counts:** tess-gui 48 → 56 (+8); core 143+3, tui 115, tilings 1431 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M228: §22e motif record layer on Ammann-Beenker + Penrose + the `--motif` CLI (Stage-2 items 3+4, strong tier; registry unchanged, built-ins 170, memberships 189).** Commit a8aece7 (7 files, +1057/−12), picked onto the M227 tip as `7d529bc` (worker base was the pre-M220 `5b9e287`): one conflict, resolved by the orchestrator — the M209 usage flag-set pin, where HEAD carried `--vertex-orbits` (M226) and the worker side carried `--motif`, each extended against its own base; resolved to the union (21 flag names: 19 base + `--vertex-orbits` + `--motif`; the motif anchor row merged from the worker's side; the `documented == expected` oracle verified by the gates). **Stop decisions (recorded):** (1) outline/figure-chords only — the M211 monster-interior-motif deferral honored; the record `figure()` IS the full ornament (AB `star_figure(16,8)` = 8 unit diameters per vertex, double-listed 16 raw pairs; Penrose `star_figure(10,2)` = 10 chords Mᵢ→Mᵢ₊₂, two closed pentagons per vertex). (2) Penrose record = **Monster102** ({10/2}, the (10,3) rung — thin-rhomb 144° corners with separation 1/φ on the mid-edge axis ρ = (√5−1)/4), NOT Monster104 ((10,2) pins the vertex axis); absorption labels AB = LandingIdentity Monster168, Penrose = BoundaryInference Monster102. (3) value-bearing `--motif NAME` with a single value `22e`; unknown values refused at parse by name. **Impl:** new `medallion/motif22e.rs` — `substrate_edge` MEASURED not assumed (deviation: the Penrose patch edge is region-dependent, 0.6305 on [−4,4]² — refinement stops by a global scale rule — so the emitter measures and inflates medallions to apothem = edge/2 per diss §3.10.1's inflation law; scale covariance pinned); `placed_contacts` record frame rotated so contact 0 → +x (the global contact grid 22.5°·k / 36°·k covers both substrates' edge directions); `figure_walls` per-vertex emitter; AB/Penrose extra walls; 7 unit tests. `weave.rs`: `MedallionLayerSpec.motif` gate field + 3-row table (M172 `motif: None`; the two carrier rows, both `suppressed: &[]` — virtual vertex-centered medallions) + `motif_layer_spec`/`motif_carriers`/`fused_weave_motif`/`fused_weave` + shared `fuse`; `wiring_with(…, None)` for ungated rows only. `main.rs`: parse arm + named value refusal + gate set (`--motif` requires `--strapwork`, mutually exclusive with `--medallion-weave`, refused with `--deform` and `--dual-overlay`) + dispatch arm with a runtime carrier refusal naming tiling + carriers; the USAGE row folded in the feature commit. **Deviations (empirically corrected):** Penrose thin rhombs are seed 1, not seed 0 as the recon note said (proven by diag² = (3−√5)/2 vs the (5+√5)/2 class, drift 1e-14); byte-identity-under-permutation replaced by raw-chord-multiset permutation invariance + fused-map identity on the engine's 1e-6 SegKey grid (drift < 1e-12) — chord layers legitimately order-dependent on surviving endpoint bits, documented in `fuse_layers`. **Pins:** off-state byte identity (`fused_weave` == walls on both carriers); AB 16 raw/vertex → dedup 8/vertex (365 verts pinned), all diameters length e centered on vertices, rhomb diag² = 2±√2·e² (192 rhombi); Penrose 10 chords/vertex = e·sin36° subtending exactly 72° (cos = (√5−1)/4); full chord-coverage span walk; fused censuses δ=45 AB (18,136 walls, 3880 odd-degree) and δ=36 Penrose (13,606 walls, 354 odd-degree); SVG `<line>` census == wall count; **honest gate truth** — fill/interlace/outline-interlace fail NAMED with exact counts at every probed δ (no classic angle closes either fused weave — the M172 documented-blocker shape); CLI e2e parsed line censuses (Penrose 196,921 vs 23,301 off; AB 45,330 vs 7,304) + all six refusals emit exactly their named errors. **Counts:** tess-tilings lib 1431 → 1438 (+7); integration + `medallion_22e` (10 tests) + `medallion_m172` updated (table 1→3 + motif_carriers pin); tess-tui 115 → 116 (+`usage_motif_gates_match_doc`); core 143+3, gui 56 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M229: citations move to the detail view — the E13 item (fast tier; registry unchanged, built-ins 170, memberships 189).** Commit 257c08d (`crates/tess-gui/src/ui.rs` only, +244), picked cleanly onto the M228 ledger tip as `39952d4`. **The move:** card line-2 summaries no longer carry the citation segment. tess-core's `browse.rs` (`summary_line`/`attr_lines`) is untouched — the segment is still composed there; the GUI strips it at draw time via two module-level helpers: `citation_segment(card)` recomposes the segment by the *same* rules as `summary_line` (`{source} {year}` / `{source}` / `{year}`, trimmed, skipped when the name echoes it, `None` when the card declares no citation), and `strip_citation(summary, citation)` exact-match filters the " · "-joined segments (the citation is the only segment that can equal that string; an empty result falls back to the description fragment — the treatment an empty summary already gets). `draw_card` strips before deriving `desc`. **The detail view PART 2 was already the citation home** (M227: `source: {source} ({year})` + the doc path + the F3 block) — all 8 F1+F3 pins stayed green with zero re-derivation. **Scope honesty:** the About overlay's static attributions (Kaplan/Tactile, Jeandel–Rao) are deliberately NOT moved (app-level credits, not per-tiling citations); tess-tui is untouched (E13 is the GUI's half — the TUI card line keeps its citation; no TUI detail view exists to move it to); `tiling_doc_path` unchanged (single call site = detail view PART 2). **Pins +7** (citation_segment builds the source+year pair; source-only/year-only/absent; blank-source None; name-echo skip; strip drops only the citation segment; card summary keeps the other segments; a headless 3-pass grid pass — girih-decagon-patch paints NO citation on its card while the same gui's detail view still paints `source: Lu & Steinhardt (2007)`). **Counts:** tess-gui 56 → 63 (+7); core 143+3, tui 116, tilings 1438 untouched-green. Insurance suite at integration.
- 2026-11-27 — **M230: Islamic section keys — the section headers M214 deferred (worker tier; registry unchanged, built-ins 170, memberships 189).** Commit 5aaade8 (`browse.rs` + `ui.rs` + `app_ui.rs`, +497/−86), picked cleanly onto the M229 tip as `04864a0`. **The mechanism:** `tess_core::browse::islamic_section_key(card)` derives the section from DECLARED card facts, id-free — the `[p,q]`-bracket `base_tiling` guard (→ §4 Najm) over a `method` match (girih/Darb-i-Imam → §2 girih tiles, Hankin/Kaplan constructions → §3, "Najm template" → §4, "σ-frame walk" → the Andritz heading, everything else → §1 classic residual, which catches the method-less hexagram). `section_key` gains an Islamic arm that delegates to it, so the tab grid's header and the M227 detail-view F3 label are the same derivation (M218 honesty). The GUI's static `ISLAMIC_SECTION_TABLE` is deleted; the F3 block calls the tess-core derivation through a new `selected_card()` helper; the print line is byte-identical. **Pins:** `islamic_section_table_covers_the_registry` reshaped 1:1 into `islamic_section_keys_partition_the_registry` (full-family 6/8/15/3/4 via the derivation, on-tab 6/6/15/3 via the tab walk, browse-model ids == live ids); tess-tui gains `islamic_grid_plan_surfaces_tess_core_section_keys` (plan headers == distinct keys in first-appearance order, mirroring the M221 Laves pin); tess-core +3 (`section_keys_follow_islamic_declared_facts`, `islamic_family_partition_counts`, `islamic_section_keys_appear_in_first_appearance_order`). **Zero classification edits** (hexagram resolves through the §1 residual — no method strings touched) and **zero render-code changes** (`plan_grid_rows`/`sectionize` were already generic); both UIs now draw the four §-headers on the Islamic tab. **Counts:** tess-core 143 → 146; tess-tui 116 → 117; tess-gui 63 unchanged; tess-tilings lib 1438 untouched. Insurance suite at integration.
- 2026-11-27 — **M231: Landing A — the Tile family/reflected contract + the per-family palette rule (strong tier; registry unchanged, built-ins 170, memberships 189, mode count 10).** Commit 839cc4a (70 files, +923/−113: tess-core `tiling.rs`/`paint.rs`/`raster.rs`/`svg.rs` + ~60 tess-tilings emit-site files + 3 new census test files; **zero UI-crate edits** — the D3-era verification verdict held: M222/M223 already satisfy spec §2.3's routing items), picked onto the M230 tip as `6d725c6` and **orchestrator-amended at pick → `79f6047`**: `mirror_tiles`' reflected semantics corrected from the worker's set-true to the **flip** (`!t.reflected`) — a mirror adds one y-axis reflection to each placement per the field's own definition, so the pass must be an involution on the flag (canonical ↔ reflected); set-true is correct only while every input is `false`, which Landing B's Hat tagging (`reflected: h.refl`) would break the day it lands. The pin was renamed `mirror_tiles_forwards_family_and_sets_reflected` → `mirror_tiles_forwards_family_and_flips_reflected` with an added involution case (true→false). **The contract:** closed `FamilyTag` enum (None default, NOT u8 — exhaustive match; doc comment states it is NOT the taxonomy category) with None/Penrose/Andritz/Uniform/TwoUniform/Isohedral/Hat/Turtle/Spectre — including the **Isohedral fold-in** from the B1 memo (1 variant + the `instance.rs` emit site; byte-identity preserved because no rule arm reads Isohedral yet). `Tile` gains `family` + `reflected`, written explicitly at all 96 literal sites (60 production + 38 test; no `Default` derive, M201 `level` precedent). **Tagged = 44 cards:** 4 Penrose + 4 Andritz at emit sites, 11 Uniform + 20 TwoUniform via a category match inside the single `lattice.rs` emitter (the kuniform duals stay untagged — they live in Laves per the spec's own census note, and Laves is outside the rule's both-tabs scope), 5 Isohedral identity-only; the Hat/Turtle/Spectre enum variants exist but their sites stay `None`/`false` (Landing B). **The rule:** `paint::family_slot` as single source of truth consulted by `tile_rgb` AND `raster::color_index` (M192 sync), overriding only Pattern/Proto/Role/Metatile for tagged tiles, slots < 8, no new ColorMode. **Slot tables (D7 design decisions, recorded):** Uniform polygon-type map triangle→7, square→5, hexagon→3, octagon→1, dodecagon→0 (the D6 union census = 5 ≤ 8; `shape_class` alone is non-injective — the family tag disambiguates); Penrose keyed (proto, vertex-count) with golden-triangle/gnomon keyed on shape (similarity-identical half-shapes across penrose/penrose_p2 — a test-driven fix); P1 diamond = thin rhomb → one color; Andritz 0→6, 1→3, 2→2. **Byte-identity gate: 1700 cells (170 × 10 modes, rgb + raster FNV-1a/64) = 0 violations** — changes confined to exactly the 39 rule-bearing cards × 4 identity modes (156 cells); 126 untagged + 5 Isohedral byte-identical in all 10 modes. 9 new census pins (`family_tag_survival_census` incl. the exact 44-card list, `polygon_type_census`, `per_family_palette_census`, thin-rhomb cross-card, raster/tile_rgb sync, identity-modes-only). **Counts at the pick tip:** tess-core 146 → 147 (+1 mirror pin); tui 117, gui 63, tilings lib 1438 untouched-green (the 9 census tests are integration-side). Insurance suite at integration.
- 2026-11-28 — **M232: Say-awen 21-fold substitution design — prototiles, exact inflation in K₂₁, implementation-ready spec (§23i Tier-2; docs-only, no census movement).** Frontier-tier delivery: new `docs/sayawen-21-substitution-design.md` (776 lines), picked verbatim from `e3b0ce4` with an orchestrator §8.4 note re-anchoring the base-relative census deltas (165→166 / 186→187 at the M183-era tip) to the current **built-ins 170 → 171 / memberships 189 → 190**; INDEX.md entry added. **Canonical-source discipline:** prototile definitions T_{n,k} (isosceles, legs 1, apex (n−2k)π/n, base s_{n,k} = 2cos(kπ/n), pseudo-prototile s_{n,0} := 1), the leg/base replication identities, the boundary placement convention, the KSK criterion + interrupted-chain remark naming σ₂₁(T₂₁,₃), M₂₁ with p₂₁ = −(x²−1)(x³+2x²−x−1)·g₂₁ (g₂₁ non-Pisot; μ₂₁ = 1/s₁₀ ≈ 6.69075), and the G₂₁/w/u coordinate tables (length algebra only) fixed text-exactly from arXiv:2408.17082v2; dissection interiors and per-side orders are labeled DERIVED and spike-certified — no figure content consumed (text-only discipline held end-to-end). **Design:** per-side boundary multisets (left leg even incl. the pseudo-tile, right leg odd, base {T₀…T₁₀₋ₖ}) + interior fill by rhomb units (two isosceles halves glued base-to-base) with the complete two-family attachment algebra — 40 attachment geometries per pending edge, apexes {q, p+u} iff (t mod 2 == 0) == (fam == 0), 200/200 position-independent checks; single-family enumeration proven a half-coverage trap (battery item B7). Inflation σ₂₁: T_{21,k} ↦ μ₂₁·T_{21,k}; the count matrix N certified row-wise with exact area closure N·a = μ₂₁²·a in K₂₁. **Campaign verdicts (Stage-B search; corner-priority + P-prune both load-bearing — nopset ablation collapses):** k=1 [2,…,2,2,1] exhausted/unique; k=2 [2,2,4,4,4,4,4,4,4,3,1] exhausted — exactly **15 unique dissections**, one N, one rhomb fill (deficit 83.576814000530 exact), 5 distinct boundary-order triples, Stage-C ALL OK ×15; k=10 exhausted/unique; **k=9 exhaustive NEGATIVE** (158,107 nodes, 931 dead ends, 0 solutions — no rhomb-pair dissection exists at k=9 in the vocabulary: the vocabulary itself binds, so an engine hard-coding rhomb-pair interiors for all 11 rows would be wrong); k=3 and k=8 honestly cap-bounded (400,001 nodes, 0 solutions, best fill ≈115.2 / ≈106.0 of 153.772 — no near-miss area closure); k=4..7 open at the quantified wall **|P₄| > 4·10⁶ exact sub-sums** (exact pairing d_k = d_{11−k}: (2,9) = 78,379 and (3,8) = 2,144,466 build; (4,7)/(5,6) do not). C4 full-matrix checks permanently gated (the full 11-row N does not exist in-spike); machinery banked. **Implementation spec at the M181 bar:** per-prototile exact tables in the Z[γ] basis, engine data contract = verbatim M183 §5 transfer + substitution-layer additions, battery design B1–B9 (incl. mixed-sign regressions and the tie-arm unreachability assert citing the **p = 43 square-class certificate, not a norm value**), registry-entry plan (category Nonperiodic, grounded in the paper's own claims), and the D = 8 recommendation: ship on the 21-first path (K₂₁ transfers verbatim at D = 6; K₁₇ stays at its measured D = 8 NON-QUALIFICATION wall). **Verification:** Stage-A field battery 64/64, geometry smoke 16/16, family-algebra 200/200, T-junction prune replay zero false positives (tree-identical A/B), corner-priority A/B at k=2 (first four uniques within 3,001 nodes / 90 dead ends vs 30k / 3,510 LIFO), Stage-C independent rebuild + vertex/direction censuses ALL OK per certified row. Gates at commit: `cargo check --workspace --all-targets` 0 warnings; registry pin 165/186 no movement on the delivery base. Docs-only: built-ins 170, memberships 189, mode count 10 unchanged; no code, no registry change. Scratch banked at `.scratch/sayawen-21-substitution/` (Stage-A/B/C batteries, logs, solution JSONs).

- 2026-11-28 — **M233: aperiodic family consumption — Hat/Turtle/Spectre tagging, reflected-hat highlight, large-tile outline, metatile dispatch (Landing B, strong tier; registry unchanged, built-ins 170, memberships 189, mode count 10).** Commit 4901c3d (11 files, +2139/−66: `hat.rs`/`turtle.rs`/`spectre.rs` emit-site tagging; `paint.rs`/`raster.rs`/`svg.rs` + tests; `family_tag_survival_census.rs`; `main.rs` + `app_ui.rs` (TUI); `ui.rs` (GUI); `docs/USAGE.md`), picked cleanly onto the D1–D20 audit-corrections tip (`36304de`) as `0660eed`. **D1 tagging:** the three aperiodic emit sites now write the family tag — hats `reflected: h.refl` (the only genuine per-tile source; H1-only hats CLUSTER_HATS), Turtle/Spectre `family` tagged with `reflected: false` (per-leaf refl is always false at emit — the FLIP is baked into the levels; whole-patch parity depth%2==1 stays the honest per-view fact). **Tagged set 44 → 47** (survival census re-pinned with `APERIODIC = ["hat", "turtle", "spectre"]`). **D2 reflected-hat highlight (`--highlight-reflected`):** `reflected_accent(c) = lighten(c, 140)` per channel `c + ((255−c)·140+127)/255` — injective and disjoint at 8-bit for all 7 ramps (worst luma lift 20.9); OFF delegates to the byte-identical `tile_color`; `family_slot` gains NO aperiodic arm (the accent is paint-time, not a palette rule). TUI twin via `paint::reflected_palette_256` + `nearest_free_256` (skips BORDER 255 / GAP 254 / OUTLINE 253). **D3 large-tile outline (`--large-tile-outline`, `-o`):** SVG Pass 3 appends exactly one `<g data-large-tile-outline="true">` after the Pass-2/M205 split — accent `0xFF7A1A` at 2× the grout stroke, family-keyed (`svg::large_tile_outlined`: all hats, all spectres, turtle proto-0); empty membership emits nothing; the M205 off-state golden stays green. **D4 metatile dispatch:** `metatile_class` is family-keyed — Hat 0–3 (equals the legacy table on hats' proto-0/seed-1..9 emission), Spectre 4–7, Turtle cells slot 8, Mystic-Sigma companion hat buckets; everything else is the exact pre-B `legacy_metatile_class`. **Byte-identity battery (170 cards × 10 modes, rgb + raster FNV): 1698/1700 cells bit-identical** — changes exactly at `turtle metatile` and `spectre metatile` (rgb AND raster hashes both moved); the `hat metatile` cell is bit-identical by construction (the finalized Hat band reproduces the legacy bucket table on hats' emission range, and the palette's two 4-slot bands cannot both move while keeping the 4-tone separation). The brief's "exactly 3 changed cells" predated the finalized band layout — honest correction recorded; the D4 requirement (dispatch on `tile.family`, the 3 tagged cards re-pinned, 167 untagged identical in all modes) is satisfied. **D6 surfaces:** export honors both flags for both aperiodic entry families; TUI canvas keys `f` (reflect-highlight) / `o` (large outline) + a status-bar fragment when on, with the raster twin (`raster::OUTLINE = 253` boundary-grout recolor); GUI render-bar checkboxes (`tile_rgb_reflected` fills + a trailing accent `closed_line` pass). **Thumbnails deliberately EXCLUDED** (TUI browse thumbs and GUI card textures keep the plain `tile_rgb`/`raster` path — identity previews; pinned by `render_canvas_applies_the_aperiodic_toggles` contrast + the untouched-code argument). **Pins:** core `reflected_accent_*` (5 paint tests incl. `reflected_palette_256_is_injective_and_sentinel_free`), 2 raster reflected tests + `raster_aperiodic_outline_off_is_byte_identical` + `raster_aperiodic_outline_recolors_only_marked_boundary_grout`, 7 svg tests incl. `large_tile_outline_group_is_family_keyed`, `metatile_class_hat_cluster_role_buckets` with band vectors `[0,0,0,0,1,2,2,3,3]`/`[4,4,4,4,5,6,6,7,7]`; TUI `aperiodic_toggle_flags_parse_and_exclude_decoration`, `highlight_reflected_export_lightens_by_the_spec_blend` (blend re-derived from spec, not `paint::lighten`), `large_tile_outline_export_appends_one_group_for_aperiodic_cards`, `aperiodic_toggles_compose_with_mirror_and_supertiles` (also pins the Landing A law through export: a mirrored chair is ALL reflected → every fill lightens — the old "unreflected chair + mirror" premise was wrong), app_ui `aperiodic_toggle_keys_and_status` + `twin256_for_selects_the_active_ramp` + `render_canvas_applies_the_aperiodic_toggles`; GUI `canvas_aperiodic_toggles_shape_list` (headless: off = pre-B list, accent = 2-px closed paths trailing all grout, both-on square identical); census `shape_signature_is_family_blind_for_the_aperiodic_cards` + `metatile_bands_separate_the_three_aperiodic_cards`. **Flags 21 → 23** array entries (21 base + `--highlight-reflected` + `--large-tile-outline` incl. the `-o` alias), canonical 20 → 22; USAGE +2 rows (located by the documented-text pins via unique anchors). In-session fixes: the `--dual-overlay` composition case moved penrose→square (penrose is not dualizable) and the outline-group tile count now counts Pass-1 fill paths. **Counts:** tess-core 147 → 164 lib (+17) + 3 integration; tess-tui 117 → 124 (+7); tess-gui 63 → 64 (+1); tess-tilings lib 1438 unchanged + census integration 1 → 4 tests. Insurance suite at integration.

- 2026-11-28 — **M234: TUI browse status bar — live tab denominator + per-category state-array overflow fix (orchestrator micro-landing; registry unchanged, built-ins 170, memberships 189, mode count 10).** Commit `6ae4adc` (`crates/tess-tui/src/app_ui.rs` only); tess-tui 124 → 125 (+1); all other crates untouched; flags unchanged 23/22. **Denominator:** the browse status line hardcoded `(tab {}/10)` while the tab list has 11 entries (`TilingCategory::ALL`, `tess-core/src/category.rs:80`), rendering “tab 11/10” on the last tab; the denominator is now `tui.tabs.len()`. **State-array overflow (crash-class, found by the new pin):** `cursors`/`scroll` were `[usize; 10]` — sized for the ten-category era — while the struct's contract (app_ui.rs:91) indexes them by `TilingCategory::ALL` position, now 11; landing on the 11th tab (Tab-walk; the digit-jump `'0'` pins index 9) panicked `highlighted_card()` at `cursors[10]` (index out of bounds) during the browse status render — reachable in the shipping app. Both arrays and both init sites (`new()` + the `fresh_tui()` fixture) are now sized `[usize; TilingCategory::ALL.len()]` / `[0; TilingCategory::ALL.len()]`, so the state follows the category count by construction. **Pin:** `status_bar_tab_denominator_matches_the_tab_count` — renders the first and last tabs over the shared fixture and asserts `(tab 1/{n})` / `(tab {n}/{n})`; the last-tab draw is the overflow regression catch. **Recorded, not fixed** (pre-existing behavior, pinned by the wrap test at app_ui.rs:1815–1821): digit-jump `'0'` maps to `switch_tab_to(9)` (Aperiodic) from the ten-tab era (app_ui.rs:522/:540), leaving the last tab (index 10) digit-unreachable — UX-wart candidate logged in REVIEW.md.

- 2026-11-28 — **M235: isohedral tile marks — the “copies map” overlay (C4, strong tier; registry unchanged, built-ins 170, memberships 189, mode count 10).** Worker commit `6ee7d72` picked onto the M234 tip as `e882d28` (10 files, +1671/−5: new `families/isohedral/marks.rs` +809; `tess-core/src/svg.rs` +429 and `tiling.rs` +12 — the shared `Tiling::tile_marks` hook; `isohedral.rs`/`engine.rs`/`instance.rs` — adj lift + hook impl; `tess-tui/src/main.rs` +198 + `app_ui.rs` +50; `tess-gui/src/ui.rs` +142; `docs/USAGE.md` +1 row). One pick conflict in the app_ui.rs tests region (M234 and C4 both inserted a test before `twin256_for`) — unioned, both kept. **The marks model (marks.rs):** inside each isohedral tile, the marks that show how copies map — aspect-class glyphs keyed on the seed-pack aspect index (NA = 1/4/3/4/4 for IH1/IH6/IH7/IH27/IH29), edge-pair marks from the lifted `adj` quad (a′, di, dj, l′), arrow/orientation direction from `curves`; every read gated on `FamilyTag::Isohedral` through one helper; design (b) kept — the seed overload stays, NO aspect field on `Tile`. **Data lift:** `adj` only (its dead-code gate removed); `orbit_d` KEEPS its gate (pairing-D battery allow-list, not a drawing datum). **SVG:** one `<g data-tile-marks=…>` group, flag-gated (`--tile-marks`, default off), group order walls < marks < overlay < orbits; stroke `0.0090` at min side 3; OFF byte-identical. **Flag arithmetic:** expected set 23 → 24 (canonical 22 → 23); USAGE +1 row. **Surfaces:** TUI `m` key + `tile_marks` field + status fragment — documented deviation: NO raster arm (the per-cell palette model cannot draw marks; canvas cell-invariance pinned by `tile_marks_toggle_key_and_status`); GUI render-bar checkbox + canvas draw through the shared hook (pure append, exact count/colors-in-order vs the hook, the `deco_d` degenerate law mirrored) via `canvas_tile_marks_shape_list`. **Verification (programmatic):** off-state byte-identity at the strongest form — 13/13 default exports sha256-identical to a freshly built base (`2ba3d0a`) binary, and 10/10 on-state exports strip the group back to the base binary's bytes; `None ≡ Some(&[]) ≡ legacy entry` pinned through every layer incl. mirror; on-state CLI-SVG census: glyphs == tiles and per-edge pairs == tiles on every IH card (ih6 516 tiles → glyphs [132,120,132,132], 3096 pairs; ih27 676 → [169×4], 3380; ih29 50 → [13,13,12,12], 250); reversal ratios corroborate the group laws (0 reversed on p1/p3 — orientation-preserving; both classes on pgg/p4g). **Counts:** tess-core 164 → 167 lib (+3) + 3 integration; tess-tilings lib 1438 → 1443 (+5); tess-tui 125 → 128 (+3); tess-gui 64 → 65 (+1); integration suites untouched-green. Insurance at integration.

- 2026-11-28 — **M236: docs-only micro-fix — USAGE-audit defect fold + stale-comment sweep (registry unchanged, built-ins 170, memberships 189, mode count 10).** Fold of .scratch/usage-audit/REPORT.md's four confirmed doc defects: README's export-flag list gains the 10 flags it was missing (--medallion-weave, --motif, --highlight-supertiles, --mirror, --dual-overlay, --symmetry-overlay, --vertex-orbits, --highlight-reflected, --large-tile-outline, --tile-marks); USAGE's TUI render-mode key line now mirrors the live status-bar string (app_ui.rs:1282 — c/d color cycle/reset, f/o/m aperiodic toggles; the doc predated d and all three overlay toggles); USAGE's GUI render-bar paragraph names the three overlay checkboxes (labels verbatim: large-tile outline, highlight reflected, tile marks); the --scale default cell drops its stale "(1.0 for most tilings)" clause (the doc-default pin records that cell as unpinned — absence stays green). Stale-comment sweep: TAXONOMY.md per-tab census — Islamic 29→30, Aperiodic 11→6, Nonperiodic 13→18 (mixed-vintage piecemeal drift: its Aperiodic 11 matches M190's vec while its Duals 36 / Pentagon 15 are post-M190 values; the paragraph-sum check 188≠189 caught what the docs-surface recon's single-figure flag missed); all eleven figures now match the registry_groups_are_complete_and_canonically_ordered vec (sum 189). tess-gui/ui.rs:5 "ten category tabs" → eleven (stale since the Isohedral tab — the comment-only cousin of the M234 tab {}/10 bug). The tiling_docs_metadata_tokens_match_registry doc comment "Covers all 169 registered tilings" → 170 (the assert three lines below already required 170). No code paths, no flags, no test-count changes. Verified: 0-warning gate; all six doc/registry guards green; tess-tui green incl. the doc-default pin (one unrelated single-test flake observed once at the battery — re-run green; flake-hunt dispatched to the fast tier); gui 65 / core 167 green; full insurance at integration.

- 2026-11-28 — **M237: ColorMode::Orbit — the isohedral symmetry-orbit color mode with reflected-shade (B1, strong tier; mode count 10 → 11; registry unchanged, built-ins 170, memberships 189).** Worker commit `9217047` picked onto the M236 tip as `5b01776` (10 files, +598/−33: tess-core paint/raster/svg/view/tiling.rs, tess-tui app_ui.rs + main.rs, tess-gui ui.rs, docs/USAGE.md; new `tess-tilings/tests/orbit_mode_census.rs` +5 integration). **The mode:** the 11th `ColorMode` (appended last — ALL-index pins stable), labels/parses "orbit"; `orbit_class(tile)` is gated on `FamilyTag::Isohedral` and returns the seed-pack aspect index (`Some(seed)` for IH cards, `None` otherwise); `orbit_index = orbit_class.unwrap_or(shape_class) % 4` (the modulo is the minimal total fix — `tile_color` indexes `palette_for(mode)[idx]` unclamped and the 0..=7 shape-class fallback would panic a 4-entry ramp); `ORBIT_PALETTE` = amber/jade/red/indigo; reflected-shade = per-channel `(3v+2)/4` (multiply-luma 0.75), applied only when mode == Orbit and reflected and orbit_class is some, composing under the `--highlight-reflected` accent. **Cascade:** every §5 + §5a site of the brief — `ALL.len()` 10→11, `next()`, label/parse, `expected_modes` + the is-eleven rename, the USAGE `--mode` row, ramp arms (the GUI exhaustive match + the three TUI catch-alls), `twin256` 7→8 + `palette256_orbit`, GUI selector enumeration, thumbnail re-key via `label()`, and all three sweep-caught mode-comment sites. NO new flag (24/23 unchanged), NO Tile field, seed overload unchanged. **Verification (programmatic):** off-state FNV battery — 10 pre-existing modes × 170 cards × (paint + raster + svg), grand hash before == after, 0/1700 diffs (worker-session battery, deleted pre-commit; TSVs salvaged at ~/.local/share/opencode/scratch-salvage/b1-impl/) — plus the committed census: per-IH-card distinct orbits == engine NA (ih1→1, ih7→3, ih6/27/29→4), `orbit_class == Some(seed)` registry-wide for IH tiles and None for >1000 non-IH tiles, raster round-trip == `orbit_index` per interior pixel, Orbit disjoint from the Pattern rainbow; reflected-shade through `mirror_tiles` (the only production reflected:true route) with Rec.709 luma drop ≥ 20, end-to-end through the SVG fill pass. **Recorded deviations:** the raster has no reflected band (the engine emits reflected:false; the svg mirror is paint-path only — consistency note); the `tiling.rs` FamilyTag::Isohedral doc comment corrected (doc-only). **Counts:** tess-core 167 → 173 lib (+6) + 3 integration; tess-tilings lib 1443 (unchanged), integration 59 → 64 (+5); tess-tui 128; tess-gui 65; medallion_22e 10; census file 4. Insurance at integration.

- 2026-11-28 — **M238: USAGE.md pinned into the tess-tui binary via include_str! (flake-class fix, fast tier; no flag/mode/census changes — counts identical).** Worker commit `716788a` picked onto the M237 tip as `a8b45c4` (1 file, +8/−11: `crates/tess-tui/src/main.rs` only — both `usage_doc()` definitions, `#[cfg(test)]`-side, now `include_str!("../../../docs/USAGE.md").to_string()` instead of a runtime `fs::read_to_string` under `CARGO_MANIFEST_DIR`). **The race this closes:** `usage_doc()` re-read the doc from disk at runtime while the export-contract / doc-default-pin tests bake expectations into the binary at compile time — a tree change mid-suite (a commit landing while a suite runs) swapped the doc under a stale binary, producing a single spurious failure of `tests_export_contract::usage_export_defaults_match_doc`; this fired once each in the M236 and M237 windows, never reproduced solo or with `--test-threads=1` (root-cause report: `.scratch/tui-flake/REPORT.md`). After the pin, doc and compiled pins share one commit: editing USAGE.md now forces a tess-tui recompile (dependency registered — demonstrated via `cargo check --all-targets -p tess-tui` recompiling on doc append and restore; note the include lives in `#[cfg(test)]` modules, so the dep registers on the test target only and bare `cargo check -p tess-tui` under-demonstrates). **Recorded remainder:** `thumb.rs:389-392` `doc_text` (test-side) stays a runtime read of the same doc — safe because the include_str! recompile keeps the read and the compiled pins in lockstep; converting it is a trivial follow-up if ever wanted. **Verification:** suite 128/128 before (quoted from runner output; baseline tee failed) and after; doc-pin tests solo green (`tests_export_contract` 20/20 incl. the flag-set pin 24/23 and `doc_claim` 3/3); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings. **Counts identical:** tess-core 173 lib + 3, tess-tilings 1443 lib + 64 integration, tess-tui 128, tess-gui 65, medallion_22e 10; flags 24/23; mode count 11; registry 170/189; survival 47. Pick gates green at integration (0 warnings + tui 128/128); full-workspace insurance at landing.

- 2026-11-28 — **M239: G4+G5+G2a — GUI browse keyboard navigation + user-specified viewport center (strong tier; the last two queued GUI parity items from the 2026-11-26 review; no CLI flag — 24/23 untouched).** Worker commit `1e2bb72` picked onto the M238 tip as `a42d3b1` (1 file, +779/−32: `crates/tess-gui/src/ui.rs` only). **G4+G5 (Browse keyboard model, mirroring the TUI's handle_key Browse arm):** the cursor IS the selection — derived from `app.selected_id()` within the active tab's filtered card list (`browse_filtered_ids`/`browse_cursor_index`), so per-tab memory and search-jump stay in sync by construction with no new cursor field; arrows + `j`/`k`/`h`/`l` walk with row steps by the grid's recorded column count and `rem_euclid` wrap; `Enter`/`Space` open through the exact selection funnel the click path uses; `1`-`9`/`0` tab jump (`Num1..Num9→0..8`, `Num0→9` — the TUI's 10-digit ceiling on 11 tabs), bounds-checked; `/` focuses the search field with the paired-`Text("/")` strip (a TextEdit processes text the frame it gains focus — without the strip the field would open pre-filtered on `/`); everything sits inside the existing `!ctx.wants_keyboard_input()` guard, and BOTH guard branches are tested (keys fire unfocused; a focused field swallows them while text types through). **H → Shift+H:** egui keys are case-less, so lowercase `h` walks left (raw-event `modifiers.shift == false`) and **Shift+H** toggles the About panel (raw shift check); About hint + docs updated. **G2a:** a `center X,Y` text field + `⌖ set` button in the render bar (chosen over C-then-click for headless testability and CLI-shape parity); `parse_center_input` mirrors the CLI `--center` grammar (`split_once` comma, trim, finite — junk/non-finite is a silent no-op); `apply_center_input` writes `app.viewport.center` DIRECTLY — never `reset_view`, `select_id`, or the `default_view_center` hook (the M220 invariant `select_id_preserves_user_pan_and_zoom` re-run green); center is in `RenderKey`, so the next pass regenerates exactly once; commits via button click and Enter-in-field. **Consequential guard:** `draw_render`'s Escape/Left/Right now sit behind the same `!ctx.wants_keyboard_input()` guard — a focused TextEdit locks its arrows via egui's focus-lock filter without consuming the events, so unguarded arrows would switch tilings mid-edit; no pre-existing test injected Escape/arrows (grep-verified), regression-safe. **Tests:** 8 new headless key/click-injection tests (real `egui::Context` + `RawInput.events` + `ctx.run`, two-pass focus injection for the guard-swallow branches); `render_walk_keys_swallowed_while_center_field_focused` and `browse_slash_focuses_search_and_focused_field_swallows_the_keys` each cover both branches; `center_set_button_click_writes_center_and_regens` asserts the exact center + exactly one cache miss. **Counts:** tess-gui 65 → 73 (+8); tess-tui 128 (±0); tess-core 173 lib + 3; tess-tilings 1443 lib + 64; 0 warnings. **Recorded gaps:** the Shift+H About toggle is not headlessly testable (lives in `eframe::App::update`, needs an unconstructible `&mut eframe::Frame`); at ≤~850px window width the pre-existing render-bar RTL zoom-cluster overrun can swallow the center control's hit rect (pre-existing quirk, inherited — an own-row/collapsible redesign is out of scope). Pick gates green (0 warnings + gui 73 + tui 128); insurance at landing.

- 2026-11-28 — **M240: census-literal sweep fix — 12 stale comment/doc literals + the append-only M207/M219 history-narrative completion (orchestrator docs micro-landing; registry unchanged, built-ins 170, memberships 189, mode count 11, flags 24/23).** Fold of `.scratch/census-sweep/REPORT.md` (fast tier, 12-item edit list, zero broken pins) through the apply-ready spec `.scratch/m240-prep/PATCH.md` (all 13 current texts re-verified live at the M239 tip before apply; one drift caught and fixed in-spec: the #13 draft's "the 36th Islamic card" phrase does not exist in the M219 ledger — the actual quote is the classic-compositions sibling directly after `star-cross`). **The 12 literals:** lib.rs census anchor block (Islamic 29→30; Aperiodic 11→6, Nonperiodic 13→18; membership census 188→189 = 170 primaries + 19 secondaries); lib.rs's two in-test pin comments ("169 tilings, 188 memberships" → 170/189; "188 memberships over the 169 implemented tilings" → 189/170); weave.rs module doc (169/188 → 170/189); ui.rs "same ten options" → eleven (stale since M237's Orbit — the comment-only cousin of the M234 tab-denominator bug) and "169-tiling full registry" → 170-tiling; README "ten color modes" → eleven; palette_index_reachability.rs module doc 169→170 with the 42 annotated as the frozen M222 probe-era figure, not a live census. **Date-stamped annotations, not rewrites:** the two medallion design docs keep their frozen landing-time figures verbatim and gain bracketed live-census notes ("[M172-era figures — live census at M240: 170 built-ins / 189 memberships]"; "[landing-time figures — live census at M240: …]"). **#13 — append-only narrative completion:** the lib.rs per-tab history narrative was frozen at review-A3 ("Laves 33 -> 36, built-ins 166 -> 169, memberships 185 -> 188") and never recorded what moved the census after it; appended in the block's own `->` style, both deltas verified against their CHANGELOG ledger lines before drafting: M207 (the five substitution cards M190 relabeled as non-periodic substitutions — Aperiodic 11 → 6, Nonperiodic 13 → 18, built-ins/memberships unchanged 169/188) and M219 (star-cross-8-2 — Islamic 29 → 30 in the per-tab convention, built-ins 169 → 170, memberships 188 → 189). No existing narrative line rewritten. Comment/doc-only: no code paths, no flags, no test-count changes; 0-warning gate green; full insurance at landing.

- 2026-11-28 — **M241: census-comment clause fix — dropped the stale "+ 2 untyped PentagonTypes: ih27/ih29" membership-breakdown clause (orchestrator docs micro-landing; registry unchanged, built-ins 170, memberships 189, mode count 11, flags 24/23).** Post-M240 follow-up finding (stage-2 pre-docs delivery + orchestrator verification): the lib.rs census anchor block's membership breakdown summed to 21 (3 regular Laves + 5 isohedral→Laves + 9 Wallpaper + 2 typed PentagonTypes + 2 "untyped PentagonTypes") against its own 19 header — the untyped clause is drift from the pre-tab-chore era and has no live counterpart: the only two PentagonTypes secondaries in the registry are the typed M122 pair (`laves.rs:542` + `cairo.rs:119`, cairo-pentagonal type 4 / floret-pentagonal type 5), while ih27/ih29 hold Laves secondaries through the classify.rs `laves()` helper (grep census: 8 Laves + 9 Wallpaper + 2 PentagonTypes = 19 ✓). The clause predated the 2026-11-24 tab chore, when ih27/ih29 moved to Isohedral primaries; the M240 sweep grepped stale FIGURES and did not test the breakdown's internal arithmetic — a sweep-methodology lesson recorded for the next census pass. Comment-only: one clause removed, the ", M122" attribution kept, arithmetic now self-consistent; no code paths, no flags, no test-count changes. 0-warning gate green; full insurance at landing.

- 2026-11-28 — **M242: D2 phase-2 stage 1 — the IH10 template spike (first np=0 isohedral card wired end-to-end; built-ins 170→171, memberships 189→191, per-tab Isohedral 5→6 and Laves 36→37, survival 47→48).** IH10 — the Grünbaum–Shephard p3 hexagon with an empty shape-parameter set — landed from the banked phase-1 fit record as ih10-p3-hexagon (P3 / Hexagonal lattice / Isohedral primary + Laves secondary via the classify.rs helper; SHAPE_IDS/DEFAULTS empty, SPECS = the two shared SIMILARITY_PARAMS views). Per-card battery: covers/rotated/deterministic, exactly-once, the 112-rev shared-edge identity, orbit-D census, aspect symmetry, transcription spot-check at 1e-9, plus the first np=0 engine-path smoke test (resolve_params → the empty pinned vector; generate at defaults emits tiles carrying J-arc interior points). The ×76 surface map is now empirically validated: 30 distinct sites (15 CI-pinned mechanical, 4 silent closed lists — orbit_mode_census IH_CARDS, tess-tui main nv/na records, marks.rs cards(), kuniform/dual.rs non-dualizable — and ~11 prose/comment sites); all 45 SITES.md rows confirmed real with 5 files / ~10 sites found missing (three by failing tests: the survival-census r.len() pin, the TUI tab-bar painted counts, the Laves-tab cards.len()); two documented deviations: the tess-core browse fixture scaled 5→6 so its mirror claim stays true, and the M162 build-arc prose left as frozen milestone history. Worktree gates green (0 warnings; core 173+3, tilings 1452+64, tui 128, gui 73); orchestrator pick + ledger census re-derivation (per-tab listing Laves 37 / Isohedral 6, membership head 191 = 171 + 20 with 6 isohedral→Laves, tab-history M242 entry, mega-line tail 171, the two status-line comment quotes re-derived to the live-compared pins' figures 171/191/20). Stage 2 — the 76-card landing on this template — dispatches next. Full report: .scratch/d2-phase2-spike/REPORT.md.

- 2026-11-28 — **M243: D4 — prototile-insets export (flags 24→25; registry unchanged — built-ins 171, memberships 191, per-tab, survival 48, mode count 11; no census movement).** The new `--prototile-insets` CLI flag (default off; mutually exclusive with `--decoration` and `--dual-overlay`) renders per-child prototile inset previews for the 14 shaped Nonperiodic cards: inside each parent tile, the outlines of the substitution children the card's own `children()`/child-table encodes, drawn at child scale in the parent's own frame (the substitution dissection, not the tiling itself), in violet `rgb(139,92,246)` at 0.6× the base tile-border stroke weight, as one marked group `<g data-prototile-insets="true">` appended after the tile-marks group, each child path carrying `data-parent` (the parent tile index) and `data-proto` (the child's prototile class); the 4 degenerate cards (domino, period-doubling, period-tripling, thue-morse) and every card without a shaped dissection emit nothing. TUI `i` key = status-only toggle. Off-state byte-identity pinned for all 18 Nonperiodic cards; on-state per-card inset census matches hooks for all 14 shaped cards; 10 documented design deviations recorded (girih per-child 431 + synthetic slot parent ids, hirschhorn frame-mark, pentiamond lex-min anchor, f64 λ rescales <1e-9, among others). Landed via pick of the worker commit eee4fe5 (base ecfb0fc, stale by M240–M242): cherry-pick auto-merged with zero conflicts (the preflight prediction held), fold-file check 21/21 identical, all anchors text-verified at the b95b1ed tip. New integration test file tests/prototile_insets_export.rs (6 tests); tess-tui battery +17 tests (worker-reported at its base; landing-tip runner counts recorded by the M243 insurance). Full report: .scratch/d4-impl/REPORT.md.

- 2026-11-28 — **M244: D2 stage-2 — the 75-card isohedral landing on the M242 IH10 template (built-ins 171→246, memberships 191→341, per-tab Isohedral 6→81 and Laves 37→112, survival 48→123, secondaries 20→95; mode count 11, flags 25 unchanged).** 75 new cards from the banked phase-1 fit record — rows76 minus IH10, ids ih{n}-<group>-<shape> over ih2..ih93 (each: empty SHAPE_IDS/DEFAULTS, SPECS = the two shared SIMILARITY_PARAMS views, Isohedral primary + Laves secondary via the classify.rs laves() helper), landing per-card battery (covers/rotated/deterministic, exactly-once, shared-edge identity, orbit-D census, aspect symmetry, transcription spot-check) + the np=0 engine-path smoke test. Landed via pick of the worker commit 15910f1 (base b95b1ed, stale by M243): cherry-pick auto-merged with zero conflicts on the contested surfaces (lib.rs, USAGE.md, app_ui.rs, main.rs, ui.rs), fold-check 225 added + 22 modified = the delivery's 247 files (+18676/−124) exactly. Worktree gates green (0 warnings; tess-tilings lib 2080, integration 64, tess-tui 128, tess-gui 73, tess-core 173+3 at the worker's base; gen.py 81-card gate PASS 243/243 with the shipped-5 rows byte-identical; DEFAULTS==PARAMS re-check OK over all 80 non-ih10 card modules; stale-literal sweep clean outside the SWEEP-frozen history). **Documented deviations:** D1 — six cards' decorative CURVES (ih36/38/42/79 ×1/2, ih39 ×1/4, ih69 ×1/8) carried area-non-preserving symmetric bulges the curve-free stage-1 replica validation could not see; interior deviations rescaled by the largest power-of-two with a clean engine-faithful overlap survey — amplitudes are OUR choice, not Tactile data, and the per-card docs do not mention the rescale (it lives in the full report); D2 — orbit_mode_census ramp pin restated fold-aware (`orbit_index == seed % len`, `colors.len() == NA.min(4)`) for the 11 cards with NA > 4 against the 4-slot ORBIT_PALETTE; D4 — the 11 IH templates without a fitted record (IH35/48/60/63/65/70/75/80/87/89/92) stay unshipped, named in the tab-history entry and design-doc §8; D9 — gen.py's 5-row gate CSV heading mismatch is era-stale by design (every other segment byte-identical, proving the shipped rows preserved). Duals PROPOSED-grade — 38 of the dual_of strings PROPOSED, never claimed verified. Orchestrator pick + ledger census re-derivation (per-tab listing Laves 112 / Isohedral 81, membership head 341 = 246 + 95, tab-history M244 entry, mega-line tail 246, the status-line comment quotes re-derived to the live-compared pins' figures 246/341/95; `--dual-overlay` still refuses all 81 IH cards by design — the 31-id dualizable set unchanged; the Laves-grid test now steps row-by-row so a 112-card stride cannot hop a section header). Full report: .scratch/d2-stage2-report/REPORT.md.

- 2026-11-28 — **M245: F2+B3 — the islamic-scoped strapwork-bands mode (flags 25→26; registry unchanged — built-ins 246, memberships 341, per-tab, survival 123, secondaries 95, mode count 11; no census movement).** One new CLI flag `--strapwork-bands` (default off; mutually exclusive with `--decoration` and all nine overlay flags that key off the tiling render; requires `--strapwork DEG`) renders a self-contained decoration render of the wall map whose faces are painted with the restrained islamic 3-tone palette — class 0 star lapis (`DECOR_FACE_STAR = DECOR_FACE_A = 0x2A5284`), class 1 petal ochre (`DECOR_FACE_PETAL = DECOR_BAND = 0xC68A3D`), any other class background charcoal (`DECOR_FACE_BG = 0x282A3A`, defensive arm only — unreachable in scope) — via a new `FacePaint` enum in `render_svg_decorated` (`Default = TwoTone`, the pre-existing path; `ThreeTone` paints the face layer). Style pinned to `Decoration::Fill` (no interlacing under the flag — over-under interlacing remains the existing `--decoration interlace` surface); the scope gate is the live `classify_into` "Islamic" family check (36 ids, not `TilingCategory::Islamic`'s 27; no new `FamilyTag`); the 32 never-clean cards fail honestly with the `DecorationError` (no SVG, exit 1 — no outline fallback). GUI twin: "strapwork bands" checkbox in the render bottom panel (after "prototile insets"), fixed canonical δ=60° (`STRAPWORK_BANDS_GUI_DELTA_DEG`), plan carried in `RenderCache.strapwork: Option<Result<DecorationPlan, String>>` (computed once at cache regen; `strapwork_bands` in `RenderKey`/`cache_key` — toggle = full regen), draw block after `prototile_insets` (Err → centered red text; Ok → concave-safe ear-clipped mesh fill). Off-state byte-identity pinned 6× FNV-1a 64 on the square 1200×1200 canvas (01_square_plain 7674428364832930590 / 02_hexagon_walls 11567791402353055102 / sc_fill_2.0 4049923777699982871 / pic3636_fill_1 12496429496090590067 / hexagram_fill_1 17911483284637531624 / sc_interlace_2 7103177644315813102). On-state census in `tess-tilings::strapwork_bands_on_state_census` (scope gate == 36-id census; 20 ever-clean cells × 4 styles = 80 renders through `FacePaint::ThreeTone` (finite + exact 3-tone palette, `fother == 0`); 90° degenerate cells pass Fill/Outline and refuse Interlace (333 pic-3-6-3-6 / 228 hexagram); 32 never-clean cards fail fast with the exact named `DecorationError`). 6 files +1174/−28, no engine change (strapwork.rs untouched); +9 tests (4 tess-tui + 1 tess-gui + 4 tess-tilings census mod). **Deviations:** (1) no outline fallback for the 32 never-clean cards — hard failure, not BRIEF §3.6's outline clause (§6 acceptance bar wins); (2) GUI dynamic error carried in the render cache, not `TilingResult.message`; (3) `strapwork_bands` in `RenderKey` (full regen); (4) GUI δ fixed at 60° (no δ input); (5) 32 never-clean cards fail Fill at every δ the mode can be invoked at. Pick commit `7058749`. [Erratum, 2026-11-28: the original entry left the ledger predraft's hash-slot sentinel verbatim around the filled hash; cleaned in place per the M245 audit finding — REPORT-M245.md.] Full report: .scratch/f2b3-impl/REPORT.md.

- 2026-11-28 — **M246: 22e tracker-row refresh — the §22 census rows brought to the post-M211/M228 state (orchestrator docs micro-landing; registry unchanged, built-ins 246, memberships 341, per-tab, survival 123, secondaries 95, mode count 11, flags 26).** Three edits, drafted by the §22 survey program and pre-verified byte-unique at the apply tip (.scratch/proposed-22-survey/ROW-REFRESH-DRAFT.md + ROW-REFRESH-VERIFY.md): (1) PROPOSED.md Summary row 22 — the 22e cell gains the prose-partial parenthetical (house convention: no partial glyph exists anywhere; the 24c/24e prose pattern), listing the landed substrate (M211 K₁₆ field + (16,3) hexadecagon monster record; M228 motif record layer on Ammann-Beenker + Penrose + the --motif CLI) and the SURVEY residual set verbatim (Kepler's Aa, 6-D case, Fig. 3.42b/d rosette-transform variants, motif menagerie n ≤ 12 (Bonner's (10,2)), (16,c) c ∈ [2,6] rungs, vertex-tangency octagon variant, interior motif figure-only STOP); 22f/22h stay unmarked (substrate-missing / research-tier respectively — both accurate). (2) ROADMAP.md 22e block — the stale 🔭 proposed marker dropped for the same partial parenthetical (the survey's "Discrepancy flagged" defect: the row showed 22e as open in full). (3) PROPOSED.md fields-layer enabler note — date-stamped M240-style: the K₁₆ half fired (landed M211 with the (16,3) monster record); K₂₀/20-fold remains on demand. Aux verdicts re-verified NO-CHANGE-NEEDED (24c partial note :49, 22c chain :152-162, 22h :195-200). Comment/doc-only: no code paths, no test-count changes; 0-warning gate at landing.

- 2026-11-28 — **M247: islamic phase-1 — the --interstitial-weave secondary layer on the honeycomb interstice tiles (worker landing folded from the phase1-islamic worktree; registry unchanged — built-ins 246, memberships 341, per-tab [11,20,112,17,15,81,30,8,23,6,18], survival 123, secondaries 95, mode count 11; flags 26 to 27).** Worker commit 9462ad1 (base 3dcd61d; 8 files +1435/−3), folded by the orchestrator per the BRIEF-PHASE1 contract (scope check → fold-check exact → census pins → ledger). The flag — plain:<deg>|star:<deg> — lets the operator CHOOSE a secondary layer for the composition card's interstice tiles: plain re-fires the PIC primary at the interstice sites, star emits the {6} Hankin star; both fuse through the existing walls_layered/fuse_layers pipeline with zero fuse-engine change (fused_weave/fuse/wiring_with untouched; the off state is byte-identical — cmp-identical debug SVGs at δ 30/60/90 (8,138,536 / 8,002,248 / 6,133,388 B) plus in-tree FNV + error-string pins). New InterstitialSel + interstitial emitter field in weave.rs; interstitial_walls on the honeycomb card; named parse/validation refusals including the no-op trap at --strapwork 45; one-line arm_cut lazy-fallback hardening in hankin_motifs.rs (zero-crossing arms previously eager-evaluated their fallback and could panic — reachable only via the new star-on-reflex usage). Battery: the OFF column reproduces the banked U5 fused column cell-for-cell; the ON column is outline-only at all 9 δ in both columns (18/72 OK, fill odd-degree 9/9 unnamed, interlace/OI open-ends 9/9 with medallion witness, ray-edge 0/72); 54 verbatim CLI DecorationError texts captured to .scratch/islamic-phase1/on-state-stderr/ with all counts matching the pinned table. 14 new tests (5 in-lib battery + 6-test integration file + 3 tui). Honest stops held: no interlace claim anywhere (0/36 non-outline passes — gated on Phase-2 per DESIGN-INTERLACE-ZORDER.md), no D2 card growth, secondary chosen-not-inferred, zero palette surface touched. Gates at the worker base: CARGO_INCREMENTAL=0 cargo check --workspace --all-targets exit 0 with 0 warnings; cargo test --workspace --no-fail-fast exit 0 — 26 suites, 2561 passed, 0 failed (worker-reported; landing-tip counts are the insurance's). Full report: .scratch/islamic-phase1/REPORT.md.
- 2026-11-29 — **M248: Kepler's Aa — the Dessecker-Eberhart five-overlap rosette as a figure-only motif layer (worker landing folded from the kepler-aa-impl worktree; registry unchanged — built-ins 246, memberships 341, per-tab [11,20,112,17,15,81,30,8,23,6,18], survival 123, secondaries 95, mode count 11; flags STAY 27 — --motif aa is a VALUE on the existing flag, not a new flag).** Worker commit a7f6e83 (base 5d099a7; 7 files +1160/−19), folded by the orchestrator per the Kepler-aa brief contract (design-review binding findings honored: rec 7 C5 census by-construction and never cited as figure-measured evidence; recs 9/15 verdict-only; every design cite re-derived at the worker's own tip with a drift table — only line numbers drifted post-M247). New medallion/motif_aa.rs (679 ln) emits 110 raw walls as one C5 placement set fired from a measured substrate edge e and rosette origin O (bbox center of all tile vertices, permutation-invariant): 20 rhomb outlines (H = e·cos18°, S = e·sin18°) + 10 through-O guides + 30 figure-only pentacle-ring walls ({5/2} star chords φ·s + 5 ring-pentagon outlines, s = e/φ³ PROPOSED) + 50 (10,2) monster ornament chords ({10/4} star lines at the rhomb centers, apothem-e/2 contact-circle convention, chord = H). One weave.rs carrier row (motif Some("aa"), single table source via motif_carriers); --motif aa parse value + named refusal "expected 22e | aa" + case-list pin + tightened gate test; no registry change (Aa rides the penrose carrier), no fuse-engine change, zero palette surface. Honest M228 gate inherited verbatim: outline passes, fill fails NAMED "380 odd-degree", interlace/outline-interlace fail NAMED "352 open" at δ=36 — no decoration-closure or weave-closure claim anywhere; pentacle existence (diss L1966–1968) stays OPEN; AA_CENTER_OFFSET = 0.0516 ±0.0026 and s = 1/φ³ are PROPOSED-grade TODO-pins (unblock: vector original or ≥1200 dpi re-raster). Three design arithmetic corrections recorded at implementation: obtuse-tip radius √(ρ²+S²)·e = 245.9 px at e = 785 (the design's √(ρ²+H²) = 747.7 px is a typo), 5-rhomb common-overlap radial boundary 0.277947e (not 0.382976e), monster ornament chord = H = e·cos18° (not e). Fused census at δ=36: 3961 fused / 1970 motif-only walls, validity stats (216,136,189,1417); off-state byte identity holds (aa row motif-gated; fused_weave == walls; no FNV pin moved); the two medallion_layer_specs table-count pins 3→4 are mechanical wiring-shape updates, not census changes. 18 new tests (9 in-lib: frame measures, rhomb ratio cot18°, guide census, pentacle/monster analyticity, purity, permutation invariance, scale covariance, C5 set-equality under 72° about O; 9-test integration battery: table shape, off-state byte identity, named refusals, raw census 110 + analytic lengths to 1e-12, adjacent-rhomb edge-direction disjointness, O strictly inside all 5 rhombs + obtuse tips inside the pair overlap, fused δ=36 census, SVG <line> census == wall count, determinism bitwise + on the engine grid). Gates at the worker base: CARGO_INCREMENTAL=0 cargo check --workspace --all-targets exit 0 with 0 warnings; cargo test --workspace --no-fail-fast 2579 passed / 0 failed (worker-reported; landing-tip counts are the insurance's). USAGE --motif row value set updated in this ledger pass (worker-flagged staleness). Full report: .scratch/kepler-aa-impl/REPORT.md.
- 2026-11-29 — **M249: palette taxonomy — the --palette classic|invert|mono-ochre flag on the strapwork-bands export surface (strong-tier landing folded from the palette-land worktree; registry unchanged — built-ins 246, memberships 341, per-tab [11,20,112,17,15,81,30,8,23,6,18], survival 123, secondaries 95, mode count 11; flags 27 to 28 — expected list + USAGE row + default/gate/flag-set pins synced).** Worker commit aeecac9 (base 2b0727b; 3 files +596/−9), folded by the orchestrator (clean auto-merge over M248's main.rs/USAGE edits; zero-warning gate at the fold exit 0 via a separate target dir while the M248 insurance held the primary lock). Provenance: the exp-palette experiment — the program's FIRST experiment→landing conversion. invert is the only mathematically defensible alternative reading of the M245 star/petal 2-coloring (arm-pair swap); mono-ochre is the flat-strap reading (distinct fills 3→2); classic default = the shipped M245 rule, flag-absent and explicit classic byte-identical by construction. Gates: off-state 12/12 cmp+FNV identical (6 captures × {flag-absent, explicit classic}); 8 mode pins re-derived at the tip reproducing the prototype modes.tsv exactly (landed SVGs cmp-identical to the prototype sweep); TwoTone containment — 12 off-state cells byte-identical + 4/4 named carrier refusals; refusal verbatim "bad --palette 'bogus': unknown mode (expected classic | invert | mono-ochre)"; night/mono-lapis/bone-bg refused by name (measured-and-banked, never landed); dead-arm finding reconfirmed programmatically (face counts 115/115, 3634/1733, 10824/5411, 256/267; zero class-≥2 paths under every mode — the M245 defensive background arm never fires, background-only modes are unobservable, arm untouched). Core gains a closed Palette selector (parse/name/face_paint + PALETTE_MODES) + two FacePaint arms re-combining only existing named tones; GUI untouched (draw block hard-codes the classic table — a GUI selector is a future brief). 7 new tests (2 core selector/role-table + 5 tui parse/refusal/carrier/pins/containment); suite 2561 → 2568 at the worker base (2b0727b, pre-M248; the M249 fold tip inherits M248's 2579, +7 expected — landing-tip counts are the insurance's). Full report: .scratch/palette-land/REPORT.md.
- 2026-11-29 — **M250: islamic phase-2 — the --construction-lines C2 construction render on the honeycomb medallion chords (worker landing folded from the phase2-impl worktree, branch `phase2-construction` base 8cf96d8; registry unchanged — built-ins 246, memberships 341, per-tab [11,20,112,17,15,81,30,8,23,6,18], survival 123, secondaries 95, mode count 11; flags 28 to 30 — the pair is two distinct parse-accepted flags, deviating from the brief's 28→29 single-entry assumption; expected list + USAGE rows + gate pins synced).** The flag pair drops the generic δ-ray wall layer entirely and emits the medallion record chords as their FULL supporting lines clipped to the view bbox, restricted to an orientation-class set S — a new `tess_core::construction` module (canonical_lines 7-decimal normal-form dedup → angle_class 15°-grid classification → class filter → clip_line bbox clip → the engine's own split over the bare layer via a new `strapwork::fuse_extra` = `fuse_layers(∅, extra)`, the injection shape the spike validated engine-exact: split_arrangement ≡ fuse_layers(∅,·) at 39,776 = 39,776 walls). Placement is extension, never re-placement; the three semantic gate sites are untouched; the map is δ-free (`--strapwork DEG` is the family gate only — five DEG values 30/45/60/90/137.5 render byte-identically, pinned in-tree, documented in USAGE, never refused). Class-set law: S must avoid the three forbidden consecutive 15°-class triples {(165°,0°,15°),(45°,60°,75°),(105°,120°,135°)} — class indices {(11,0,1),(3,4,5),(7,8,9)}, the three-at-a-point concurrences the not2 gate refuses (94 such crossings measured on the all-classes pilot map, now expressed in-engine as the untouched gate's named error); `--construction-classes` validates each degree to the 15° grid in [0,180), refuses duplicates, and refuses any forbidden triple by name (parse-time); carrier scope dodecagon-hexagram-honeycomb ONLY with the brief-pinned render-time refusal `--construction-lines is not carried by tiling '<id>' (carriers: dodecagon-hexagram-honeycomb)` (mirroring M247: parse is registry-free). Exclusivity: requires `--strapwork DEG`; mutually exclusive with `--medallion-weave`, `--motif`, `--interstitial-weave` (the four flags are alternative readings of one medallion layer); refused with `--deform` (δ-free map, no contact angle to deform) and `--dual-overlay`; `--strapwork-bands` composes (orthogonal fill-style render of the construction map). Measured anchors (spike `.scratch/islamic-phase2/`, port reproduces exactly): pilot window (−3.5,−2.5)×(3.5,2.5) S=axis grid 159 tiles/492 chords → 324 canonical lines (class census 12/46/0/46/18/46/0/46/18/46/0/46) → 48 kept/2 grazers → 750 walls, core 352 clean deg-4 Joints, 20 strands; full region (−15,−10)×(15,10) = the CLI default view 2,189 tiles/6,096 chords → 3,342 lines → 186 kept → 12,520 walls, core 6,168 clean deg-4, 80 strands, Fill/Outline/Interlace all pass the full gate battery; all-classes pilot 39,776 walls fails not2 with the measured 94. Golden construction pin (ASPECT-SCOPED @1200×800 3:2, default S): 29,935 B / FNV-1a-64 6414171356983943727 (`--strapwork 60 --construction-lines --decoration outline`; 160 data-deco="side" paths = 80 strands × 2 rails). Off-state: flag absent byte-identical — 246/246 default-state renders (bytes + FNV @1200×800) identical to baseline-m249-tip.json (`.scratch/phase2-impl/raw/offstate-metrics.json`) and the banked golden pins re-verified at the tip (M247 honeycomb 8,002,248/2331480880661924968; M245 TwoTone 26,247/4049923777699982871; band δ=60 girih-sc 26,132/8993544615697567559, pic-3-6-3-6 605,799/4790598292706197105, hexagram 1,839,958/16596058118033702346). Census caveat honored: expected[] counts parse-accepted spellings, so the pair adds 2 entries (28→30), not 1; built-ins census untouched. 18 new tests (8 core units: canonical merge/sign canonicalization, 15°-grid classes, clip spans/grazers, parse accept/refusals, forbidden-triple refusals, the triple-free family enumeration 9/36/81/108/81/27 with 27 maximal transversal families and total 342; 7-test integration file: carrier table, non-carrier refusals, pilot/full-region pinned numbers, all-classes not2, wiring shape, extension-not-replacement; 3 tui: gates-match-doc claim battery, golden pin + δ-free law, carrier refusal verbatim; suite 2604 = 2586 + 18). Gates at the worker base: CARGO_INCREMENTAL=0 cargo check --workspace --all-targets 0 warnings; cargo test --workspace green (worker-reported; landing-tip counts are the insurance's). Full report: .scratch/phase2-impl/REPORT.md.
- 2026-11-29 — **M251: construction-lines empty-class refusal — no silent blank renders (worker landing folded from the empty-s-refusal worktree, branch `empty-s-refusal` base 45c0bce; registry unchanged — built-ins 246, memberships 341, per-tab [11,20,112,17,15,81,30,8,23,6,18], survival 123, secondaries 95, mode count 11; flags 30 unchanged; suite 2604 → 2610).** The S-set census (.scratch/exp-construction-ssets/) found the silent no-op: a `--construction-classes` set drawn entirely from the carrier's off-arrangement classes ({30°,90°,150°} — classes {2,6,10} carry zero canonical lines on dodecagon-hexagram-honeycomb) parse-accepted and rendered a blank 239 B paper rect with exit 0. Closed with a render-time named refusal placed right after the carrier gate: `arrangement_alphabet(chords)` derives the classes the chords actually draw from `canonical_lines` (derived, never hardcoded) and the render arm refuses when S ∩ alphabet = ∅, naming the empty classes and the carrier's effective alphabet {0,1,3,4,5,7,8,9,11}. Mixed sets (≥1 on-arrangement class) keep rendering byte-identically — off-arrangement classes are harmless filters, never a refusal. No precedence conflict: the three forbidden triples all contain on-arrangement classes, so no set is both forbidden-triple and all-empty. Regression contract 25/25 (driver .scratch/empty-s-refusal/raw/verify.py): default-S golden 29,935 B / FNV-1a-64 6414171356983943727 byte-identical (explicit + implicit + parse-order invariance {120,60,0} ≡ {0,60,120}); all 10 remaining positive S-set pins byte-identical; 5 forbidden-triple refusals verbatim; all 7 all-empty sets ({30},{90},{150},{30,90},{30,150},{90,150},{30,90,150}) → exit 1 + named message; bands×construction composition pin 452,232 B / 3517253090276716982 untouched. 6 new tests (2 core: alphabet derivation + empty_classes; 2 phase-2 integration incl. alphabet-is-exactly-the-design's-A; 2 export-level: triple + single verbatim refusal with no SVG written + mixed-set byte-identity) + the USAGE.md refusal sentence with its doc-anchor extended coherently. Gates at the worker base: CARGO_INCREMENTAL=0 cargo check --workspace --all-targets 0 warnings; cargo test --workspace green (2604 → 2610, +6). Full report: .scratch/empty-s-refusal/REPORT.md.
- 2026-11-29 — **M252: rosette-transform-penrose — the Kaplan rule-2 rosette transform over the Penrose P3 substrate (worker landing folded from the rosette-variants worktree, branch base de5df8c (the M248-ledger tip), rebased over M249–M251 by the orchestrator — one USAGE.md union conflict resolved (the worker's 36→37 islamic-family-id `--strapwork-bands` row + M249's `--palette` row both kept); registry CHANGED — built-ins 246 → 247, memberships 341 → 342, per-tab Quasiperiodic 23 → 24 (vec [11,20,112,17,15,81,30,8,24,6,18]), islamic family 36 → 37 (the card claims the Islamic secondary family via the classify arm), never-clean-60 32 → 33 (gate kind "odd"); survival 123, secondaries 95, mode count 11, flags 30 unchanged; suite 2610 → 2618).** The new card applies the engine's rule-2 rosette transform (truncated perpendicular bisectors, diss. Fig. 3.31) per substrate tile to the Penrose P3 5-D-lattice substrate — the SURVEY §22 residual variant (diss. Fig. 3.42b). Per-face outcomes: rhomb → {4,4,8} (two vertex quads + central octagon), acute Robinson triangle → {4,4,4} (three quads around the circumcenter), obtuse Robinson triangle → {3,3,4,4} (two 3-gon caps cut by golden-section base exits — corner-to-exit = base/φ², derived exactly — plus two apex quads sharing the base/apex bisector). Category Quasiperiodic; proto = contained-substrate-vertex-count + 1 (shifted off the legacy proto-0 metatile bucket); NO `declared_symmetry` override (the quasiperiodic precedent — aperiodic symmetry facts live on runtime `TilingResult.symmetry`; the legal-kinds census admits no `LatticeKind::None`; penrose / girih-quasiperiodic / andritz-* precedent). **Non-conformal honesty, pinned not hidden:** the substrate is a finite 5-D-ball patch whose boundary pairs Robinson triangles into bare (unpaired) triangles, so the transformed patch carries T-junctions along rhombus↔triangle seams (572 pinned at [−6,6]², 1,510 at [−10,10]²; vertex degrees to 11) — face-graph census pins + the strapwork gate record it: δ=60 fill refuses NAMED "odd-degree vertex", interlace refuses NAMED "open wall end(s)", outline passes (never-clean-60's 33rd member, kind "odd"). **`SHAPE_SLOT_WEIGHTS` re-derived (the sanctioned fix):** the card's 7 similarity classes collided on a sixth slot under the 246-tiling table (`shape_separation` flagged exactly that one co-occurrence pair); the constraint system (48 mod-8 slot variables; 354 pairwise co-occurrence disequalities + 3 class-level inequality pins, all "sum ≠ 0 mod 8") was re-solved with minimality PROVEN — no fix touching ≤6 slots exists (exhaustive for ≤3; z3 UNSAT for 4, 5, 6) and a z3 k-probe at k=7 returned SAT (1,370 s), so the minimum fix touches exactly 7 slots (6, 8, 19, 29, 32, 45, 47); independent pure-Python recheck: all 357 constraints nonzero, per-tiling injectivity over the 246 constrained tilings, forced pairs (square/45°-rhombus, thick/thin rhombus, tri/decagon) still separated; regular-polygon raw slots under the new table: triangle 3, square 1, hexagon 7, octagon 3, dodecagon 4 — triangle and octagon now fold to one raw slot, so the `uniform_polygon_slot` remap stays necessary. Battery: unit face structure (golden-section exits to 1e-9), uniform scaling, exact union with the per-substrate transforms, proto/seed/level inheritance, coverage + determinism, face-graph census pins, strapwork gate, off-state byte-identity; tess-tilings lib 2102 → 2110 (+8), workspace 2579 → 2587 at the worker base (landing-tip counts are the insurance's). Fig. 3.42d (Ammann-Beenker, 4-D) deliberately not pursued — follow-up. Gallery export 4,049 faces / 718,170 B / FNV-1a-64 344285b9cb07d87a. Full report: .scratch/rosette-variants/REPORT.md.
- 2026-11-29 — **M253: experimental tab — the TUI's curated experimental pane for unconventional designs (strong landing folded from the experimental-tab worktree, branch base 8cf96d8 (the M249-ledger tip), rebased over M250–M252 by the orchestrator — auto-merge clean, three base-era census literals in the new code corrected at pick (246→247, 341→342 ×2, flags 28→30); tess-tui ONLY — registry UNCHANGED (built-ins 247, memberships 342, per-tab [11,20,112,17,15,81,30,8,24,6,18], survival 123, secondaries 95, mode count 11), flags 30 unchanged, NO new TilingCategory / browse-model card / CLI flag; suite 2618 → 2627).** The pane is the user-directive surface (2026-11-28: "for really unproven/unconventional patterns, perhaps create an 'experimental' tab where new designs are linked for review"): a trailing TUI pseudo-tab over the NEW const table `crate::experimental::ENTRIES` — 10 curated design configurations, each an existing registered tiling id + the exact shipped export flags that draw it + provenance to the `.scratch/` measurement report that produced it + a one-line "what is unproven" note + status `experimental` (the only status; promotion graduates an entry out of the table into a real M-landing or drops it). Seed set, grouped by source experiment: girih-star-cross bands δ=45/δ=75 (`exp-sc-bands-45/75`, the M245 render's screened candidates), six honeycomb entries (`exp-hc-weave-star26/plain26`, `exp-hc-ang60/75`, `exp-hc-ang75-star26/plain26` — the interstitial-weave and δ60-vs-δ75 doctrine rows), girih-w85 interlace δ=60 (`exp-w85-interlace-60`), square interlace δ=45 (`exp-square-interlace-45`). Mechanics: h/l move the cursor, enter renders the entry's base tiling (decorations are export-only — the pane shows the exact `tess-tui export …` command line), tab switches panes, / searches the catalog; status bar "⚗ EXPERIMENTAL · N curated entries (unproven)". Pins: the pane's OWN count assert `entry_count_and_ids` (10 entries, `exp-` prefixes, provenance paths, REPORT.md cites — deliberately separate from the built-ins census asserts, the M228/22e lesson) + per-entry render-smoke through the real export path + the existing registry classify-once / tab-bar / status tests untouched-green; 9 new tests (tess-tui 148 → 157); workspace suite 2618 → 2627. Gallery: 10 reference renders byte-reproducing the cited reports' counts/FNVs (`.scratch/experimental-tab/gallery/`). The user is the visual evaluator; M254 (queued) moves rosette-transform-penrose into this pane per the user's 2026-11-29 ruling. Worktree gates: `cargo check --workspace --all-targets` 0 warnings, tess-tui 157/0 pre-merge. Full report: .scratch/experimental-tab/REPORT.md.
- 2026-11-29 — **M254: rosette-transform-penrose re-homed to the new Experimental registry category (12th TilingCategory; Quasiperiodic 24 to 23, Experimental 0 to 1; built-ins 247, memberships 342 unchanged; suite 2627 to 2630).** Landing of the user's 2026-11-29 ruling, strong tier from the `rosette-relocation` worktree (base `912af32` = M253a on M253; 12 files, +287/−77, this CHANGELOG entry folded into the same commit). The card's gallery placement moves out of a taxonomy tab without deregistering it: NEW 12th `TilingCategory::Experimental` appended AFTER `Nonperiodic` in the enum and in `ALL` (`[TilingCategory; 12]`, label `"Experimental"`, doc'd as the staging tab whose ordering says nothing about its content), and `RosetteTransformPenroseTiling::category()` returns it. **A primary-tab move, not a registration change:** built-ins 247 and memberships 342 UNCHANGED; per-tab vec `[11, 20, 112, 17, 15, 81, 30, 8, 24, 6, 18]` → `[11, 20, 112, 17, 15, 81, 30, 8, 23, 6, 18, 1]`; survival 123, secondaries 95, mode count 11, flags 30, never-clean-60 33, islamic family 37 all unchanged (the `classify_into` arm still claims `Islamic` + `Quasiperiodic`, the `FamilyTag` stays `None`, the module stays `families/islamic/rosette_transform_penrose.rs`, and the islamic §1 section key is derived from the classification, not the tab — the tess-gui 37-card family partition and the 30-card on-tab partition are untouched). **The TUI's curated EXPERIMENTAL pane gains NO entry** (`entry_count_and_ids` stays 10): the pane (M253, unregistered design configurations) and the registry category (registered built-ins) share only a name, pinned apart in `experimental.rs`'s module doc and by a new ordering assert (`Experimental (1)` left of `EXPERIMENTAL (10)` in the tab bar). Renderer untouched — the M252 golden pin re-verified byte-exact on the new binary: 718,170 B / FNV-1a-64 `344285b9cb07d87a` / 4,049 faces at 1600×1600 `--mode pattern` (`cmp`-identical to the pre-move capture). Census/guard sweep: `registry_groups_are_complete_and_canonically_ordered` per-tab vec; `readme_matches_registry` alias array gains `"Experimental"` (the zip with `browse_tabs` is length-checked) + README per-tab prose (Quasiperiodic 24 → 23 with the card off its member list, new `**Experimental** (1)` entry, "twelve tabs"); `census_surface_docs_match_registry` word-form anchors re-derived for the tab count only — README "twelve tabs", INDEX "twelve-tab gallery taxonomy", TAXONOMY live claim moved to "twelve since 2026-11-29" so the pin re-anchors from `" since 2026-11-24"` to `" since 2026-11-29"` (the ten-tabs and eleven-since-2026-11-24 steps stay as frozen history in the same sentence); every FAMILY-count claim deliberately unchanged at eleven (README "The eleven families" / "built-ins in eleven families", INDEX "eleven families with doc links", DESIGN "eleven family features", README/INDEX family tables, the eleven register slices). Docs: TAXONOMY gains a `Experimental staging tab (M254)` bullet + the 12-tab per-tab list; USAGE's browse sections say twelve and state the category-vs-pane distinction; `docs/families/islamic.md`'s M35 status line keeps "37 tilings" and DROPS its stale "227 tests" tally (per-arc test counts are not guard-checked; re-deriving one would invent a number that no census owns — the orchestrator-flagged defect closed by deletion, not by a guess). Code pins: tess-tui `registry_tabs_classify_every_tiling_once` (12 tabs, new vec), NEW `rosette_transform_penrose_classifies_experimental_exactly_once` (the card's own `Tiling::category()` reports `Experimental`; `ALL` carries the variant in exactly one slot — index 11, appended after `Nonperiodic`; exactly one browse tab claims the card, no secondaries; the Islamic family claim survives), NEW `experimental_tab_houses_the_rehomed_rosette_card` (the Experimental tab is exactly `[rosette-transform-penrose]`; the Quasiperiodic tab no longer lists it and drops 24 → 23), NEW `tab_bar_covers_the_twelve_registry_tabs_then_the_pane` (twelve pills painted in `ALL` order each with its live card count, `tab_rects` 12 + 1, and the marked pane trailing at position `tabs.len()`), tab-bar test renamed `tab_bar_shows_all_categories_with_counts` and widened 200 → 240 (each pill is ` {label} ({count}) `, so the twelve registry tabs run 219 columns and the row reaches 238 with the EXPERIMENTAL pane; the M254 pill spans columns 202-219, entirely outside the old 200 — which already clipped the pane at the base row's 220 — and `Experimental (1)` is now asserted), `search_tab_bar_shows_match_counts` widened 200 → 240 for the same reason, the Quasiperiodic fold-order list drops the card, the Tab/BackTab wrap walk steps 9 → 10 → 11 → pane → 0 both ways, and the pane pins now read "12 tabs"; tess-gui comments name the new off-tab home. Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 with 0 warnings; `cargo test --workspace` 2630/0 (tess-core 188, tess-tilings lib 2110, tess-tilings integration targets 97 unchanged, tess-tui bin 160 (+3 new), tess-gui 75). Full report: .scratch/rosette-relocation/REPORT.md.
- 2026-11-30 — **M255: theta-search continuous refinement + additive D_cell breadth (golden-section, 18 refined rows all width-floor; contact axis grid-locked REFUSED; schema v2 additive with D_cell structurally degenerate; v1 270-row document byte-identical; suite 2630 to 2637).** Landing of the 22h(b) items 1+2 (worker tier, theta-search-ext worktree, base b4decd6 = M252; rebased over M254/M254a by the orchestrator — auto-merge clean, 2 files +1500/−224, this CHANGELOG entry folded at pick). `theta_search.rs` gains golden-section refinement per refined row: one deterministic sweep per coordinate, fixed order (two-point θ_e → δ_frac; motif-θ index order; contact single δ), angle brackets parent ± 5.0°, delta_frac ± 0.1 absolute, terminate at 40 evaluations or bracket width < 1e-3 — termination census: **all 38 sweeps (30 angle + 8 δ_frac) across 18 refined rows terminate on the WIDTH FLOOR, cap never hit** (22 evaluations / 6.610696e-4° final width for 10° angle brackets; 14 / 6.211240e-4 for frac brackets; 772 total evaluations). Refined rows appear ONLY in the new `theta-search-leaderboard/v2` emission (`leaderboard_json_v2`/`_with`, byte-deterministic, two-run gate) as a trailing `refined_rows` array — rank 0, never joined into the 270-row grid ranking, each carrying provenance (parent grid-row, bracket, iteration count, final width, cap-hit flag); the v1 emission and its 270-row document are byte-identical to the M252-era bank (hard gate `v1_document_length_and_byte_identity_gate`). **The contact axis is grid-locked — pinned negative:** both contact parents refine to REFUSED points (square 45° → 43.819660112501055°, truncated-square 90° → 88.81966011250105°); every off-grid δ fails the fill precondition (2-valent end-cap inside the region), objective +∞ over the whole bracket — no off-grid contact δ escapes the closure constraint on these substrates (`contact_refinement_is_all_refused`). All 16 cell-axis refined rows score strictly below their grid parents. Item 2, additive per ruling: `D_cell := 1 − (Σ bounded-face areas)/(region area)` from the SAME fundamental-domain cell data v1 already scores; `score_v2 = 100·(1−B) + 1/(1+D_cell)` (BALANCE_WEIGHT 100 identical to v1); **structurally degenerate finding prominent:** the hankin engines partition the fundamental domain EXACTLY (engine assert < 1e-9, pipeline gate ≤ 1e-6), so D_cell ≈ 0 (≤ ~3e-16) for every scored row and score_v2 = score + 1 (hand-checked row: classic two-point square θ_e=45° δ_frac=0.5 — region 1.0, 7 cells, max_area_error 0, D_cell = 0 exactly, score_v2 = 43.108693158655505); refused rows sink (empty partition → D_cell = 1.0, score_v2 = null); the breadth term goes live the first time a substrate family does not partition exactly — the D_cell-ascending tie-break is locked by a synthetic-tuple test independent of the degeneracy. Tests: +7 (worker base 2618 → 2625; this tip 2630 → 2637; tess-tilings lib 2110 → 2117) incl. the v1 byte-identity gate, v2 two-run byte-identity, termination/cap census, contact-refusal pin, D_cell degeneracy + tie-break lock. Residual (flagged, repair queued as θ-CLI part 2): **no CLI subcommand emits `theta-search-leaderboard/v2`** — the schema surface is library-side (`leaderboard_json_v2_with`); the banked document (137,591 B / sha256 dedebfc60452b6…) is regenerated via test-side probe only. PROPOSED.md 24e section carries the additive note. Suite 2630 → 2637; registry census UNCHANGED (built-ins 247, memberships 342, per-tab vec, flags 30). Full report: .scratch/theta-search-ext/REPORT.md.
- 2026-11-30 — **M256: gui experimental pane — the posting surface for original patterns (ENTRIES → tess-core shared table + origin field; registry UNCHANGED — built-ins 247, memberships 342, per-tab [11, 20, 112, 17, 15, 81, 30, 8, 23, 6, 18, 1], flags 30, `TilingCategory::ALL.len()` 12; suite 2637 → 2648).** Strong-tier landing from the `gui-pane` worktree (base `6605a89` = M254; rebased over M255/M255a by the orchestrator — CHANGELOG tail conflict resolved: this entry joins after M255 theta and the pane branch's stale pre-M254a M254 wording was discarded in favor of the landed amended wording; 7 files, +1258/−312, this CHANGELOG entry folded into the same commit; proposed commit subject is non-M, the orchestrator assigns the number). The pane becomes the cross-front-end posting surface for pillar-3 original patterns (charter 2026-11-30: a composition built USING existing machinery qualifies; plain single-knob re-parameterizations do not): the entry table MOVES to zero-dep `tess-core/src/experimental.rs` — `EXPERIMENTAL_STATUS`; `ExpEntry` GAINING `pub origin: &'static str` (one honest line: the creative contribution vs inherited machinery); `ENTRIES` = the 4 RULED composition entries in order (`exp-hc-weave-star26`, `exp-hc-weave-plain26`, `exp-hc-ang75-star26`, `exp-hc-ang75-plain26` — ENTRY-RECLASS class (b): two-weave compositions over the honeycomb medallion-weave base, the plain:26 pair being the star-vs-plain selection over it as the creative act, the ang75 pair the weave-over-angle composition at δ=75); the 6 class-(a) seeds DROPPED (`exp-sc-bands-45/75`, `exp-hc-ang60/75`, `exp-w85-interlace-60`, `exp-square-interlace-45` — plain re-parameterizations, configs stay documented in the `.scratch/` reports, no in-repo ceremony — ODM-5 ruled); `entries()`/`command_line()`/`export_args()` + NEW `empty_state_line()` (honest empty-table contract, ODM-3 copy verbatim in both UIs); the module doc carries the pane-vs-registry-category charter (M254's `TilingCategory::Experimental` tab homes unproven CARDS; the pane homes unproven original POSTINGS; they share only a name — pinned apart) and the originality test. tess-core +5 tests (entry_count_and_ids re-pinned to the 4 ordered ids — the pane's OWN count assert, still deliberately separate from the built-ins census; provenance/status/note + export_args shape now ride a local SAMPLE const, never a live row — trap 2; schema end-to-end; empty_state_line honesty). tess-tui `experimental.rs` → a ~30-line re-export shim keeping `every_entry_tiling_is_registered` (registry access needs tess-tilings; zero-dep tess-core cannot — no dev-dep cycle, trap 3) + NEW `reexport_matches_tess_core` (cross-crate BEHAVIORAL equality — the const may duplicate per crate, never `ptr::eq`, trap 11); app_ui.rs MINIMAL: the empty-state branch (BEFORE the scroll clamp) now DRAWS `empty_state_line()` instead of returning blank — truth correction: base `render_exp_pane` already early-returned on an empty table, so the §9.1 panic was not live at base; the branch upgrades the blank to the honest contract line and the guards keep the reachable-0 posture load-bearing — the detail card gains the `origin:` line, and the five pane tests re-pin N-general (labels, ids and walk indices derived from `entries()`, tab-bar label via `format!("EXPERIMENTAL ({})", entries().len())` — posting micro-landings never touch them again); bin 160 → 158 (−4 tests moved out with the table, +2 shim pins). tess-gui port per the brief's §6 (the TUI pseudo-tab mirrored; NOT a 13th `tabs` entry, never in `tab_selected`'s indexing domain): `exp_tab`/`exp_cursor`/`exp_render` on `GuiApp` (init'd in `new()` + the hand-rolled `fresh_gui_with()`, trap 4); a trailing yellow `EXPERIMENTAL (N)` band pill, N = `entries().len()` ALWAYS and never search-scoped (trap 5), coexisting with the registry's own `Experimental (1)` pill (ODM-4, pinned side by side); `draw_browse` dispatches to `draw_experimental_pane` — single-column `▶ [EXP] <id> — <title>` list + detail card (lazy preview, title/id/status/base tiling, monospace export command ODM-2, provenance, origin, note, the SVG-export-only caption; empty state = the contract line, detail suppressed); the preview rasterizes through the SHARED lazy path, factored out of `card_texture` as `preview_texture(id, w, h)` with the exact pixel size IN the cache key, so the pane's own 480×360 raster never re-keys a card-grid texture and the grid never rasterizes a pane entry (trap 8, pinned); keys behind the same `!ctx.wants_keyboard_input()` guard: arrows/`hjkl` cursor wrap (0-safe), Enter/Space open the cursor entry into the FULL Render surface (select_id_synced + `exp_render` + params — the user's evaluation surface, no new zoom machinery, ruling 4), `/` leaves the pane and focuses the search field with the paired-`/` Text dropped, digits ignored; ODM-1 ADOPTED — `Tab`/`Shift+Tab` walk the band domain (registry tabs + trailing pane position, wrapping both ways — the TUI `switch_tab` parity; egui 0.29 has NO BackTab key, Shift+Tab arrives as Tab+shift, verified in egui's event model) with a `release_tab_focus` companion keeping Tab band-navigation instead of egui's focus chain, and pane exits force `restore_tab` via a new restoration half factored from `select_tab` (the same-index early-return would strand a pane-moved selection in another tab's domain); `walk_render` branches to the ENTRY list while `exp_render` is Some (0-safe, touching NO registry tab memory — pinned); Esc and `← back` clear `exp_render` and HOLD `exp_tab` when the render was pane-opened, while a registry-opened render never lands in the pane (pinned both ways); a yellow `[EXPERIMENTAL <id>]` marker rides the render bar beside the tiling name. tess-gui +8 headless tests (75 → 83) covering §8.3 items 1–8: band coexistence + search-independence + pill-click open + registry-pill exit with memory restore; list/detail full surface + own-size cache key + digits-ignored; cursor wrap + Enter→Render + marker + entry-list walk + Esc pairing; `/` bridge + focus; Tab/BackTab full-domain wrap; walk-never-touches-tab_selected; the GUI-side registry-resolution copy. NAMED RESIDUAL (never papered over): with the ruled N=4 boot state, the EMPTY-state render branch and the 0-entry key guards have no live-path test in either UI (the const table cannot be injected) — coverage is the tess-core `empty_state_line()` contract test + guards mirroring the proven TUI pattern (`n == 0` return, `get(i) else return`) + code review; live empty coverage returns whenever a ruled drop empties the table. Docs: USAGE.md pane prose in BOTH the TUI/CLI and GUI sections (the M253 doc debt; the registry-tab paragraph's category-vs-pane sentence stays as M254 wrote it — the GUI half is now documented by the pane bullet). Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 with 0 warnings; `cargo test --workspace` 2648/0 (tess-core 193, tess-tilings lib 2117 + integration targets 97 unchanged, tess-tui bin 158, tess-gui 83); every §10 census assert green at its at-base value. Follow-up: postings batch 1 is a SEPARATE micro-landing (+3 entries with manifest pins per ODM-6 Model B — the golden/determinism duty binds there, not here). Full report: .scratch/gui-pane/REPORT.md.
- 2026-11-29 — **M257: dual-overlay isohedral coverage — centroid dual for the 81 ih cards (frontier landing folded from the dual-overlay-ih worktree, branch base 912af32 = M253a, M-number assigned at pick; REBASED over M254/M254a/M255/M255a/M256 by the orchestrator at pick (tess-tilings lib.rs census mega-line conflict resolved chronologically — M254's segment and a NEW M257 segment both kept; CHANGELOG tail conflict resolved — this entry joins after M256; two pick slips — a stray rebase-marker suffix line and a silently-failed suite re-base — caught and repaired post-push as this M257a amendment) — at the landing tip the registry is UNCHANGED (built-ins 247, memberships 342, per-tab [11,20,112,17,15,81,30,8,23,6,18,1] — 12 tabs); at the frontier's base the registry is unchanged — built-ins 247, memberships 342, per-tab [11,20,112,17,15,81,30,8,24,6,18], survival 123, secondaries 95, mode count 11, flags 30 unchanged; suite 2627 → 2631 at the base lineage, 2,648 → 2,652 at the landing tip, +4 tests named below).** `--dual-overlay` extends from the 31 LatticeTiling duals to ALL 81 isohedral cards (design `.scratch/dual-overlay-design/DESIGN-DUAL-IH.md`, review `.scratch/dual-overlay-review/` — APPROVE-WITH-CHANGES, 6 annotations folded). **Mechanics (kuniform/dual.rs):** new `DualPrimal` lookup enum — `Lattice(LatticeTiling)` (the 31 existing cards, `dual_cells` path untouched → their renders byte-identical) or `#[cfg(feature="isohedral")] Isohedral(&'static IhTiling)` (registered instances via the isohedral family's own table — registration and lookup share one source of truth); `dual(primal, params)` grows a params parameter (the lattice arm ignores it, the ih arm needs it); the ih arm builds the dual per call from the review spike (`.scratch/dual-overlay-review/raw/spike_dual_ih.py` + `ihengine.py`, mirrored verbatim as module-private helpers): per-aspect `tile_transform(0,0)` → `tile_polygon` f64 → area-centroid anchor; per-corner exact Q(√3) through the aspect transforms; contributions keyed on the same 1e6 translation grid as the lattice duals (orbit = first-insert representative over (a,k) lexicographic, BTreeMap face order); guards (<3 contributions / non-simple face / non-positive shoelace → named `None`); faces CCW-sorted around each orbit representative; result wrapped in a synthetic `LatticeTiling` (category Laves, id "dual") so the existing two-group overlay render, lattice generation and similarity-view machinery are reused untouched — zero changes outside `families/isohedral.rs` (the `TILINGS` const 81-pack + `TILING_TABLE` static view + `instance_by_id` hoisted out of `register()`), `families/kuniform/dual.rs`, and the TUI overlay surface in `main.rs` (lookup + params threading + the three reworded surfaces: doc comment, refusal string — now naming the 31 LatticeTiling + 81 isohedral surface — and help block). **Refusal surface:** 165 flag-eligible cards → 112 accept (31 lattice + 81 isohedral) + 53 refuse; `chair` stays the named refusal example (exit 1, no partial SVG). **Gates (all programmatic):** B — new test `isohedral_duals_cover_all_81_cards_at_default_params`: 81/81 build at default shape params, per-card orbit-size census pinned `IH_DUAL_ORBIT_CENSUS` (measured oracle `dual_census.tsv`, sizes 3..12), area identity |dual-area − primal-area|/primal < 1e-12 relative (measured worst 2.56e-16), every face simple + CCW, per-aspect corner-orbit-size sequence dihedral-matches the classification's declared face configs; C — the three pilot exports at the pinned view (400×400px, world 20×20, scale 1.0, rotation 0.0 — counts valid ONLY there; any other view changes the aabb-culled counts by design): ih1 (367 primal, 724 dual), ih27 (676, 937), ih77 (1560, 743) — all three re-verified 3/3 at exactly that region by the extended group-census test AND on the CLI binary (ih1 also byte-pinned: 387,105 B / FNV-1a-64 `4920093126393626606`; ih27: 563,466 B / `5005439763688169238`; ih77: 394,183 B / `1889560901207919780`; on-state goldens `dual_overlay_on_state_goldens_ih1_ih27` pin bytes+FNV+argv, determinism triple-render byte-identical); D — sync tests: the renamed lookup test `dual_primal_for_covers_the_dualizable_card_set` (31 lattice + 81 derived from the family table + disjoint 112 + None surface incl. `chair` and the 10 unshipped ih numbers as drift guards) and new `dual_primal_for_stays_in_sync_with_the_registry` (registry iteration: exactly 31 Lattice + exactly 81 Isohedral resolutions, no other card resolves, every registered ih card MUST resolve; sampled ih cards still section "isohedral variants" in the Laves tab via the tess-core section key — classification untouched); E — off-state byte-identity: full-registry sweep (247 renders + 1 identical refusal) base-vs-branch `cmp`-clean, the 31 lattice dual goldens `--dual-overlay` sweep byte-identical, chair refusal verbatim. **Named deviations:** the spike's four geometry helpers (`area_centroid`/`shoelace_area2`/`seg_int`→`cross`/`is_simple`) live as module-private fns in dual.rs (tess-core is off-limits per the design and has no area_centroid); `#[allow(private_interfaces)]` on `DualPrimal` (the enum crosses the crate boundary as an opaque handle — pub `IhTiling` chain rejected as wider API); static promotion of `&TILINGS` succeeded so the brief's const→static 81-file fallback was NOT needed. **Tests +4** (tess-tilings lib 2110 → 2112: Gate B + registry sync; tess-tui bin 157 → 159: chair refusal + ih goldens; renames only otherwise: the ih27 refusal test flipped to the positive `dual_overlay_export_is_coercion_free_for_ih27_pgg_pentagon`, the lookup test renamed off its "31" wording). USAGE.md :40 `--dual-overlay` row reworded; tess-gui gains NO dual surface (verified absent). The design cite `app_ui.rs:1672` (test comment mentioning the ih refusal) is GONE at the base — no such comment exists anywhere in app_ui.rs at 912af32, so that file is untouched (brief-sanctioned drop, recorded in the report). Full report: `.scratch/dual-overlay-impl/REPORT.md`.
- 2026-11-30 — **M258: postings batch 1: experimental pane +3 class-(b) composition entries (pane 4→7, registry UNCHANGED — +0).** Posting micro-landing from the pane-batch1 worktree (detached @ 4ef48af = M256; rebased over M256a/M257/M257a by the orchestrator — CHANGELOG tail conflict resolved, this entry joins after M257; the pane branch's stale pre-M256a M256 copy and its stray marker-suffix line discarded in favor of the landed fixed wording): the three ruled class-(b) composition entries from `.scratch/gui-pane/BATCH1-DRAFT.md` appended to the tess-core `ENTRIES` table in paste order (penrose → triples → construction-family): `exp-penrose-motif22e-orbits` (penrose, 17,884,294 B / FNV `3b1052495e307cea` — the one clean composed render; 3/3 cited determinism, gate collapse CLEAN δ=55/65), `exp-armchair-mw-insets-orbits` (armchair triple, 689,993 B / FNV `91851cfbf6acfef2` — 6/6 TRIPLE-NEW; third pair unmeasured on armchair, honestly weakly-pinned), `exp-hc-constr-triple` (honeycomb triple, 2,022,483 B / FNV `39df0b4d6f339b54` — TRIPLE-NEW, additive layering in-memory, gate PASS, δ-invariant, byte-identical across 45c0bce/0ac7a7c; not a rulebook-measured pair). `entry_count_and_ids` re-pinned 4→7 (ordered 7-id list, paste order); two hardcoded-4 pane tests re-pinned by verification (`experimental_tab_listing_pins_the_curated_surface` ids.len 7 + last-id `exp-hc-constr-triple`; `experimental_tab_bar_shows_the_marked_tab` "EXPERIMENTAL (7)" ×2) — the count assert is not the only 4-literal. Pinned at the worktree base: all 3 renders byte-identical ×2 and FNV-matching the manifest rows (`.scratch/exp-tabmanifest/manifest.tsv`). No registry movement — built-ins 247, memberships 342, per-tab [11, 20, 112, 17, 15, 81, 30, 8, 23, 6, 18, 1], flags 30 unchanged; no new cards/categories; `every_entry_tiling_is_registered` stays vacuous-green (3 rows ride existing registered tilings). Gallery reference renders in `.scratch/experimental-tab/gallery/` (not byte-pins; ruled pins live in manifest.tsv). Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; `cargo test --workspace` 2648/0 at the worktree base (tess-core 193, tess-tilings lib 2117 + integration targets unchanged, tess-gui 83, tess-tui bin 158 — suite 2648 → 2648 at the base; 2,652/0 re-measured at the pick tip after the M257 rebase; no new tests, count-assert re-pin only). Full report: .scratch/pane-batch1/REPORT.md.
- 2026-11-30 — **M259: {9,12} strange-star pair label — comment/doc-only (registry unchanged; built-ins 247, memberships 342, survival 123, mode count 11, flags 30; suite 2,637 unchanged at the worktree base, 2,652 unchanged at the pick tip after the M256/M257/M258 rebases).** The [6,3] Najm pair (`najm-63-2e-0-3e-ac` + `najm-63-motifs`) is relabeled as the {9,12} strange-star instance (Kaplan diss. §3.11.4), scoped to the pair: dodecagon (m_A = 2 → n_A = 12) carries the 12-pointed rosette (`Motif::Rosette{n:12}`), each enneagon (m_C = 3 → n_C = 9) carries the 9-pointed star (`Motif::Star{n:9}`); bare substrate alone remains Fig. 3.21's template, not a {9,12} instance. Module docstrings + two docs pages + this entry; no code semantics, no render movement, no census movement. Full report: .scratch/label-912/REPORT.md.
- 2026-11-30 — **M260: (16,5) hexadecagon monster rung — the K₁₆ {16/4} star record closes the §22e (16,c) band with a norm-obstruction proof (worker landing folded from the n16-165 worktree, base 7d1897b = M254a; rebased over M255/M255a/M256/M257/M257a/M258/M259 by the orchestrator — clean, no conflicts; this CHANGELOG entry added at pick per the owed-entry duty).** `Monster164` ("hexadecagon {16/4} monster star (24c)", FIELD = K₁₆, SYM = 16): ρ = s22() reused (zero new machinery), exact-midpoint window (tan(π/16), b²−b−1) adjacent to (16,3)'s, e_ab [6..10], crossings (5,3)/(11,13) at t = s = ½, cos² = ½ (45°) with the b²/4 = cos²22.5° spike artifact pinned against conflation; 3 new tests (schema battery, 4 window probes, the extended M163 cross-check m163_star_matches::<Monster164>); medallion catalog 16 → 17 placements (+ ("(16,5)", 16, 5, 4)), all_sixteen_* → all_seventeen_* renames (count-neutral), kq16 finiteness loop extended. THE PROOF (module docs): (16,2)/(16,4)/(16,6) have ρ²-bases whose Q(√2)-norms give p² − 2q² = 2 (not a Q-square) → ρ ∉ K₁₆ provably — band c ∈ [2,6] fully resolved: (16,3) + (16,5) land, the rest provably out; stated in PROPOSED.md row 22 + the fields-layer enabler note + the ROADMAP 22e block (other 22e residuals intact). NO registry movement (Medallion-layer: built-ins 247, memberships 342, per-tab, flags 30 all unchanged — the Tiling census never sees monsters; the only census literal touched is the stale mod.rs:278 doc line 246/341 → 247/342, named deviation D1); no render surface (render determinism N/A — verified no monster render pins exist). Suite 2,630 → 2,633 at the worktree base (+3, all tess-tilings lib); 2,652 → 2,655 re-measured at the pick tip. Full report: .scratch/n16-165/REPORT.md.
- 2026-11-30 — **M261: postings batch 2: experimental pane +10 class-(b) composition entries (pane 7→17, registry UNCHANGED — +0).** Posting micro-landing from the pane-batch2 worktree (detached @ f77f1e0 = M260) — same commit shape as the batch-1 posting (non-M subject, M-number assigned at pick): the ten class-(b) batch-2 rows from `.scratch/gui-pane/BATCH2-ROSTER.md` appended to the tess-core `ENTRIES` table in pane-group paste order (triples → construction-ssets → construction-family → bands-composition): `exp-hc-iwp-triple` (iwp triple, 12,853,996 B / FNV `324dc3722bbbf189` — gate CLEAN, collapse dev 0.0%/−23.6%), `exp-hc-iws-triple` (star:26 sibling, 9,547,120 B / FNV `3ae4c6a0488c1c05` — gate CLEAN, dev 0.0%/+8.5%), `exp-hat-hl-outline-orbits` (hat triple, 51,549 B / FNV `baebcb1c1eb2b6f5` — gate SKIP, the only triple with the third pair measured on card; det not at source), `exp-ih1-so-marks-orbits` (ih1-p1-hexagon triple, 1,300,471 B / FNV `e39ee985e91ed35e` — gate SKIP; det not at source), `exp-hc-ssets-max6` (construction-lines maximal size-6 anchor, 706,017 B / FNV `c0e4bc31da2c4d5f` — gate PASS δ-free, 1/1 det), `exp-hc-ssets-15-75-135` (dense 15° family, 516,871 B / FNV `3c8075555c954ba1` — gate PASS; det not at source), `exp-hc-ssets-0-15-60-75-120` (size-5 in-arrangement, 367,977 B / FNV `9accd271921f9dd5` — gate PASS; det not at source; byte-identical to the {0,15,30,60,75,120} sibling — off-arrangement class 2 carries zero geometry, consumed as a group), `exp-hc-construction-orbits` (construction-lines × vertex-orbits pair, 1,576,127 B / FNV `245ad66738061f84` — gate PASS 0.0%, δ-invariant C3-delta75), `exp-hc-construction-sym-overlay` (construction-lines × symmetry-overlay pair, 1,820,952 B / FNV `b375b7e11520df21` — gate PASS 0.0%; NOT δ-invariance-proven — carries the caveat verbatim), `exp-hc-bands-default` (construction-lines × strapwork-bands, the only bands class on honeycomb, 452,232 B / FNV `30cfcb0ce716b1b6` — gate NOT RUN; 1200×1200 canvas). `entry_count_and_ids` re-pinned 7→17 (ordered 17-id list, paste order); two hardcoded-7 pane tests re-pinned by verification (`experimental_tab_listing_pins_the_curated_surface` ids.len 17 + last-id `exp-hc-bands-default`; `experimental_tab_bar_shows_the_marked_tab` "EXPERIMENTAL (17)" ×2) — the count assert is not the only 7-literal. All 10 rows re-pinned fresh at the worktree binary (f77f1e0): r1/r2 byte-identical, bytes + FNV-1a-64 exact against `.scratch/gui-pane/BATCH2-PINS.md` (10/10 MATCH, 0 divergences). No registry movement — built-ins 247, memberships 342, per-tab [11, 20, 112, 17, 15, 81, 30, 8, 23, 6, 18, 1], flags 30 unchanged; no new cards/categories; `every_entry_tiling_is_registered` stays vacuous-green (10 rows ride existing registered tilings). Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; `cargo test --workspace` 2,655/0 (count re-pins only — no new tests, no render movement). Full report: .scratch/gui-pane/BATCH2-REPORT.md.
- 2026-11-30 — **M262: {8,12} strange star najm-44-2e-0-3e-ac — Najm template ([4,4]; 2e, 0, 3e; AC) (worker landing folded from the strange-stars-812 worktree, branch base 2900154 = M257; rebased over M258/M259/M260/M260b/M261 at pick — CHANGELOG-tail and pane-count-comment conflicts resolved (main's fixed M256a/M257a entries kept, both pick-era stray lines dropped, pane 17 kept, memberships 343 taken); M-number assigned at pick).** New `najm_44_2e_0_3e_ac()` in `families/islamic/najm.rs` (third Najm substrate): case-3 AC on |AC| = 1 with m_A = 2e (octagons r_A = x/sqrt(2-sqrt(2)) at the 2Z^2 corners) and m_C = 3e (dodecagons r_C = x(sqrt(6)+sqrt(2))/2 at the half-lattice points), x = 2/(3+sqrt(2)+sqrt(3)) = (5sqrt(2)+4sqrt(3)-6-3sqrt(6))/2 = 0.32540090689572506176...; the m_B = 0 hole is a hand-pinned concave equilateral hexagon filler (all six edges = x; angles 75deg x4 + 210deg x2, signed-area-reversed to CCW; |area| = 0.15161268642060287793...), one per 2-fold edge midpoint, rot90 image = second; the 4-pointed-star first candidate was refuted by the SPIKE-812 patch battery (196 tiles, 0 triple-shared edges, 40000-point exact coverage). p4m / Square lattice |det| = 2; area census 2*sqrt(2)*r_A^2 + 3*r_C^2 + 2*A_hex = 2; vertex figures 135.75.150 x8 (degree 3) + 210.150 x4 (degree 2) per cell; six tests in `najm_tests` (radii vs 60-digit spike pins at 1e-14 incl. exact identities, tile shapes/census/closure vs emitted cells, p4m rot90 witnesses, covers/rotated-scaled/deterministic). Census: built-ins 247 to 248, memberships 342 to 343, per-tab [11,20,112,17,15,81,30->31,8,23,6,18,1], ISLAMIC_IDS 37 to 38, NEVER_CLEAN 33 to 34 (odd), suite 2,652 to 2,658 at the landing base, 2,655 to 2,661 re-measured at the pick tip. Docs: new docs/tilings/najm-44-2e-0-3e-ac.md, islamic family doc (heading/catalog row/arc 56 bullet/Verification/per-tiling link), INDEX, aperiodic, TAXONOMY, README census lines, plus guard-forced code pins (family_tag_survival_census, app_ui, tess-gui card sweep, experimental module doc); {9,12} label is the separate ODM-2 micro-landing and is NOT in this commit.
- 2026-11-30 — **M263: θ-freedom export CLI + `theta` v2 leaderboard subcommand — three export flags (flags 30 → 33) and the CLI surface for the θ-search v2 document (registry UNCHANGED — built-ins 247, memberships 342, per-tab unchanged; suite 2,655 → 2,666 at the landing base (f77f1e0 = M260), 2,661 → 2,672 re-measured at the pick tip, +11; rebased over M260b/M261/M262 at pick — M-number renumbered from the provisional M261 (postings batch-2 took M261 first)).** Part 1 — the three freedom flags the θ-search v2 leaderboard ranks, on the export command, via two new tess-tilings wrappers (`theta_search::two_point_cells`, `theta_search::motif_offset_cells` — zero visibility edits elsewhere, the rebuild-cells branch swaps `rt.cells` before `generate`): `--two-point-theta <deg>` (θ_e contact-angle freedom, `hankin-square-two-point`/`hankin-hex-two-point`), `--two-point-delta <frac>` (split-δ as a fraction of the carrier's class-0 edge), `--motif-offset <comma-sep per-class offsets>` (per-class motif-angle offsets in degrees, `hankin-4-8-8-motifs` 2 classes / `hankin-3-12-12` 3 classes, motif-path engine over the canonical Kaplan reading — the registered single-point bake is never rewritten). Parse-time finite/range validation with indexed errors, parse-time conflict cluster (`--two-point-theta`/`--two-point-delta` × `--deform` naming the pair; `--motif-offset` × `--deform`/`--medallion-weave`/`--motif`/`--interstitial-weave` naming both flags), render-time named carrier/class-count refusals, `--param` refusal hint appended, absent-pair defaulting ruling (absent member defaults to the registered classic θ_e = 45° / δ = 0.5, pinned byte-invisible). Part 2 — `tess-tui theta` (modeled on `explore`; optional `--out PATH`, stdout default) runs the whole underdetermined-θ search in one deterministic pass and emits the v2 leaderboard through the landed caller-computed path (`run_search` → `run_refinement` → `leaderboard_json_v2_with`, the banked probe call order). GATES: A1 classic-agreement — rebuilt-at-classic renders byte-identical to the bare exports on ALL FOUR carriers (the brief's two anticipated divergences were FALSIFIED by measurement: hex's ≤ 1e-15 cell delta — class-0 edge 1.0 only to 1 ulp vs the baked absolute δ = 0.5 — vanishes at 4-decimal SVG rendering; 3-12-12 at offset 0 is ONE partition, two engine encodings — 21 = 21 cells, 0 seed diffs, 26 vertex coordinates ≤ 2 ulp apart, max 4.45e-16 — the documented "identity trap" re-derived as the documented ENGINE SPLIT, routing rule intact, module doc + USAGE note rewritten to the measured truth); A2 two-run byte-determinism, 7 cases at ≥ 2 values per flag; A3 absent-flags byte-identity (all pre-existing off-state pins untouched and green); B1 `theta` two-run byte-identity (library + subcommand paths); B2 CLI emission **byte-identical to the banked v2 artifact** — measured sha256 `dedebfc60452b6c1d1d617c0622507f9891c7375c22c07b17f235b327b274217`, 137,591 B, 18 refined rows (in-suite surrogate pins FNV `0x1a807fe9b7013ece` + length + rows + schema/key order); C suite 2,655 → 2,666 (+11: tess-tilings lib +1 wrapper test, tess-tui bin +10); D `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; E purely additive (4 code/doc files + CHANGELOG, zero removals), no tess-core, no census movement beyond the export-flag pin 30 → 33 (`usage_export_flag_set_matches_code` expected[] + rows[] + the doc-anchor arrays extended; the pin carries no numeric literal). Named deviations: the two A1 retargets above (byte-arms flipped from anticipated divergence to measured identity; the two 3-12-12 FNV pins collapsed into one `T312_CLASSIC_FNV`), the absent-pair defaulting ruling, the two-point engine-infeasible refusal path constructed (catch_unwind → named Err) with no specific infeasible point pinned (none found on the allowed range), FNV pins machine-measured via the CLI route (same `export()` the tests call), M-number assigned at pick (M263). Full report: .scratch/theta-cli/REPORT.md.
- 2026-11-30 — **M264: postings batch 3: experimental pane +3 class-(b) composition entries (pane 17→20, registry UNCHANGED — +0).** Posting micro-landing from the pane-batch3 worktree (detached @ f51d264 = M262; rebased over M263 at pick — M-number assigned at pick) — same commit shape as the batch-1/batch-2 postings (non-M subject, M-number assigned at pick): the three ruled class-(b) batch-3 rows from `.scratch/gui-pane/BATCH3-RECON.md` appended to the tess-core `ENTRIES` table in pane-group paste order — all three ride the bands-composition group (appended after batch-2 `exp-hc-bands-default`): `exp-hc-bands-max6` (row 13, maximal size-6 S-set {0,45,75,105,120,165}, 66,767,232 B / FNV `4f891dc8403f57ae` (5731144746714224558) — HEAVY: 66.8 MB / 588,351 paths / ~55–102 s wall at the worktree binary, r1/r2 byte-identical; recon at the 91c1e39 binary measured 56.55/59.62 s — gate NOT RUN; 1200×1200 canvas, not the 1200×800 convention), `exp-hc-bands-s3` (row 14, dense size-3 S-set {15,75,135}, 32,612,555 B / FNV `a30c4406e81a0f19` (11748840324357295897) — HEAVY: 32.6 MB / 287,367 paths / ~24–25 s wall at the worktree binary, r1/r2 byte-identical; recon at the 91c1e39 binary measured 27.14/27.25 s — gate NOT RUN; 1200×1200 canvas, not the 1200×800 convention), `exp-hc-bands-palette-invert` (row 15, palette-invert repaint mode, 453,617 B / FNV `085d0901983bf331` (602647827591197489), 0.36/0.31 s wall, 3,999 paths / 2,692/1,307/1 faces / data-deco byte-equivalent to bands-default-S +1,385 B — ordering constraint (bands-default-S first) satisfied by table order: batch-2 `exp-hc-bands-default` sits above this row in the curated table; honest alternative reading (a) (repaint-only, weak creative content); gate NOT RUN; 1200×1200 canvas, not the 1200×800 convention). `entry_count_and_ids` re-pinned 17→20 (ordered 20-id list, paste order); two hardcoded-17 pane tests re-pinned by verification (`experimental_tab_listing_pins_the_curated_surface` ids.len 20 + last-id `exp-hc-bands-palette-invert`; `experimental_tab_bar_shows_the_marked_tab` "EXPERIMENTAL (20)" ×2) — the count assert is not the only 17-literal. All 3 rows re-pinned fresh at the worktree binary (f51d264): r1/r2 byte-identical, bytes + FNV-1a-64 exact vs the manifest rows + BATCH3-RECON.md (3/3 MATCH, 0 divergences). No registry movement — built-ins 248, memberships 343, per-tab [11, 20, 112, 17, 15, 81, 31, 8, 23, 6, 18, 1], survival 123, secondaries 95, mode count 11, flags 30 unchanged at the landing base f51d264 (33 at the pick, post-M263 — the commit subject's 'flags 33 unchanged' reads at-pick); no new cards/categories; `every_entry_tiling_is_registered` stays vacuous-green (3 rows ride existing registered tilings). Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; `cargo test --workspace` 2,661/0 (tess-core 196, tess-tilings lib 2128 + integration targets 94, tess-gui 83, tess-tui bin 160; doc-tests 0 — 2,661/0 measured at the worktree base f51d264, 2,672/0 re-measured at the pick tip; count re-pins only — no new tests, no render movement; row 6 (T5) HELD — collapse-only output is recorded data, not pane material; off-roster rows 11/16/17 CLOSED — reference anchor + seed-pair data, never entries). Full report: .scratch/gui-pane/BATCH3-REPORT.md.
- 2026-11-30 — **M265: postings batch 4: experimental pane +5 ih dual-overlay class-(b) composition entries (pane 20→25, registry UNCHANGED — +0).** Posting micro-landing from the pane-batch4 worktree (detached @ 185a8e0 = M264a; rebased over M264b at pick — M-number assigned at pick) — same commit shape as the batch-1/2/3 postings (non-M subject, M-number assigned at pick): the five ruled class-(b) batch-4 rows from `.scratch/gui-pane/BATCH4-IH-PINS.md` appended to the tess-core `ENTRIES` table in ruled order (ih1 → ih27 → ih77 → ih10 → ih45): `exp-ih1-dual-overlay` (ih1-p1-hexagon, 387,105 B / FNV `4447aea174887fee` (4920093126393626606) — r1/r2 byte-identical fresh at the worktree binary; cross-base parity vs the M257 test-pinned on-state golden, `dual_overlay_on_state_goldens_ih1_ih27` L6957, `.scratch/dual-overlay-impl/REPORT.md` §4 — MATCH; tile counts 367 primal + 724 dual (IH_PILOT_PINS (367, 724))), `exp-ih27-dual-overlay` (ih27-pgg-pentagon, 563,466 B / FNV `4576e4f1f33f9f16` (5005439763688169238) — r1/r2 byte-identical fresh; cross-base parity vs the M257 test-pinned on-state golden — MATCH; tile counts 676 primal + 937 dual (IH_PILOT_PINS (676, 937))), `exp-ih77-dual-overlay` (ih77-p6m-triangle, 394,183 B / FNV `1a3911a0d9f70ca4` (1889560901207919780) — r1/r2 byte-identical fresh; cross-base parity vs the M257 supplementary golden — REPORT-ONLY, NOT test-pinned (no byte-pin test; tile counts only in IH_PILOT_PINS (1560, 743)); gate NOT RUN; tile counts 1560 primal + 743 dual), `exp-ih10-dual-overlay` (ih10-p3-hexagon, 229,090 B / FNV `f38d496ccacc0267` (17549764054540354151) — r1/r2 byte-identical fresh; FRESH pins, first byte-pins for ih10 — no prior pin; tile counts 187 primal + 350 dual, stdout-verified; capability evidence 10/81, first-third hexagon band), `exp-ih45-dual-overlay` (ih45-cm-quadrilateral, 246,745 B / FNV `50b1bd8e3f2f1d84` (5814637012555079044) — r1/r2 byte-identical fresh; FRESH pins, first byte-pins for ih45 — no prior pin; tile counts 484 primal + 441 dual, stdout-verified; capability evidence 45/81, mid-range quadrilateral). All rows class (b): composed dual+primal overlay view of landed M257 `--dual-overlay` machinery (centroid dual; two-named-group contract `<g id="primal">` then `<g id="dual">`) over the published ih substrates — not a re-parameterization of any published tiling. All five SVGs carry the two-group contract in order (primal at byte offset 211; dual after it); every row rc-0, no stderr, no refusals. `entry_count_and_ids` re-pinned 20→25 (ordered 25-id list, ruled order); module doc "20 entries" → 25; two count-pinned pane tests re-pinned by verification (`experimental_tab_listing_pins_the_curated_surface` ids.len 25 + last-id `exp-ih45-dual-overlay`; `experimental_tab_bar_shows_the_marked_tab` "EXPERIMENTAL (25)" ×2) — the count assert is not the only 20-literal; no USAGE.md/gallery/registry movement. Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 with 0 warnings; `cargo test --workspace` 2,672/0 measured at the landing base 185a8e0, 2,672/0 re-measured at the pick tip (28 targets all green, count re-pins only — no new tests, no render movement; suite UNCHANGED at 2,672). Full report: .scratch/gui-pane/BATCH4-REPORT.md.
- 2026-11-30 — **M266: absolute-geometry L1 — the `abs/` substrate + sphere-33 card + `export --abs` route (strong-tier landing from the `abs-l1` worktree at base `4ef48af`; rebased over M263/M264a/M264b/M265 at pick — M-number assigned at pick; registry UNCHANGED BY THIS LANDING — built-ins 247, memberships 342 at the landing base, 248/343 at the pick tip, per-tab vec, `TilingCategory::ALL.len()` 12; flags 30 to 31 at the landing base — 34 at the pick tip (30 + M263's theta trio + this landing's --abs); suite 2648 to 2659 at the landing base (+11 = 8 abs in-lib + 2 oracle + 1 export route), 2,672 to 2,683 re-measured at the pick tip).** Phase L1 of DESIGN-ABSOLUTE-GEOMETRY.md (`.scratch/absolute-geometry/`): NEW zero-dep `tess-core/src/abs/` module (9 files, ~5.2k ln) — the `AbsGeom` trait exactly per design S1 (10 methods: `e`/`dist`/`geodesic`/`geodesic_from_tangent`/`tangent_at`/`angle`/`ray_meet`/`offset`/`poly_area`/`lift`; NO `origin_distance`), three model impls — `Euclid` (the engine's own straight-line arithmetic mirrored bit-for-bit), `Spherical` (stereographic frame, north-pole projection, division-form `proj3`) and `Hyperbolic` (Poincaré frame; trait impl + ORACLE test only, no card at L1) — `Model`/`Curve` currency, the D7 card registry (`abs_registry()`/`abs_registry_lookup`, a SEPARATE registry: abs cards never enter the built-in census, the wallpaper classification or either front-end tab) and `svg_abs::render_svg_abs` (S4: TRUE `A rx ry` arc commands only, zero polylines; L1 emits face fills + the 36-arc wire, the M/O join render path is L4). The sphere-33 card (`card_sphere33.rs`): the 24-chamber spherical [3,3] chamber tiling of the (2,3,3) reflection group from EXACT-INTEGER motion tables (sorted-key BFS over signed permutation matrices — deterministic, no float ordering), authored orientation (incenter at the frame origin), V−E+F = 14−36+24 = 2, valences 6×4 + 8×6, area currency Σ = 4π; the canonical element stream (207 lines / 204 elements / 252 arcs) is the render contract — the `AbsPlan` holds exactly the parsed-back stream values (parsed-value equality is the gate), the stream is a byte-exact port of the seed oracle (`{:.16e}`-round-trip floats, op-order-faithful vnorm/proj3, literal R). The θ-cap (DERIVATION-THETA §6.4): the join exists iff h < θ/2 strictly; at h ≥ θ/2 the card returns the named `CapRefusal` (per-class caps π/6 for A/C, π/4 for B; h_exit pinned — A/C 0.4405106630047 < π/6, B = π/6; refusal AND |p| = 1 exactly at h = θ/2). Batteries ported as in-file `#[cfg(test)]` modules with check counters, pinned verdicts against SEED-L1.md: **tables 116 checks / 0 failures, join 9 / 0, ORACLE 13 / 0** (the oracle parses the stream text and cross-checks the artifact byte-equality, counts 24/36/72/72/252, reflection symmetry |M1−M2| = 2h, Euler, area π/6-per-tile, wire/circ disc coverage, join invariants at FR9/FR5 sampling with bit-exact round-trips, NO-LINES margins > 1e-6, SPOTS, MEET-RAY, SEED-AUTH < 1e-12). **Euclid ORACLE gate** in `hankin.rs` under `#[cfg(test)] mod abs_oracle` (test-only; zero production lines): `ray_meet` asserted BITWISE-equal (to_bits) to the engine's private `ray_pair_intersection` filtered by the tile half-plane test — synthetic adversarial grid (LCG, parallel/near-TOL/exact-det-boundary pairs) + real `rays_for_tile` rays over four tiles × three (θ,δ) settings, zero divergences, clipping exercised. CLI: `export --abs CARD_ID` (main.rs parse arm + route to `render_svg_abs`) — carries only `--out`, every tiling-export flag a named refusal, unknown id a named error listing the registry; fixed deterministic default paint `ABS_DEFAULT_PAINT` = TwoTone (ODM-3, documented in the USAGE row); `--depth` deferred to the hyperbolic card landing (ODM-2). Gates: `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; full suite green (worker counts at landing); gate-3 regression pins — 5 banked export SVGs byte-identical (2 of the 7 candidate pins invalid at the base: pin 05 `--palette invert` fails the decoration gate at base, pin 07 references an unknown id); determinism: `export --abs sphere-33` re-renders byte-identical; export census — 24 face paths of 72 true `A` arcs, 0 polyline walls, 36 wire arcs, 0 join emits, viewBox at the exact analytic wire bbox (−(3+√10)..2+√10 × ±(√5+√10)); zero registry movement (census asserts unchanged at 247). **NAMED DEVIATIONS:** the oracle test lives inside `hankin.rs` as a `cfg(test)` module (the engine function is private; tess-core stays zero-dep); flags 30→31 (brief §5 anchor drift); PROPOSED.md untouched per orchestrator ruling (22f noted in the report); 2 of 7 gate-3 pins invalid at base (above); tables VERDICT = TSV rows + 25 named checks; `origin_distance` dropped from the spherical impl (unused private inherent, never in the S1 surface). Full report: `.scratch/abs-l1/REPORT.md`.
- 2026-11-30 — **M267: {9,18} strange star najm-63-3v-0-3e-ac — Najm template ([6,3]; 3v, 0, 3e; AC) (worker landing folded from the strange-stars-918 worktree, branch base f51d264 = M262; rebased over M263/M264a/M264b/M265/M266 at pick — three conflicts resolved: the experimental.rs census comment (249/344 + flags 34 with provenance), the app_ui pane-pin comment (25 kept + 344 taken), the CHANGELOG tail (chain kept, this entry appended after M266); census built-ins 248→249 / memberships 343→344 holds at BOTH the landing base and the pick tip; flags 30 at the landing base — 34 at the pick tip (30 + M263's θ trio + M266's --abs); suite 2,661→2,668 at the worktree base, 2,683→2,690 re-measured at the pick tip; pane 25 at the pick tip, unchanged by this landing).** New `najm_63_3v_0_3e_ac()` in `families/islamic/najm.rs` (fourth Najm substrate): case-3 AC on |AC| = 1 with m_A = 3v (18-gons r_A = 2*sin(20deg) at the 6-fold corners, Case B: vertex on the AB ray) and m_C = 3e (enneagons r_C = 2*sin(10deg) = b9^2 - 2, K9-exact, at the 3-fold corners), x = 2/(cot(10deg)+cot(20deg)) = 4*sin(10deg)*sin(20deg) = 0.23756469845553882520... (60-digit pins; r_A is degree 6, not in K9 — rides f64, pinned by 1e-14 identities); the m_B = 0 hole is a hand-pinned concave equilateral octagon filler (all eight edges = x; angles 60deg x4 + 200deg x2 + 220deg x2, signed-area-reversed to CCW; |area| = 0.15333130841782217114...), one per 2-fold edge midpoint (three per cell, D2-symmetric about each center); the naive 680deg hexagon first candidate was refuted by the SPIKE-918 patch battery (9x9 patch, 412 interior edges all exactly 2-way, 20000-point exact coverage). p6m / Hexagonal lattice |det| = 3*sqrt(3)/2; area census 36*sin^3(20deg) + 2*18*sin^2(10deg)*sin(40deg) + 3*A_oct = 3*sqrt(3)/2 (closed at 0.0); vertex figures 160.140.60 x4 (degree 3) + 160.200 x3 (degree 2) + 140.220 x3 (degree 2) per cell; seven tests in `najm_tests` (radii vs 60-digit spike pins at 1e-14 incl. exact identities, tile shapes/census/closure vs emitted cells, p6m witnesses rot60/rot120/rot180 with the +/-2 lattice window load-bearing, covers/rotated-scaled/deterministic). Census: built-ins 248 to 249, memberships 343 to 344, per-tab [11,20,112,17,15,81,31->32,8,23,6,18,1], ISLAMIC_IDS 38 to 39, NEVER_CLEAN 34 to 35 (odd — verified odd at all 9 classic deltas), suite 2,661 to 2,668 at the worktree base (+7, all tess-tilings lib). Docs: new docs/tilings/najm-63-3v-0-3e-ac.md, islamic family doc (heading/catalog row/arc-56 heading + bullet + Verification rewrite/per-tiling link), INDEX, aperiodic, TAXONOMY, DESIGN, README census lines, plus guard-forced code pins (family_tag_survival_census, app_ui, tess-gui card sweep + islamic partition test, browse module doc, experimental module doc); the {9,18} motif plate (ODM-4) is a separate, deferred landing and is NOT in this commit; ROADMAP.md no-op (the 24c line's {9,18} is the medallion instance — different notation, not amended).
- 2026-11-30 — **M268: registry-dedup documentation (doc-only) — the KEEP + DOCUMENT ruling (2026-11-30) implemented: the three strict visual-dupe relationships annotated in their per-tiling docs, one `## Relationship` block each (6 files +80/−0: girih-quasiperiodic/girih-decagon-patch META-only — infinite quasiperiodic vs finite 611-tile documentary figure, one-directional docstring lineage; ih72-pmm/ih76-p4m and ih57-p2/ih62-p4 strict pairs — 484-cell frames, width-only differences in wallpaper-group attribution / np count / lattice kind); annotations honest about limits (default-params-only verification, the girih authority claim as a docstring citation, byte-count-only sharing); guards green (tiling_docs ×2 + family_docs + readme), no registry/census/code changes; rebased over M263/M264a/M264b/M265/M266/M267 at pick — clean doc-only replay, M-number assigned at pick; suite 2,683→2,683 at the landing base 9f92d18, 2,690→2,690 re-measured at the pick tip; registry 249/344, flags 34, pane 25 all unchanged.**
- 2026-11-30 — **M269: pane-render-fix — experimental pane entries apply their flags to the live canvas (both UIs; fixes the user-reported 2026-11-30 defect that every pane entry rendered as the same bare base tiling — the pane-open/walk sites applied only e.tiling, never the entry's flags string): tess-core pub parse_pane_flags (vocabulary parse; the CLI mutual-exclusion law stays in parse_export) + PaneFlags + pane_caption_lines — the per-entry `canvas: … / export-only here: …` caption split shared by both detail cards, replacing the blanket SVG-export-only line, with the constr-triple/orbits/sym-overlay trio caption-distinguished — plus the svg face_paint_rgb law extracted byte-identically from render_svg_decorated (all byte pins untouched); tess-gui apply/clear at open/walk + all three exits, strapwork δ into the RenderKey (the bands twin re-plans at the entry's angle — plan_60 ≠ plan_75 proven) + palette re-role at paint through the shared law, pill EXPERIMENTAL PANE (N) with the curated-postings hover tooltip; tess-tui apply (aperiodic pair, status line reflects it) at open/walk + clear at Esc/b and registry open_render, captions, pill/footer/titles renamed — ZERO main.rs edits (M266 drift rule); 12 new tests [7 core pane, 1 svg law, 2 GUI incl. the bands-twin δ/palette proof, 2 TUI incl. 25/25-entry parser parity vs parse_export]; dual-overlay stays caption-only (class (c) follow-up); 5 deviations recorded in the REPORT [weave δ is pane-state-not-render; GUI bands construction-lines captioned export-only; TUI marks/insets/bands captioned never applied; TUI detail-card clips at 30 rows — pre-existing law, = UI-audit S3; pane δ/palette state persists across walks, clears on every exit]; export determinism ×2 byte-identical 684,861 B md5 82b1e1edb07f13a1ebbf639d177f097e; rebased over M263/M264a/M264b/M265/M266/M267 at pick [clean — the predicted UI-file conflicts did not materialize, both-sides survival greps green] and re-rebased over M268 [clean] — M-number assigned at pick; suite 2,672→2,684 at the landing base 913c439, 2,690+12=2,702 re-measured at the pick tip; registry 249/344, flags 34, pane 25 all unchanged; REPORT preserved at .scratch/gui-pane/PANE-RENDER-FIX-REPORT.md.**
- 2026-11-30 — **M270: absolute-geometry L2 — Hyperbolic-Poincaré arm render-real + the first hyperbolic card `hyp-45` through `export --abs` (strong-tier landing e28fdb4 picked — 10 code files +1,180/−179 [abs/replicate.rs Dunham-BFS +103, card_hyp45.rs, tess-tui main.rs +7]; dup-history pick: the landing base a1af237 is the abs-L1 landing whose main twin is the M266 replay 9f92d18, so `git rebase --onto main a1af237` replays only e28fdb4; ONE CHANGELOG conflict resolved --ours [main's M-chain kept; strong's two non-M abs entries dropped and re-folded here]; registry UNCHANGED BY THE LANDING — built-ins 247→249, memberships 342→344, flags 31→34 across the rebase span [M263 theta trio + M266 --abs], 249/344/34 at the pick tip; suite 2,659→2,672 at the landing base a1af237 [+13 = the hyp-45 in-file battery, all in `tess-core` abs], 2,702+13=2,715/0 re-measured at the pick tip; 0-warn cold check; survival greps identical main-vs-pick; M-number assigned at pick).** Phases L2–L3 of DESIGN-ABSOLUTE-GEOMETRY.md (`.scratch/absolute-geometry/`), frontier-queue target T1: the `Hyperbolic` arm becomes render-real and the first hyperbolic star-pattern card lands end-to-end. NEW `abs/replicate.rs` — Dunham-style depth-budgeted BFS (breakage #2: a hyperbolic {p,q} has NO translation lattice; seed tile, reflect across every edge geodesic level by level, dedupe by 7-decimal rounded vertex keys; FIFO frontier + fixed child order 0..3 = bit-identical reruns; the DEPTH knob is the absolute analog of `MAX_TILES`, the frontier 1-tile edges reported honestly, not hidden; replication stays OUT of the `AbsGeom` trait per D2). NEW `abs/card_hyp45.rs` (~860 ln): finite patch of the regular hyperbolic **{4,5}** (the dual of the design's {5,4} spike framing), seed = central square at vertex radius `rho0 = tanh(R/2)`, circumradius `cosh R = cot(pi/4)·cot(pi/5)` = 1.3763819 (design fact; pinned vs 80-step bisection on "seed corner angle = 2pi/5" — residual 2.2e-16 float fixed point, gate 1e-12 — AND vs the literal 0.397975426784791 at 1e-14). **Exit-gate census (hyp_fill.tsv spike re-pinned programmatically, all 13 tests green):** fill per depth **1/4/12/28/64/148** = **257 tiles** bit-identical across reruns, diagonal-midpoint center currency gated at 1e-11 (spike observed 1.29e-13), min center gap ≥ 1.0; **692** undirected edges = 336 interior(×2) + 356 frontier(×1), none >2; max valence **5** with **80 of 436** vertices fully surrounded; every corner angle = 2π/5 within 1e-9 and every tile area = **2π/5** (Gauss–Bonnet defect) within 1e-9; min vertex disk margin ≥ 4.8e-3 → **zero boundary crossings, zero overlaps**; the four dihedral-4 mirror-axis edges are true DIAMETER edges (det ≤ 1.4e-16 against the nearest non-diameter 1.5e-3 — a clean 10-order gap). θ-law batteries: E-law identification `E = cosh` through the trait surface (absolute-star C1/C3 protocol, 5 hyperbolic + 2 spherical probes ≤ 1e-9 — the 22f deferral closed); right-triangle currency cosh(OV) = cot·cot, Pythagoras, sine rule, and the **edge-length closed form cosh(s/2) = cos(pi/4)/sin(pi/5)** (the SIDE quantity — the conflation the spike warned about is pinned apart); the join constructed model-intrinsically (offset curves of the two walls ∩ miter tip) satisfies **sinh(l)·sin(theta/2) = sinh(h)** at all 1028 corners × h ∈ {0.05, 0.3, θ/2, 3θ/4} (gate 1e-11·(1+sinh h), worst measured 2.8e-12 at shallow offset-circle crossings on depth-5 tiles, seed corner ≤ 8.9e-16), feet exactly perpendicular at distance h (1e-10); **hyperbolic miters UNCAPPED** — the join exists at h = θ/2 and 3θ/4 where the spherical card returns `CapRefusal` (DERIVATION-THETA §6.4 pinned as a contrast: the cap is sine saturation, `sinh` never saturates; `corner_meet` carries the refusal type for API parity, never fires). **Six `Hyperbolic` bugs FOUND AND FIXED (L1 shipped the arm trait-complete but construction-untested — every one is a named deviation):** 1 `dist` carried an extra factor 2 in the denominator (the Klein-model form pasted into the disk — returned ≈ d/2); 2 `geodesic`/`geodesic_from_tangent` ill-conditioned near lightlike hyperboloid crosses (diameter edges yielded radius-1e15 garbage circles) — replaced by the spike's linear-solve orthogonality doctrine with `det < 1e-13` → `Line`; 3 `drop_h2` divided by `v₂` (gnomonic → KLEIN model) instead of `1 + v₂`, so `drop∘lift ≠ id`; 4 `midpoint` flow-based (~5e-10 drift) → exact hyperboloid chord midpoint `normalize(lift p + lift q)` (~1e-15); 5 `offset` diameter-line branch used `sinh 2w/cosh 2w` (off by 2 in the argument); 6 `offset` geodesic-circle branch `plane_of` sign error put the equidistant circle outside the disk (NaN distances) — replaced by the coaxal-family closed form `center = c/(1 + s·r·sinh w)`, `radius = r·cosh w/|1 + s·r·sinh w|` (Python-verified 1.2e-15 on axes; side selection by EXACT circle-power/half-plane sign, never by sampled distance). `ArcAbs` gains `line: bool` (diameter geodesics have no finite circle: the straight CHORD *is* the true geodesic — render emits one `L`, batteries assert collinearity with the model center instead of a discriminant); `FaceAbs` arity generalized 3 → Vec (chambers are triangles, {4,5} faces are quads). `render_svg_abs` accepts both card ids; the `export --abs` route gains the hyp-45 arm. USAGE `--abs` row documents the two-card registry. **Gates:** `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings; `cargo test --workspace` 2672/0 (tess-core lib 201→214, tess-tui 159 and tess-gui 83 unchanged); L1 gates unmoved — tables 116/0, join 9/0, ORACLE 13/0 bitwise green; sphere-33 `export --abs` **byte-identical to the L1 bank** (10,333 B — the `line`-field and arity surgery did not disturb it); hyp-45 export byte-identical ×2 (167,503 B, FNV-1a-64 `348cea82525a6eb5`); off-state identity — the 5 valid banked export pins sha256-identical (L1 gate pattern verbatim); SVG-artifact census from the rendered file: 949 paths = 257 faces + 692 wires, 1708 `A` + 12 `L` (8 face-chord + 4 wire-chord incidences vs the structural diameter census 8/4), zero polyline commands, viewBox the exact analytic wire bbox. **NAMED DEVIATIONS:** the recon/design sketched the {5,4} framing — the card lands the DUAL {4,5} (quad faces, valence-5 currency matches the hyp_fill ground truth exactly); the L2 interface matches the design seam (no falsifier fired — the divergences are inside the arm, bugs 1–6); design exit-gate "per-vertex defect 2π/5" read as the per-tile Gauss–Bonnet area (5×2π/5 = 2π is flat at each vertex — the battery pins per-TILE area 2π/5); law gate 1e-11 not the originally-hoped 1e-12 (conditioning, documented above). OPEN (honest, in module docs): depths beyond the budget, {p,q} ≠ {4,5} (L5), exact fields (D6 deferral), TUI/GUI raster (§7), the M/O join render (L4). **ORIGIN (recon §T1.5, class (c)-leaning):** ours — the AbsGeom framework, the derived Θ law + miter-cap theorem, the verification-oracle methodology, the deterministic BFS port, the six corrected closed forms, chord-aware arc encoding, and this card; inherited — Kaplan-style absolute trigonometry (frame-circle algebra), Dunham-style replication, the hyp_fill spike ground truth. Full report: `.scratch/abs-l2/REPORT.md`.
- 2026-11-30 — **M271: K₁₂ square-class admission gate + first rotated (12,c) pin census (T2-A — worker-tier landing a4cc072 picked; 3 files +829/−1 [monster/k12.rs new 620 ln, dod12.rs +208/−1, mod.rs +1]; fences honored — fields.rs/Field enum, (12,c) catalog rows, catalog_pairs 17, medallion catalog 17, registry/census literals, render surface all untouched; rebased over M266/M267/M268/M269/M270 at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,672→2,687 at the landing base 913c439 [+15 = 12 k12 + 3 dod12], 2,715+15=2,730/0 re-measured at the pick tip).** New monster-local exact type `K12` = a + b√2 with a,b ∈ Q(√3) (`monster/k12.rs`; the shipped `Field` enum is untouched — K₁₂ deliberately not shipped): two-level norms `n2`/`n_full`, the Q(√3)-square sub-test with the (p±t)/2, (p−t)/6 branch test (m = 0 sub-case load-bearing for the 3/4 row), branch-matched `k12_sqrt` root recovery with exact soundness (square the root, compare to x), and `K12::admits(cos2)` as the sole public gate surface — the M260 norm-obstruction shape (n16.rs L43-63) lifted one field level (Q(√2) → Q(√3); K₁₆ → K₁₂). 8-discriminator battery: 5 accept / 3 reject exactly, the cos²(π/24) top-norm trap rejected at N₂ (naive top-norm would accept); landed-constant cross-check 5/5 + 4/4; 196-grid square-recovery + norm-multiplicativity censuses. First rotated (12,c) pin census at the 45° class: 9/9 theta-class probes admitted at all three rungs; the three certified base pins (4·P ∈ Z[√3]²) rotate to exact two-part values — denominator rule /4 at c ≤ 3, /8 at c = 4 (genuine) — with isometry 2bx² + 2by² = px² + py² asserted exactly; (12,4) pin map byte-pinned (198 bytes, FNV-1a-64 0x5c2c4789bfc9a8d4, byte-deterministic ×2). Spike: T2-SPIKE.md §2/§3/§7 (row-8 table values corrected — report D1, verdict-preserving); O1–O3 remain OPEN, no pane material.
- 2026-12-01 — **M272: taylor-socolar strap z-order — straps render above hexagons via two-pass emission (FINDINGS F7 / UI-3, the user-reported defect that some hexagon corners overlap the straps; order-only landing, 1 file +17/−3 [families/aperiodic/taylor_socolar.rs generate()]; base 537d5d7 = M271, ff-merged at pick, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,730/0 delta 0 measured at the landing tip, 0-warn).** `generate()` emitted pieces in per-site template order (strap protos 1–3 before the body proto 0), so later hexagons painted over earlier strap ends — measured 247 strap→hex document-order transitions at 800×600 (367 at 240×120) with 887/887 straps painting before the last hexagon. Emission is now z-ordered: all proto-0 body pieces first, then all proto 1–3 strap pieces; per-tile geometry, proto, seed, poly, level, reflected, family, site order, piece order, the coverage contract and MAX_TILES handling are byte-identical — order-only. Both surfaces (tess-tui SVG export AND the tess-gui raster path — both paint in generation order) now paint all straps on top. Battery (old→new, 800×600 default export): strap→hex transitions 247→0, every strap index > every hex index (hexes 0–893, straps 894–1780), fill-class counts identical (894 gray / 663 red / 224 blue + 1 bg), d-attribute multiset sha256 identical, byte length identical (320,897); 240×120: 367→0 transitions, same identity pattern (479,431 B). Only `taylor-socolar` rides the module (half-hex is a separate module/id — not affected). No golden pins touched (no byte-pin test covers taylor-socolar; the three standard tests + the thin-strip rasterizer guard pass unmodified). Full report: .scratch/taylor-zorder/REPORT.md.
- 2026-12-01 — **M273: pattern-mode slot-0 collapse two-tone fallback — the 18 all-gray cards now alternate gray212/blue in the default mode (FINDINGS F6 / UI-2, the user-reported defect that IH1/IH8/IH10/IH11/IH12/IH14/IH17/IH18/IH20/IH41/IH57/IH62/IH64/IH68/IH72/IH74/IH76 + pentagon-1 rendered uncolored by default; strong-tier landing 2ed6492 from the grayfallback worktree at base 537d5d7 = M271; rebased over M272 at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,730→2,736 at the landing base [+6 = the pattern_collapse_fallback battery], 2,736/0 at the pick tip; 0-warn).** Root cause: PALETTE[0] = 0xD4D4D4 (the "single" tone) doubles as pattern index 0, and the 18 single-aspect cards emit seed ≡ 0 (mod 8) for every tile — blast radius census-exact (full-registry 249-card pattern-mode census: exactly those 18 cards ≥99.5% gray212, nothing else in the registry above 90%). Fix = one law in the shared tess-core paint layer: `PatternGuard::detect` (paint.rs +228) is active exactly when mode is Pattern, ≥2 tiles, and EVERY tile's pattern_class is 0 (exact collapse, no threshold); the discriminator `two_tone_slot` = splitmix64 bit 0 over the tile's signed-area centroid divided by its own √area side, quantized to a 2⁻²⁰ dimensionless grid → {PALETTE[0] gray212, PALETTE[1] blue} — tile-intrinsic (no emission index, no order, no viewport), hence view-stable, and the √area normalization cancels uniform rescale. Consumption: svg.rs guarded pass-1 fill (SVG export, +9), raster.rs `color_index_guarded` (TUI canvas + GUI card thumbnails, +31), tess-gui ui.rs guarded main-canvas fill via `tile_rgb_reflected` (+7 — the GUI's main vector canvas paints tiles itself, not through svg/raster; an inactive guard delegates to the unchanged originals byte-for-byte). Constraints honored: PALETTE/GRAY_PALETTE/PATTERN_GRAY_PALETTE untouched, generate() untouched (geometry/proto/seed unchanged — paint only), modes Single/Proto/Gray/PatternGray untouched, dual-overlay painter untouched. Battery: 6 new tests in `tess-tilings/tests/pattern_collapse_fallback.rs` (18 collapsed cards two-tone with exact per-card blue-count pins within the 35–65% band [measured 47.1–53.4%]; 7 controls byte-pinned vs pristine pre-fix FNV+length captures; viewport class-stability on 4 cards across two panned viewports — 608/623, 780/800, 1502/1580, 162/168 matched tiles, 100% class agreement; render-twice determinism; raster two-tone sync; guard-off law); old-vs-new 240×120 across ALL 249 cards: 231 byte-identical, 18 changed — 18/18 color-only (fill-stripped bytes identical), 0 geometry changes; post-fix census zero cards ≥99.5% gray (max 0.744, an unaffected multi-class card). Pin delta (the only one, proven color-only): tess-tui `dual_overlay_on_state_goldens_ih1_ih27` case `dual_ih1` — 387,105 B / FNV 4920093126393626606 (0x4447aea174887fee) → 386,922 B / FNV 16416037410266650217 (183 of 367 primal fills flip gray→blue; the dual painter itself untouched; dual_ih27 unchanged). Full report: .scratch/grayfallback/REPORT.md.
- 2026-12-01 — **M274: glb-binary-n7 byte-identical DFS acceleration — 4.5× off the interactive-size generation tax (FINDINGS F4 R2, implementing the delivered investigation's ranked option R2 [the R1 bytes-changing depth-rule option remains PENDING USER RULING and is NOT in this commit]; fast-tier landing d8e26c7 from the glb-investigation worktree at base 537d5d7 = M271; rebased over M272/M273 at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,730→2,731 at the landing base [+1 = the tile_pair_disjoint_matches_exact_engine regression pin], 2,731/0 at the pick tip; 0-warn).** The investigation (`.scratch/glb-investigation/REPORT.md`) attributed 100% of the card's ~23 s user time to `refine_level`'s exact `interior_disjoint`/`ksign` K₇ interval-arithmetic conflict closure (level 4 = 95%, conflict calls 6.1k→510.9k superlinear). The fix, one file +115/−6 [families/quasiperiodic/glb_binary_n7.rs]: (1) float-classification with exact-engine-on-doubt — new hot-path predicate `tile_pair_disjoint(a,b)` computes the f64 cross from now-cached float vertices: cr ≤ −1e-6 → provably not-Greater [skip exact], cr ≥ +1e-6 → provably Greater [edge fails, early break], |cr| < 1e-6 → ambiguous band → the exact K₇ sign runs (boundary-contact cases correctly included); FLOAT_SEP_MARGIN 1e-6 sits ~6 orders above float error (≪1e-12) and far below real separations; the exact engine is untouched, now `#[cfg(test)]`, and pinned against the accelerated predicate by a new regression test; (2) hoisting — `TileR` caches its float vertices once in the constructor (previously re-evaluated per conflict call). Mechanism (temp instrumentation, fully reverted): level-4 exact cross_sign calls 6,145,228 → 1,329,277; 78.4% of edge-vertex decisions float-resolved; the classification sum 3,080,824 + 1,735,127 + 1,329,277 exactly reproduces the baseline count. Verified: byte-identity across all 7 configs (240×120, 1200×800, 600×400, --scale 2.0, --scale 0.75, --mode proto, --param depth=5 — old-vs-new identical, re-verified on the final clean build); user-time speedup at load 35–45: 240×120 mean 23.64 s → 5.23 s (4.52×), 1200×800 mean 18.70 s → 4.11 s (4.55×), 3 runs each with uptime logged. Caveats honestly recorded in the report: no --seed flag exists on this card (params are scale/rotation/depth — the seed-variant config was N/A); 600×400 and 1200×800 yield identical bytes (same tile set/geometry — expected). GUI note: the preview band already pins depth=3; the full-window canvas tax now drops ~4.5× with this fix, and the queued F2/F3 canonical-raster cache addresses the per-pan/zoom re-generation itself. Full report: .scratch/glb-investigation/r2/REPORT.md.
- 2026-12-01 — **M275: tess-gui async first paint — the window + UI shell map in ~0.4 s instead of ≈47–57 s (FINDINGS F1 / UI-1 P0, the user-reported multi-minute startup stall; worker landing b1dd01c from the async-firstpaint worktree at base 537d5d7 = M271; rebased over M272/M273/M274 at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,730/0 at the landing base (28 binaries, re-summed from test-final.log), 2,737 expected at the pick tip [+6 M273, +1 M274] — re-measured by the landing insurance; 0-warn; diff tess-gui-ONLY: ui.rs +474/−101, main.rs +9/−1 [new() → new_lazy(&cc.egui_ctx) at main.rs:25]; zero tess-core changes).** Attribution (temporary CPU-jiffy profiler, banked profile2.log): 36.41 CPU-s of the ≈40.5 s pre-window burn was `browse_tabs_with` building the 12-tab browse table synchronously in the ctor (browse.rs:538/541), 4.02 s the first frame's 11 visible card textures paid on the UI thread, init ≈0.05 s. Fix = two deferrals, both std::thread + mpsc, polled by `poll_async_work` at the top of update: (a) tab table on a `tess-tab-load` worker thread — `GuiApp::new_lazy` = `new_unloaded()` (cheap: App::new + registry ≈0.05 s) + `start_tab_load(ctx)`; Browse draws a placeholder band until the Vec<Tab> lands, and a single draw_browse guard makes every tab-indexing helper unreachable while pending; the worker calls ctx.request_repaint() after send — verified thread-safe in eframe 0.29.1 (routes to EventLoopProxy::send_event(RequestRepaint), glow_integration.rs:251) because the event-driven loop would otherwise never poll the channel; (b) card previews on an 8-worker pool — the pixel pipeline extracted VERBATIM from preview_texture into free fn `preview_image` (shared by sync + async paths, no egui Context in workers; ColorImages are Send), `PreviewJob` carries the exact card_key so workers need nothing else, round-robin fan-out (per-worker channels + own registry each), results upload in-frame via poll_async_work, `in_flight` + mode/size invalidation prune stale jobs on arrival (no double generation — once-per-(card,mode) per session; tab switch away/back = cache hits, measured 0.11 CPU-s vs 0.10 sync analogue); each worker repaints after every send, the poll side never requests repaints (a poll-side spin would burn full event-loop rate for the slowest job's duration); the None (pending) arm paints a dim "rendering" fill in the card slot. Deliberately synchronous: draw_canvas regen on Render entry (test contract canvas_cache_tracks_view_params_and_selection), EXPERIMENTAL pane preview (M269 contract), sync GuiApp::new() kept for all 9+ test call sites (pool start cfg!(test)-gated so headless grid tests keep synchronous textures — no test calls update). Battery: 3 cold starts t_window 0.36–0.38 s (old sync 47.33/56.97 s at base; target ≤2 s met ~130×; post-window CPU ≈41 s is the DEFERRED work, not new work — run-3 per-thread sampling shows tess-tab-load cum 36.60 CPU-s, thread vanishes at t=46 s; run-2's 5.70 s post-window is a one-off unexplained outlier, documented); 13-entry tab sweep (12 registry tabs + PANE) all settled ≤22.3 s wall (budget 120 s), every entry content_changed=True, per-tab CPU within ≈0–25% of the M3 audit's numbers — which are proven TRUNCATED LOWER BOUNDS (its window ended at last ≥100 ms sample + 2 s; Duals 1.26 s covered only the first 2 s of a 2.41 s run; Isohedral cut 4.6 s before quiet), at 1.8× the old audit's loadavg; settled Uniform double dump byte-identical (md5 78a7ecbf…, 1,403 distinct colors in the card region); pane revisit 0.11 CPU-s. No golden pins touched (no render-bytes change: pipeline verbatim, clip-rect gate preserved, same WxH). Pre-existing "pane selected-pill no-op" mystery resolved en route: browse-mode select_tab early-return on the active tab, mislabeled state — no code quirk. Full report: .scratch/async-firstpaint/REPORT.md.
- 2026-12-01 — **M276: previews disk-L2 canonical-raster store + `tess-tui warm` — the two-tier preview cache, phase 1 (FINDINGS F2+F3 non-GUI half; frontier landing 306a969 from the f2f3-cache worktree at base 537d5d7 = M271; rebased over M272–M275 at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,730→2,751 at the landing base [+21 = 16 previews-store tests + 5 USAGE/DESIGN doc-anchor tests], 2,758 expected at the pick tip [+7 from M273/M274] — re-measured by the landing insurance; 0-warn; diff 254 files +2,228/−4 [tess-core previews.rs NEW module + tess-tui warm dispatch + thumb L2 consumption + previews/ 249 PNGs 4.0 MB, user-authorized check-in]; zero tess-gui files touched — phase 2 GUI wiring follows).** What shipped: (1) **canonical rasters** — one PNG per (card id, effective params, effective mode) at a canonical quality under `previews/`, keyed by content-addressed tEXt metadata (identity is metadata-driven, never name-parsed — the underscore id `penrose_p2` proved it), staleness via a version key: corrupted/absent store rows regenerate from live bytes, valid rows skip (demonstrated live + pinned in-suite); (2) **downscale() v3 law — own-cell transfer** — the original area-threshold downscale erased the canonical raster's 1–2 px grout hairlines and diverged from live renders on ~62% of boundary cells, and the earlier hairline-shift remedy was proven WRONG too (the live boundary pass paints the dest cell CONTAINING the seam, so the directional +dx/2/−dy/2 shifts pushed marks one cell off live's painter on ~50% of seams; the live cell additionally depends on seam subsample phase + generator tile-order tie-break — a phase lottery unrecoverable from a class raster): the final law marks every canonical BORDER pixel's OWN destination cell (center), identity-safe at 1:1; (3) **`tess-tui warm`** (additive dispatch, parser order untouched): renders every registered card's canonical raster with per-card effective-params keying, `--force` / `--only ID` / `--json`, valid-load skip, over-cap exclude (cap 30 s, thumb::WARM_CARD_CAP_SECS), TSV+summary or JSON; (4) **TUI thumb consumption** — L2 raster decoded + downscaled when present, live generation unchanged as fallback. Equivalence battery (programmatic, in-suite bounds with measured worst cases): fill classes near-exact ≤2.5% (aggregate 9/415 wrong, sparse Penrose cards only), grout networks mutually within Chebyshev distance 1 with live grout NEVER lost (0/1297 misses), L2-only marks ≤60%/card, flips ≤40% (residual dominated by trihexagonal's fg-erasure wall, documented); identity downscale byte-exact. Full warm: 249 rendered / 0 skipped / 0 excluded / 0 failed — 134.1 s wall, 200.4 s user, max card 2.69 s (girih-star-cross); glb-binary-n7 0.64 s under the depth-3 preview pin (its 26 s depth-4 cost never occurs at preview depth — no exclusions needed). Phase 2 (GUI wiring: disk-cache reads, RenderKey decoupling for pure view transforms, async warm-on-startup) is scoped to be a wiring exercise and queues behind `pane-hc-impl` for ui.rs serialization. Full report: .scratch/f2f3/REPORT.md.
- 2026-12-01 — **M277: pane exp flags live on the tess-gui canvas — the 9 dropped export-only flags now render (FINDINGS F8 Phase A; salvage landing 05c36d5 from the pane-hc-impl worktree at base 3429e11 = M275 tip [the fast-2 implementer implemented all 9 passes and died mid-verification on the standing image-read crash; a worker-tier salvage audited the uncommitted diff, completed the battery and landed it]; rebased over M276 + the AGENTS.md docs commit at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,737→2,738 at the landing base [+1 = tab_band_walk_survives_a_focusable_titlebar_widget], 2,759 expected at the pick tip — re-measured by the landing insurance; 0-warn; diff 3 files +1,339/−105 [tess-gui ui.rs +1,185/−44, tess-core experimental.rs +137/−56, tess-tui app_ui.rs +17/−5 test-only]).** The 9 flags the M269-era apply_exp_flags parsed but dropped (medallion-weave, interstitial-weave, motif, decoration, construction-lines, construction-classes, symmetry-overlay, vertex-orbits, dual-overlay) each gain a live canvas pass mirroring the CLI's fused-wall-map dispatch: medallion/interstitial/motif/construction-lines/construction-classes through the fused-wall arms (ui.rs @3384–3562 → wall pass @4246; the interstitial arm fuses the interstice figure into the medallion layer), decoration as the Kaplan §3.7 twin @3956–4190 built on the SAME fused map (plan_decoration, padded region), symmetry-overlay as the C5 overlay @4334–4476 (gold cell/rose spokes/green mirrors/cyan glides), vertex-orbits as orbit dots @4453 (ORBIT_A/B alternating), dual-overlay as the tandem primal+dual mesh pass @4201–4245. Supporting machinery: apply_exp_flags @1593 / clear_exp_flags @1643 (pane-open overrides the bare select_id_synced defaults; parse failure applies NOTHING and the detail card captions the whole entry — never a silent subset); compute_strapwork_plan takes the fused weave so the bands twin renders on the same fused map the wall pass paints (the plain-δ fallback, byte-identical to pre-fix, is toggle-only); STRAPWORK_BANDS_GUI_DELTA_DEG @157 (60°) pinned by apply/clear; RenderKey @473–510 carries all 9 flags — a flag flip is a cache-key miss, so a stale canvas is impossible; experimental.rs canvas_applied law @879 (every flag is honor-able on the GUI) and export_only @934 now names only the layers the GUI genuinely does not paint. Caption semantics (app_ui.rs, test-only): the TUI caption assertions name every export-only layer plus the angle (the caption SOURCE is the shared experimental.rs module; no TUI behavior changed). **Bands open question RESOLVED: VISIBLE** — the bands entries paint lapis 0x2A5284 / ochre 0xC68A3D mesh faces on the Eulerian fused wall map (bands-default live census lapis=182,649 / ochre=61,218 px; bands-palette-invert swaps to 60,607/184,520, proving --palette invert end-to-end); the old "bands invisible" symptom was the pre-fix plain δ=60° wall map being non-Eulerian on the honeycomb (2,344 odd-degree vertices) → plan_decoration Fill refusal → canvas byte-identical to base plus ONE centered red refusal TextShape — that honest refusal remains the bands-TOGGLE-ONLY behavior (probe-verified). **En-route fix (live-verification catch): the Tab key never advanced the tab band** — the titlebar's focusable About button, auto-focused by egui on the same frame as a Tab press, tripped wants_keyboard_input() before the browse handlers ran; fix = release_tab_focus(ctx) Tab-gated at the top of the browse draw + About made non-focusable + the regression test above (fail pre-fix / pass post-fix). Documented-not-fixed: the CLI keys its construction arm on `Some(delta) if a.construction_lines` while the GUI keys off the flag alone — not exploitable (all 26 entries pass CLI validation; the render panel exposes no standalone construction-lines checkbox). Verification (all file-based, no image ever read into a model): headless probe — base + 16 entries pairwise-distinct hashes, 3 toggles (vertex_orbits, symmetry_overlay, strapwork_bands) flip the hash and return to base exactly (RenderKey proof), bands-toggle-alone = base + 1 refusal TextShape; live X11 battery run 6 — **106 PASS / 0 FAIL, EXIT=0** (two-gated bare-base capture [filter gate 853 < 0.7×1685 + honeycomb three-color signature], 16 exp-hc-* entries + 4 bonus via pill click → Enter → Right-walk, per-entry structural refusal guard [non_bg_nontext > 5,000 — replacing the defective refusal_red==0 assert: refusal red IS PALETTE[2]], 21/21 canvas md5s pairwise distinct, entry captures byte-identical across runs 3–6); render-CPU sum 11,870 ms across 21 captures, heaviest 1,560 ms, no settle-cap approaches; `cargo test --workspace` 2,738/0; cold start t_window 0.33 s ≤ 2 s (P0 intact). Probe-side probe bugs disclosed (no app defect): xdotool `key shift Tab` is sequential = plain Tab, so BackTab was never sent (run-2's Down+Return walk invalidated for scrambling the flag/paint mapping). Full report: .scratch/pane-hc-impl/REPORT.md (battery + cost tables from run 6, forensics runs 2–6).
- 2026-12-01 — **M278: browse tab-index parallel fan-out — additive `browse_tabs_with_parallel`, byte-identical `Vec<Tab>` (FINDINGS F9 core half [the ui.rs `start_tab_load` switch is the follow-up landing, NOT in this commit]; fast-tier landing b46d55e from the f9-browse-parallel worktree at base 665ba8b = M276 tip; rebased over M277 + the AGENTS.md docs commit at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,758→2,762 at the landing base [+4 = the browse_parallel_identity battery], 0-warn; diff 5 files +300/−13 [tess-core browse.rs, lib.rs re-export, tiling.rs +1 supertrait bound, NEW tess-tilings/tests/browse_parallel_identity.rs, NEW tess-tilings/examples/browse_parallel_timing.rs]).** The F1 attribution's 36.41 CPU-s `browse_tabs_with` tab-table build runs SERIALLY on the GUI's one `tess-tab-load` thread (~15 s wall user-reported post-window); this landing builds the parallel machinery and proves it, the switch lands next. Design: per-card `card_meta_with` metas fanned out over contiguous registry index slices — one scoped std thread per slice, results concatenated IN SLICE ORDER (= registry order), then the EXISTING grouping/sort/tie-break tail runs; the serial fn was refactored to precompute metas in registry order and share one private `assemble_tabs` tail with the parallel path so the two entry points cannot drift; `workers` is a pure fan-out hint (results identical for every N; N=8 documented as the production default); registry sharing rides a `Tiling: Send + Sync` supertrait addition — the landing's single accepted scope extension, all 60 impls verified plain stateless structs, zero engine change. Byte-identity proof (all in-suite, `browse_parallel_identity` 4 passed): full-registry serial 1× + parallel 3× at N=8 plus N=1/2/8 (Debug-string + structural equality), 12-card stress registry N=8 ×10 reps + N=1/2/8/64, empty-registry edge; every EXISTING browse/tab-order test passes UNMODIFIED. Timing (debug harness `examples/browse_parallel_timing.rs`, `/usr/bin/time -v` + `uptime`, loadavg ~29): serial 21.49 s wall / 18.98 CPU-s vs parallel N=8 7.94 s wall / 18.20 CPU-s — **2.70× wall at 222% CPU**, `byte-identical: true` self-checked in-process; HONEST caveat: the brief's 2–5 s wall target was NOT met under this shared box's ambient load (26–50) — the contiguous non-cost-balanced partition and CPU contention bound it; the GUI switch landing re-measures at release build (the M275 36.41 CPU-s attribution was release-GUI — debug CPU-s here are not comparable 1:1). Zero tess-gui files touched; `start_tab_load` still calls the serial path until the follow-up. Full report: .scratch/f9-browse-parallel/REPORT.md (includes the exact fenced ui.rs switch diff).
- 2026-12-01 — **M279: previews store staleness key covers the render law + full re-warm (F10, the M276 defect the orchestrator audit caught live: the merged-tip warm reported "skipped (valid store hit)" while the store served pre-M273 all-gray renders — pentagon-1/ih1 PNGs were 95% #D4D4D4 with ZERO blue — and pre-M272 z-order for taylor-socolar; the TUI thumb path was feeding ≥19 stale cards; fast-tier landing 74e2b3a from the preview-staleness worktree at base 665ba8b = M276 tip; rebased over M277/M278 + the docs commit at pick — clean, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,758→2,760 at the landing base [+2 = render_law_is_folded_into_the_store_key + prune_orphans_deletes_only_unmatched_pngs, plus the existing key-formula test re-pinned], 0-warn).** Root cause: the store's version key hashed generation/params (PREVIEW_VERSION file-format const) but NOT the paint/render producing code, so M272/M273's render-law changes were invisible to staleness. Fix: `pub const RENDER_LAW_VERSION: u64` — a const-compatible FNV-1a over `include_str!` of paint.rs + raster.rs + previews.rs (std-only, no build script, no manual bump discipline) — folded into the hex8 filename segment in `params_segment()`; ANY edit to the three producing sources (code or whitespace) re-keys every file, `PreviewStore::load` misses stale-law rows, and warm re-renders. PREVIEW_VERSION stays 1 (tEXt schema unchanged, so identity renders stay byte-identical). The store gains `prune_orphans()` (deletes only non-expected `*.png`s), wired into the full-registry warm pass (skipped for `--only`), with the prune count in TSV + JSON summaries; Makefile rider [the stale "~230 tests" suite-count comment] + previews.rs module docs + USAGE.md updated. Battery: **19 changed = EXACTLY the expected set** (the 18 M273-collapsed cards + taylor-socolar) verified by set comparison; **227 re-renders byte-identical** to M276-era content (the filename segment moves, the bytes do not — determinism proof); pentagon-1 / ih1-p1-hexagon blue census **48.1% / 49.8%** in the 35–65% band (gray212 share 47.4% / 46.8%, was 95%); taylor-socolar bytes differ as expected; spot-checks on 5 unaffected cards identical. **Store = 246 PNGs, honestly short of 249:** 3 cards (girih-star-cross, ih44-pg-quadrilateral, truncated-hexagonal) exceed the deliberate 30 s warm cap under ambient load — measured 37–50 s while the M276-era base for girih was 2.69 s, i.e. LOAD-SENSITIVE LOWER BOUNDS under ~20 cores of shared-box xmrig + landing-suite contention, NOT proven over-cap; a retry pass on a quieter window rendered 2 of the original 5 exclusions (ih39-p6-triangle 16.18 s, ih42-pm-quadrilateral 29.46 s, both byte-identical to M276-era content — contention thesis proven) and they are included. The 3-card gap is covered by design (store miss → live generation fallback); a genuine quiet-box retry precedes any over-cap verdict, and an opt-in `--cap-secs` warm override is the documented rider for the next warm-touching landing (phase 2's warm-on-startup hook). Full report: .scratch/preview-staleness/REPORT.md.
- 2026-12-01 — **M280: tess-gui tab index built with browse_tabs_with_parallel — the F9 switch (completes M278; worker landing 18da624 from the f9-ui-switch worktree at base a2fb388 = M278 tip; rebased over M279 at pick — clean [disjoint files: tess-gui ui.rs vs previews/store/warm], M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,763/0 at the landing base [two complete-log runs — pre-restart and a post-restart re-run], 0-warn; diff 1 file +5/−2 [tess-gui ui.rs only]).** The single change: `start_tab_load`'s `tess-tab-load` worker (ui.rs:1307–1311, re-located from the M275-era 1152 hunk past M277's +1,185/−44) now calls `tess_core::browse_tabs_with_parallel(&registry, tess_tilings::classification, 8)` instead of the serial `browse_tabs_with` — exactly the fenced diff banked in the M278 report, no deviations; the F1 machinery (worker thread, send + request_repaint wake, placeholder band, single draw_browse guard) and the three test-path serial call sites untouched. Cold battery (debug build, 3 canonical starts @ loadavg 27–28, uptime rows beside each): window map 0.41–0.47 s (F1 P0 ≤ 2 s intact); index span placeholder→settle 7.33–7.54 s vs 21.49 s serial reference on the same tree (~2.9×; the release-GUI win is expected larger per M275's 36.41 CPU-s release attribution); process CPU at index 18.2–18.4 s vs serial 19.0 s (pure fan-out, no added work); settled double-dumps all byte-identical, md5 78a7ecbfd0b4622aa0213a9874ff75b9 = F1's banked settled-Uniform hash (byte-identical tab table in the live app, corroborating M278's in-suite identity battery). The user-reported ~15 s "loading tiling index…" pause drops ~2.9× in debug; FINDINGS F9 is now fully landed (M278 core + M280 switch). Full report: .scratch/f9-ui-switch/REPORT.md.
- 2026-12-01 — **M281: tess-gui card previews served from the L2 disk store — three-tier preview consumption + worker self-heal + `warm --cap-secs` (F2/F3 phase 2, the GUI half of M276 — completes the FINDINGS queue; worker landing 7e98bbb from the f2f3-phase2 worktree at base b693102 = M280 tip, no rebase needed, M-number assigned at pick; registry 249/344, flags 34, pane 25 unchanged; suite 2,765→2,772 at the landing base [+7 = the phase-2 unit tests in ui.rs], 0-warn; diff 4 files +490/−40 [tess-gui ui.rs +423, tess-tui main.rs warm rider, thumb.rs contract pins, USAGE.md]; zero tess-core changes).** What shipped: (1) `preview_image_from_store()` — the L2 read helper (store.load → law window → downscale → ramp; None → live fallback); (2) the preview-pool worker path serves L2 hits directly and SELF-HEALS store misses via the existing `store_render` (default-mode only, 30 s cap) so the store converges toward full coverage during normal use — never on the UI thread (pane preview stays sync per M269/M275); (3) the sync `preview_texture` path gains the same L1→L2→live ladder for the cfg!(test) headless path; (4) `warm --cap-secs <f64>` opt-in override (validated positive-finite) — the F10 rider; (5) thumb.rs/USAGE.md pin the three-tier contract (L1 in-process / L2 disk / L3 live) + the writer rule (warm + GUI self-heal only). M275 rules held: event-driven request_repaint only, sync paths sync, store write path untouched. **RenderKey decoupling for pure view transforms (DESIGN §9) is NOT in this landing** — banked in the f2f3 wiring doc as a follow-up. Battery (worktree, loadavg 27–35): populated cold-start grid settle **0.884 s** vs the M275 ~21–22.3 s live floor (~24× — the user-directed sub-second goal met); index span unchanged 7.358 s; cleared-store run converges byte-identical to the banked M275/F9 settled dump (md5 78a7ecbf…), self-heal 0→11 rows; non-default colormap still live-generates (store count unchanged); tab revisit 0.12 s CPU; pgrep clean. The settled populated-grid md5 differs from the live hash BY DESIGN (store thumbnails follow the M276 downscale-law equivalence bounds, not byte-identity). Self-heal evidence: the battery wrote a store row for truncated-hexagonal (one of the 3 F10 load-capped cards) under the 30 s cap — the cap knob can close the 3-card gap on a quiet box. Honest gaps: cleared-store full-grid wall time not pinned (monitor died at the settle instant); two battery pops died at their settle moment with no code-level mechanism (external window closes during the user's active display session); X server wedged from ~21:56 blocked clean re-runs (user's session, untouched; re-run recipe banked). Full report: .scratch/f2f3/PHASE2-REPORT.md.
- 2026-12-02 — **M282: experimental pane curation cleanup — 22 duplicate postings removed, pane 25 → 3 (user ruling 2026-12-01; worker landing 81bbb9c from the pane-clean worktree at base 45c4d31 = M281 tip, no rebase needed, M-number assigned at pick; 3 files +183/−640 [experimental.rs −630 gross, tess-gui ui.rs, tess-tui app_ui.rs]; suite FLAT 2,772/0 [zero tests deleted — all 12 surgical sites restructured/re-pointed, none removed], 0-warn).** Removed: the 16 exp-hc-* honeycomb postings + 6 exp-ih* isohedral-duplicate postings with their batch scaffolding; kept: exp-penrose-motif22e-orbits, exp-armchair-mw-insets-orbits, exp-hat-hl-outline-orbits (the user-named possibly-original three); exp-sample untouched (test-only shape-contract const, never a posted row). Registry cards untouched (the Islamic-tab dodecagon-hexagram-honeycomb card explicitly protected by the ruling); flag/paint machinery untouched (the pane rebuild builds on it); memberships unaffected (zero exp refs in browse/classify). Test surgery: pane-count pins 25→3 (entry_count_and_ids, tab-bar labels ×2, list/detail needles), walk/detail tests re-pointed to keepers, bands/weave apply-coverage moved to test-only local ExpEntry fixtures through the same apply_exp_flags mapping (no new pane entries), walk-memory test made size-agnostic; one real test-expectation bug fixed en route (the hat keeper carries --vertex-orbits itself — product code was correct). Sweep exp-hc-|exp-ih over crates/ + live docs/ = zero matches (positive-control verified the sweep works). Previews store: zero exp-* PNGs tracked (nothing to delete). Context: Phase 0 of the pane REBUILD program — .scratch/pane-rebuild/PROGRAM.md is the compaction-proof program record (three original prototypes queued: Darb-i-Imam aperiodic interleave P1, θ-search-selected freedom weave P2, fill-class bands interleave P3). Report: .scratch/pane-clean/REPORT.md.
- 2026-12-02 — **M283: Prototype-1 "Darb-i-Imam Aperiodic Interleave" — the first from-scratch experimental-pane entry (pane 3 → 4; worker landing f6e1aab from the pane-p1 worktree at base b9d40a2 = store-row tip, no rebase; 13 files +1,212/−54; suite 2,772 → 2,783/0 [+11], 0-warn).** NEW `tess-tilings/src/families/islamic/girih_qc_weave.rs` (400 ln): decagon medallion emitter ({10/3} Hankin rosette — edge-midpoint chords step 3, census-picked over {10/5}/{10/4}) + interstitial emitter (star:75 secondary over the suppressed bobbin/bow-tie interstice tiles, census-picked over Plain@45/60/75 and Star5/Star8), fused into ONE wall map through the weave engine; `medallion_layer_specs()` gains its SECOND row (girih-quasiperiodic) — the interstitial carrier lock was a table row, not mathematics, so `--interstitial-weave` now carries on the quasiperiodic substrate automatically. Pane entry `exp-girih-qp-interleave` on girih-quasiperiodic (M18, 3-prototile Darb-i-Imam substitution, Lu & Steinhardt 2007), flags `--strapwork 54 --medallion-weave --interstitial-weave star:75` (δ* re-derived with the final figures; the pre-scan 75-densest law did not survive the new emitters — the re-scan picked 54). Derivation chain (all 5 research steps banked with tables in .scratch/pane-rebuild/p1-build/): seed→prototile map, rosette-step census, bobbin/bow-tie medallion-vs-interstitial question, interstitial regime grid, δ-law re-scan. Pinned floors (in-test, the F11 bar): 0/171 d-shape overlap vs bare, 9.3% vs med-only (≤15% floor), 8.2× paths (≥5×), 7.8× bytes (≥7×); determinism pair byte-identical; in-process↔CLI md5 bridge identical across all three compositions; off-state byte-identity law kept (honeycomb row untouched, its six test binaries green). Legibility (F11 defect A gate): ΔL 41.894% relative > 10%; stroke coverage 74.86% @480 / 86.74% @1200 (2×-upscale converged); uninked strokes classified off-canvas by true segment-vs-rect test (612/450, 0 anomalies). Regime pin: outline = only completing style at every δ (fill odd-degree 7/7, interlace open-end 7/7, δ=75 no-op trap pinned in-loop). Test additions: qp_interleave_p1 5/5, medallion table-length meta-pins 4→5, TUI walk adapted to 4-entry order + new girih detail caption; 5 deviations documented in the report (incl. a renderer viewBox scale bug found+fixed en route; librsvg GI renderer broken → pixbuf). Origin line: novel derivation — figure choices by banked census/scan, not copied; inherited: Hankin contact machinery + medallion/weave engine (M172 lineage) + published Darb-i-Imam substrate (M18). Unproven pending the user's visual evaluation (the pane's design). Context: Phase 3 of the pane-rebuild program (.scratch/pane-rebuild/PROGRAM.md); P2/P3 census winners banked (tp-hex-ref0; pic-3-6-3-6 bands δ=90 classic), entry phases queued. Report: .scratch/pane-rebuild/p1-build/REPORT.md (460 ln).
- 2026-12-02 — **M284: Prototype-2 "θ-search-selected two-point weave" — the θ-search v2 census winner posted (pane 4 → 5; worker landing e191604 from the pane-p2 worktree at base 13c2318 = M283 tip, no rebase; 4 files +1,099/−39; suite 2,783 → 2,788/0 [+5: two_point_p2 4/4 + parity extension], 0-warn).** Entry `exp-theta-search-hex-two-point` on hankin-hex-two-point (M99 lineage): flags `--strapwork 45 --two-point-theta 25.000252506123434 --two-point-delta 0.5997627517420715 --decoration outline` = leaderboard row tp-hex-ref0 (refined rank 0; B=0.8369, score_v2=17.3099; M177 objective + M255 golden refinement + M263 CLI machinery). Derivation = leaderboard consumption + census (p2-census evidence banked): 90 cells → 86 ok / 4 honest refusals [two rank-0 refined rows refuse at CLI parse, negative δ_frac −7.33e-05 outside [0,1] — recorded, not clamped; the walk is in the origin line]. Machinery: PaneFlags gained two_point_theta/delta vocabulary with CLI-value-law parse arms, EXPORT-ONLY on both surfaces at full float precision — the canvas/export split is honestly captioned on GUI and TUI detail cards (canvas: base tiling + outline decoration; export-only: the θ/δ tokens; the L2 store thumbnail renders the true θ-freed pattern via the CLI path; canvas hook = banked follow-up, neither canvas re-renders θ-freedom points by construction). Test kit tess-tilings/tests/two_point_p2.rs (827 ln): byte-determinism pin (FNV 0x1dfc8a0308cde784, 2,929,434 B), distinctness floors vs classic ported from the census norm_d (multiset ≤ 0.186, set ≤ 0.034, novelty ≥ 100; Rust port verified bit-exact against the Python reference before commit), leaderboard-provenance pin (fresh in-process θ v2 doc, full-precision θₑ/δ match), legibility gate as permanent pin (ΔL_rel 0.418942 = 4.2× the F11 bar, IEC 61966-2-1, colors text-parsed from the actual render). Pin-site surgery: all 4-count sites updated (module doc, entry_count_and_ids, TUI listing + tab-bars, walk tests re-threaded, detail-card block, parity test pins θ/δ field-for-field); exhaustive grep = no 4-count pin remains. Origin line: selected by the landed θ-search v2 objective over the documented two-point freedom set; the winning point's pattern is not a published render; unproven pending user visual evaluation. Context: Phase 4 of the pane-rebuild program; P3 entry queued. Report: .scratch/pane-rebuild/p2-entry/REPORT.md.
- 2026-12-02 — **M285: Prototype-3 "pic-3-6-3-6 strapwork-bands interleave, δ=90 classic" — the first FILL-class pane posting (pane 5 → 6; worker landing 41aeb95 from the pane-p3 worktree at base 231068a = M284 tip, no rebase; 4 files +976/−47; suite 2,788 → 2,792/0 [+4: pic_bands_p3], 0-warn; NO machinery change — M245/M249 bands+palette machinery carries it as-is).** Entry `exp-pic-bands-d90` on pic-3-6-3-6: flags `--strapwork 90 --strapwork-bands --palette classic` = the p3-census winner card (perfect 1:1 face-class balance 1,273 lapis + 1,273 ochre + 1 paper; B′-proxy 1.000 LABELED TEXT-ONLY [1−CV over per-class path counts, not the M177 face-width objective]; 0.0% d-shape overlap vs bare, multiset AND set; byte-determinism FNV 0x15f6196d9e8ba3ea, md5 twin 05fb5cab… matches the banked CLI export; IEC contrast floors cleared 2.68/1.79/4.79). Canvas-LIVE (unlike M284's export-only θ tokens): bands + palette have M277 paint passes — canvas-side GUI test proves the entry re-plans exactly once at pane δ=90, plan Ok, both face classes painted, split ≤130%. Derivation = census consumption (p3-census banked): grid over the ONLY two survey-verified Eulerian-passing substrates; δ=45/75 refuse with named odd-degree errors, δ=60/90 pass with FULLY DISJOINT d-shape populations (0.0000) — the entry sits at the δ=90 point; alternatives honestly rejected in the walk (invert tied, kept as alternative; mono-ochre failed three-tone; hexagram weaker balance; fill-variant shape-identical with weaker 3-tone contract). Eulerian honesty in the note: bands refuses on every other surveyed Islamic substrate — this card exists BECAUSE the wall map closes. Fill-class F11 gate shape documented: face-class contract + palette contrast (fill paints no strokes — the outline ΔL gate does not apply). Pin surgery: 5 sites (experimental.rs doc/ENTRIES/count/parse-doc; app_ui.rs listing/tab-bars/walk/detail-card; ui.rs walk both directions). Origin line: composed fill-class render, δ/palette selected by banked census; inherited: strapwork-bands + palette (M249) machinery, published pic-3-6-3-6 substrate; unproven pending user visual evaluation. Context: Phase 5 of the pane-rebuild program — ALL THREE PROTOTYPES NOW BUILT; Phase 6 publish next. Report: .scratch/pane-rebuild/p3-entry/REPORT.md (285 ln).
- 2026-12-02 — **M286: Hankin theta-field extreme columns — first alternating-contact-angle card `ah-col-20-80` (AH-5, fast-tier landing 7c2246f amended with orchestrator pin surgery; from the ah-col-20-80 worktree at base 9708b26 = M285 tip, no rebase; registry 249→250, memberships 344→345, islamic 39→40, Islamic tab 32→33; suite 2,792→2,797 expected [+5 = the hankin_hex_field_ah5 kit], 0-warn).** The θ-field program's first card (user directive 2026-12-02, AH-BRIEFS.md AH-5; design record ORIGINAL-AVENUES.md): contact angle as a spatial FIELD instead of Kaplan's one global scalar — 6³ hexagon substrate, column coloring c(m,n)=m mod 2 on a rectangular 2-hexagon supercell (basis [(3,√3),(0,√3)]; class 0 θK=20° at (0,0), class 1 θK=80° at (3/2,√3/2), δ=0 one-point): straps run straight through flat edges within a column and kink by 60° at every slanted inter-column edge — the θ-field signature joint, the largest bend of the round, both angles outside the documented 30–67.5° sweep. STITCH architecture: per-class PUBLIC `build_cells` calls + `Cell.seed` remap (lattice.rs pub fields) — ZERO hankin.rs edits, no conflict with the strong-tier θ-field engine job (which owns the engine). Lattice-kind correction (honesty-test-driven): Rectangular, not the brief's Hexagonal guess — orthogonal certificate u=(3,0), v=(0,√3), |u|²=9≠|v|²=3, no 60°/120° basis exists. Kit gates 5/5: per-class completeness (both classes fully pair at 20°/80°), partition exactness, sliver census clean (min face area 0.0752/0.3317, min interior angle 20.000° — no slivers at the extreme angles), byte-determinism (flag-free export 251,327 B, FNV-1a-64 0xa49a3e6064dd93f3, two CLI runs + in-process route identical), distinctness vs kit-internal uniform baselines through the same stitch 19.44% / 20.50%. **Strapwork-override probe (orchestrator-mandated mid-flight after the main-tree finding that `--strapwork DEG` is LIVE on lattice hankin cards — hankin-3-6-3-6 s45≠s60): case (ii) CONFIRMED on this card — the flag overlays a uniform contact angle and does not depict the stored per-class θ-field (s45/s60 byte-different from each other AND from flag-free); all pins and the distinctness matrix are built on FLAG-FREE exports.** Fast-tier verdict (user-directed capability test): PASSED — the worker self-resolved the probe, corrected the lattice kind with a certificate, delivered a clean-scope landing (forbidden files untouched; the 4 stale forbidden-file count pins finalized by the orchestrator in this amend). Full report: .scratch/pane-rebuild/ah5-col-20-80/REPORT.md. Context: AH-BRIEFS.md AH-5; Job 1 (strong tier, 4 tricolor/column cards) + AH-6 in flight; pane posting queued behind the clear-out.
- 2026-12-02 — **M287: experimental pane removal of P2+P3 per the user's library-denominator evaluation ruling (pane 6 → 4; machinery fully retained; worker landing 05b8bf3 rebased onto the M286 tip as a73a99e — clean, orchestrator M-number assigned at pick; 5 files +47/−1,907; suite 2,797→2,789 expected [−8 = the two removed test kits], 0-warn).** USER RULING 2026-12-02: serious evaluation against the LIBRARY denominator (named registry cards), not pane-internal deltas — verdicts: **P2 `exp-theta-search-hex-two-point` indistinguishable from the 'hankin two-point hex weave' card** (its `--decoration outline` ink is θ-INDEPENDENT — the published classic midline graph renders at every θ/δ token; the two-point machinery is real — tokens DO reach pattern-mode renders at 97.42% between extremes — but the entry never rendered it; class (a)); **P3 `exp-pic-bands-d90` = registry flags on its OWN substrate card** pic-3-6-3-6 (δ=90 bands partition structurally disjoint from the khatam classic — 2,546 six-vertex bands vs 1,968 triangles + 1,074 hexagons — but the same 3-tone kagome gestalt; class (a)); **P1 `exp-girih-qp-interleave` HELD** (the evaluation's wrong denominator was the periodic 10-fold girih-star-cross, 28 tiles, 99.02% raster delta; against its OWN substrate girih-quasiperiodic: same 342 filled regions + a NEW 9,910-stroke layer, 100.0% of whose line midpoints lie strictly inside region interiors — rosette medallions + interstitial stars, 0% boundary re-trace — verbatim the user's composition ruling; class (b)/(c)). Removed: both ExpEntry rows, the two_point_p2/pic_bands_p3 kits (−1,520 test ln), walk/detail/listing pins re-threaded 6→4, P3's gui canvas test. PROTECTED and grepped-present (pillar-2): all CLI flags, PaneFlags two_point vocabulary (pane_flags_two_point_tokens kept — the only live coverage of the user-protected parse arms), girih_qc_weave.rs, the second medallion weave-table row, all P1 tests; zero dangling entry-id refs. Evidence: .scratch/pane-rebuild/p23-removal/REPORT.md; evaluation battery in .scratch/gui-pane/ (ENTRY-RECLASS.md, ORIGINALS-INVENTORY.md). Context: Phase 7 of the pane-rebuild program; pane clear-out to penrose-only + the AH θ-field postings queued next (ORIGINAL-AVENUES.md / AH-BRIEFS.md; the fast-tier AH-5 landed as M286).
- 2026-12-02 — **M288: Hankin theta-field mid columns `ah-col-35-60` — the second alternating-angle card (AH-6, fast-tier landing [worktree tip] rebased twice through M286/M287 with full orchestrator pin reconciliation; 17 files +~750/−55 net of the rebase; suite expected 2,789→2,793 [+4 = the hankin_hex_field_ah6 kit] at its tip [2,789 = 2,797 M286-tip − 8 P2/P3 kit tests; the pre-insurance check also caught the both-lines rebase silently eating the AH-5 classification arm's closing — syntax error, repaired from the b32beb3 reference before the suite ever ran], 0-warn).** 6³ hexagon substrate, column coloring c(m,n)=m mod 2 on the rectangular 2-hexagon supercell, class 0 θK=35° (the UNTESTED 30–45° transition — measured: truncated-12-gon core, area 1.8501324120, min interior angle 110.000°), class 1 θK=60° (the classical {6/2} hexagram register), δ=0 one-point, 25° kinks at every slanted inter-column edge; straight straps run vertically within columns. STITCH architecture (per-class public `build_cells` + `Cell.seed` remap; zero hankin.rs edits). Kit gates 4/4: completeness both classes, partition exactness (Σ = 3√3/2, diff −4.4e-16), byte-determinism (flag-free 251,327 B, FNV-1a-64 0x82c7fbb4c05c81bf), distinctness vs kit-internal uniform baselines (engine-raster 15.2%/9.7%; PIL route 64.2%/48.1%). Strapwork probe: case (ii) CONFIRMED (flag overrides; all pins flag-free; s45/s60/flag-free mutually byte-distinct). Registration mirrored at every hankin-hex-two-point site incl. the browse §3 section-key match arm ("Hankin θ-field (two-angle column alternation)"), shape_separation collapsed census 44→46 rows (rebase had silently dropped AH-6's 44→45 declaration bump while keeping both AH rows — caught by orchestrator row-count census, 46 declared = 44 base + 2 AH cards), NEVER_CLEAN_60 35→37 ("odd"), ISLAMIC_IDS 39→41, lib.rs scope-gate test renamed _the_41_, docs (README/INDEX/TAXONOMY/DESIGN 109→111/islamic.md/aperiodic.md) at true post-AH-5+AH-6 values, forbidden-file count pins escalated by the orchestrator (ui.rs sweep 251, islamic 41, browse 41, §3 17 ×2, sums 41/34, tab len 34; app_ui 346, vec slot 34, ("Islamic", 34)). Full report: .scratch/pane-rebuild/ah6-col-35-60/REPORT.md. Context: AH-BRIEFS.md AH-6; Job 1 (4 θ-field cards) in flight; pane surgery (penrose-only clear-out + exp-ah postings) queued.
- 2026-12-02 — **M289: Hankin θ-field engine `build_cells_theta_field` + the four-card AH set `ah-col-45-60`, `ah-col-30-60`, `ah-3col-30-45-60`, `ah-3col-45-60-67p5` — strong-tier Job 1 of AH-BRIEFS.md (worker landing rebased + collapsed onto the M288 tip as a5ddb2e, ff-merged clean; 19 files +1,425/−52; orchestrator surgery 19 edits across the 4 forbidden files at merge; suite 2,793 → 2,803 expected at the merged tip [+5 kit tests run, 3 ignored], 0-warn).** ENGINE (pillar-2): `build_cells_theta_field` in hankin.rs (+129 ln) — per-class θ-fields as a first-class engine path: each seed class carries its own contact angle θK, the θ-search/family machinery generalizes from one uniform angle to a per-class field. CARDS (hankin_hex_field.rs +250 ln, STITCH lineage): two-angle columns (45°/60°, 30°/60°) + THREE-angle tricolor columns (30°/45°/60° on the c=(m+2n) mod 3 coloring, 45°/60°/67.5°) — the tricolor classes realize the corrected Avenue-B bipartite analysis (tricoloring realizable, 2-color impossible on 6³). SHAPE-WEIGHTS NO-SWAP (the finding): Job 1's 3col windows collide with the M273 two-tone injectivity contract; CP-SAT proves BOTH full palette-preservation AND slot-parity-preservation INFEASIBLE (hopless 12-gon/triangle witness), k≤4 exhaustive-empty → `SHAPE_SLOT_WEIGHTS` untouched byte-for-byte, M273 pins provably intact; the two windows land as a closed, count-pinned `PALETTE_COLLISIONS` exemption in shape_separation (fail-closed: unlisted cards still fail on collision). Distinctness: 15-pair matrix all-distinct, minimum pair ah-col-45-60 vs ah-col-30-60 at 15.1970% with the structural explanation (diff-stripe autocorrelation at exactly 72 px = the 3-unit alternating-column lattice; 85% pixel agreement inside the shared-60°-column regions). Rebase record: 10 conflict files resolved to base+4 arithmetic — registry 255, memberships 350, islamic 45, Islamic tab 38, LATTICE 115 (the worker's catch: 111+4, each AH card is a lattice table), NEVER_CLEAN_60 41, ISLAMIC_IDS [45], COLLAPSED 49 rows; §3 contiguity preserved by registering all six θ-field cards at the END of the §3 run (before the §4 najm block). Surgery finding: tess-core `islamic_specs()` is a hardcoded subset fixture registry — the 4 cards added there in register order (fixture comment 37→42); browse.rs count pins escalated +4 (fixture-family 42, §3 21 both views, on-tab 36). Full report + evidence corpus (flag-free canonical exports, decorated-strap45 study, matrix/structural scripts, CP-SAT proof package): .scratch/pane-rebuild/ah-field/REPORT.md. Context: Job 1 of 6 AH briefs; the pane surgery (penrose-only clear-out + six exp-ah postings per PANE-SURGERY-BRIEF.md) is the next dispatch, then user evaluation.
- 2026-12-03 — **M290: rays-only presentation for the six AH θ-field cards (USER DIRECTIVE 2026-12-02: "the hexagons used in the construction and measurement of the midpoints should be removed, leaving only the polygons produced by the rays") — strong-tier substrate-suppression job (c500c76 ff-merged onto the M289 tip; 15 files +975/−250; suite 2,803 → 2,805 expected [+2 net: 3 new witness tests, 1 rename-absorbed], 0-warn).** ROOT CAUSE: no literal hexagon paths existed — all 7 per-tile stitch faces of a hexagon shared `seed = class id`, so each hexagon painted as a flat class-colored blob; the paint layer cannot separate ray-edges from substrate-edges. MECHANISM (structural, engine-level): new entry `hankin::build_cells_ray_faces` lays the paired rays of every lattice instance jointly (`infer_segments`/`arrangement_faces` untouched, empty tile ⇒ no boundary curves), one face per lattice orbit (quantized-centroid floor + minimal cyclic rotation key), asserting Σ orbit areas = |det lattice| as the plane-tiling witness (k = 3 closes on all six cards first try). All six cards (`ah-col-20-80`, `ah-col-35-60`, `ah-col-45-60`, `ah-col-30-60`, `ah-3col-30-45-60`, `ah-3col-45-60-67p5`) rewired to emit merged ray-faces — the ornament polygons ARE the tile set (khatam/weave precedent). VERIFICATION (all programmatic): classic identity (`hankin-3-6-3-6` export byte-identical, md5 bf918521…; all classic kits green via full suite); coverage contract exact on all six (Σ = |det| ≤ 2 ulp; torus edge parity all classes ×2; 6,561 fine-grid samples covered exactly once, 0 nudges; clipped-area rel ≤ 1.23e-16); determinism (six flag-free double exports byte-identical, MD5/FNV/byte counts re-banked in kit pins); shape census 1,209 → 537 face paths per card, 0 hexagon-scale 6-gons, 4 congruence-cluster colors; distinctness 15/15 with substrate masking GONE (old min pair 45-60 vs 30-60: 15.20% → 62.38%; new min pair col-35-60 vs col-45-60 at 14.0091%); shape_separation COLLAPSED tuples re-measured under ray-face emission (3col-30-45-60 (3,4), 3col-45-60-67p5 (2,4)), PALETTE_COLLISIONS re-derived to 3 entries [(3col-30-45-60,1), (col-35-60,1), (col-45-60,1)] — kit green. FLAKE ROOT-CAUSED en route: `run_preview_job_miss_self_heals_store` = the self-heal store write gated by `WARM_CARD_CAP_SECS` = 30.0 s WALL-CLOCK (ui.rs:1185), legitimately exceeded by star-cross's canonical render under ambient load 26–50 → the known-flake fix (count-basis or async write) is banked as a separate job; characterization + evidence chain in .scratch/pane-rebuild/ah-rays-only/REPORT.md §6. Consequence for the experimental pane: all six exp-ah entries' note pins re-source from this landing's exports (pane-surgery follow-up pass, next). Context: user evaluation set growing — ah-check ×3 (5a7d00a) and ah-hsq ×2 (c429107) queued for rebase + emission adaptation onto this tip, then pane 7 → 12 and user visual comparison.
- 2026-12-03 — **M291: experimental pane surgery — clear-out + six AH θ-field postings, pane 4 → 7 (worker-tier pane job, two passes, ff-merged onto the M290 tip `eafea3d`; 4 files +390/−856; suite expected 2,805 → 2,800 [−5: the `qp_interleave_p1` kit deleted with the P1 phase], 0-warn).** PASS 1 (clear-out, per the 2026-12-02 disposition ruling): the three remaining pre-rebuild entries (exp-armchair, exp-hat, exp-girih-qp-interleave-p1) removed from the pane; `tess-tilings/tests/qp_interleave_p1.rs` deleted (all removed machinery stays shipped and registered — pane removal only); zero dangling functional refs (flagged out-of-scope comment touches in `girih_qc_weave.rs` only). PASS 2 (postings + re-pin): the six flag-free AH θ-field cards posted after exp-penrose-motif22e-orbits with per-entry origin lines (creative derivation vs inherited machinery), provenance, and unproven status — all `flags: ""` per the strapwork law (decorated exports can never show a stored θ-field); the nine `PIN-PENDING-SUBSTRATE-FIX`/`PCT-PENDING-SUBSTRATE-FIX` placeholders staged in pass 1 resolved from the M290 rays-only exports (6 byte/FNV/size note pins MATCH the substrate job's banked pins byte-for-byte; penrose pin unchanged 189,031 B / f508607961bc9dfd, confirming M290-unaffected; 3 percentages re-sourced from the post-fix distinctness matrix — 20-80 baselines 0.787365/0.787956, closest pairs 14.0091% (45-60 vs 35-60) and 59.4345% (30-60 vs 35-60)). FINAL 21-pair census on rays-only renders: 21/21 byte-distinct and pixel-distinct (Chrome-rasterized, any-channel |Δ|>10); pane minimum ah-col-35-60 vs ah-col-45-60 at 14.0091% (the pre-fix 8.2812% minimum was substrate-masking; 45-60 vs 30-60 now 62.38%); every AH card = 537 fill-face paths, 4 congruence-cluster colors, 0 hexagon-scale 6-gon fills. Pane tests re-threaded in both UIs (walk/listing/detail/tab-bar, entry census prose); `pane_census.py` made N-generic for the coming 7→12 pass. Targeted: tess-core experimental 13/0, tess-gui exp 4/0, tess-tui exp 68/0. Next: ah-check ×3 and ah-hsq ×2 postings (pane 7 → 12, 66-pair census) once their rebases onto the rays-only mechanism land; then GUI relaunch and user visual comparison.
- 2026-12-03 — **M292: AH-7 checkerboard θ-field family — `ah-check-30-60`, `ah-check-45-60`, `ah-check-20-80` (USER DIRECTIVE 2026-12-02 arrangement ruling: "the arrangement of the contrasting tiles is better in the theta-field tricolor sweep, where the two types of tiles are arranged in a 'checker board' pattern (rather than simply in just alternating columns, as in the other new tilings)" — fast-tier job, two passes: build + rebase onto the M290 rays-only mechanism; ff-merged onto the M291 tip `e4bc8db`; 18 files +1,547/−437 approx; suite expected 2,800 → 2,805 [+5: the `hankin_hex_field_ah7` kit], 0-warn).** GEOMETRY: one shared 6³ tricolor substrate (corrected Avenue-B analysis: a true 2-color checkerboard is impossible on 6³ — the hexagon-face adjacency dual is the triangular lattice with 3 pairwise-adjacent hexagons at every vertex; the proper tricoloring c(m,n) = (m+2n) mod 3 IS realizable with ZERO same-class adjacency — every hexagon's 6-neighbor ring alternates the two other classes; that zero-same-adjacency interleave is the "checkerboard" quality the user prefers). THREE θ MAPPINGS on the same substrate — class 0 → θa (islands, never adjacent to another class-0 hexagon), classes 1+2 → θb: 30-60 (maximal register contrast: edge-of-transition vs classical {6/2}), 45-60 (softer pair — isolates the arrangement effect), 20-80 (extreme pair, both proven fast-tier acute registers). MEASURED CHECKERBOARD CENSUSES (kit gate 3, per card): class populations [17,16,16], θa density 0.3469 (≈1/3), 32 ring-alternation verdicts, 17 θa islands, 96 class-1↔2 same-θ adjacency endpoints — minimum same-tone-adjacency two-tone design on this substrate at the 1/3–2/3 split. EMISSION: `build_cells_ray_faces` (M290 rays-only mechanism) with `theta_e = [90−θa, 90−θb, 90−θb]`; merged partition Σ = 9√3/2 exact, torus edge parity 30/36/36 classes all ×2; p6m measured by the class-tagged D6 probe. REGISTRATION: §3 end-of-run before the §4 najm block (tab contiguity preserved); NEW method string "Hankin θ-field (tricolor two-tone checkerboard)" with its browse.rs section-key arm; vertex config 6.6.6. PINS: tess-tilings lib.rs (registry 258, memberships 353, Islamic tab 41, ISLAMIC_IDS 48, NEVER_CLEAN 44 — all three cards "odd"), lattice 118; orchestrator surgery: browse.rs islamic_specs fixture +3 rows in register order + §3 census 21→24 (both views) + fixture-family 45 + on-tab 39, tess-gui ui.rs (registry sweep 258; islamic family/cards/sum 48; live §3 24; on-tab 41 + §3 24 + partition 41 + stale prose), tess-tui app_ui.rs (memberships 353, per-tab vec slot 41, tab bar (Islamic, 41)), README census 258/353 ×2, islamic.md heading 48. COLLAPSED +2 (ah-check-45-60/20-80 measured (2,3); ah-check-30-60 does NOT collapse — its 6-gon core stays visible under both render keys, honest estimate-vs-measured flag); PALETTE_COLLISIONS +1 (ah-check-45-60). DISTINCTNESS re-derived under rays-only emission (pre-fix numbers carried substrate masking): mutual min 0.3458 (30-60 vs 45-60), col min 0.6269 (vs ah-col-30-60), sweep min 0.2248 (vs ah-3col-30-45-60), uniform min 0.2091 (vs uniform 60°) — floors held with headroom. DETERMINISM: byte/FNV export pins now REAL (post-fix): 0x211ac/0x26a93/0x26a93 bytes + 3 FNVs. Docs: 3 per-tiling pages + islamic.md catalog rows. Next: AH-8 rebase (hexagons + squares substrate, 2 cards) onto this tip, then pane pass B (7 → 12, 66-pair census) and the user's full visual comparison.
- 2026-12-03 — **M293: AH-8 orthogonal-hexagon substrate family — `ah-hsq-60-60`, `ah-hsq-60-90` (USER DIRECTIVE 2026-12-02: "try arranging the hexagons in an orthogonal grid (which produces a complementary square tile in the corners between the hexagons). those squares can, in turn, also be divided by rays bisecting each side (similar to the hexagons), producing an interesting secondary tiling pattern" — fast-tier job, two passes: build + rebase onto the M290/M292 tips; ff-merged onto the M292 tip `8f1e601`; 17 files +1,160/−71; suite expected 2,808 → 2,814 [+6: the rewritten `hankin_hex_field_ah8` kit], 0-warn).** SUBSTRATE (the user's orthogonal arrangement, fully derived): stretched flat-top hexagons — vertices (±3/2, 0), (±(3−√3)/2, ±√3/2), interior angles 90° at E/W vertices and 135° at the four oblique vertices — on the SAME rectangular lattice ⟨(3,0),(0,√3)⟩ the whole AH program uses; the square condition v − c = h forces exact 45°-rotated squares (side √(3/2)) at the cell centers, edge-to-edge with the hexagons; per lattice cell 1 hexagon + 1 square, Σ area = 3√3 = |det| EXACT; vertex types (6,6,4) and (6,6,4,4) (NOT 6³ — a genuinely new substrate for the family); hexagons chain vertically sharing horizontal edges, every slant edge shared by exactly one hexagon and one square. TWO CARDS: `ah-hsq-60-60` (θH = θS = 60° — one continuous strap system flowing through hexagons AND squares, the classic single-system Hankin look) and `ah-hsq-60-90` (hexagons 60°, squares 90° perpendicular side-bisection — each square quarters into 4 congruent mini-diamonds, literally the user's "interesting secondary tiling pattern"). EMISSION: `build_cells_ray_faces` per-class through public APIs (M290 mechanism, AH-7 pattern), seeds = congruence cluster; merged face censuses measured (60-60: 5 orbits [2 hex 1.0209, 2 oct 0.9510, 0.5490, 1 dodec 1.6543], min angle 60°, exact runs; 60-90: 4 orbits [2 hex 1.1582, 1 oct 1.2255, 1 dodec], min 60°); fine-grid 3,225 samples 0 wrong; byte/FNV determinism pins REAL post-fix (128,195 B / 0x6da27bb73b27c905; 107,315 B / 0x0341833bef7eadc6). REGISTRATION: after the ah-check block, §3 end-of-run before §4 najm (tab contiguity); same method string as the θ-field family (existing browse.rs section-key arm covers). PINS: registry 260, memberships 355, Islamic tab 43, islamic 50, NEVER_CLEAN 46 (re-measured 1,212/1,044 odd vertices under ray-face emission), lattice 120, browse fixture 47 rows, §3 26 both views, README (total/memberships/per-tab/family-table), islamic.md heading 50, ui.rs 260/50/26/43, app_ui.rs 355/43. SHAPE-MODE: the pre-fix "4 shape classes share 3 colors" failure on ah-hsq-60-90 re-ruled under the ray-face population — COLLAPSED 3→4 (60-60 only) and BOTH cards enter PALETTE_COLLISIONS (closed exemption, fail-closed, M289/M290 precedent). ENGINE LIMITATION documented (not bypassed): θ pair [90,90] and `uniform_baseline(80.0)` panic at hankin.rs:717 (k = 6 orbit-closure witness) — the sweep is restricted to [30,45,60]; the two registered cards are unaffected. Distinctness: u80/u90 baselines dropped (same panic); 60-60 vs u60 comparison skipped by design (60-60 IS the uniform-60 construction on this substrate). Docs: 2 per-tiling pages + islamic.md rows. Next: pane pass B — add ah-check ×3 + ah-hsq ×2 to the experimental pane (7 → 12, 66-pair census), GUI rebuild, relaunch, the user's full 12-entry visual comparison.
- 2026-12-03 — **M294: pane pass B — the five new AH families posted, experimental pane 7 → 12 (pane job pass B, ff-merged onto the M293 tip `e5582db`; 3 files +218/−34 approx; suite expected 2,811/0/3 unchanged [pane tests re-threaded, not added], 0-warn).** Five flag-free entries appended after the six ah-col/3col postings, each with honest origin/provenance/unproven status and `flags: ""` (strapwork law): `exp-ah-check-30-60`, `exp-ah-check-45-60`, `exp-ah-check-20-80` (AH-7 tricolor two-tone checkerboard — origin: creative derivation on the corrected Avenue-B tricolor analysis + the user's 2026-12-02 checkerboard arrangement directive; inherited: Hankin contact machinery, stitch composition, the published 6³ substrate) and `exp-ah-hsq-60-60`, `exp-ah-hsq-60-90` (AH-8 orthogonal hexagon+square substrate — origin: creative composition, the v−c=h orthogonal arrangement + per-class θ through the ray-face engine; inherited: Hankin machinery, ray-face emission). Entry note pins sourced from the landed AH-7/AH-8 reports (check-30-60 135,596 B / 0x5171c68470bdb8ce; hsq-60-90 107,315 B / md5 42ab2c5b…; etc.) — fresh 480×480 flag-free double exports of all 12 entries: 24/24 byte-identical pairs, all 7 pass-2 pins reproduced byte-for-byte, all 5 new pins match their reports exactly. 66-PAIR CENSUS (12 entries, Chrome-rasterized): 66/66 byte-distinct and pixel-distinct; minimum pair ah-col-35-60 vs ah-col-45-60 at 14.0091% (32,277 px) — the pass-2 minimum preserved; all 15 AH-AH pairs reproduce pass-2 exactly to the pixel (render-path stability evidence). Face census on the 5 new renders: expected orbit classes only (9-face checks; hsq 5/4 orbits; the 1.6543285245 dodecagon orbit identical across both hsq cards), no substrate 6-gon fills. Both UIs' pane tests re-threaded (walk/listing/detail/tab-bar (12), flags-test walk, entry census prose 260/355 corrected in the module doc). Targeted: tess-core experimental 13/0, tess-gui exp 4/0 + pane 11/0, tess-tui exp 68/0 + pane 5/0. The full 12-entry comparison set (penrose motif-22e orbits + 6 column/tricolor θ-fields + 3 checkerboard + 2 hexagon+square, all rays-only) now awaits user visual evaluation on the experimental tab.
- 2026-12-03 — **M296: AHO2 — extended-ray high registers + the closing octagon checkerboard, `ah-oct-70`/`ah-oct-80`/`ah-oct-50-70` (USER DIRECTIVE 2026-12-03: "generate a few at higher contact angles... 70 and 80 degrees. and, now, apply the 'checkerboard' approach previously mentioned where alternating octagons use a different contact angle. try combinations like 70 and 80 degrees alternating, 50 and 70 degrees alternating, 30 and 70 degrees alternating" — strong-tier job; ff-merged onto the M295 tip `a81b8f6`; 20 files +999/−61; suite expected 2,820 → 2,830 [+10: the `hankin_oct_field_cb` kit], 0-warn).** CARDS: uniform `ah-oct-70` and `ah-oct-80` both CLOSE (at a uniform shared midpoint the two inward rays are exact colinear negations — the engine dedups them into one through-ray, the same law that closes 45/60/30; the k=6 orbit-closure witness never fires; 6 merged faces/cell; Σ = |det| = 3+2√2 ≤ 2 ulp; δ=60 refuses honestly); checkerboard `ah-oct-50-70` closes on the parity supercell ⟨(2L,0),(0,L)⟩ (28 merged faces, Σ = 2(3+2√2) EXACT; TRUE 2-color checkerboard — the octagon axis-edge adjacency graph is the square lattice, bipartite: every edge-sharing pair opposite class, the 4 diagonal neighbors across gap squares same class, class density exactly 1/2, unlike the 6³ substrate where the ah-check family needed the tricolor). MIXED-MIDPOINT SCIENCE (the brief's key deliverable, REPORT §2): the 8-arm angle multiset at a mixed midpoint pinned in closed form {2θa×2, (θb−θa)×4, (180−2θb)×2} — analytically AND via the 28-face interior-angle census (20°/40°/100° ×16 for 50-70); gap-square parity confirmed programmatically (every gap square borders exactly 2 class-0 + 2 class-1 octagons; diagonal pairs share parity). TWO GENUINE REFUSALS documented, never bypassed: `cb(70,80)` — the mixed midpoints produce four 10° sliver arms the 1e-9-quantized greedy pairing strands through k=6 (area closes at k=3 but `assert!(complete)` fires; panic captured verbatim in the REPORT); `cb(30,70)` — strands on distance-0 colinear degeneracies elsewhere in the global arrangement (uniform controls cb(a,a) fail the other gate: "never closed to |det| within k=6"); both dropped per the drop-and-document rule, engine rescue QUEUED as a separate additive-only investigation (hard constraint: landed cards byte-identical). Engine `hankin.rs`: ZERO non-doc diff lines (re-verified post-rebase; the M295 kit's landed byte/FNV pins unmoved). SHAPE-MODE (tip guard, measured not guessed): `ah-oct-70` clean 3/3; `ah-oct-80` shares 1 tone (like `ah-oct-60`) → PALETTE_COLLISIONS 7→9; `ah-oct-50-70` shares 2 tones AND collapses under the old key (5→7) → COLLAPSED 52→53 (header 51→53 — stale at the tip, fixed). Worker self-corrections en route: browse fixture is a hand-built 44-row subset, not the registry (family 50→53, on-tab corrected 49→47); tess-gui/tess-tui suites are `--bin` not `--lib`. Distinctness: loosest pair `ah-oct-70` vs `ah-oct-80` = 0.1350 — flagged honestly for the visual evaluator (the two registers differ by 10° of emission angle; pane-level culling is the user's call). PINS: registry 266, islamic 56, memberships 361, Islamic tab 49, §3 32 both views, browse fixture 53 family / 47 on-tab, lattice 126, NEVER_CLEAN 52, survival census 263→266, README/INDEX/TAXONOMY/DESIGN/islamic.md/aperiodic.md swept. Next: pane pass C posts all six octagon cards (45/60/30/70/80/50-70), pane 12→15, 105-pair census, GUI relaunch, user batch review. M297 PANE PASS C (orchestrator-direct — three subagent dispatch attempts died on backend ECONNREFUSED): the six AHO extended-ray octagon cards posted to the experimental pane, 12 → 18 — exp-ah-oct-45/60/30 (M295 trio) + exp-ah-oct-70/80/50-70 (M296 trio), all flag-free, origin lines per the pillar-3 taxonomy (inherited: published 4.8.8 substrate + Hankin contact + build_cells_ray_lines; creative: the extended-ray θ-field treatment, the register axis, the true-2-color checkerboard), notes carrying the sourced byte/FNV pins (fresh renders reproduce all six exactly), the shared 144,202-B topology note (60/70/80), the honest ah-oct-70-vs-80 0.1350 distinctness flag, the ray-law provenance (refuted full-line reading → literal stop-at-first-meeting), and the 50-70 mixed-midpoint science. Both UIs re-threaded: roster tests pin 18 ids ending exp-ah-oct-50-70, TUI tab bar EXPERIMENTAL PANE (18), flag-free walks extended 0..10 → 0..16 (wrap-back assertions follow the new last entry). 153-pair census (N-generic, Chrome-rasterized, `passc/census-final.txt`): 153/153 byte+pixel distinct; the 66 pass-B values reproduce exactly (spot-checked to the pixel); the pass-B minimum ah-col-35-60 vs ah-col-45-60 14.0091% remains the global minimum; ah-oct-70 vs ah-oct-80 22.1107% is the new octagon tightest pair (flagged). Verification: cargo check --workspace --all-targets 0 warnings; tess-core experimental 13/0; tess-tui --bin exp 68/0; tess-gui --bin exp 4/0. INTEGRATION FIXES (insurance round 1, partial log before a load timeout — both the worker's abandoned +5-plan leftovers): `family_census_matches` pinned 58 (5-card arithmetic) vs 56 actual → 56; `ISLAMIC_IDS` never extended with the 3 landed cards (53, array len const + in-body `assert_eq!(len, 53)` + test name `..._the_53_islamic_ids` + "50-card census" prose) → 56 everywhere, test renamed `..._the_56_islamic_ids`; full `cargo test -p tess-tilings --lib` re-run green 2,165/0 (the worker's 7-guard subset missed both surfaces — lesson reiterated: enumerate EVERY assert in EVERY census test body, including array-len consts and in-body len pins). PREVIEW-STORE FIX (user bug report 2026-12-03: "cached tiles with the default coloring scheme not loaded from disk — fresh start slowly populates as if computed"): ROOT CAUSE — the L2 preview store went cold at a render-law bump: `RENDER_LAW_VERSION` is a compile-time content hash of paint.rs+raster.rs+previews.rs (anti-staleness by design), a landing edit re-keyed every row, and nothing re-warmed — the store held 260 stale-law orphans + 93 self-healed rows (visited cards only), so every fresh start live-generated nearly everything. FIX: `tess-tui warm` re-rendered the store (167 rendered + 95 validated hits = 262 rows, 1 load-capped exclusion, 0 failed, 260 orphans pruned); PROOF: warm run 2 = 0 rendered / 262 hits / 48.5s wall (vs 21 min cold) — fresh starts now load from disk in ms per card. POLICY: previews/ is a machine-local cache (invalidates on every law bump, rebuilt by warm) — the M276-era checked-in PNGs are removed from the index and `previews/` is git-ignored; the landing protocol gains the rule: any landing touching paint.rs/raster.rs/previews.rs re-runs `tess-tui warm` before push. Non-default coloring modes are never stored (default-mode rows only, by design).
- 2026-12-03 — **M295: AHO — extended-ray Hankin θ-field on the orthogonal octagon grid, `ah-oct-45`/`ah-oct-60`/`ah-oct-30` (USER DIRECTIVE 2026-12-03, corrected mid-message from hexagon to octagon: "try placing the octagons in an orthogonal/rectangular grid. these leaves a secondary pattern of smaller squares at the corner of each octagon. 'extend' the rays both inside the octagon (until they meet other rays), and outside the octagon (where the edge of the octagon is at a multiple of 45deg) until it meets a ray from an adjacent octagon" — strong-tier job; ff-merged onto the M294 tip `7b1075f`; 17 files +1,521/−61; suite expected 2,814 → 2,822 [+8: the `hankin_oct_field` kit], 0-warn).** SUBSTRATE: the classic truncated-square tiling 4.8.8 — regular octagons (side 1) on the square lattice ⟨(1+√2,0),(0,1+√2)⟩, |det| = 3+2√2 EXACT; four 45°-rotated gap squares (side 1) at the corners where four octagons meet (the user's "secondary pattern of smaller squares"); octagon class byte-reused from the registered hankin-4-8-8 machinery; vertex config 4.8.8. RAY LAW — the orchestrator's brief proposed realizing the rule as full straight lines through every midpoint (verified equivalent at θ=45°: axis-edge outward continuations coincide with the neighbor's own inward rays; the four gap-square midpoints' lines x=±1/(2√2), y=±1/(2√2) inscribe an axis-aligned square in each gap — MEASURED exactly: the θ45 gap face is exactly 1/2 = the inscribed square). THE WORKER REFUTED the full-line reading at θ=60/30: line directions there (15°/75° family) have irrational intercept ratios against the lattice → the parallel-line family is DENSE, not locally finite — no finite face complex exists. IMPLEMENTED INSTEAD: the user's LITERAL rule — rays extend from midpoints and STOP AT FIRST MEETING (global greedy pairing + midpoint-slot dedup + intrinsic-anchor orbit merge); the new additive engine entry `hankin::build_cells_ray_lines` (hankin.rs +319) keeps `infer_segments`/`arrangement_faces` untouched and closes all three registers at k=3; Σ orbit areas = |det| ≤ 2 ulp (6 faces/cell), classic cards byte-identical (hankin-3-6-3-6 md5 bf918521…, both hankin-4-8-8 cards cmp-identical; an initial apparent diff was the battery's own missing --width/--height flags — aspect, not content). MEASURED: θ45 gap face exactly 1/2 (inscribed axis square — all faces exact Q(√2)); θ30 gap exactly (√3−1)/2; δ=60 refusals 1088/1088/1248 odd vertices (NEVER_CLEAN 46→49); flag-free double-export determinism byte+FNV pins; distinctness matrix worst pair 0.3252 ≥ 0.2 floor. PINS: registry 263, islamic 53, memberships 358, Islamic tab 46, §3 29, browse fixture 50 rows, lattice 123 (roster), NEVER_CLEAN 49; README/INDEX/TAXONOMY/DESIGN/islamic.md/aperiodic.md swept — stale counts zero. The three cards join the experimental pane next (pane pass C, 12 → 15). Context: the outside-extension rule is the first cross-boundary ray capability in the AH program — rays are no longer confined to their own tile. SHAPE-MODE (integration fix, insurance round 2): `ah-oct-60`'s window shares one tone across two of its three merged orbit classes (6/8/16-gon faces) → `PALETTE_COLLISIONS` 6→7 with the count-pinned closed exemption (`ah-oct-60`, shared 1), per the M289/M290/M293 precedent; `ah-oct-45`/`ah-oct-30` measured clean (3 classes / 3 colors) and none of the three collapses (old vertex-count key = geometric classes = 3), so the COLLAPSED census is untouched; probe verified all three cards' shape censuses programmatically before pinning (fail-closed: only the measured collision entered the list). The insurance round-1 catch (`family_tag_survival_census.rs` registry pin 260→263) is folded into this landing too.
- 2026-12-04 — **M298: strap-line render style — `--strap-lines` classic-Hankin boundary linework as an export flag (USER RULING 2026-12-04, verbatim: "pure strap lines, classic hankin, but do color the resulting polygons per the different 'color mode' rules" — worker-tier job, ff-merged from the strap-lines worktree at base 1c6dc7d = M297 tip, no rebase; 6 files +566/−17; suite 2,830 expected FLAT on registry counts [render feature, zero tiling changes: tess-core 247 passed incl. 3 new strap-line tests, tess-tui --bin 180 incl. the gate + pin tests, tess-gui exp 4, hankin kits 18 green], 0-warn).** MECHANISM: face boundaries stroked as THIN pen lines at `STRAP_LINE_STROKE_FACTOR = 0.3` × the base border stroke (paint.rs — deliberately below every annotation factor: marks 0.75, insets 0.6), ink unchanged (BORDER), fills exactly the active color mode's own law — one law, two surfaces: tess-core svg.rs additive entry `render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines` (the D4 entry delegates off-state, byte-identity BY CONSTRUCTION — no existing signature touched) and raster.rs `raster_strap_lines` (the grout network is already the one-cell hairline form, surface byte-identical to `raster`, pinned by an 8-mode identity test). tess-tui: `--strap-lines` flag + named refusals (`--decoration`/`--strapwork-bands`/`--dual-overlay` replace the tiling render; `--abs` carry audit), gate test, flag-set contract extended, USAGE.md/README rows; NEW determinism double-export pin: ah-oct-50-70 480×480 strap-on, 247,103 B / FNV-1a-64 0x7c676e4580235810, thin stroke 0.0240 present / heavy 0.0800 absent. **RENDER_LAW_VERSION bumped 0x056ad3713768e4de → 0xde6e84a81b4fd6aa** (paint.rs + raster.rs are hashed) — the bump is the ONLY side effect: default-route SVGs byte-identical pre/post (ah-oct-45 0xd6eedf8052eada63, ah-oct-50-70 0xf3efcc6e0981dece — both unchanged), all landed byte/FNV pins green; grout census @480²: dark-pixel coverage drops to 13.8% (ah-oct-45) / 27.3% (ah-oct-50-70) of base with identical fill sequences. CONTEXT: resolves the 2026-12-04 "-r" investigation — the extended-ray octagon cards already have NO substrate edges in their geometry (fast-worker stop report: 0/6,384 SVG sides on the 4.8.8 boundary; engine passes arrangement_faces an empty tile list); what read as "octagon edges" was the heavy face-border stroke styling, which this flag replaces with classic pen linework. Staged for the pane pass D preview-toggle wiring (raster surface ready, wiring out of scope). The k-register deep-star cards (Kaplan contact 50/70, 45/65, 70, 80) REFUSED on the current engine the same day (5/5 honest refusals, verbatim panics banked in .scratch/pane-rebuild/ah-oct-k/ + ah-oct-r45-65/) — the engine-rescue investigation is in flight. Full report + flag-on renders: .scratch/pane-rebuild/strap-lines/REPORT.md.
- 2026-12-05 — **M299: engine-rescue — interior-completeness gate closes the Kaplan-register shallow octagon cards `ah-oct-k70`/`ah-oct-k80` (strong-tier job, worker landing d49c537 from the engine-rescue worktree at base 1c6dc7d = M297 tip, cherry-picked onto the M298 tip `41234ef` clean [zero conflicts, pre-flighted]; 19 files +1,011/−85; suite expected `2,846` [+`11` = the `hankin_oct_kaplan` kit + interior-gate module tests], 0-warn).** RESOLVES the M298-entry k-register investigation (the 2026-12-04 five-candidate refusal day). ROOT-CAUSE DISCOVERY: the prior "shallow angles never close" claim was WRONG in mechanism — the orbit-closure WITNESS closes EXACTLY at every patch k = 3..8 (Σ six orbit areas = |det| ≤ 2.3e-14); the default gate refused on a constant 16-RAY RIM-LAYER STRANDING — 4 corner + 12 side rim rays of the outermost octagon ring whose natural partners lie OUTSIDE the finite sampling box (ring positions advance with k, `maxused` 7.059 patch-independent, `zeroCand` = 0: the finite-box greedy artifact, nothing else; the entire shallow band θe ≤ ~22.5 shares the anatomy). ENGINE (additive-only, hankin.rs): `build_cells_ray_lines_interior(tiles, theta, delta, lattice, kmax)` — pairing completeness measured on the INNER box (interior rays must all pair; rim rays may strand) so at a witness-passing patch interior completeness IS the periodic infinite construction; an interior strand panics loudly (`hankin: extended-ray interior pairing incomplete at closing patch k = {k} ({n} inner rays stranded)`); `with_budget` exposes kmax. Default `build_cells_ray_lines` delegates byte-identically (kmax = 6, old gate) — every landed card's byte/FNV pins green throughout; the interior entry reproduces every default close bit-identically, debug AND release. CARDS CLOSED (2, the k-prefix marks Kaplan-contact-labeled cards): `ah-oct-k70` (Kaplan contact 70 = θe 20; 6 merged orbit faces — 16-gon 2.25834 + 4×hexagon 0.82581 + 8-gon 0.26685; render 153,082 B / FNV 0x5dee641c579c7e44) and `ah-oct-k80` (contact 80 = θe 10; faces 1.44170/1.05921/0.14990; 153,082 B / 0x99ea64f9afa7621c). CHECKERBOARDS PROVEN STRUCTURAL (4 reads × both swap orders × both gates, Σ bit-stable at every k = 3..8): θe (40,20) deficit −1.5543, (45,25) −1.8535 (swap-symmetric), (20,10) −0.8737, (60,20) runaway 40.1→178.2 — geometric open channels, NOT sampling artifacts; the Kaplan checkerboard register is closed FOREVER with measured evidence, refusals pinned verbatim in tests (`default_entry_still_refuses_the_shallow_registers`, `interior_entry_still_refuses_the_open_checkerboard_channels`). REGISTRATION: registry 266→268, islamic 56→58, Islamic tab 49→51, §3 32→34, memberships 361→363, lattice 126→128, NEVER_CLEAN 52→54, ISLAMIC_IDS 58 (len const + in-body assert + rename), browse fixture probe-measured, 2 per-card docs (ah-oct-k70.md/ah-oct-k80.md), new kit `hankin_oct_kaplan` 8/8, PALETTE_COLLISIONS + `("ah-oct-k80", 1)` (closed exemption, fail-closed, M289+ precedent). CONTEXT: the user's "as acute as workable" axis reaches Kaplan contact 80 on octagons; post-M299 rescue ladder queued under the interior gate — cb(70,80) reference anatomy, then (75,85)/(65,85)/(55,75) per the oct-sweep Class-A measurements, plus uniform θe {5,15}; the dodecagon/decagon shallow ladders (θe {5,10,15}) and 4 multi-class registers carry the same signature. Full report: .scratch/pane-rebuild/engine-rescue/REPORT.md.
- 2026-12-05 — **M300: uniform-octagon completion — the eight missing uniform registers of the extended-ray octagon θ-field family, `ah-oct-25/35/40/50/55/65/75/85` (USER DIRECTIVE 2026-12-05: "generate a few more checkerboard, with as acute angles as workable, and some non-checkerboard with new angle combinations" — the non-checkerboard half; worker landing `b35c828` cherry-picked onto the M299 tip `79c2c3f` [14 conflicted files resolved k-cards-first per the directive, zero pin drift; 23 files +1,227/−103; suite 2,846 FLAT — the `hankin_oct_field` kit extends in place 3→11 cards, no new test fns], 0-warn).** ELIGIBILITY (measured, cited from the main-tree oct-sweep REPORT): all eight registers CLOSE on the base engine — 6 orbit faces/cell, Σ = L² ≤ 4.6e-16, including the extreme deep-contact θe 75 (contact 15°) and θe 85 (contact 5°); no engine work — hankin.rs FROZEN (zero-diff verified post-rebase). PER-CARD GEOMETRY (kit `expected()` decimal pins — no Q(√2,√3,√6) closed form found for any of the eight by the denominator-≤40 search that pinned θ=60; same machinery as the landed cards): hexagons ×4 + gap 8-gon (X-crossing at 2θ / 180−2θ) + 16-gon (runs 2θ and 180−2θ families) — θe=25: hex 0.7383417648243555 / gap 0.3180148828668985 / 16-gon 2.5570451825818665 (sweep witness 4.572e-16); θe=85: 0.0623270662506723 / 0.9195498155886423 / 4.6595690441548605 (3.048e-16); all eight odd @δ=60 (NEVER-CLEAN measured, odd-vertex counts 1312–1760 @±5). DOC-CENSUS CORRECTION: the oct-sweep REPORT's deep-contact interior-angle tallies for θe 75/85 were INCOMPLETE (did not sum to the 6480° orbit totals); complete measured censuses: 75 = {30°×12, 120°×4, 150°×12, 165°×8, 195°×8, 240°×4}, 85 = {10°×12, 100°×4, 145°×8, 170°×12, 215°×8, 260°×4} — family-doc rows cite the measured complete tables (this worktree's probe is the authority). KIT: CARDS/NAMES 3→11 ascending θe; byte/FNV pins 3→11 — all 11 reproduce EXACTLY on the merged tree (`determinism_byte_and_fnv_pins` green, no drift); `all_cards_refuse_delta60_fill`; distinctness matrix extended (11×11 registry + 3 landed + 8 baselines, 231 measured pairs); Kaplan kit `hankin_oct_kaplan` 8/8 green untouched by the rebase. PINS (merged tip, re-derived empirically per rebase, never arithmetic-guessed): registry 268→276, memberships 363→371, islamic family 58→66 (ISLAMIC_IDS len const + in-body assert + test rename `..._the_66_islamic_ids`), Islamic tab 51→59, §3 hankin run 34→42, full-family browse partition 55→63, NEVER_CLEAN 54→62 (61 odd + 1 ray-edge), lattice 128→136 (+ DESIGN.md claim), PALETTE_COLLISIONS 10→14 [+ ("ah-oct-50",1)/("ah-oct-55",1)/("ah-oct-75",1)/("ah-oct-85",1) closed exemptions, fail-closed M289+ precedent; the live sweep re-measured the merged list], COLLAPSED 53 untouched, docs/tilings 268→276 files, 8 per-card docs ah-oct-{25..85}.md. INSURANCE: attempt 1 hit the 4h cap at 2666/0 under loadavg ~45–60 ambient (LOAD-FLAKE, composed completion); attempt 2 GREEN 38/38 result lines / 2,846 passed / 0 failed. CONTEXT: the "non-checkerboard with new angle combinations" half of the directive — the uniform ladder now spans θe 25–85 in 10° steps plus the M299 Kaplan-contact pair (θe 20/10); the checkerboard half lands as M301. Full report: .scratch/pane-rebuild/oct-uniform/REPORT.md (+ REBASE.md).
- 2026-12-05 — **M301: octagon COLUMN pairs — `ah-oct-col-50-70` / `ah-oct-col-45-65`, the first class-arrangement cards of the extended-ray octagon θ-field family (USER DIRECTIVE 2026-12-05 "some non-checkerboard with new angle combinations" — the non-checkerboard construction class; derived from the oct-arr design-space probe: COLUMNS periodicity kernel m mod 2 ⟨(2L,0),(0,L)⟩ index 2, Σ = 2L² = 2(3+2√2); worker landing `d642f43` [base 41234ef] chain-rebased twice — `8cd9820` onto the uniform tip, then `d7d3155` onto the M300 tip `2e9c332`, both ZERO-DRIFT [kit 10/10 + both byte/FNV render pins reproduced exactly at every hop]; 17 files +1,054/−85; kit `hankin_oct_field_col` 10/10; hankin.rs FROZEN).** CONSTRUCTION: column parity m mod 2 on the orthogonal octagon grid — even columns fire (θa, θb), odd columns fire (θb, θa); MEETING LAW pinned in the kit: mixed-column midpoints fire 8 arms {±θa, ±θb}, same-class midpoints make two-line continuous straps (the law INTER-04's anisotropic bands then reproduced in band form). PROVABLY DISTINCT from the landed checkerboard cb(50,70) despite the identical angle multiset (corner/angle/area censuses differ — local gap algebra does not determine layout, orientation against the lattice does). CARDS: ah-oct-col-50-70 = 28 orbit faces, render 245,176 B / FNV-1a-64 0x98bcbdeb77e8ac94; ah-oct-col-45-65 = 24 faces, 207,583 B / 0xfda5b1ea8e1165b2; pmm/rectangular symmetry declared empirically; δ=60 refusals pinned; COLLAPSED 55 untouched, PALETTE_COLLISIONS 14→16 (closed exemptions, fail-closed M289+ precedent). PINS (at d7d3155, re-derived empirically per rebase, never arithmetic-guessed): registry 276→278, memberships 371→373, islamic family 66→68 (ISLAMIC_IDS len const + in-body assert + test rename), Islamic tab 59→61, §3 hankin run 42→44, full-family browse partition 63→65, NEVER_CLEAN 62→64, lattice 136→138, docs/tilings 276→278 files, 2 per-card docs. INSURANCE: attempt 1 at `8cd9820` EXIT 101 on `run_preview_job_miss_self_heals_store` — ROOT-CAUSED LOAD-FLAKE, not a regression (the test's star-cross canonical sits in the 30–120 s band and `WARM_CARD_CAP_SECS=30` skips the store BY DESIGN under multi-suite contention; isolated rerun GREEN 50.93 s at loadavg ~34; pre-existing fragility — post-chain hardening queued: swap the test's card to a fast one + a separate explicit cap-behavior test); composed completion GREEN: tess-tilings 2,168/0 + all kits, tess-tui 180/0 (5,787 s), tess-gui 92/1-flake with the isolated rerun green. CONTEXT: first of the class-arrangement landings — oct-arr's blocks (index 8) and tricolor (index 3) refused on the base engine per the probe; the M300 entry's "checkerboard half" phrasing anticipated this slot; the acute-cb rescue batch (cb 70-80/75-85/65-85/55-75 + k75/k85) follows as the next chain node. Full report: .scratch/pane-rebuild/oct-col/REPORT.md (+ REBASE.md).
- 2026-12-06 — **M302: spaced-grid extended-ray θ-field — `ah-oct-sp-cb-50-70` / `ah-oct-sp-tri-50-70-50p0001`, the first cards on the SPACED 4.8.8 octagon grid (USER DIRECTIVE 2026-12-05: extended rays crossing the interstitial gap bands of the spaced grid at pitch p = L+g, L = 1+√2, gap g = 0.25; landing `8a01866` built on the M301 tip `e033c6d`, 17 files +1,282/−59; kit `hankin_oct_field_sp` 11/11 at 193.90 s; hankin.rs FROZEN md5 `e88a7030e7ef732e19b23403420de286`).** CONSTRUCTION: the two kernels fire the extended-ray θ-field across the widened inter-octagon gap bands — class assignment is the CB parity / tricolor kernel carried on the spaced substrate; ray faces reach the gap band crossings that the standard 4.8.8 pitch (L) suppresses. SYMMETRY MEASURED (grid-free data-driven scan: same-shape centroid-pair bisectors + self-diameter axes + pair-solved r90 centres; matcher calibrated 16/16 on the landed registry): `ah-oct-sp-cb-50-70` = p4m / Square; `ah-oct-sp-tri-50-70-50p0001` = cm / CenteredRectangular; the kit re-verifies each with exact analytic candidate sets (no r270 false-positive at r90-true centres). CARDS: cb = 5 similarity classes / 3 tones; tri = 12 classes / 6 tones; renders 137,185 B / FNV-1a-64 `0x7b258f4bfc91251a` and 135,584 B / `0xd907d40f494b1358`; distinctness floors ≥ 0.8551. CATEGORY: Experimental PRIMARY per the M254 staging mandate — the two cards carry the honest unproven status pending the user's visual verdict (GUI release build GREEN, 19,507,008 B; live on X11 :0 window `0x03200005` PID 3095285 at this landing). HEALTH PROBE (CARD-11b): kit 11/0; `shape_separation` 4/0; `family_tag_survival_census` 4/0; CLI `tess-tui list` exit 0 listing both spaced ids; tab census 280/375 with Experimental (3); doc/ledger smoke 2/0. PINS (empirical, not arithmetic-guessed): registry 278→280, memberships 373→375, islamic family 68→70 (`ISLAMIC_IDS` len + scope-gate rename), Islamic tab stays 61 (Experimental primary), Experimental tab 1→3, §3 Hankin full 44→46 while on-tab stays 44 (off-tab family members 7→9), lattice 138→140, NEVER_CLEAN_60 64→66 (odd: 1744 / 1754 odd vertices at δ=60 in the ±5 region), docs/tilings 278→280 files, shape `COLLAPSED` 55→57 / `OVER_CAPACITY` 3→4 / `PALETTE_COLLISIONS` 16→18. Note: the tess-core browse FIXTURE does not carry the spaced cards and stays 65/59/44; the live-registry GUI and the TUI census carry 70/61/46. Full evidence: .scratch/pane-rebuild/card-11-spaced/ (probe runs 1–5). **INSURANCE VERDICT (merged tip 2026-12-07):** composed full-workspace evidence at `af3b38e` — 26-target gate chunk green (tess-core 244/0, medallion 3/0, tess-gui 93/0, tess-tilings lib 2,168/0, all 22 integration targets incl. the five θ kits; dod kit 4/0), 11-target resume chunk green, workspace doctests green — plus tess-tui full 180/0 at M304 (4,589 s suite; the tile-marks test 161 s after the export cache). Merged-tip fast gate 244/0 + 7/0 (175.93 s wall); cargo check --workspace --all-targets EXIT 0 zero warnings; pure fast-forward, no code change between the verified tip and main.
- 2026-12-06 — **M303: interior-gated dodecagon θ-field rescue — six cards `ah-dod-5`, `ah-dod-b-5`, `ah-dod-25-45`, `ah-dod-b-25-45`, `ah-dod-tri-25-45-65`, `ah-dod-b-tri-20-30-45` on the 3.12.12 / 4.6.12 dodecagon substrates (USER DIRECTIVE 2026-12-04: extend the θ-field to the dodecagon grids; worker landing `8268c28` [base `79c2c3f` = M299 tip], cherry-picked onto the M302-era tip `8a01866` with all 44 conflict blocks resolved union/numeric — zero code drift; 22 files +2,550/−118; kit `hankin_dod_rescue` 10/10 at 330.58 s; hankin.rs FROZEN md5 `e88a7030e7ef732e19b23403420de286`).** CONSTRUCTION/RESCUE: the six fields ALL refuse the DEFAULT whole-box extended-ray entry with the byte-identical message `hankin: extended-ray pairing incomplete at closing patch k = 3` (12 refusals, kit `default_entry_refuses_all_six_fields_verbatim`) and close only through `hankin::build_cells_ray_lines_interior` at k = 3 — COMPLETE scaffold 24 rays / 12 pairs / 13 faces per dodecagon class (dodecagon partition 11.196…62847 vs exact 11.196…63202); budget k = 8 reproduces the k = 3 closing BIT-IDENTICALLY for all six. δ=60 fill refused with odd-degree vertices (1180 / 960 / 1654 / 1152 / 1972 / 770). COLORING HONESTY: (A) parity is an IMPROPER split (pinned negative witness — (1,0)/(0,1) share parity yet edge-touch); (B) parity/tricolor vacuous on 4.6.12 (dodecagons never share an edge or vertex); (A) tricolor `(m+2n) mod 3` is proper — six edge-steps ±a₁, ±a₂, ±(a₁−a₂) shift the class by +1, +2, −1 (never 0). CARDS: shallow uniforms θe 5 (`ah-dod-5` 9 orbit faces; `ah-dod-b-5` 12); parity two-class ⟨2a₁, a₂−a₁⟩ θe 25/45 (32 / 38 faces); tricolor ⟨3a₁, a₁+a₂⟩ θe 25/45/65 (63 faces) and 20/30/45 (42 faces); both dodecagon supercells are BIT-EXACT ×2 / ×3 multiples of the substrate determinant. SHAPE/PALETTE (measured window): COLLAPSED 57→62 (+5 dod entries), OVER_CAPACITY widened to the three-tuple form (signature count, palette-slot count) 4→8 — girih-star-cross 536/8, `ah-oct-col-50-70` 9/4, `ah-oct-col-45-65` 11/5, `ah-oct-sp-tri-50-70-50p0001` 12/6, ah-dod 14/8, 16/8, 13/7, 11/8; `ah-dod-b-5` measured clean; PALETTE_COLLISIONS 18→15 (with the column-pair and spaced-tricolor exemptions folded once the widened capacity covers them; the spaced-cb 2 retained). DISTINCTNESS: full 45-pair 480×480 raster matrix measured in the kit; sibling floors 0.8435 / 0.8435 / 0.7234 / 0.8878 / 0.7234 / 0.8479, other-registry floors down to 0.4938. RENDERS (byte + FNV-1a-64, two of them byte-identical re-renders): `ah-dod-5` 105,265 / `0x0047b611f060d54a`; `ah-dod-b-5` 95,319 / `0x85c03ea31172a4c7`; `ah-dod-25-45` 141,122 / `0x8cd85b63e65e5302`; `ah-dod-b-25-45` 114,887 / `0xdc61de770899651a`; `ah-dod-tri-25-45-65` 165,961 / `0xfd3240d3b300c1f8`; `ah-dod-b-tri-20-30-45` 93,556 / `0xb6025c64b8d0d1b9`. PINS (merged tip, re-derived empirically per rebase, never arithmetic-guessed): registry 280→286, memberships 375→381, islamic family 70→76 (`ISLAMIC_IDS` len + scope-gate rename), Islamic tab 61→67, §3 Hankin full 46→52 / on-tab 44→50, browse fixture 65→71 (hankin 44→50, tab 59→65), lattice 140→146, NEVER_CLEAN_60 66→72, docs/tilings 280→286 files (+6 per-card docs), GUI partition 70→76 / §3 46→52 with the tab 61→67 / on-tab §3 44→50. CROSS-BATCH: the sibling dodecagon batch `ah-dod-16` / `ah-dod-45` / `ah-dod-72` / `ah-dod-b-16` / `ah-dod-b-45` lands next and MUST extend `DISTINCT_PAIRS` and re-measure the six cross pairs — the angle registers are disjoint but the distinctness claim is deferred until measured. Full report: .scratch/pane-rebuild/dod-rescue/REPORT-draft.md. **INSURANCE VERDICT (merged tip 2026-12-07):** the dodecagon kit `hankin_dod_rescue` 10/0 within the same 26-target gate chunk; every other suite green as recorded in the M302 verdict (tess-core 244/0, medallion 3/0, tess-gui 93/0, tess-tilings lib 2,168/0, 22 integration targets, 11-target resume chunk, doctests; tess-tui 180/0 at M304). Merged-tip fast gate 244/0 + 7/0; 0-warn; pure fast-forward.
- 2026-12-07 — **M304: export registry cache — tile-marks insurance runtime cut from ~5 h to minutes (tooling; registry unchanged).** **INSURANCE VERDICT (merged tip 2026-12-07):** targeted tile-marks 1/0 in 161.11 s wall / 155.23 s user; full tess-tui 180/0 in 4,589 s wall at this commit (down from >4 h); merged-tip fast gate 244/0 + 7/0 (175.93 s wall); cargo check EXIT 0 zero warnings; release build of tess-tui/tess-gui EXIT 0.
  Commit on the dod landing branch after M303 (`af3b38e`), 2 files: `crates/tess-tui/src/main.rs`
  (new `export_registry()` OnceLock helper + `export` reads it) and this CHANGELOG fold.
  MEASURED ROOT CAUSE: the tess-tui `tile_marks_export_inserts_one_group_for_isohedral_cards`
  test does 81 IH cards × 2 exports at 600×600; every `export` call ran
  `tess_tilings::registry()`, which materializes all 286 card factories. Direct timing at the
  dod tip: `tess-tui list` (registry only) = 121.83 s wall / 110.84 s user; one IH export
  `ih1-p1-hexagon` 600×600 = 134.47 s wall / 111.99 s user — i.e. the export geometry itself
  is ~1 s and registry construction is 99% of each call (162 calls → ~5 h CPU, the harness
  killed the first detached run at 4 h with no verdict).
  FIX: a process-level `OnceLock<tess_core::Registry>` shared across export calls; `Registry`
  is immutable after registration and every `Tiling` impl is `Send + Sync`, so one instance is
  safe. CLI processes call export once (no behavior change); test binaries that export
  repeatedly now pay registry construction once.
  VERIFICATION: targeted test green after the change in **161.11 s wall / 155.23 s user**
  (loadavg 25; log `.scratch/dod-landing/tilemarks-cached.log`), down from the >5 h CPU
  projection (first detached run killed at 4 h with no verdict); byte-identity assertions
  unchanged: off/on differ only by the marks group, stripping the group restores off bytes
  exactly; `cargo check --workspace --all-targets` EXIT 0, zero warnings. Scope = tess-tui
  main.rs only; no geometry, registry census, docs or kit change.
- 2026-12-07 — **M305: fast merge-cycle gate — sub-5-minute regression smoke (tooling; registry unchanged).** **LANDING VERDICT (merged tip 2026-12-07):** cold-worktree gate EXIT 0 in 240 s (41.22 s cold compile); merged-tip default tier EXIT 0 — 244/0 tess-core and 7/0 tess-tilings guards, 136.27 s fast-tier / 2:18.04 total wall / 235.42 s user at loadavg 25.9; cargo check --workspace --all-targets zero warnings.
  Branch commit `87983fe` rebased onto the M304 tip `21283c0`, 2 files: new
  `tessellix/scripts/fast_gate.sh` and `tessellix/Makefile` (+4/−1 `fast-gate` target).
  Iterative development could not pay the full-suite wall cost: at steady loadavg 26–50 the
  workspace gate measured 24,260 s over 26 targets, tess-tilings lib 4,049 s, and tess-tui's
  180-test binary exceeded 4 h before the harness window killed it. Per-test attribution
  against the prebuilt lib binary showed the cost is structural: each registry-wide guard
  calls `Registry::new()` and pays ~110–120 s CPU at the dod tip; doc-text/anchor guards cost
  milliseconds; raster/byte/distinctness/shape-separation/census suites dominate the rest.
  **Default tier** = compile bar (`cargo check --workspace --all-targets`) + `tess-core --lib`
  (244 tests incl. browse fixture pins) + one filtered tess-tilings lib invocation
  (`registry_groups_are_complete_and_canonically_ordered` + `registry_params_well_formed`
  concurrently, plus census ledger, tiling/kuniform constructor-claim guards and the
  DESIGN/README/AGENTS anchor guards). **FAST_DOCS=1** adds the registry-wide doc/range/census
  guards for cycles that move membership or census numbers. **Family smoke**
  (`scripts/fast_gate.sh <kit>`) runs a kit skipping distinctness/byte/fnv/raster/render/
  export/shape/sweep batteries.
  **Measured**: 16.35 s wall / 25.26 s user on the pre-dod main tip (loadavg 15); 129 s wall /
  218 s user for the fast tier at the dod tip (loadavg 27); merged-tip full default tier
  **175.93 s wall / 290.18 s user** (loadavg 26; fast tier 136.57 s / 2,161 filtered).
  **Honest boundary recorded in the script header:** fast gate is a regression smoke, NOT the
  landing insurance; every excluded suite is named there. Protocol: workers run `make check`
  + `make fast-gate` (+ family smoke when geometry is touched) before reporting; the
  orchestrator runs the same on each rebased tip; full insurance remains per landing batch.
- 2026-12-07 — **M306: θ-field register consolidation — 22 baked angle registers into 5 parametric cards (strong tier; registry 286→269, memberships 381→364, Islamic tab 67→50, docs 286→269).**
  USER DIRECTIVE 2026-12-06: the θ-field families' baked-in angle registers become five
  parametric cards whose contact/field angles are editable Float parameters. New
  `families/islamic/ah_param.rs`: `AhParamCard` carries an angle builder, a per-angle cell cache
  (cap 32, key = angle bit patterns, refusal sentinels cached too) and a `Tiling` impl that
  delegates to a `LatticeTiling` carrying exactly the cells the register card baked — retained
  defaults render byte-identically. Merged cards (params after the scale/rotation pair):
  `ah-oct-25` θ 25..85 step 5 default 25 (absorbs `ah-oct-30..85`), `ah-oct-k70` θK 70..80 step 10
  (absorbs `ah-oct-k80`), `ah-oct-col-50-70` θa/θb 0..90 step 5 default 50/70 (absorbs
  `ah-oct-col-45-65`), `ah-hsq-60-60` θK_hex/θK_sq 0..90 default 60/60 (absorbs `ah-hsq-60-90`),
  `ah-check-45-60` θK_island/θK_ring 0..90 default 45/60 (absorbs `ah-check-30-60`,
  `ah-check-20-80`). 17 ids removed; the builders call the SAME measured engine entries
  (`cells_for_angle` / `cells_for_angle_shallow` / `col::cells` / `cells_for_angles`), so every
  removed register's geometry stays reachable at grid angles — proved by 480×480 byte+FNV
  reproduction of all 17 registers and byte-identical retained defaults. Refusal contract: a
  non-closing angle answers `tiles=[]`, `periodic=Some(lattice)`, message `"θ-field register
  refused closure at this angle — measured registers only; see doc"`; engine `assert!` panics
  are caught under the build serialiser; values are read-clamped and non-finite input falls back
  to the default. MEASURED REFUSAL SURFACE (2026-12-07): oct and Kaplan close across their whole
  declared range; the column card closes only at (50,70) (45,65) (55,70) (30,80) and refuses at
  (0,0) (15,45) (20,80) (50,65) (60,60) (70,70) (90,0) (90,90); the orthogonal-hexagon card
  closes iff θK_hex ≤ 70° at any square angle (full 361-pair grid); the checkerboard closes
  everywhere — the earlier "(90,90) refuses" claim was measured FALSE, and the doc/code wording
  is corrected to that. Docs: 5 retained per-card docs rewritten (H1 == registered name,
  Parameters section, reproduction claims, measured coverage), 17 docs deleted, family doc
  re-counted to 59. VERIFICATION: 8 kits green, 90 tests (12/12/14/10/11/10/11/10, exit 0 —
  judge by exit, not wall; log `.scratch/ah-param/kit-runs.txt`); 15 new lib coverage-trio tests
  green; `cargo check --workspace --all-targets` 0 warnings, 0 errors; `hankin.rs` md5
  `e88a7030e7ef732e19b23403420de286` unchanged; `tess-core --lib` 244 green. `make fast-gate`
  and `FAST_DOCS=1` failures were ALL census-owned pins (registry tab 67→50, memberships
  381→364, README census, docs metadata 286→269, scope gate's removed `ah-check-30-60`,
  NEVER_CLEAN 72→55) and remain follow-ups of the census/pane landing (shape_separation closed
  lists drop the 2 removed COLLAPSED rows and 8 inert PALETTE_COLLISIONS + 1 OVER_CAPACITY row;
  8 pane entries render removed registers and need `--param` re-pointing). Full report:
  `.scratch/ah-param/REPORT.md`.
- 2026-12-07 — **M307: post-consolidation census/pane follow-up — census/doc pins re-derived and all 18 experimental pane postings preserved through `--param` overrides (registry unchanged; M306 follow-up).**
  M306 removed 17 baked register ids and merged 22 cards into 5 parametric carriers; this
  landing closes every census-owned surface that still pinned the pre-consolidation registry
  and restores the experimental pane's pixels through the merged carriers. Census numbers were
  re-derived from the LIVE registry (grep/array/assert-measured, never arithmetic-guessed):
  built-ins 286→269, tab memberships 381→364, per-tab vec `…, 81, 50, 8, …` in both `lib.rs`
  and TUI `app_ui.rs`, Islamic family (`ISLAMIC_IDS`) 76→59, Islamic tab 67→50, §3 Hankin
  52/50→35/33, lattice 146→124, `NEVER_CLEAN_60` 72→55, docs anchor 286→269, INDEX `59 | 28`;
  browse fixture 54 cards / 48 on-tab / 33 Hankin; GUI partition family 59 (7/8/35/5/4), on-tab
  50 (6/6/33/5), §3 35/33. `shape_separation` closed lists were measured from live failure
  actuals: COLLAPSED 62→60 (drops `ah-oct-col-45-65`, `ah-check-20-80`), OVER_CAPACITY 8→7
  (keeps `ah-oct-col-50-70` 11/5), PALETTE_COLLISIONS 15→7. Scope-gate test renamed
  `scope_gate_covers_exactly_the_59_islamic_ids` (fast-gate filter prefix preserved). Cross-doc
  dangling refs redirect honestly to merged carriers with angle overrides (`ah-oct-25`
  `--param theta=…`, `ah-oct-k70` `--param theta_k=80`, `ah-oct-col-50-70`
  `--param theta_a=45 --param theta_b=65`); `ah-dod-b-5.md` needed no edit; sweep grep leaves
  only retained-card self-matches. PANE MACHINERY (pillar 2): repeatable `--param ID=VALUE` arm
  in `experimental.rs::parse_pane_flags` with named errors (empty pair / missing `=` / non-finite
  numeric); `apply_pane_params` + `pane_params` resolve kind-identically to the CLI export arm;
  `canvas_applied` captions `param id=value` on BOTH surfaces. Exactly 10 postings redirect onto
  the 5 carriers with ids/titles/notes/origins/provenance untouched (3 non-targets keep empty
  flags; the 18-id ordered pin unchanged). GUI/TUI apply params on open and walk
  (select → flags → params), caption named errors in the pane detail card AND the
  render-bar/status marker, clear them on every exit path and cursor move; pane thumbnails
  render the entry's ACTUAL config (override rides the params cache key) while card-grid
  previews and the worker pool stay default; export parity asserts `pf.params == a.params`.
  VERIFICATION (all programmatic): `cargo check --workspace --all-targets` EXIT 0, 0 warnings;
  `tess-tilings --lib` 2183/0 in 4,746.7 s; `tess-core --lib` 248/0; `shape_separation` 4/0 in
  223 s; GUI pane-open 2/0 (298 s) plus pane/partition/sweep 14/0 (569 s); TUI pane 5/0 (297 s),
  export smoke 1/0 (134 s), census/tab 5/0 (312 s); `FAST_DOCS=1 make fast-gate` EXIT 0 in
  548 s (core 248, fast tier 7/7, slow doc tier 12/12). `hankin.rs` md5
  `e88a7030e7ef732e19b23403420de286` frozen; forbidden family surfaces untouched.
  INSURANCE REVIEW: full-workspace round 1 fail-fast exposed one census-owned pin outside the
  fast-gate surface — `tests/family_tag_survival_census.rs` still asserted registry size 286
  against the live 269 (`tagged_cards` 123 unchanged; AH cards carry `FamilyTag::None`);
  fixed 286→269 and re-gated. Report:
  `.scratch/param-consolidation/ah-census/FINAL.md`.
- 2026-12-08 — **M308: dodecagon θ-field — five extended-ray Hankin registers on the two uniform dodecagon substrates (`ah-dod-16/45/72` on 3.12.12; `ah-dod-b-16/b-45` on 4.6.12; registry 269→274, memberships 364→369, Islamic tab 50→55).**
  The first DODECAGON θ-field cards: a regular side-1 dodecagon template on each
  uniform substrate fires its Hankin rays through the PUBLIC
  `hankin::build_cells_ray_lines` entry (extended rays, DOD-ONLY midpoint policy —
  one template class per call, gap tiles carry no rays). New module
  `families/islamic/hankin_dod_field.rs` (317 lines, `THETA_16/45/72`, the two
  landed substrate lattices, five constructors) and kit `tests/hankin_dod_field.rs`.
  Measured closure windows: (A) 3.12.12 θe ∈ [16,55] ∪ [65,85] with a genuine 60°
  hole and a degenerate 30° register; (B) 4.6.12 closes on [16,50] only (the full
  gap-firing policy is structurally dead). θe=16 is the most acute register
  program-wide (boundary (15°,16°]; A@15 and B@15 refuse pairing-incomplete at
  k=3); δ=60 fill refuses with odd-degree vertices on all five cards. Kit 10
  gates: bit-exact substrate tables, orbit census Σ=|det| ≤2 ulp, complete
  pairing, TRUE-interior angle runs re-pinned from measurement (reflex >180° on
  star-shaped faces), exact-½ squares at (B) θe=45, cross-substrate central-face
  congruence (2.7e-15/5.0e-15), byte+FNV determinism pins at 480×480
  (98585/98625/98577/88047/88023 bytes), δ=60 refusals, and the distinctness
  matrix at floor 0.2 with the honestly-flagged 45-72 pair 0.1936 @ 0.15. The
  kit's five M306-removed uniform comparators (`ah-oct-30/45/60/70/80`) are
  restored through the retained parametric carrier `ah-oct-25` at their former
  theta values (M306's own byte-identity basis), reproducing ALL 105 build-tip
  matrix pairs with zero missing pairs and zero value mismatches. Census
  re-derived from the LIVE registry at the consolidated tip: Islamic family
  59→64, §3 Hankin 35→40 full / 33→38 on-tab, `NEVER_CLEAN_60` 55→60, lattice
  124→129, docs 269→274, `COLLAPSED` 60→63 (the three (A) cards collapse — two
  distinct hexagon orbits share vertex count 6), `PALETTE_COLLISIONS` 7→8
  (`ah-dod-16`, shared 1), `OVER_CAPACITY` 7 unchanged; scope gate renamed
  `scope_gate_covers_exactly_the_64_islamic_ids`. VERIFICATION: rebase of
  `06690d5` (build base `41234ef`) onto the M306+M307 tip `1869ac7` preserved the
  consolidated register block, the five retained parametric defaults, the pane
  `--param` machinery, and the landed `hankin_dod_rescue` six; `cargo check
  --workspace --all-targets` 0 warnings; kit 10/10 with every byte/FNV pin exact;
  `tess-tilings --lib` 2183/0 (5,925 s); `tess-core --lib` 248/0; GUI targeted
  2/2; TUI targeted 4/4; `FAST_DOCS=1 make fast-gate` exit 0 in 811 s; `hankin.rs`
  md5 `e88a7030e7ef732e19b23403420de286` frozen. Report:
  `.scratch/pane-rebuild/dec-chain/dod-rebase/REPORT.md`; chain brief
  `.scratch/pane-rebuild/dec-chain/BRIEF.md`.
- 2026-12-09 — **M309: insurance runtime reduction — parallelize registry-wide sweeps and cache kit rasters (test-only; registry and census unchanged, suite unchanged at 40 cargo-scheduled binaries / 2,934 tests).**
  USER CONCERN 2026-12-09 ("obscene runtimes"): landing insurance had become a
  multi-hour serial campaign — M308 hit the harness 8 h ceiling mid-run and only
  16 of 40 suites finished. Root cause found programmatically: heavy suites rebuilt
  the eager whole registry per card/raster/row (`registry()` eagerly constructs
  every eager card's geometry), and the heaviest single tests ran their registry
  loops on one core (per-test probe: `sweep::tests::theta_axis_is_deterministic_
  across_runs` 6,499.6 s; orbit census 14,158 s wall at only ~2-core parallel
  factor); the serial binary chain sums suite walls instead of overlapping them.
  Five test-only changes: ONE immutable registry build shared per suite (`Registry`
  is Send+Sync via the `dyn Tiling: Send + Sync` supertrait bound; precedent
  `tess-core/src/browse.rs` `browse_tabs_with_parallel`), fixed scoped fan-out
  `PAR_THREADS = 6` (`std::thread::scope`, no new crates), results reassembled by
  original index so assertions/rankings/emission order are byte-identical; the
  deliberate two-run determinism gates keep TWO FULL fresh registry builds per pin
  (fanned out concurrently, never cached); kit distinctness matrices share one
  registry build with a per-id raster cache and indexed job fan-out; `sweep.rs`
  hoists the declared-symmetry table lookup out of `theta_row` (one build per axis)
  and evaluates the 7 θ rows in parallel, reassembled in `THETA_GRID` order; and
  `theta_search.rs` parallelizes the contact/two-point/motif row loops and the
  three refinement target loops, with the v1/v2 document gates untouched.
  `classify.rs` deliberately unchanged (pure table-lookup tests, no fan-out
  upside — honest no-op). Measured (test/debug profile, same command convention
  and box, loadavg 37–45 recorded beside every number): the 15 affected suites
  **44,401.8 s → 7,403.2 s (12.3 h → 2.06 h, 6.0× aggregate)**; orbit_mode_census
  14,158.3 → 339.97 s (**41.6×**), hex ah7 5,726.1 → 357.29 s (16.0×), hex ah8
  5.8×, oct cb 4.9×, oct kaplan 4.3×, oct field 3.6×, dod field 3.2×, lib gates
  6,950.5 → 1,311.8 s (5.3×); honest low-end col 1.8× and dod_rescue 1.3× (no
  fan-out surface; the rescue kit's two-run pairs stay serial inside each worker).
  Peak RSS rose on raster-heavy suites (up to 6.3 GB vs ~1.4 GB for the lib-gate
  baseline — 6 concurrent raster sets; wall time was the objective and the memory
  trade-off is recorded for pool sizing). EVERY byte/FNV/MD5 render pin,
  distinctness floor minimum, census count, emission order, ranking and v1
  document byte length (100,323 bytes) reproduced EXACTLY: all 13 kit suites +
  the 4 lib gates green, and 25/25 `--nocapture` pin re-runs exit 0;
  `cargo check --workspace --all-targets` 0 warnings. Suite roster unchanged
  (40 cargo-scheduled binaries, 2,934 tests, 3 ignored — the M307-era "2,935–2,945"
  figures included 14 stale binaries no longer built by `cargo test --workspace`;
  corrected honestly at the M308 subject amend). Report: `.scratch/perf-opt/REPORT.md`;
  runtime plan `.scratch/perf-opt/RUNTIME-PLAN.md`.
- 2026-12-09 — **M310: AH-DEC girih-decagon θ-field — four extended-ray Hankin registers `ah-dec-20/45/72/85` on the 10.6.10 girih-decagon substrate (registry 274→278, memberships 369→373, Islamic tab 55→59, suite 2934→2942 / 41 cargo-scheduled binaries).**
  The first DECAGON θ-field cards: a registered girih-decagon 10.6.10 substrate
  (regular side-1 decagons + forced bowtie infill, cmm, centered rectangular
  lattice, |det| = 2a³ − 5a/2 with a = 2cos 18°) fires every decagon edge
  midpoint's Hankin rays extended across the substrate through the PUBLIC
  `hankin::build_cells_ray_lines` entry (decagon-only emission; the bowtie class
  stays silent). New module `families/islamic/hankin_dec_field.rs` (317 lines;
  substrate table + lattice borrowed bit-identically from `girih_decagon()`,
  pinned at the bit level) and kit `tests/hankin_dec_field.rs`. Cards (engine θe
  from the edge normal, δ = 0): `ah-dec-20` θK 70 (8 orbits/cell, Σ = |det|
  within 1 ulp), `ah-dec-45` θK 45 self-conjugate (8 orbits, within 2 ulp),
  `ah-dec-72` θK 18 FLAGSHIP (central face closes into a REGULAR decagon — 10 ×
  144°, sides sin 72, area (5/2)cot18·sin²72 — ringed by its {10/3} girih
  rosette companions: 2 gnomons + 4 kites + 2 hexagons; 9 orbits, within 1 ulp),
  `ah-dec-85` θK 5 (8 orbits, Σ = |det| exactly). The cb supercell probe ladder
  cb(72,45)/cb(45,72)/cb(20,72)/cb(72,20)/cb(85,20) ALL FIVE genuinely refuse at
  "extended-ray pairing incomplete at closing patch k = 3" — reported honestly,
  nothing built. Registration at the END of the §3 run after `ah-dod-b-45` and
  before the §4 najm block, method `Hankin θ-field (girih decagon 10.6.10
  substrate, extended rays)`. Kit 8 gates: bit-exact substrate tables, orbit
  census per-card ulp budgets with scaffold 20/10/11 COMPLETE, full area/angle-run
  tables, flagship exact-arithmetic pins, δ=60 fill refusal (odd-degree vertices
  1425/1265/1040/1478 → `NEVER_CLEAN_60` 60→64), byte+FNV determinism pins per
  card, registry-name pins, and the distinctness matrix (floor 0.2 everywhere
  except the mutual ah-dec-72 vs ah-dec-85 pair at 0.1193 @ 0.05, 2.4× margin;
  ah-oct set min 0.7933, rosette min 0.8265, girih comparators min 0.6756). The
  kit's five M306-removed uniform comparators (`ah-oct-30/45/60/70/80`) are
  restored through the retained parametric carrier `ah-oct-25` at their former
  theta values (node-1 settled pattern); all minima reproduce EXACTLY. Census
  re-derived from the LIVE registry at the post-M308 tip: Islamic family 64→68,
  §3 Hankin 40→44 full / 38→42 on-tab, `NEVER_CLEAN_60` 60→64, lattice 129→133,
  docs 274→278, INDEX `68 | 28`, scope gate renamed
  `scope_gate_covers_exactly_the_68_islamic_ids`; `COLLAPSED` 63→66 (ah-dec-20/
  45/85 collapse 3→4 each — two distinct six-orbit classes share vertex count 6;
  ah-dec-72 clean), `PALETTE_COLLISIONS` 8→11 (dec-20 1, dec-72 2, dec-85 1;
  dec-45 clean), `OVER_CAPACITY` 7 unchanged. The tess-core browse fixture stays
  frozen at 54/48/33 per M307 + node-1 precedent (only the new method key joins
  the classify arm). HONEST CORRECTIONS folded at integration: the rebase body's
  stale "COLLAPSED and OVER_CAPACITY unchanged" clause rewritten to the measured
  `COLLAPSED 63→66 / OVER_CAPACITY unchanged`, and the `browse.rs` test-glyph
  commentary restored from the accidental 57/51 to the frozen fixture's 54/48
  (the live registry is 68/59; the fixture deliberately stays 54/48/33).
  VERIFICATION: cherry-pick of `36a8dd8` (build base 41234ef) onto `bb7a9f4`,
  re-based onto the post-M309 tip `2da7905`, preserved the M306 consolidation,
  M307 pane/census machinery, M308 dod-field block, and the M309 runtime
  machinery untouched; module + four per-card docs byte-identical to `36a8dd8`;
  `cargo check --workspace --all-targets` 0 warnings; kit 8/8 with every
  byte/FNV pin and routed minimum exact; `tess-tilings --lib` 2183/0; `tess-core`
  251/0 (lib 248 + medallion_offstate 3); GUI 94/0; TUI 182/0;
  `FAST_DOCS=1 make fast-gate` exit 0 in 708 s at the original base;
  `hankin.rs` md5 `e88a7030e7ef732e19b23403420de286` frozen. Report:
  `.scratch/pane-rebuild/dec-chain/dec-rebase/REPORT.md`.
- 2026-12-10 — **M311: AH-DEC interior-gate rescue — six girih-decagon θ-field cards: cb supercell checkerboards `ah-dec-20-72/45-72/85-20` + Kaplan-register interiors `ah-dec-k75/k80/k85` (registry 278→284, memberships 373→379, Islamic tab 59→65, suite 2942→2950 / 42 cargo-scheduled binaries).**
  The dec-rescue batch: three cb supercell checkerboards on the 2× cmm
  two-class supercell (cb_lattice bit-exact 2× |det| = 18.017073246471934;
  interior entry k = 3; order swaps cb(72,20) = cb(20,72) and cb(72,45) =
  cb(45,72) measured congruent — equal face counts/histograms, max area
  diff 4.4e-15 / 7.1e-15, one card per geometry) plus three interior-gate
  Kaplan-register uniforms `ah-dec-k75/k80/k85` (θe 15/10/5 via
  `cells_for_angle_shallow`, interior k = 3; default-gate refusals pinned
  verbatim — rim stranding / pairing incomplete at closing patch k = 3).
  The node-3 module `families/islamic/hankin_dec_field.rs` is a 636-line
  SUPERSET of M310's 317-line module: same four deep constructors plus
  `cells_for_angle_shallow` and cb machinery; taken wholesale and PROVEN
  compatible — M310's kit `tests/hankin_dec_field.rs` stays byte-identical
  (zero diff) and re-passes 8/8 with the unchanged 480×480 byte/FNV pins
  (123491 / 118751 / 90576 / 123228 bytes; FNV `8b2878c0cfa58692` /
  `31dbad5a46526419` / `40d67e26a42f2abc` / `cd0b79aa00e4cfea`); M310's
  routed comparator minima (oct-set 0.7933, rosette 0.8265, girih 0.6756)
  remain untouched by construction. Registration placed at the END of the
  §3 run, after M310's dec block (ah-dec-20/45/72/85) and before the §4
  najm block, with a placement comment naming the M306-consolidated removal
  of the old anchor `ah-oct-k80`; module declaration, register(),
  classification arms (cb → pmm/rectangular, k → cmm/centered),
  `lattice_tilings()` entries, census IDS and docs all moved together. All
  six refuse delta=60 (odd-degree gate, counts 1404–1780 ±5 region),
  recorded in `NEVER_CLEAN_60`. The old lib.rs census comment claiming the
  cb ladder genuinely refuses at k = 3 (no checkerboard card) is corrected
  honestly: the dec-rescue landing rescues all five through the interior
  entry. Census re-derived from the LIVE registry at the post-M310 tip
  `98e0b18`: built-ins 278→284, memberships 373→379, Islamic family
  68→74, Islamic tab 59→65, §3 Hankin 44→50 full / 42→48 on-tab,
  `NEVER_CLEAN_60` 64→70 (69 odd + 1 ray-edge, hankin-3-6-3-6), docs
  278→284, lattice 133→139, regression pin 284, per-tab census
  `[11,20,112,17,15,81,65,8,23,6,18,3]`, INDEX anchor `74 | 28`, scope gate
  renamed `scope_gate_covers_exactly_the_74_islamic_ids` (fast-gate filter
  prefix kept). Doc guards moved together (`n_docs == r.len()`, metadata
  tokens, README/TAXONOMY/DESIGN/family totals, 74 rows / 74 links).
  `shape_separation` re-measured: COLLAPSED 66→72 (+6), OVER_CAPACITY
  7→10 (+3, cb trio 13/11/10), PALETTE_COLLISIONS 11→16 (+5 measured: cb
  trio shared=6, k75/k80 shared=1, k85 clean 4/4). HONEST DEVIATION: the
  node brief expected PALETTE +6 (17); the live measurement is +5 (16), and
  the committed pin records the measured 16. Cross-batch distinctness vs
  the now-registered siblings ah-dec-20/45/72/85, 6×4 matrix measured at
  the row-284 tip: tightest k75 vs ah-dec-20 = 0.1318 (floor 0.05, 2.6×
  margin); next lowest k80 vs ah-dec-20 = 0.2502; cb pairs 0.8508–0.9782;
  k-uniforms vs deep registers 0.3767–0.8392; every other crossing clears
  0.2. The kit's own 15-pair mutual matrix stays green (k75-vs-k80 0.1656
  floor 0.05; k80-vs-k85 0.2211 floor 0.15). The stale "cross-batch not
  computable at the build tip" commentary was replaced with the measured
  floors. The tess-core browse fixture stays frozen at M307's 54/48/33 by
  precedent; only the classify arms (two rescue method keys →
  HANKIN) and the live-registry comment 68/59→74/65 moved. `hankin.rs`
  FROZEN (md5 `e88a7030e7ef732e19b23403420de286`, zero edits); M306's five
  retained parametric cards, M307's pane `--param` machinery and its
  cross-doc redirects preserved. HONEST CORRECTIONS folded at integration:
  the rebased commit body's stale pre-M306 base literals were replaced with
  the measured deltas (built-ins 274→284 → 278→284, memberships 369→379 →
  373→379, family 64→74 → 68→74, tab 55→65 → 59→65, COLLAPSED 63→72 →
  66→72, PALETTE 8→16 → 11→16 (+5), OVER 4→10 → 7→10). VERIFICATION:
  cherry-pick of `962da16` (build base 79c2c3f) onto `98e0b18` (post-M310),
  one commit `459c907` → amended M311; module + six per-tiling docs
  byte-identical to `962da16`; `cargo check --workspace --all-targets` 0
  warnings; kits `hankin_dec_rescue` 8/8 (4793 s) and `hankin_dec_field`
  8/8 (5538 s) with every byte/FNV pin exact; `tess-tilings --lib` 2183/0
  (9803 s); census 4/0; shape_separation 4/0; `tess-core` lib 248/0 +
  `medallion_offstate` 3/0; `tess-gui` 94/0 (93 parallel + the timing-gated
  self-heal isolated — load-bound flake, not a regression, documented);
  `tess-tui` 182/0 (12273 s); `FAST_DOCS=1 make fast-gate` 12/0 in 730 s;
  suite roster 38 integration executables + 4 unit binaries = 42 targets,
  suite arithmetic 2,942→2,950. Report:
  `.scratch/pane-rebuild/dec-chain/dec-rescue-rebase/REPORT.md`.
- 2026-12-10 — **M312: tess-tui test suite runtime — one shared immutable registry + scoped-thread fan-out of the two-run determinism gates (test-only; suite count unchanged 182 tests / roster 42 / suite 2,950; user time 21,525.55→10,740.71 s = 2.00×; wall 7,120.98→1,820.02 s, load-affected).**
  The last unoptimized insurance tail. Root cost measured empirically: the
  eager `tess_tilings::registry()` build is ~158–168 s user; ~26 lookup-only
  test sites (thumb 17 call sites / 3 test mods, app_ui 4, main 4,
  experimental 1) each paid a fresh build just to `.get()`/`.iter()` a few
  cards, and the three two-run byte-identity gates ran their two independent
  runs sequentially (the theta gates ≈ 2 × ~790 s each). Changes are
  TEST-ONLY (`#[cfg(test)]` / test helpers in the four tess-tui src files):
  reuse the EXISTING M304 process-level cache `export_registry()`
  (`OnceLock<&'static Registry>`, Send+Sync) at every lookup-only site —
  one build per test binary instead of ~26; fan out
  `explore_two_runs_produce_identical_bytes`,
  `theta_v2_document_is_two_run_byte_identical` and
  `theta_cli_two_runs_produce_identical_bytes` into `std::thread::scope`
  (2 scoped threads each, distinct output paths, each run still builds its
  OWN FRESH registry — the cache never reaches `explore`/`run_sweep` or
  `theta_search` internals, so the two-run contract is preserved exactly).
  All byte/file comparisons and asserts stay on the main thread in the
  original order; worker panics propagate through `join().expect(...)`.
  Production paths, `export_registry()`/`SHARED_OUTCOME`, `fresh_tui`/
  `Tui::new` fresh builds and every pin untouched. Pin proof: suite
  **182/0** green; 9/9 `--nocapture` re-verify exit 0 (theta doc pin
  `refined_n == 18`, len 137,591, FNV-1a-64 `0x1a807fe9b7013ece`;
  l2-hit bounded; card-cache byte pins); assertion-macro census identical
  (`assert!` 321 / `assert_eq!` 194 / `assert_ne!` 8 / `debug_assert!` 0
  in main.rs); test count 182. HONEST FLOOR (documented, not hidden):
  37 Tui-constructing tests keep fresh builds (~5,800 s user floor) because
  `App::new` owns a non-`Clone` `Registry` (adding `Clone` is a production
  change, out of scope), and theta/explore internal registry builds
  (~5 per `theta_v2_document`) bypass the cache by construction and must
  stay fresh for the determinism gates. `l2_hit` left sequential after
  sharing (~30 s of renders, not a build hotspot). VERIFICATION:
  `cargo check --workspace --all-targets` 0 warnings (54.55 s);
  `tess-core --lib` 248/0 (0.92 s); `tess-tilings --lib` 2183/0
  (2673.40 s); baseline user 21,525.55 s / wall 1:58:41 / RSS 10.33 GB →
  after user 10,740.71 s / wall 30:20.55 / RSS 10.17 GB, same-box
  `/usr/bin/time -v cargo test -p tess-tui`, loadavg recorded beside every
  number (wall load-affected; user time is the cost claim). `FAST_DOCS=1
  make fast-gate` was NOT run by the worker session (honestly recorded);
  the full insurance at the merged tip covers it. The worker session died
  with an infrastructure error (`ECONNREFUSED`) AFTER the verification
  battery completed; the orchestrator finalized the report, commit message
  and single commit from the captured evidence (the `/tmp` baseline log
  was salvaged into `evidence/salvage-tmp/`) — no measurement was re-run
  or invented. Suite count unchanged: 42 cargo-scheduled binaries /
  2,950 tests (2,947 passed + 3 ignored). Report:
  `.scratch/perf-opt/tui-runtime/REPORT.md`.
- 2026-12-11 — **M313: GUI first-paint stall — lazy one-card registry seed, worker-built registry hand-off, and Arc-shared preview registries (production UI fix; registry census unchanged 284 built-ins / 379 memberships; suite 2,950→2,951 with tess-gui 94→95 tests; release map latency 44,169→396 ms ≈112×; RSS ~802→194 MB ≈4.1×; startup+worker CPU ticks ~88.8→46.6 s ≈1.9×; loadavg recorded beside every run).**
  The reported GUI startup failure — the `tessellix` window
  (`IsUnMapped`) for ~44 s release / >60 s debug while the main thread
  burned CPU — was root-caused to `GuiApp::new_lazy` paying the eager
  `tess_tilings::registry()` build on the UI thread before the first
  frame, plus `App::new`; eframe 0.29 hides the window until
  `post_rendering()` after the first painted frame. M312 measured that
  eager build at ~158–168 s user in debug; the release battery measures
  it as 37–38 s of the tab worker's registry+table lifetime. Fix:
  `new_lazy` seeds the `App` with ONE square spec card (the full
  registry's first card); the tab worker builds the full registry AND
  the tab table, sending `(Registry, Vec<Tab>)`; `poll_async_work`
  swaps on landing and carries placeholder-frame user state (viewport
  zoom/center, color mode, search, param cursor) instead of resetting
  through `App::new` defaults. `Registry` now derives `Clone` (Arc card
  sharing), so the 8 preview workers clone the loaded registry instead
  of rebuilding it ~8 times. The tab table still lands off-thread;
  Browse keeps its existing "loading tiling index…" placeholder. New
  unit test `lazy_registry_swap_carries_the_placeholder_frame_state`
  pins the swap semantics with two cheap Archimedean cards (never pays
  the eager build). HONEST TRADE: the registry+tab wall is unchanged
  (release 37/38/37 → 37/36/37 s; debug 166 s) — it is deferred off
  first paint, not reduced; the full grid still waits for the worker.
  VERIFICATION: pre-fix 3-run release baseline maps 43,646–44,785 ms
  (median 44,169), RSS 796,740–813,560 kB, CPU ticks 8,761–8,955 at
  the tab-landing frame → post-fix 3 runs 387/396/401 ms (median 396),
  RSS 194,080–195,236 kB, CPU ticks 4,643–4,671; debug post-fix map
  501 ms, tab lifetime 166 s, RSS 210,376 kB, CPU ticks 20,172; loadavg
  27.1–30.8 recorded per run; `cargo check --workspace --all-targets`
  0 warnings; `tess-core --lib` 248/0; new GUI swap test 1/0;
  `scripts/fast_gate.sh` 258 s wall (<5 min; core 248/0 + tess-tilings
  fast tier 7/0). Full workspace insurance GREEN: **42 suites /
  2,948 passed + 3 ignored = 2,951 tests / 0 failed**, every suite exit 0
  (aggregate user time 127,970.21 s; bounded parallel pools — the first
  pool covered 35 suites then hit the harness's 6-hour cap at 21,600 s,
  the resumed remaining 7 finished in 24,749 s; per-suite logs and
  `/usr/bin/time` files at `.scratch/gui-startup/`). Report:
  `.scratch/gui-startup/REPORT.md` + `run-base-*`/`run-fix-*` battery
  logs (programmatic only; no image evidence).
- 2026-12-11 — **M314: 22h(a) zellij-kit — Moroccan 8-point/45° piece-library foundation + one finite `zellij-star8-saft-patch` card (built-ins 284→285, memberships 379→380, Nonperiodic 18→19, Islamic family/IDS 74→75, Islamic tab stays 65, `NEVER_CLEAN_60` 70→71 odd with 128 odd-degree walls at δ=60; suite 2,951→2,968 with 17 new lib tests = kit 8 + card 9; full-workspace insurance deferred to the async merged-tip pool).**
  Pillar-3 foundation built on pillar-1 sources: Kaplan (2022) 8-point/
  45° skeleton family and Castéra (2010). Piece geometry is derived, not
  transcribed; saft proportions are undocumented and pinned here as a
  derived choice. New module `medallion/zellij_kit/` (`pieces`, `edges`,
  `batteries`): exact star8, square, 45°-rhombus, saft hexagon, octagon,
  diamond and cross polygons in K16 = Q(2cos π/8) with the gcd-reduced
  `Kq16` denominator wrapper; edge-mate contract (length class,
  orientation class); closure/orientation/edge-mate/float batteries with
  1e-9 float cross-checks; two-run byte determinism. ONE finite-patch
  card `zellij-star8-saft-patch` in `families/islamic/`, mirroring the
  `girih_decagon_patch` precedent: the REGION-SPIKE region — 1 star8 +
  8 safts = 9 pieces, exact area 80−52√2 in Q(√2) ⊂ K16 — edge-to-edge
  disk, empty beyond the rim, Nonperiodic primary with families
  [Islamic, Nonperiodic], deterministic emission. Census re-derived live
  from the failing guards; the per-card doc and the family/README/
  TAXONOMY/INDEX census surfaces synced. HONEST ORIGIN verbatim
  (source-anchored skeleton family; derived fill pieces; saft
  proportions undocumented; a piece-library foundation, not Castéra's
  inventory and not a 22h(a) card). VERIFICATION (programmatic only):
  targeted gates green — kit+card lib 17/0 (0.02 s warm); docs guards
  family_docs 291.16 s, tiling_docs 516.14 s, readme 606.26 s,
  census_surface 631.41 s, metadata-token 234.52 s; registry_groups
  289.69 s; family_census 11/0 at 267.02 s; scope gate covers the 75
  Islamic ids 259.24 s; never-clean guard 264.18 s; shape_separation 4/4
  at 328.29 s; `cargo check --workspace --all-targets` exit 0 / 0
  warnings in 41.21 s; two-run byte determinism; `hankin.rs` md5 frozen
  at e88a7030e7ef732e19b23403420de286; diff audit 17 files +1839/−48 on
  the §2.2 surfaces only. Deviations named: the 12-gon D4 Greek cross
  replaces the brief's 8-gon sketch; central coverage windows; census-
  surface pins are test/doc-only and guard-forced; no USAGE row (no
  flag). Full workspace suite DEFERRED per the 2026-12-11 fast-iteration
  directive: the async merged-tip bounded insurance pool owns the
  verdict, and any failure is backed out or repaired; push gates on it.
  Report: `.scratch/22ha-moroccan/zellij-kit/REPORT.md`.
- 2026-12-12 — **M315: REVIEW-current P0/P1 — portable leaderboard gates (no host-banked byte pins), zero-warnings bar restored, `make check` gains `--all-targets`, and the impact-scoped selector repaired for git-less/binary-only/nested surfaces (fast-tier landing `45af5b9` from the review-p0p1 worktree at base `97f4412`, rebased onto the pane tip `5b722a1` — clean; 4 files +233/−103; suite FLAT 2,968 tests / 0 failed on the pre-rebase gate evidence).**
  T1 (carried 12-05 T1, the suite-red cause): `theta_search`'s `v1_document_length_and_byte_identity_gate` dropped the absolute 100,323-B pin (renamed `v1_document_byte_identity_gate`; one shared search bundle per test binary, two-run identity + schema assertions retained per review T-1c), and the tess-tui twin `theta_v2_document_matches_the_banked_bytes` dropped the 137,591-B + FNV pins (renamed `theta_v2_document_structure_gate`; `refined_n == 18` + schema kept; the adjacent untouched `theta_v2_document_is_two_run_byte_identical` remains the portable identity gate; dead `fnv1a64` helper removed so the zero-warnings bar holds). W1: one-line `Some(delta)` → `Some(_)` at tess-tui main.rs:1581. D3: Makefile `check:` now `cargo check --workspace --all-targets`. T-3 + audit M1–M4: `scripts/impacted_tests.sh` rewritten — git-less fallback (positional/`--paths` changed paths, clear message), mktemp-unique command list per invocation under `/tmp/opencode` (the stale fixed-path collision from another session on this shared box was captured as evidence), `--bin` for the bin-only UI crates, nested integration files map to their parent target, `abs/mod.rs` → `abs::`, tess-core `lib.rs` honest no-root-tests note, and seven named doc/census guard filters replacing the 2,130-test `--lib tests::` over-select. VERIFICATION (programmatic only, loadavg recorded beside each): both theta gates green on this host — v1 1/0 at 685.5 s test / 11 m 25.8 s wall, v2 1/0 at 365.4 s / 6 m 05.6 s; five tess-tui guide filters green (export 27, explore_contract 12, explore 6, theta_contract 4; `tests::` 115 + one pre-existing failure — the stale M314 Nonperiodic order pin, proven unrelated by a pristine-base rerun and repaired separately as M320); seven guard filters select exactly 1 intended guard each; no invalid `--lib` remains for UI crates. `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings in 51.18 s. `hankin.rs` untouched; diff audit on the four owned files only. Report: `.scratch/review-fixes/P0P1-REPORT.md`.
- 2026-12-12 — **M316: REVIEW-current test-modularity batch — the Islamic browse fixture moves from tess-core into a tess-tilings integration test (E6), the duplicated test helpers collapse into a cfg-test `testkit` module (T-6, carried 12-04 M4), and `check_coverage` carries its cost contract (T-4). Worker landing `7a42198` from the review-testkit worktree at base `5b722a1`, rebased onto M315 `f72bc7f` — clean; 5 files +353/−862.**
  E6: `tess-core/src/browse.rs`'s hand-maintained `islamic_specs()` mirror (~80 rows) and its 3 fixture-dependent tests were removed (−303 lines); the new `crates/tess-tilings/tests/islamic_browse_schema.rs` (+174) feeds the REAL `tess_tilings::classification` into `browse_tabs_with(&registry(), classification)` and pins the live schema — 75 family / 65 tab memberships, partitions `[8,8,50,5,4]` (family) / `[6,6,48,5,0]` (on-tab), runs `(§1,6)(§2,6)(§3,48)(§4,5)`, first-appearance §1–§4, and five edge cases (hexagram→§1, najm-63→§4, girih ×2→§2, andritz→Andritz). Drift now fails in the crate that owns the registry; the census's `scope_gate_covers_exactly_the_75_islamic_ids` cross-guards it. T-6: `assert_finite_svg` 3 definitions → 2 shared functions in `src/testkit.rs` (+151; predicate + decoration variant, 4 call sites unchanged, interstitial battery imports aliased so its assertions stay byte-identical); `check_iso` 7 definitions → 1 shared fn across 31 call sites (7 imports swapped); `aabb_inside` 7 definitions + 14 calls → 1 private fn + 2 calls; `Rng` stays in `crate::tests`. T-4: `check_coverage` documents O(samples × tiles) and the rule to keep battery regions to a few hundred tiles and widen coverage by shifting the region, not enlarging it. VERIFICATION (impact-scoped only, no full workspace): 152 passed / 0 failed — browse 10, pentagons 131, decoration_finiteness 1, strapwork_bands 4, interstitial_secondary 5, islamic_browse_schema 1; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite arithmetic: −3 tess-core fixture tests, +1 tess-tilings integration test, net −2 (2,968 → 2,966 expected; if later re-derived live). `hankin.rs` untouched. Report: `.scratch/review-fixes/TESTKIT-REPORT.md`.
- 2026-12-12 — **M317: REVIEW-current documentation batch — stale census literals refreshed to the live registry, the agent contract names eleven families including isohedral, palette-bearing briefs own their tess-core surfaces, and the no-scaffolding contribution path is stated honestly (fast-tier landing `380bce6` from the review-docs worktree at base `97f4412`, rebased onto M316 `4ac8630` — clean; 4 files +29/−6, comments/docs only).**
  E8 (carried L3/L4 + audit): `crates/tess-core/src/experimental.rs:24` census comment 269/364 → **285/380** (the pane's own count assert stays separate per the module docs); `PATTERNS.MD` "Implemented: 166" → **285** and the renamed guard cite `readme_catalog_matches_registry` → `readme_matches_registry`; `tessellix/AGENTS.md` "ten families" → "eleven families" with `isohedral` named as the largest (81 cards; deliberately no hard-coded 81 to avoid the same rot). X4/E4: `AGENTS.md` and `docs/briefs/TEMPLATE.md` now state that palette-bearing families also touch `tess-core` (closed `FamilyTag` enum in `tiling.rs`, palette arms in `paint.rs`, emit sites), so a brief's Files-you-own checklist must account for that cross-crate change. X2 (user ruling: fleet-brief protocol only): `AGENTS.md` states "No scaffolding exists — this protocol is the contribution path" (no generator/xtask/macro/template crate; copy-nearest-precedent; a skeleton generator remains a proposed option). Stale-literal sweep (`\b(269|364|166)\b` over *.rs/*.md/*.MD/*.toml): only `experimental.rs:24` and `PATTERNS.MD:10` were live stale literals; `lib.rs` ×6 and CHANGELOG stay append-only history, `sayawen-21-substitution-design.md:686` stays frozen per the M240 precedent, and kuniform's two "166 boundary edges" are geometry, not census. VERIFICATION (targeted guards only): the six guard filters — `registry_groups_are_complete_and_canonically_ordered`, `readme_matches_registry`, `census_surface_docs_match_registry`, `tiling_docs_match_registry`, `family_docs_match_registrations`, `census_m_ledger_matches_changelog` — **6 passed / 0 failed / 0 ignored**, 459.23 s; live facts re-verified from the guards: 285 built-ins / 380 memberships / 11 families (`family_cases()`) / 12 tabs / isohedral 81 cards. `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT (docs/comments only). `hankin.rs` untouched. Report: `.scratch/review-fixes/DOCS-REPORT.md`.
- 2026-12-12 — **M318: REVIEW-current E5 — the duplicate-id guard becomes release-safe, plus a global id-uniqueness census and a loud-panic regression test (carried 12-04 L6; fast-tier landing `fbfea8d` from the review-registry-guard worktree at base `97f4412`, rebased onto M317 `0f6ad93` — clean; 2 files +43/−1).**
  `crates/tess-core/src/registry.rs`: `Registry::register`'s `debug_assert!` is now an always-on `assert!` carrying the same named message that names the duplicated id in every profile (release builds no longer silently shadow duplicates); no `RegisterError` type exists in the workspace (grep-verified), so the panic path is the correct hardening and the signature/census/ordering are untouched. New integration binary `crates/tess-tilings/tests/global_id_uniqueness.rs` builds the full `registry()` and asserts `every_registry_id_occurs_exactly_once` (id multiset sums to `registry.len()`, each id once) — chosen at the tess-tilings surface because only that crate can construct the real registry (tess-core building tess-tilings is a cycle), so a registry.rs unit test could only guard fakes. New `#[should_panic]` test `registry::tests::duplicate_id_panics_loudly_in_every_profile` proves the duplicate path fails loudly. VERIFICATION (targeted only): `cargo test -p tess-core --lib registry` **4 passed / 0 failed** (3 pre-existing + the new panic test); `cargo test -p tess-tilings --test global_id_uniqueness` **1 passed** at 98.4 s (registry construction dominating, matching review T-2.1); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** (all four crates, full-log grep). Suite +2 (2,966 → 2,968 expected; re-derive live). `hankin.rs` untouched. Report: `.scratch/review-fixes/REGISTRY-GUARD-REPORT.md`.
- 2026-12-12 — **M319: REVIEW-current X1 pilot — the uniform family's triple id bookkeeping collapses into one `TILINGS` const table (single source of truth), behavior byte-identical (frontier-tier landing `5b3a079` from the review-family-table worktree at base `97f4412`, rebased onto M318 `bf5f4f1` — clean; 1 file +65/−49, `families/uniform.rs` only).**
  One `pub(crate) const TILINGS: &[(&str, &str, fn() -> LatticeTiling)]` table (11 rows) now feeds `register` (by-value loop in table order = the old register slice), `lattice_tilings()` (derived from the label/constructor columns, preserving the old `(label, constructor)` pairs byte-exact — the labels include the Archimedean face configs, which are not derivable from classification), and the census's expected ids (derived from column 0) with the `r.len() == 11` count still the hand-edited pin plus added table-length and duplicate-id assertions so the guard is not weakened. The isohedral const-value shape cannot carry `LatticeTiling` (`Vec<Cell>` is heap-bearing), so the pilot uses const constructor fn pointers — the documented recipe. VERIFICATION (targeted only): `families::uniform` lib filter **34 passed / 0 failed** (all module batteries + `family_census_matches`); four `--exact` guards green — `registry_groups_are_complete_and_canonically_ordered`, `family_docs_match_registrations`, `lattice_culling_matches_brute_force`, `lattice_area_identity_over_the_lattice_class` (4/0 at 187 s); `browse_parallel_identity` small-registry 2/0. Byte-identity harness (deleted before commit): 11/11 uniform card fingerprints identical pre/post (sorted diff empty, sorted md5 `1a71eb68d678959f456004ef86e4bd02`), registry order identical (`square, hexagon, triangle, truncated-square, trihexagonal, snub-trihexagonal, elongated-triangular, rhombitrihexagonal, truncated-trihexagonal, truncated-hexagonal, snub-square`), census set/classification unchanged. Only the internal iteration order changed (table order vs the old hand list), which `BTreeSet` equality and the classification loop make order-insensitive. `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT. Deferred separately: the "census `IDS`" doc-text debris in lib.rs/README/TEMPLATE/uniform.md recorded in §5 of `.scratch/review-fixes/X1-PATTERN.md` (per-family migration recipe for the remaining 10 families, with measured triple-list line counts). `hankin.rs` untouched. Report/docs: `.scratch/review-fixes/X1-PATTERN.md` + `.scratch/review-fixes/x1-battery/`.
- 2026-12-12 — **M320: M314 integration repair — the stale Nonperiodic tab-order pin that left the tess-tui suite red after `zellij-star8-saft-patch` registered (fast-tier landing `5df8d1d` from the review-tab-order worktree at base `5b722a1`, rebased onto M319 `aeaea36` — clean; 1 file, 1 insertion, `tess-tui/src/app_ui.rs` only).**
  Root cause proven programmatically to be a stale pin, not a browse.rs sort bug: the failing assertion's live `left` side matched the stable-sort derivation exactly — `nonperiodic_rank` (browse.rs:189–198) puts omino/chair first, iamond/triangular second, everything else third, registry order within each rank. `zellij-star8-saft-patch` is a Nonperiodic primary registered immediately after `girih-decagon-patch` with tile_set "8-point star + saft hexagons" (no bucket keyword) → rank 2 → sorts last; the fix appends `"zellij-star8-saft-patch"` after `"girih-decagon-patch"` in `nonperiodic_tab_orders_ominoes_then_iamonds_then_the_rest`. Twin surfaces verified programmatically: the whole tess-gui crate was grepped for all 19 Nonperiodic ids — 13 hits, all order-independent selects/asserts, no id-list or order pins (count pins 75/65 were already M314-aware); tess-core browse.rs has no real-id pins; TUI count pins already said 19. VERIFICATION (loadavg recorded per run): the single filter reproduced the failure pre-fix (1 FAILED, 120.10 s test / 2:19.13 wall at loadavg 11.17), then post-fix **1 passed / 0 failed** (108.14 s / 1:49.31 at 15.29); `app_ui::tests` ×2 **54 passed / 0 failed** (128 filtered; 403.39 s / 6:43.69 at loadavg 26.04); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** (179 crates, 0:25.83). Suite FLAT (one expectation line; no test added or removed). Note: the pre-M315 selector emitted `--lib 'app_ui'` for this bin-only crate; the M315 rewrite emits `--bin` and this landing is the first to use the corrected surface. `hankin.rs` untouched. Report: `.scratch/review-fixes/TAB-ORDER-REPORT.md`.
- 2026-12-12 — **M321: REVIEW-current hygiene batch — the 85 KB single-line census ledger becomes a readable multi-line comment block (L1, carried), and the X1 pilot's doc-debris wording folds into the pilot's own surfaces (orchestrator landing in the main tree at `d768ed2`; 5 files, docs/comments only, no production code).**
  L1: `crates/tess-tilings/src/lib.rs`'s census ledger was one 85,066-character comment line; it is now 582 `//` lines (average 149 chars, maximum 657) split at milestone and clause boundaries. The `census_m_ledger_matches_changelog` extraction rule (header anchor + consecutive `//` lines, M-tokens from the block) still sees an identical token set — 204 numeric occurrences, 119 unique M-numbers, verified by set equality before/after. X1 pilot debris: the "census `IDS`" wording in `lib.rs` module docs, `README.md`, `docs/briefs/TEMPLATE.md` and `docs/families/uniform.md` now says "table-derived census ids", matching the M319 single-source table. No `IDS` list was removed — only the prose describing it was refreshed; CHANGELOG itself stays append-only history (the 636 KB is the milestone record, deliberately untouched). VERIFICATION (targeted guards only): seven filters green — `registry_groups_are_complete_and_canonically_ordered`, `census_m_ledger_matches_changelog`, `readme_matches_registry`, `family_docs_match_registrations`, `tiling_docs_match_registry`, `census_surface_docs_match_registry`, `tiling_docs_metadata_tokens_match_registry` — **7 passed / 0 failed** at 250.09 s; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Suite FLAT (no test added/removed). `hankin.rs` untouched.
- 2026-12-12 — **M322: fleet tier capacity update — the worker tier now carries two concurrent jobs (user directive 2026-12-12); tier parallelism mandates 4 fast + 2 worker + 1 strong + 1 frontier = at most eight concurrent jobs, with every slot an independent job in its own worktree (policy-only landing; AGENTS.md tier rule updated; no code or test change).**
  The orchestrator immediately filled the second worker slot with the M6 card-metadata probe-caching review job (`review-cardmeta`, base `0a03731`) alongside the E2 RenderOptions job; the other tiers remain at one in-flight job each. The user's capacity raise applies to the worker tier only — fast-worker stays at four (2026-11-27 directive), strong-worker and frontier stay at one. Suite FLAT; `hankin.rs` untouched.
- 2026-12-12 — **M323: REVIEW-current M7 — lattice index arithmetic becomes panic-free (saturating casts, i128 tile-count, period-reduced seed indexing) while generator output stays byte-identical (carried 12-04; fast-tier landing `0b252eb` from the review-casts worktree at base `d768ed2`, rebased onto M322 `02d18fb` — clean; 1 file +197/−10, `lattice.rs` only).**
  Three debug-build panic windows closed: (1) bounds extraction now uses `saturating_sub/add` after the saturating `floor()/ceil() as i64` casts (NaN→0, ±inf/out-of-range→±i64::MAX/MIN documented in place); (2) the tile-count comparison runs in `i128` with `saturating_mul` — exact for any window that can pass, and a saturated product produces the honest refusal — keeping `MAX_TILES = 250_000` and the exact message `"too many tiles for this view — zoom in"`; (3) `SeedPattern::base` reduces `i + j` modulo the pattern period via `rem_euclid`, mathematically identical for every i64-fitting index and defined at the extremes. VERIFICATION: `cargo test -p tess-tilings --lib lattice` **17 passed / 0 failed** (2189 filtered) incl. both culling/area guards and six new M7 cases (huge ±2e9 bbox refusal, ±1e308 span refusal, ±inf defined 9-tile result, NaN defined empty, extreme sliver defined, normal region unchanged); mutation check — old arithmetic restored panics 3/6 with the exact `multiply/subtract/add overflow` messages, fixed tree green 6/6; canonical `square` export md5 `0e79098789978cc744770ffce366a135` (48 tiles) and `triangle` `a35fd859c4becc6d6ccb6cc9c07f7c34` (90 tiles) pre/post byte-identical; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings. Suite +6 (2,968 → 2,974 expected; re-derive live). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/CASTS-REPORT.md`.
- 2026-12-12 — **M324: REVIEW-current E7 — the two disjoint dangling source citations are removed: the SAMPLE pane fixture's provenance string and the census ledger's checkpoint clause (fast-tier landing `1054b4f` from the review-citesrc worktree at base `ba8fa3e`, no rebase needed; 2 files +4/−5).**
  `crates/tess-core/src/experimental.rs`'s `#[cfg(test)]` SAMPLE fixture cited the dangling `.scratch/exp-sample/REPORT.md`; its provenance is now `"exp-sample — schema fixture placeholder, no external report"`, keeping the pinned `"exp-sample"` substring (`schema_constructs_end_to_end`), while the provenance test iterates only live ENTRIES. `crates/tess-tilings/src/lib.rs`'s M215 census ledger clause `; search script checkpointed .scratch/colormode-gui-shape-fix/wsearch.c` was dropped (the live token sits in the M321-split ledger, not at line 260 as the inventory's pre-split numbering said); the parenthetical closes after "star-cross among them)" and every M-token is preserved. VERIFICATION: removed tokens 0 matches in both files; remaining `.scratch` file tokens in these two files 16/16 exist → 0 dangling; `census_m_ledger_matches_changelog` 1/0 (M-token set matches); `cargo test -p tess-core --lib experimental` 17/0; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings. Suite FLAT. `hankin.rs` untouched. Report: `.scratch/review-fixes/CITESRC-REPORT.md`.
- 2026-12-12 — **M325: REVIEW-current E7 — the 76 mechanical `.scratch/d2-fit/FITTING-PLAN.md` citation tokens are stripped from the isohedral data modules, comment-only (fast-tier landing `a0dea80` from the review-citedata worktree at base `6a62cef`, no rebase needed; 76 files +76/−152).**
  Every occurrence sat on line 3 of the uniform three-line `//!` header in `crates/tess-tilings/src/families/isohedral/data_ih*.rs` (76 files × 1); the dangling `; see .scratch/d2-fit/FITTING-PLAN.md` clause is removed while the attribution ("GENERATED by poc.py (d2 phase 1) from the Tactile table (fitted exact coefficients)") and "Do not edit by hand" stay verbatim. The 81 `ihN.rs` instance modules (the concurrent X5 macro scope) carry none and were untouched; the five token-free `data_ih` headers (ih1/6/7/27/29, citing the in-repo design doc) were left alone. VERIFICATION: occurrences 76 → 0 in the isohedral dir and repo-wide; `git diff -U0` changed lines all start with `//` — **0 non-comment**; for all 76 files HEAD-minus-header equals working-minus-header byte-for-byte (data tables unchanged); `cargo test -p tess-tilings --lib families::isohedral` **690 passed / 0 failed** at 179.97 s; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/CITEDATA-REPORT.md`.
- 2026-12-12 — **M326: REVIEW-current E7 — the dangling docs-prose citations are closed: five re-pointed to existing siblings and six annotated as deleted, with guard independence re-proven (fast-tier landing `628b946` from the review-citerepoints worktree at base `ba8fa3e`, rebased onto M325 `b0c689b` — clean; 8 files +20/−16).**
  Re-points: `docs/briefs/cap-cut-project.md:12,46,90` and `cap-hat-substitution.md:297` → `.scratch/cap-worktree-salvage/` (holds all four probe scripts the brief names); `docs/briefs/kaplan-22a-motifs.md:105` → `.scratch/kaplan22a/` (its NOTES.md is titled "kaplan-22a NOTES (durable scratch)"). Annotations "(scratch workspace deleted)": `ammann-a3-a4.md:138` (the inventory's `ammann-a34-recon/` suggestion was rejected — that is the orchestrator recon artifact already cited by name, and M186 banks the real A3 scratch at `ammann-a3/`, not an obvious rename), `isohedral-generator.md:109` + `isohedral-generator-design.md:4,319` (spike files absent disk-wide; `isohedral-claims/` is a later prose audit only), `girih-decagon-patch.md:88` and `hole-inference.md:138` (no sibling). VERIFICATION: re-census over the 8 touched files — 16 token occurrences, 10 resolve on host disk, 6 carry the same-line deleted marker, **0 unannotated dangling**; the four doc guards (`readme_matches_registry`, `census_surface_docs_match_registry`, `tiling_docs_match_registry`, `family_docs_match_registrations`) **4 passed / 0 failed**; guard independence re-verified at this base (brace-matched bodies have 0 `.scratch` refs); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT. `hankin.rs` untouched. Report: `.scratch/review-fixes/CITEREpoints-REPORT.md`.
- 2026-12-12 — **M327: REVIEW-current E7 promotion — the nine load-bearing pane provenance reports move from machine-local `.scratch/` into tracked `docs/experimental-reports/`, and all 19 provenance strings plus the guard literals re-point in lockstep (fast-tier landing `f587fd0` from the review-expromote worktree at base `b0c689b`, rebased onto M326 `c57a9a0` — clean; 10 files +1810/−38, 137,361 B of promoted reports).**
  Nine reports promoted byte-exact (md5 table in the report): `exp-pairs.md` (30,652 B), `ah5-col-20-80.md`, `ah6-col-35-60.md`, `ah-field.md`, `ah7-check.md`, `ah8-hsq.md`, `ah-oct.md`, `ah-oct2.md`, `zellij-kit.md` (10,392 B). `crates/tess-core/src/experimental.rs`: all 19 entries' provenance strings re-pointed to `"<name> — docs/experimental-reports/<name>.md"` with prefixes/narratives preserved; the provenance test literals `".scratch/"` → `"docs/experimental-reports/"` and `"REPORT.md"` → `".md"`; the contract comments (~L35/68/113/1384) and section comments reworded/re-pointed, so the promoted-token grep count is **0**; the `SAMPLE` fixture stays untouched. VERIFICATION: `cargo test -p tess-core --lib experimental` **17 passed / 0 failed** (incl. `every_entry_has_provenance_status_and_note` and `schema_constructs_end_to_end`), `cargo test -p tess-tui --bins experimental` **9 passed / 0 failed** (the `exp-pairs` name-prefix pin), `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Remaining `.scratch/` provenance strings: 0; one out-of-scope gallery reference survives by design (dir exists). Suite FLAT. `hankin.rs` untouched. Report: `.scratch/review-fixes/EXPROMOTE-REPORT.md`.
- 2026-12-12 — **M328: REVIEW-current T-9 + T-2.1 — feature gating restored across the medallion tree and the shared test registry installed, with the compile matrix and fast-gate lane made honest (strong-tier landing `0f0616a` from the review-gating worktree at base `97f4412`, rebased onto M327 `20c514d`; 37 files +265/−47 after the rebase and the one integration fix).**
  T-9 root cause: the post-review medallion tree referenced `families::quasiperiodic` / `families::islamic` without cfg guards (7 errors all-off, +14 lib-test; every partial build failed) and nothing ran the hygiene check. Repair: the consuming medallion submodules are gated (quasiperiodic cluster ×7, weave→islamic), the cross-family `rosette_transform_penrose` card sits behind `quasiperiodic` as a pure cfg-block (mod decl, register line, census IDS, `EXPECTED_LEN` 75/74 — default registration untouched at 75), and 17 test binaries + 1 example carry `required-features`. En-route root cause fixed: `sweep.rs`'s canonical test imported an islamic-gated symbol despite being uniform-only. T-2.1: every guard rebuilt the registry per call; a `OnceLock<Registry>` `test_registry()` now serves all 23 read sites (production `registry()` untouched; `card()` returns `&'static Registry` with the stale "not Sync" doc corrected). Rebase integration fix: `testkit.rs` gains module-level `#![allow(dead_code)]`, because the M316-shared test helpers have no consumers in feature-subset test builds — without it the partial-feature lanes emitted 7/7/5 warnings. VERIFICATION on the rebased tree: `cargo check -p tess-tilings --all-targets` for default / no-features / uniform / islamic → all exit 0 with **0 errors and 0 warnings**; `census_m_ledger…` and the named registry guard pair green; `registry_groups_are_complete_and_canonically_ordered` **1 passed / 0 failed** at 236.39 s; census both cfg branches green (default 75; islamic-only 74); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings; `make check-no-features` works; `scripts/fast_gate.sh` gains the feature-matrix branch (`bash -n` clean; ~0.4 s cached / ~2.7 s after a touch). Suite FLAT (2,974 expected; gating adds no tests). Documented follow-up: partial-feature *test* runs still hit full-registry pins (pre-existing, out of T-9's compile-matrix scope). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/GATING-REPORT.md`.
- 2026-12-12 — **M329: REVIEW-current M2 — 89 float-sort comparisons become `total_cmp` across 19 production files, with finite-data output byte-identical and every comparator chain converted wholesale (carried 12-04; fast-tier landing `7683c38` from the review-floats worktree at base `d768ed2`, rebased onto M328 `31b8e23` — clean; 19 files, comparator-only changes).**
  Every `partial_cmp(...).unwrap()`/`.expect(...)` in allowed production source was converted to `total_cmp`, including the two masked `unwrap_or(Ordering::Equal)` comparators (`strapwork.rs` face traversal, `ammann_a4.rs` `zcmp`) and the one `.expect("angles are finite")` site (`arrangements.rs`); `Vec<f64>` motif offsets use a lex helper `total_cmp_f64_slices`. Direction, tie-break precedence and dedupe semantics are untouched; post-conversion grep shows zero remaining `partial_cmp` sites in allowed source. Deferred to their owning jobs: `crates/tess-core/src/svg.rs` (12 comparisons / 5 sites, the RenderOptions refactor) and `tess-gui/src/ui.rs` (8 / 3, the GUI-split landing); `tess-tui/main.rs:741` is an `Option::expect`, not a comparison; `wis_12_fold.rs`'s `Q::partial_cmp` is exact-rational, not `f64`. VERIFICATION: byte identity proven on all seven emitted artifacts between the base-built and post-change tess-tui — four canonical SVGs (704 tiles each), `sweep-square.json/.csv`, and `theta-v2.json` (18 refined rows) — `cmp` + SHA-256 all identical, no re-pin and no byte drift on finite data; targeted suites `tess-core` **72 passed / 0 failed** (`paint` 45, `strapwork` 21, `symmetry::overlay` 6; `svg::orbits` honestly has 0 tests but its export path is byte-checked), `tess-tilings` **1,210 passed / 0 failed** across all ten mandated filters incl. theta byte-identity gates and fields exact-vs-float order batteries; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT (comparator conversion; no test delta). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/FLOATS-REPORT.md`.
- 2026-12-12 — **M330: REVIEW-current M6 — the card probe's generate-derived symmetry facts are memoized process-wide per tiling identity, turning repeated full-registry builds from 14.0 s into 1.5 ms (worker-tier landing `5b33512` from the review-cardmeta worktree at base `0a03731`, rebased onto M329 `5ef7b00` — clean; 2 files +587/−11).**
  `crates/tess-core/src/browse.rs`: the generate-derived `group`/`lattice`/`notes` facts are memoized in a private `OnceLock<Mutex<HashMap<…>>>` keyed by `(opaque id(), FNV-1a-64 fingerprint of declared ParamSpecs)` — identity-only, documented; tess-core still encodes no tiling semantics. `class` stays per-call, trait reads (`id/name/description/category/params`) stay per-call, and the periodic masking (incl. the Experimental P1-placeholder rule) is recomputed per call. The mutex is held only around O(1) map ops — **probe generation runs outside the lock**, so `browse_tabs_with_parallel`'s fan-out stays parallel; concurrent double-misses insert once via the `Entry` API and count both probes. No new public API; the `(runs, hits)` counters are `#[cfg(test)]`-only. New companion test `tests/browse_memo_latency.rs` (`#[ignore = "measurement: …"]`, T-7 pattern). VERIFICATION (debug, loadavg 16–19, 24 cores): 285 tilings / 380 cards serial cold **14.008671123 s** → warm **1.532601 ms** (9140×), parallel warm N=8 1.423215 ms, schema byte-identical (asserted in-test); cache-hit counts exact — first call per identity `(runs=1, hits=0)`, two more `(runs=1, hits=2)` → zero extra generate calls on the second full-registry build (285/285 memo hits). Test surfaces: `tess-core --lib browse` **16/16**, `islamic_browse_schema` 1/1, `browse_parallel_identity` 4/4 (full-registry serial vs parallel N=1/2/8), dual registry-sync 1/1, `browse_memo_latency --ignored` 1/1, tess-gui bins browse 4/4 + tab 12/12, tess-tui bins browse 6/6 + tab 23/23 + list 2/2; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings (run twice, second forced by touching all four crate roots). No `CardMeta` field changed; `browse_tabs`/`_with`/`_with_parallel` outputs and ordering byte-identical cold or warm; thread-safe and deterministic (parallel stability pinned). Honest note: first-build-per-process cost is unchanged — the memo removes *repeated* builds (the suite's 5× full-registry builds, repeated UI construction). Suite +6 (`--lib browse` 10→16). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/CARDMETA-REPORT.md`.
- 2026-12-12 — **M331: fleet build admission control — a flock slot wrapper now fronts every fleet compile, with sccache and CARGO_INCREMENTAL=0 wired in; release builds are orchestrator-only (`scripts/build_slot.sh` new, `AGENTS.md`/`Makefile` documented; 3 files).**
  `scripts/build_slot.sh` takes one of N `flock` slots from `/tmp/opencode/build-slots` before `exec`ing the command, so at most `BUILD_SLOTS` cargo processes compile at once (default 4; N ≈ cores/jobs-per-build). The slot fd survives the exec, releasing when the wrapped command exits; portable to worker hosts (bash, `flock`, `mkdir` only). Measured: six `sleep 1` tasks at 2 slots finished in **3 s wall** (serialization proven); `BUILD_SLOTS=2` accepted. The wrapper exports `CARGO_INCREMENTAL=0` (sccache cannot cache incremental builds) and `RUSTC_WRAPPER=sccache` when present, sharing one cache across worktrees at nearby commits — making per-worktree `target/` dirs disposable. sccache 0.7.7 verified: a wiped `CARGO_TARGET_DIR` second `cargo check -p tess-core` took **0.23 s vs 1.87 s** cold, stats showing **1 cache hit / 1 miss** (`SCCACHE_DISABLE=1` opts out). Measured host: 24 cores, ambient loadavg 27–34; main `target/` = **22 GB debug + 995 MB release**, so release builds are not the disk weight. Policy recorded: **workers never run `cargo build --release` unless briefed**; the orchestrator release-builds only `tess-tui`/`tess-gui` after a landing. Suite FLAT (tooling/docs only, no Rust change). `hankin.rs` untouched.
- 2026-12-12 — **M332: REVIEW-current T-2b — the per-family subset lane is exposed as `make test-family FAST_FAMILY=<kit>`, at full integration-binary strength, documented and guarded (fast-tier landing `97ba6e4` from the review-testfamily worktree at base `689784d`, no rebase needed; 2 files +14/−1).**
  `Makefile`: new `test-family` target (in `.PHONY`) with an empty-name usage guard (`usage: make test-family FAST_FAMILY=<kit>`, exit 1) running `$(CARGO) test -p tess-tilings --test $(FAST_FAMILY)` — full strength, no fast_gate smoke skips. `fast-gate` untouched; `scripts/fast_gate.sh` untouched (`bash -n` clean, empty diff). `AGENTS.md` Commands: documents the honest per-family lane, kit discovery via `ls crates/tess-tilings/tests/*.rs` (40 live kits), and the distinction from `scripts/fast_gate.sh FAST_FAMILY=<kit>` (smoke variant skipping raster/byte/distinctness). VERIFICATION: `make test-family FAST_FAMILY=orientation_separation` **1 passed / 0 failed**, 304.04 s test / 319.55 s wall (/usr/bin/time USER 299.53 s, MAXRSS 460,860 kB) at load 14.69 → 25.73; empty FAST_FAMILY exits non-zero with the usage line; `make help` lists the target; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings (44.6 s). Honest cost note recorded: 39 of 40 kits call `tess_tilings::registry()`, so the debug registry build dominates each kit (T-2 cost). Suite FLAT (Makefile/docs only). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/TESTFAMILY-REPORT.md`.
- 2026-12-12 — **M333: REVIEW-current T-5 — the first per-family `generate` latency guard ships: an 11-family warm budget test plus an ignored re-baseline table (fast-tier landing `4c68e31` from the review-t5guard worktree at base `689784d`, rebased onto M332 `d5ed5d8` — clean; 2 files +348, `tests/perf_guard.rs` new).**
  `crates/tess-tilings/tests/perf_guard.rs` (std-only, zero dev-deps): `perf_all_families_warm_budget()` loops the 11 families serially with family-scoped registries and each representative card's default `ParamSet`; 1 discarded cold `generate`, 3 warm samples, median-of-3, one retry on cap breach, collect-all/fail-once with the full table. Caps exactly per the audit: uniform/quasiperiodic/arrangements/pentagons/laves/kuniform/reptiles/aperiodic/pavers = 25 ms floor (quasiperiodic, aperiodic at 50), islamic 50, isohedral 3,500; rule `max(25 ms floor, 50× measured warm-median)` documented in-file. Companion `#[ignore = "measurement: T-5 per-family generate latency table"]` prints cold / warm-1 / median-of-7 / min with no assertion. Not added to `fast_gate.sh` — islamic `register()` alone is ~2 min CPU and the lane is contention-sensitive; AGENTS.md documents the on-demand slow lane. VERIFICATION: guard **1 passed / 0 failed / 1 ignored** at 158.59 s (loadavg 16.32→28.53), margins 48×–378×, no retries; ignored table **1 passed** at 175.12 s printing isohedral 66.880 ms median (audit 70.0 ms) and all families (uniform 0.091, quasiperiodic 0.501, arrangements 0.189, pentagons 0.061, laves 0.152, kuniform 0.127, reptiles 0.069, aperiodic 0.645, pavers 0.050, islamic 1.476); mutation check — uniform cap 25→0.001 produces `FAILED`, the message names `uniform: warm median 0.130 ms > cap 0 ms (after one retry) (card square)` and collects all 11 rows with `<-- OVER CAP (after retry)`, restored byte-identical (md5 `0d9e584c…`, no traces). `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings at 46.68 s. Suite +1 gate +1 ignored companion. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/T5GUARD-REPORT.md`.
- 2026-12-12 — **M334: fleet efficiency — `scripts/fast_gate.sh` now takes build slots for all seven of its cargo invocations, so merge-cycle gates honor the flock admission control (fast-tier landing `0ee21da` from the review-gateslots worktree at base `d5ed5d8`, rebased onto M333 `3821f87` — clean; `fast_gate.sh` +8/−7).**
  Every live cargo call (:31, :40, :42, :45, :61, :81, :93) is wrapped as `scripts/build_slot.sh cargo …` with semantics unchanged (`set -euo pipefail`, exit codes, `FAST_FAMILY`/`FAST_DOCS` branches); a header line documents BUILD_SLOTS=4 and the sccache/CARGO_INCREMENTAL=0 wiring. `Makefile`, `AGENTS.md`, `build_slot.sh` untouched. VERIFICATION: `bash -n` clean; `scripts/build_slot.sh true` acquires slot 2/4; default gate **exit 0 — wall 4:28.61 / user 296.81 s** (loadavg 28.8→26.9) within the <5 min budget, tess-core lib **252/0**, tess-tilings fast tier **7/0** (2,199 filtered), all check steps clean; `orientation_separation` branch **exit 0 — wall 7:21.05** (kit **1/0** at 293 s, matching M332's 304 s); sccache delta hits +426, misses +89; workspace `--all-targets` check 0 warnings. Slot acquisitions observed 5 per default run, 6 per family run. Honest note: the only warning anywhere is the pre-existing `total_cmp_f64_slices` dead-code warning in the `--no-default-features` partial build (fixed immediately in M335). Suite FLAT. `hankin.rs` untouched. Report: `.scratch/review-fixes/GATESLOTS-REPORT.md`.
- 2026-12-12 — **M335: integration repair for M329/M333 — the partial-feature matrix stays warning- and error-free: the `total_cmp_f64_slices` helper is cfg-gated to its islamic consumers, and `tests/perf_guard.rs` carries all-family `required-features` (2 files).**
  M329 left `theta_search.rs`'s new lex helper `total_cmp_f64_slices` compiled but unused when `islamic` is off (its only consumers `rank_motif_rows` and `grid_order_motif` are already `#[cfg(feature = "islamic")]`), producing the sole partial-build dead-code warning found by M334's verification. Fix: the helper now carries `#[cfg(feature = "islamic")]`, with a comment naming both consumers. M333's `tests/perf_guard.rs` loops every family's `register`, so it failed to compile in partial-feature builds (`error[E0433]: could not find uniform in families`); fix: a `[[test]]` entry with `required-features` listing all eleven families, matching the M328 precedent. VERIFICATION: `cargo check -p tess-tilings --all-targets` for default / no-features / uniform / islamic → all four **Finished, 0 warnings and 0 errors** (exit 0); `make check-no-features` works; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Default-feature behavior unchanged (islamic default-on ⇒ helper compiled as before; perf_guard's required-features are satisfied). Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`.
- 2026-12-12 — **M336: fleet efficiency — the Makefile's compile targets now route through the flock admission control, with `release` explicitly marked orchestrator-only (fast-tier landing `df1f5fa` from the review-makeslots worktree at base `95c2715`, no rebase needed; `Makefile` +14/−10).**
  Added `SLOT_BUILD ?= scripts/build_slot.sh $(CARGO)` and used it for `build`, `check`, `check-no-features`, `clippy`, `test`, `test-one`, and `test-family`; the "Fleet builds" header comment records the wiring, and a note above `release` states it is orchestrator-only per M331 (workers must not use it). Untouched: `fmt`/`fmt-check`, `gui`/`tui`/`list`/`export`, `clean`, `help`, and `fast-gate` (already slot-wrapped inside `fast_gate.sh`). VERIFICATION (loadavg 18–29): `make help` lists all 17 targets unchanged; `scripts/build_slot.sh true` acquires slot 2/4; `make check-no-features` green at 4.61 s; `make check` green **0 warnings** at 35.01 s (user 52.89 s); `make test-one T=square_covers_region` **4 passed / 0 failed** at 0.85 s warm; `make build` green producing debug `tess-tui` 74 MB / `tess-gui` 249 MB at 2.77 s (sccache-warm); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Not run by scope: `make test` (full suite) and `make release` (orchestrator-only). Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/MAKESLOTS-REPORT.md`.
- 2026-12-12 — **M337: REVIEW-current X3 + T-2(d) — the closed-registry ruling and the cargo-over-nextest decision are recorded in tracked docs (fast-tier landing `fa4da45` from the review-decisions worktree at base `95c2715`, rebased onto M336 `448d98e` — clean; 2 files +29).**
  `docs/DESIGN.md:51–67` new section `Registry extensibility: closed by decision` (user ruling 2026-12-12): the built-in registry stays closed — no external testkit crate, no registry-injecting constructors; the fleet-brief protocol is the contribution path; rationale records that both UIs hard-code `tess_tilings::registry()`, the correctness battery is crate-private, and an injectable-registry API is declined; it links the recorded X2 note (`AGENTS.md:174`). `AGENTS.md:36–45` records the T-2(d) verdict: keep cargo filtered runs for the lib lane; nextest is absent on the host (no install path/network at audit time), and PERFAUDIT's measured ~0.3 s per-launch (176 MB test binary; 4-test run 0.333 s at loadavg 15–26) extrapolates to ~660 s across the 2,202-test lib versus cargo's single launch; revisit only if isolation/retries become needed, and any future install must be ≥0.9.150 (GHSA-vc25-qg58-w57c affects 0.9.125–0.9.149). VERIFICATION: four doc guards — `readme_matches_registry` 217.18 s, `tiling_docs_match_registry` 172.73 s, `family_docs_match_registrations` 79.32 s, `census_surface_docs_match_registry` 166.64 s — **4 passed / 0 failed**; all three `unique_anchor` pins in the edited files still occur exactly once; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings after a forced recheck; full suite not run. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/DECISIONS-REPORT.md`.
- 2026-12-12 — **M338: REVIEW-current E7 closure — the last unhandled dangling `.scratch/` citation is removed; the six remaining dangling rows are all M326-annotated, so unhandled dangling is 0 (fast-tier landing `8299d10` from the review-e7rest worktree at base `ba35c12`, no rebase needed; `tess-tui/src/main.rs` +1/−3).**
  Programmatic re-census in tracked scope (CHANGELOG ledger and user-owned `REVIEW-*.md` excluded): **147 rows / 90 distinct tokens**, of which 140 rows / 85 tokens exist live under `.scratch/`, leaving **7 dangling rows / 5 tokens** — six doc rows already annotated "(scratch workspace deleted)" by M326, and exactly one unhandled: `tess-tui/src/main.rs`'s test comment citing `.scratch/pane-rebuild/strap-lines/REPORT.md`. The audit's "39" reconciled cleanly: `git grep -c` = 39 lines at both `3821f87` and `ba35c12` (lib.rs:2338 has two tokens on one line → 40 occurrences), and exactly one of those was dangling. The pointer clause is stripped (the pin values `EXPECTED_BYTES`/`EXPECTED_FNV` live in the test itself); the inventory's re-point suggestions for `ammann-a34-recon/` and `isohedral-claims/` are rejected as *different* workspaces — M326's measured rationale stands, annotations kept, provenance not falsified. After: 146 rows / 89 tokens, raw dangling 6 rows / 4 tokens (all annotated), **unhandled 0**. VERIFICATION: `pane-rebuild/strap-lines` **0 matches** in main.rs and across tracked in-scope files; provenance literals confirmed `docs/experimental-reports/` + `.md` (`experimental.rs:1401/1406`); no guard or runtime parses `.scratch/` paths; `cargo test -p tess-tui --bin tess-tui strap_lines` **2 passed / 0 failed** (180 filtered); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/E7REST-REPORT.md` (plus `e7rest-dangling.tsv`).
- 2026-12-12 — **M339: REVIEW-current T-8 — the theta/explore engine output contracts move from the 2,614 s TUI suite to a tess-tilings integration binary, with the document builders promoted into the library and byte identity proven (worker-tier landing `0131d5d` from the review-t8 worktree at base `689784d`, rebased twice onto M338 `a4fc20b` — clean; 4 files +676/−592).**
  `tess-tilings`: `theta_search::v2_document()` promoted as documented public API with exact call order (`run_search → run_refinement → leaderboard_json_v2_with`); `sweep::{leaderboard_json, leaderboard_csv, write_gallery}` plus 13 helpers promoted — an automated brace-matched diff proves all 15 bodies byte-identical except intended `pub`/rename/path-qualification; `write_gallery` keeps the islamic gate (calls the islamic-gated `theta_gallery_svg`); sweep module doc updated to the single fs entry point. New `tests/engine_output_contract.rs` (`cfg(all(uniform, islamic))` per precedent) carries the 5 moved pins — no absolute byte-length pins (T-1 policy), M312 scoped-thread shape, fresh registry per run. `tess-tui`: `theta()`/`explore()` delegate to the library; the theta/explore cluster, wrapper and 5 tests are removed, imports/comments updated; CLI-parse and doc-coupling pins stay. VERIFICATION (rebased tip, loadavg 15.9→16.2, via build_slot.sh): `engine_output_contract` **5 passed / 0 failed at 547.42 s**; `--bins theta` **8/8 at 170.35 s** (from 11/658.93 s pre), `--bins explore` **16/16 at 105.03 s** (from 18/151.33 s); `--lib theta_search` **16/16**; four feature matrices exit 0 with 0 warnings/errors; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Byte identity: `theta-v2`, `explore.json`, `explore.csv` and the gallery are all **IDENTICAL pre→post** (theta-v2 sha256 `dedebfc6…4217`, the banked artifact; gallery-sum diff empty) — no repin. Honest notes: the CLI-level two-run pins now exercise the library surface (deleted glue was parse+write only; parse stays pinned tess-tui-side); wall-time deltas are load-confounded, so the structural claim is count-based. Suite: TUI loses 5 pins, tilings gains 5 — FLAT overall. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/T8-REPORT.md`.
- 2026-12-12 — **M340: REVIEW-current X1 extension — the `laves` family adopts the uniform pilot's single-source `TILINGS` const-array, with registration, lattice table and census ids all derived from one list (fast-tier landing `596166d` from the review-x1batch worktree at base `ba35c12`, rebased onto M339 `522965f` — clean; `families/laves.rs` +60/−40).**
  `pub(crate) const TILINGS: &[(&str, &str, fn() -> LatticeTiling)]` carries the 8 entries in old register order (the cairo entry keeps its short `"cairo"` label — the same label≠id case as uniform's Archimedean labels); `register` becomes a loop over `TILINGS`, `lattice_tilings()` derives cols 1–2, and the census `IDS` const is deleted in favour of col 0. Guards mirror uniform's five asserts with the `laves` prefix; classification arms untouched; count pin stays 8 by hand. **Second pilot stopped honestly:** `kuniform` register lists **40** tilings but `lattice_tilings()` lists only **33** — the seven primaries landed M95–M108 were never added to the culling cross-check. The uniform shape derives the lattice table from *every* entry, so replicating it would add 7 battery comparisons and break the pinned **139** in `lattice_area_identity_over_the_lattice_class` (`lib.rs:3637`, quoting DESIGN.md) — a behavior change out of scope; the file is untouched and the gap is documented with a recommended follow-up (prove the 7 entries pass the battery, extend the 139 pin, then apply the pattern). VERIFICATION: `families::laves` **29 passed**, `families::kuniform` **154 passed** (non-regression), `family_census_matches` **11 passed**, `lattice_culling_matches_brute_force` **1 passed** at 108 s, `registry_fingerprint_stability…order_sensitivity` **1 passed**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Byte identity pre→post: `tess-tui list` 366 lines **cmp clean**, `cairo-pentagonal` SVG (697 tiles, md5 `2d5b31cf…e34`) and `kuniform-p6m` SVG (672 tiles, md5 `b1686097…819`) **identical**. No tests added/removed; census counts and tab membership unchanged. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/X1BATCH-REPORT.md`.
- 2026-12-12 — **M341: T-5 follow-up — the perf lane is exposed as `make perf-guard` and `make perf-table`, both through `SLOT_BUILD`, documented as an on-demand slow lane outside `fast-gate` (fast-tier landing `4051703` from the review-perfmake worktree at base `3da2ae1`, no rebase needed; `Makefile` +12/−2).**
  `perf-guard` runs `$(SLOT_BUILD) test -p tess-tilings --test perf_guard`; `perf-table` runs the ignored companion with `--ignored --nocapture`; both are added to `.PHONY` and listed in `make help`. The slot-list header comment is updated and the honest note records why the lane is **not** part of `fast-gate` (islamic `register()` ~2 min CPU, contention-sensitive; PERFAUDIT §A.4). VERIFICATION (loadavg 20–29): `make perf-guard` **1 passed / 0 failed / 1 ignored at 152.64 s**, wall **3:06.34 / user 136.53 s**; `make perf-table` green printing the 11-family table, wall 2:28.83 / user 140.07 s, **isohedral median 37.304 ms** (min 33.101) ≈34× the next-slowest family (aperiodic hat 1.098 ms); `make check` exit 0 / **0 warnings** at 39.62 s. The cap margins remain ≥40× under this run. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/PERFMAKE-REPORT.md`.
- 2026-12-12 — **M343: integration repair for M342 — the partial-feature matrix is green again: the F1 regression pins stop borrowing the islamic-gated sweep panic helper (1 file, fields.rs +21/−1).**
  The status refresh at `66dd666` found `--no-default-features` and `--features uniform` lanes red (`E0425: cannot find panic_payload_message in crate::sweep`): M342's `ksign_refusal` test helper called `crate::sweep::panic_payload_message`, which is `#[cfg(feature = "islamic")]`-gated (sweep.rs:1144). The exact coupling T-9 flags — the F1 fix's own test helper became the regression source. Fix: a self-contained `panic_payload_message` extractor inside the fields test module, with a comment recording why delegation is avoided (sweep is islamic- and, after T-2(c), research-gated). VERIFICATION: `cargo check -p tess-tilings --all-targets` for default / no-features / uniform / islamic → all four **Finished, 0 warnings, 0 errors**; `cargo test -p tess-tilings --lib fields` **60 passed / 0 failed** (2,154 filtered). Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`.
- 2026-12-12 — **M344: REVIEW-current X5 — the 81 isohedral instance modules are macro-ized into two macros in `families/isohedral.rs`; instance code drops 14,453 → 3,045 lines (−79%) with byte-identical geometry (frontier-tier landing `bb579e9` from the review-ihmacro worktree at base `d768ed2`, rebased twice onto M343 `6da9afa` — clean; 82 files +1,749/−12,920).**
  Two macros (237 added lines in `families/isohedral.rs`) generate every instance module from its `data_ih*` tables; **81/81 cores migrated**, no module excluded. Bespoke tails stay verbatim in `extras`: ih10 (`np=0` variant `pts.len() > NV + 2`, with its `ParamSet`/`Query` imports), ih7 (Q√3), ih27 (Cairo topology), ih29 (straight-edge + `field::Q`). VERIFICATION — byte identity is fully programmatic: a temporary probe over all 81 cards at `(-4,-3)–(6,5)` with default params, FNV over proto/seed/level/reflected, every polygon point and periodic vector, produced an **empty 81-line census diff** before vs after; `tess-tui --list` is **132,527 bytes, FNV `0x1e5f6454787d328b`, byte-identical** (366 lines / 81 `ih*` cards); seven pilot pattern exports (1200×900, s2.0, r0) replayed with the final post-cutover binary all MATCH; an identity dry-run re-extracting `git show HEAD` originals vs generated invocations was **81/81, 0 failures** (metadata literals, shape ids, defaults, spec label/max/default, eight test args, census maps, full test-name sets). Gates at merged tip: `--lib families::isohedral` **690 passed / 0 failed at 184.54 s** (1,524 filtered); `browse_parallel_identity` **4/0** at 109.98 s, `family_tag_survival_census` **4/0** at 91.61 s, `orbit_mode_census` **5/0** at 143.18 s; registry guard 1/1 and params 2/2 at base; `pattern_collapse_fallback` 6/6 incl. the 18-card render test alone at 2,226 s; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` 0 warnings. No STOPs. En-route honesty: the integration compile exposed `warning: unused macro definition: ih_np0_smoke` (test-only uses outside `cfg(test)` lib builds) and unused `ParamSet`/`Query` imports in generic np=0 tails — fixed by `#[cfg(test)]`-gating the macro definition and dropping those imports except ih10's verbatim tail. Registry order/census/generation unchanged. Suite FLAT (no test changes). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/X5-MACRO.md`.
- 2026-12-12 — **M345: REVIEW-current X1 follow-up — the seven kuniform primaries join the lattice cross-check, the pinned lattice class grows 139 → 146 honestly, and `kuniform` adopts the TILINGS single-source pattern (fast-tier landing `889210b` from the review-kuniformx1 worktree at base `3da2ae1`, rebased onto M344 `71e386e` — clean; 3 files +100/−132).**
  The seven primaries `n20/n12/n19/n4/n14/n3/n15` (landed M95–M108) were registered but absent from `lattice_tilings()`; the follow-up **proved them lattice-representable** before changing anything: `lattice_culling_matches_brute_force` and `lattice_area_identity_over_the_lattice_class` both pass with all seven included, and every per-tiling Σ-areas == |det| identity holds over all 146. The pinned count in `lib.rs` moves **139 → 146** (assert value and failure text) and `DESIGN.md:71` moves `All 139` → `All 146`; the guard re-runs green. Then `kuniform` adopts `pub(crate) const TILINGS: &[(&str, &str, fn() -> LatticeTiling)]` with **40 entries in register order** (the n7/n6 historical tail quirk preserved; fn pointers because `LatticeTiling` holds a `Vec`); `register()` loops it, `lattice_tilings()` derives cols 1–2, the census `IDS` const is removed, and five guards mirror uniform's asserts with the `kuniform` prefix (count 40 / register-vs-TILINGS len / membership / duplicated-id / classification arms). Classification arms untouched. A pre-existing stale `124` doc-comment above the test is left untouched (out of scope; recorded in the report). VERIFICATION at merged tip (loadavg 9.1→4.1, via build_slot.sh): kuniform lib **154 passed / 0 failed at 68.85 s**; area identity (146 pin) **1/0 at 137.91 s**; culling **1/0 at 71.00 s**; fingerprint stability/order-sensitivity **1/0** at base. Byte identity pre→post: `tess-tui list` **byte-identical**, `kuniform-p6m` (672 tiles, md5 `b1686097…819`, the M340 baseline) **identical**, and the newly-added `kuniform-n20` (1,223 tiles, md5 `c5579cc6…4f9`) **identical**. `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / 0 warnings. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/KUNIFORM-X1-REPORT.md`.
- 2026-12-12 — **M346: REVIEW-current T-2(c) — the θ/explore engines move behind a non-default `research` feature, so the default tess-tilings lib no longer compiles or tests them while the UIs keep their CLI (worker-tier landing `af3da65` from the review-researchfeature worktree at base `522965f`, rebased onto M345 `182f7e1` — clean; 4 files +40/−2).**
  `crates/tess-tilings/Cargo.toml` gains `research = []` (not in `default`); `lib.rs` gates `pub mod sweep;` and `pub mod theta_search;` with `#[cfg(feature = \"research\")]`, updates the module docs truthfully and adds a crate-doc **# Features** section (no root re-exports existed for either module). Consumers mapped exhaustively: `tess-tui`'s dependency gains `features = [\"research\"]` (no `main.rs` edit — CLI surface code-identical; theta/explore commands plus the freedom-flag wrappers and pins run unchanged); `tests/engine_output_contract.rs` extends its file-level cfg to `all(uniform, islamic, research)` (M339 precedent); the 20 `sweep::tests` + 16 `theta_search::tests` ride their modules' gate; `tess-gui`, `tess-core` and other tests/examples carry **zero references**. No API-semantics change anywhere — no STOP condition. VERIFICATION: four feature matrices at the merged tip (`default`, `--no-default-features`, `--no-default-features --features islamic`, `--features research`, all `--all-targets`) **exit 0, 0 warnings**; default `engine_output_contract` **0 tests, exit 0**. Default-lib census reconciles exactly: 2,206 at M339 + 8 new F1 field pins (M342) = 2,214, minus the 36 gated engine tests = **2,178** at the merged tip, with **0** `sweep::`/`theta_search::` module entries and the five family name-match false positives still present; the base-tree full default run was **2,170/0 at 478.91 s**. With `research` on: lib `theta_search` **16/0**, lib `sweep` **22/0**, `engine_output_contract` **5/0 at 348.80 s**; `tess-tui --bins theta` **8/0**, `--bins explore` **16/0** (M339 counts held). Byte identity: `theta --out` pre = post = the banked sha256 `dedebfc6…4217` (`cmp` clean); explore JSON (`dbeea3de…`) / CSV (`27c27f3d…`) / gallery (5/5 per-file sha256s) all cmp-identical. `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Honest notes: wall-clock comparisons against M339 are load-confounded (parallel lanes), so all structural claims are count-/byte-based; `impacted_tests.sh` has a pre-existing feature-gating no-op filter (deliberately not changed, out of scope). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/RESEARCH-FEATURE-REPORT.md`.
- 2026-12-12 — **M347: docs-truth follow-up to M345 — the stale "all 124 lattice tilings" doc-comment above `lattice_area_identity_over_the_lattice_class` now states the live **146** (orchestrator docs-only landing in the main tree at `35c9c76`; 1 file +1/−1).**
  The M345 follow-up updated the assertion value and failure text and `DESIGN.md` to 146 but explicitly left this pre-existing doc-comment untouched as out of scope. This follow-up closes that residue: the comment describing the pin's scope now matches the enumerated class. The two earlier ledger comments (`146 → 124` and `lattice 124 → 129`) remain untouched — they are historical migration records of past landings, not live claims. VERIFICATION: `cargo check -p tess-tilings --all-targets` exit 0 / 0 warnings; grep confirms no remaining live "124 lattice" claim outside the historical ledger lines and CHANGELOG history. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`.
- 2026-12-12 — **M348: REVIEW-current L1 decision — the CHANGELOG's append-only ledger role is recorded: it is immutable history, never a browse surface, with readability carried by the docs tiers (fast-tier landing `6db7422` from the review-l1ledger worktree at base `e83ce80`, no rebase needed; `AGENTS.md` +12/−0).**
  Recorded immediately after the Architecture `docs/` bullet where the existing CHANGELOG lines live (:133). Policy: the CHANGELOG is the **immutable append-only ledger** — the M-commit is the unit of history and `census_m_ledger_matches_changelog` reads its headers — never rewritten, reordered or pruned; its size is accepted. Readability lives elsewhere: `docs/INDEX.md` as the map, `docs/families/*.md` as guides, `docs/experimental-reports/` for promoted provenance, and `DESIGN.md` for architecture decisions. The source-ledger rule stands: the `lib.rs` census block stays multi-line `//` comments split at milestone/clause boundaries (M321 precedent: 582 lines, longest 657 chars at :334) — never one mega-line. Stale-claim sweep found none in AGENTS/DESIGN/docs (the 12-04 "cap entry size" suggestion was never adopted). VERIFICATION: 11 doc-guard filters green **11 passed / 0 failed / 0 ignored at 174.51 s** (includes the AGENTS.md- and CHANGELOG-reading guards); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**; CHANGELOG unchanged **3,648 lines / 695,927 bytes** byte-identical (the live size sits slightly above the review's estimate; before/after equality is the invariant). Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/L1-LEDGER-REPORT.md`.
- 2026-12-12 — **M349: docs follow-up to M346 — the non-default `research` engine lane is documented in `AGENTS.md`: commands, measured default-feature skip behavior, and the 2,178/+36 census (fast-tier landing `06606b5` from the review-researchdocs worktree at base `8010e66`, no rebase needed; `AGENTS.md` +25/−1).**
  Commands section gains `--features research --lib theta_search`, `--lib sweep`, and `--test engine_output_contract` with the measured default behavior. Truthfulness correction against the shorthand: default `--lib sweep` runs **2 tests** — substring matches on the generator tests `taylor_socolar_cstate_sweep` and `pythagorean_ratio_sweep_covers` — while the engine-module tests are **0**; `--lib theta_search` and `--test engine_output_contract` default runs are 0 tests / exit 0. Feature-model bullet states `research` is not a family feature and not default-on, `tess-tui` enables it explicitly for `theta`/`explore`, and the default lib/lib-test lane stays generators-only (**2,178** default; **+36** — 20 `sweep::` + 16 `theta_search::` — with research). VERIFICATION: census measured live at 2,178 / 2,214; contract binary 5 tests with research; 11 doc-guard filters **11/0** at 430.29 s (2,167 filtered); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Harness note: the shared build-slot dir was saturated (a daemon-leaked slot plus slow-lane jobs in other worktrees), so the documented `BUILD_SLOTS=6` override was used on fresh slots; no other worker's jobs touched. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/RESEARCH-DOCS-REPORT.md`.
- 2026-12-12 — **M350: REVIEW-current E1 — `tess-gui/src/ui.rs` (9,692 lines) is split into a `ui/` module directory along its existing section boundaries, with every moved slice verbatim and the full 95-test GUI suite unchanged (frontier-tier landing `f43e3df` from the review-e1ui worktree at base `71e386e`, rebased onto M349 `f2e4689` — clean; 9 files +9,736/−9,692).**
  Deleted `ui.rs` becomes `ui/{mod,cards,search,layout,preview,text,assembly,tests}.rs`: crate/module doc + `GuiMode`/`GuiApp` struct + render/meta caches (`mod.rs`), card geometry constants/sizing (`cards.rs`), pure browser logic + section/entry selection (`search.rs`), grid math/walk/tab keys/center parsing/mode row (`layout.rs`), preview cache key/raster pipeline/store path (`preview.rs`), text/citation/depth helpers (`text.rs`), constructors/metadata/`eframe::App::update`/About+pane/Browse/canvas-cache/draw/params (`assembly.rs`), and the unchanged test body (`tests.rs`). The only textual changes are `pub(super)` qualifiers forced by module nesting (private → `pub(super)` inside the `ui` subtree; all names/signatures/values identical) plus per-module `use` headers. A slice-preservation checker compared each mapped old range line-by-line after normalizing only `pub(super)` — **14/14 slices MATCH**. Public surface (`pub struct GuiApp` fields/order/types, `GuiApp::new`/`new_lazy`) unchanged; `main.rs` compiles unchanged. **Deferred sub-item, honestly:** retiring the copied `line_bbox_endpoints` (`ui.rs:643`, duplicate at `tess-core/src/svg.rs:881`) has no public tess-core equivalent today and `svg.rs` is owned by the in-flight E2 worker — the ui-side copy moved verbatim and stays behaviorally untouched; retirement waits on E2. VERIFICATION: `cargo test -p tess-gui` **95 passed / 0 failed / 0 ignored at 848.22 s** (M314 baseline 95/0 identical); merged-tip `cargo check -p tess-gui --all-targets` exit 0 / 0 warnings and debug build 8.56 s (base-tree workspace check 0 warnings at 18.87 s); preview/pixel tests (`card_texture_pixels_differ_across_same_index_space_modes`, `card_texture_pixel_bytes_differ_across_classification_modes`, `run_preview_job_miss_self_heals_store`) are the byte-level UI evidence; no test bodies changed. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/E1UI-REPORT.md`.
- 2026-12-12 — **M351: REVIEW-current X1 extension — `pentagons` adopts the single-source TILINGS pattern with a documented Hirshhorn exclusion, and a `Built` enum unifies the family's two constructor shapes in-family (no tess-core API change) (fast-tier landing `fa83cc9` from the review-x1pentagons worktree at base `71e386e`, rebased onto M350 `55a3240` — clean; `families/pentagons.rs` +169/−57).**
  `pub(crate) const TILINGS` carries **14 rows** (`(id, culling label, constructor fn)`) in the exact historical registration order (2, 3, 1, 7, 8, 6, 9 …, 15, hirschhorn), single-sourcing `register()`, `lattice_tilings()` and the census ids — the old triple-listing plus hard-coded count are gone (count `14` is the one hand-edited number). The uniform `fn() -> LatticeTiling` shape cannot hold `HirschhornTiling::new()` (returns the type directly; no `Box` impl/downcast in tess-core), so the honest in-family unifier is a small `Built` enum (`Lattice(LatticeTiling)` / `Direct(HirschhornTiling)`) with 14 one-line wrappers — zero constructor-semantics change and no tess-core touch. `LATTICE_EXCLUDED = &["hirschhorn"]` carries the aperiodic rationale; census asserts it is a strict, stale-free subset of TILINGS ids. Census guards mirror uniform's five asserts with the `pentagons` prefix. Mid-flight catch: the test-only `LATTICE_EXCLUDED` would raise dead_code in plain builds; fixed with `#[cfg_attr(not(test), allow(dead_code))]` per the tess-gui UI-1 precedent. VERIFICATION at merged tip (loadavg 18.5→9.8, via build_slot.sh): `families::pentagons` **130/0 at 7.31 s**; live-146-pinned `lattice_area_identity_over_the_lattice_class` **1/0 at 150.22 s**; `lattice_culling_matches_brute_force` **1/0 at 78.83 s**; census 11/0, fingerprint stability 1/0 at base. Byte identity PRE captured from a cold base build before any edit: `tess-tui list`, `pentagon-1` (130 tiles) and `hirschhorn` (440 tiles) exports all **byte-identical pre/post** (md5 + cmp clean). `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` **0 warnings**; no full suite. Suite FLAT (no tests added/removed). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/PENTAGONS-X1-REPORT.md`.
- 2026-12-12 — **M352: REVIEW-current T-6 residual — the 17 private `fnv1a64` test-side copies all consume the authoritative `tess_core::previews::fnv1a64`; local definitions are deleted with pins byte-for-byte unchanged (fast-tier landing `1e83e97` from the review-fnvdry worktree at base `e83ce80`, rebased onto M351 `816fcf5` — clean; 17 files +17/−170).**
  Scope: `tess-tui/src/main.rs` (test module), `tess-tilings/src/medallion/monster/dod12.rs` (test module) and 15 `tess-tilings/tests/*.rs` integration binaries. **Every one of the 17 bodies was diffed first** and is materially identical FNV-1a-64 (basis `0xcbf29ce484222325`, prime `0x100000001b3`, XOR-then-wrap-multiply, no truncation, no const path): twelve spell the prime `0x00000100000001b3`, one uses `_`-separated literals, two use `for &x`/`for &b` forms, two are byte-for-byte bodies — all consumed; none kept; no differing body existed. Each file deletes its local `fn fnv1a64` + doc comment and adds `use tess_core::previews::fnv1a64;` to its existing import block; `git diff -U0` confirms no pin line touched. `dod12.rs`'s stale "copied, not imported" house-rule comment went with its function (brief overrides it); `previews.rs`'s own `fnv1a64_const`/known-vector stay untouched (authoritative module, not a copy). VERIFICATION (CARGO_INCREMENTAL=0, via build_slot.sh): `cargo check --workspace --all-targets` exit 0 / **0 warnings**; `hankin_dec_field` **8/8**, `hankin_dod_rescue` **10/10**, `hankin_hex_field_ah` **6/6 + 3 ignored** (pre-existing measurement dumps), `pattern_collapse_fallback` **6/6 at 2,123 s** (incl. its FNV control pin), `tess-tui --bin tess-tui` **7/7** FNV tests, `tess-tilings --lib dod12` **8/8** — **45 passed / 0 failed**. Suite FLAT (no tests added/removed). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/FNVDRY-REPORT.md`.
- 2026-12-12 — **M353: REVIEW-current X1 extension — `pavers` adopts the single-source TILINGS pattern; its old census IDS ordering is proved non-load-bearing and ids derive in register order (fast-tier landing `5f357f6` from the review-x1pavers worktree at base `e83ce80`, rebased onto M352 `f082021` — clean; `families/pavers.rs` +73/−58).**
  `pub(crate) const TILINGS: &[(&str, &str, fn() -> LatticeTiling)]` carries all **14 entries in old register order** (basketweave → … → basketweave-3); label == id for every entry (no cairo-style quirk; verified against the old hand-written lattice list). `register()` loops TILINGS by value (same signature/order), `lattice_tilings()` derives cols 1–2 (same entries/order/labels), and `mod census`'s hand-written `IDS` is deleted — ids derive from col 0 — with the guard upgraded to uniform's five asserts (count 14, register-vs-TILINGS len, membership, no duplicate id, classification arms; only the count stays hand-edited). **IDS-order determination — NOT load-bearing:** the old IDS was a private test-only const consumed solely as a `BTreeSet` (membership) plus an arm-existence loop; no test anywhere pins its vector order (its classification-arm ordering was a historical artifact); global consumers are order-insensitive (culling/area iterate per-entry; fingerprint order-sensitivity is about per-tiling param specs; tab order follows registration order, which TILINGS preserves). Set equality verified programmatically (same 14 ids, no duplicates); a doc note records the determination and no ordered projection is needed. VERIFICATION (via build_slot.sh): `families::pavers` **60/0**; `family_census_matches`, `lattice_culling_matches_brute_force`, `lattice_area_identity_over_the_lattice_class` (**class still 146**) and `registry_fingerprint_stability_sensitivity_order_sensitivity` all green; `tess-tui list` **byte-identical** (cmp clean, 366 lines); `basketweave` export **byte-identical** (md5 `c562efe7…9996` both sides, 322 tiles); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` RC=0 / **0 warnings** (full-log grep 0; cargo warning replay re-confirmed on fresh runs). No tests added/removed; census counts and tab membership unchanged. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/PAVERS-X1-REPORT.md`.
- 2026-12-12 — **M354: REVIEW-current E2 — the 12-entry SVG render ladder is consolidated into `RenderOptions<'a>` + `render_svg_with_options`, with byte identity 22/22 over the pre/post matrix and the legacy ladder retained as an in-tree parity oracle (worker-tier landing `3d2cd4e` from the review-svgoptions worktree at base `d768ed2`, rebased onto M353 `56831b1` — clean; 25 files +1,226/−1,285).**
  API: 12 public ladder fns (widest 63-char name, 13 positional args) + the private `svg_body` wrapper become **one struct `RenderOptions<'a>`** (10 fields, `Clone+Copy+Debug`, hand-written `Default` = plain render) **+ one fn `render_svg_with_options`**; no shims. `render_svg_decorated`/`render_svg_abs` are untouched by design. Files: `svg.rs` (+ refactor, 92 test-call conversions, `legacy_ladder` parity oracle), `tess-tui/main.rs` (dual arm + strap-lines/marks-insets collapse), `sweep.rs` (2), one example, 21 tess-tilings test files (43 conversions); **`tess-gui`: zero diff**. **3 new parity tests** compare the consolidated entry against verbatim frozen copies of all 13 retired fns across every rung on/off-state, mirror on/off, and dual-shape annotation inertness. Byte identity **22/22 IDENTICAL** (md5 + FNV-1a-64 + length): square (periodic/self-dual), hat (aperiodic toggles), ah-oct-50-70 (islamic θ-field), ih1-p1-hexagon (marks), girih-decagon-patch (insets) × feature states — no pin re-cut anywhere. Gates: tess-core `--lib svg` **53/0** (48 preserved + 3 parity + 2 adjacent), tess-tui export/theta contracts **31**, tess-gui render **5**, tess-tilings light exports **41**, hankin **127**, workspace check **0 warnings**. Merged-tip re-run (loadavg 10.4→11.7, via build_slot.sh): `--lib svg` **53/0**, strap-lines 2/0, and `vertex_orbits_export` **1/0 at 1,698.78 s**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Honest note: the combined post-rebase export-battery run was terminated by a 3,600 s harness timeout under ambient load before its export binaries completed — the base-tree battery (all 41 light exports green) and the 22/22 byte matrix remain the evidence, with the merged-tip rerun covering `svg`, `strap_lines` and one export binary. En-route incident, disclosed in the report: a routine `cargo fmt` had re-wrapped ~375 unrelated files (committed tree isn't rustfmt-1.8.0-stable); all non-intended files were reverted to HEAD and `svg.rs` rebuilt as HEAD + intended edits, with `rustfmt(rebuilt) == rustfmt(working)` a 0-line diff — the final commit carries zero formatting churn. Suite +3 parity tests; no pin re-cut. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/RENDEROPTIONS-REPORT.md`.
- 2026-12-12 — **M355: REVIEW-current M8/F5 — the θ-document `json_f` renders non-finite values as distinct valid-JSON strings (`"NaN"`, `"Infinity"`, `"-Infinity"`), so a measured-but-not-finite score can no longer be conflated with a refused `null`; certified bytes stay identical (worker-tier landing `5c8364e` from the review-f5json worktree at base `e83ce80`, rebased onto M354 `6ceedaf` — clean; `theta_search.rs` +320/−1).**
  Finite values keep the exact `format!("{v}")` bytes; `null` stays reserved for refusal/absence (`json_opt`/`json_opt_str`). Four research-gated tests added: finite rendering unchanged; NaN/±∞ tokens distinct valid JSON strings with a 7-case hand-rolled validator (serde_json isn't a tess-tilings dep; tess-core ships no JSON helper and has zero deps); `json_opt(None)` → `null` and `json_opt(Some(NaN))` → `"NaN"` proving the conflation gone; non-finite row JSON validity. VERIFICATION: `--lib theta_search` **20 passed / 0 failed at 520.56 s** (16 baseline re-measured first-hand pre-edit at 493.74 s); research-feature `engine_output_contract` **5/0 at 411 s**; feature-gated `cargo check -p tess-tilings --features research --all-targets` and default `--all-targets` both exit 0 / **0 warnings**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Byte identity: `theta --out` cmp-clean pre vs post **and vs the M346 bank**, sha256 `dedebfc6…4217`; explore JSON/CSV cmp-clean pre + banked; all five gallery SVGs equal bank. **Residual flagged, not fixed:** `sweep.rs`'s own `json_f` (:1345) carries the same non-finite→`null` conflation; the F5 contract names `theta_search.rs` only, so the sweep twin stays a follow-up candidate. Suite **+4** (16→20 in theta_search under `research`). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/F5-JSON-REPORT.md`.
- 2026-12-12 — **M356: REVIEW-current X1 extension — `arrangements` adopts the single-source TILINGS pattern with a documented two-id lattice exclusion; the constructor unifier carries one variant per direct implementor (fast-tier landing `590e4fa` from the review-x1arrangements worktree at base `56831b1`, rebased onto M355 `3f2a227` — clean; `families/arrangements.rs` +135/−23).**
  `pub(crate) enum Built` — `Lattice(LatticeTiling)`, `Pinwheel(PinwheelTiling)`, `Pythagorean(PythagoreanTiling)` — with wrappers `built_pinwheel`/`built_pythagorean`/`built_windmill`; pentagons' M351 precedent adapted for **two** direct implementors (a single `Direct(...)` variant can't type two payloads under `register(impl Tiling + 'static)`), same role semantics with zero constructor change and no tess-core API touch. `TILINGS: &[(&str, &str, fn() -> Built)]` carries the **3 rows in old register order** (pinwheel, pythagorean, windmill; label == id matching the old lattice label); `register()` loops it with a `match` on `Built`; `LATTICE_EXCLUDED = &["pinwheel", "pythagorean"]` (aperiodic rationale, test-only with `#[cfg_attr(not(test), allow(dead_code))]`); `lattice_tilings()` = TILINGS minus excluded with `Lattice` arm → `(label, t)` and direct arms `unreachable!`, reproducing exactly the old `vec![("windmill", windmill::spec())]`; census `IDS` removed and derived from col 0 — the old classification-arm order (windmill-first) was consumed only as a **set**, proved non-load-bearing (pavers M353 precedent), documented in the census doc. Guards mirror uniform/pentagons with the `arrangements` prefix (count 3, register-vs-TILINGS len, membership drift, no duplicate id, classification arms) plus the `LATTICE_EXCLUDED` strict/stale-free subset assert. VERIFICATION (via build_slot.sh): `families::arrangements` **23/0**, explicit `family_census_matches` **11/0**, `lattice_culling_matches_brute_force` **1/0**, `lattice_area_identity_over_the_lattice_class` **1/0** (live class 146), `registry_fingerprint_stability_sensitivity_order_sensitivity` **1/0**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` **0 warnings**. Byte identity PRE cold-base vs POST (`export --width 1200 --height 900 --scale 2.0 --rotation 0 --mode pattern`): `list` 366 lines md5 `d96cba0a…b75f`, `pinwheel` 64 tiles md5 `b788db90…f6e1`, `pythagorean` 28 tiles md5 `f09ff5a1…ad7`, `windmill` 32 tiles md5 `7cf06521…79e6` — **all cmp-identical**. Honest harness note: this cargo rejects multi-filter `cargo test a b c`, so the four lib gates ran as four separate invocations — all green. Suite FLAT (no tests added/removed). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/ARRANGEMENTS-X1-REPORT.md`.
- 2026-12-12 — **M357: REVIEW-current GUI render-pane fix (user directive 2026-12-12) — the five overlay checkboxes move into a second row beneath the render bar, honest per-tiling capability gating replaces the unconditional no-op toggles, and the nine θ params of the five compound Hankin cards render as bounded sliders (frontier-tier landing `2df7e83` from the review-renderpane worktree at base `55a3240`, rebased onto M356 `7572e13` — clean; `tess-gui/src/ui/{assembly,mod,tests}.rs` only, +653/−42).**
  Row two is a distinct `TopBottomPanel::top("render_toggles")` emitted only when the selected card declares an overlay capability; zoom/reset/name stay on row one, so narrow windows no longer collide. Visibility is derived from the freshly regenerated result and cached as `ToggleCaps` beside the canvas cache under the existing `RenderKey` (no new trait API, per E3): bands → `classify_into(id).families.contains("Islamic")`; large-tile outline → any tile where `svg::large_tile_outlined(tile)` holds (Hat/Spectre/Turtle); reflected → any `tile.reflected` (Hat today); marks → non-empty `Tiling::tile_marks(...)` (IH today); insets → non-empty `Tiling::prototile_insets(...)` (14 dissection cards). Incapable cards emit no checkbox, and selection/param regeneration resets stale overlay fields; paint-time flips keep the direct-state honest refusals (non-islamic bands, never-clean δ cards) untouched. Measured matrix programmatically pinning square=none, hat=reflected+outline, IH=marks, reptile=insets, islamic=bands. θ sliders: exactly the five `AhParamCard` cards' nine ids switch from `DragValue` to `egui::Slider` (`min..=max`, `step_by(step)`, value shown); `ah-hsq-60-60`'s `theta_k_hex` is tightened to the measured closing envelope **0..70** (closes ≤70, refuses ≥75) while its registry ParamSpec stays 0..90; `ah-oct-col-50-70` keeps 0..90 with hover listing the closing pairs (50,70),(45,65),(55,70),(30,80); the other bounds are declared specs. `RenderKey` keeps `strapwork_bands` + `strapwork_delta_deg`; the four paint-time toggles stay out; preview raster path keeps all flags out (preview byte pins unchanged). VERIFICATION: full `cargo test -p tess-gui` **99 passed / 0 failed** (95 existing + 4 new) at 714.50 s; merged-tip rerun **99/0 at 861.48 s**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**; `cargo build -p tess-gui` success; canvas off/on shape-list byte-equality and cache-contract tests green; pane flag/parser pins intact. Suite **+4**. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/RENDERPANE-REPORT.md`.
- 2026-12-12 — **M358: REVIEW-current X1 extension — `reptiles` adopts the single-source TILINGS pattern via a 10-variant `Built` enum; its census IDS order is proven entry-for-entry identical to register order, so col-0 derivation preserves the pinned order exactly (fast-tier landing `1793066` from the review-x1reptiles worktree at base `7572e13`, rebased onto M357 `b03f87b` — clean; `families/reptiles.rs` +140/−32).**
  A plain fn-pointer tuple cannot hold the ten distinct unit-struct constructors, so the pentagons/arrangements `Built` precedent applies: ten one-line wrappers, `pub(crate) const TILINGS: &[(&str, &str, fn() -> Built)]` with 10 rows in old register order and a documented empty label column (no lattice list exists), `register()` by-value loop with `match`, and census ids derived from col 0 with the uniform five-assert guard set (`reptiles` prefix). Base-commit extraction proved ORDER IDENTICAL 10/10, so no set-only caveat was needed; no test-only const remains (no `#[cfg_attr]` carve-out). VERIFICATION: `families::reptiles` **138 passed / 0 failed**, `family_census_matches` **1/0**, `registry_fingerprint_stability_sensitivity_order_sensitivity` **1/0**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 30.07 s. Byte identity PRE cold-base vs POST: `list` 366 lines plus armchair (`f802a9e4…`), sphinx (`de1892da…`), tangram (`875346ac…`), pentiamond-ad-factor-2 (`cd41a874…`) — **all cmp-identical**. Suite FLAT (no tests added/removed). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/REPTILES-X1-REPORT.md`.
- 2026-12-12 — **M359: REVIEW-current M2 residual — the 8 production `partial_cmp(...).unwrap()` sort comparators in `svg.rs`'s symmetry-overlay path become `f64::total_cmp`, with every `.then_with` chain and tiebreak preserved; the 4 test-only sites are untouched and a finite-sample battery proves ordering equivalence except the documented signed-zero tie (fast-tier landing `76e9e8c` from the review-m2svg worktree at base `7572e13`, rebased onto M358 `6a95caa` — clean; `tess-core/src/svg.rs` +48/−8).**
  Sites: centers (:723–724), mirrors (:755–757), glides (:773–775) → `total_cmp`; production now has zero `partial_cmp`. The in-test battery `total_cmp_matches_partial_cmp_on_finite_sample` asserts agreement over 144 ordered pairs from a 12-value finite sample incl. ±0.0 (the sole divergence is the signed-zero tie, never materialized in rendered output). VERIFICATION at merged tip: `cargo test -p tess-core --lib svg` **54 passed / 0 failed** (53 baseline + battery; 202 filtered, 0.05 s); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 17.85 s. Byte identity at the base tip: canonical `square`, `triangle`, `hat` and square `--symmetry-overlay` exports all **cmp-identical** pre/post (md5 e.g. square `0d8eaa37…`, overlay 804 KB `f0aff1fe…`). No pin re-cut; suite +1. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/M2-SVG-REPORT.md`.
- 2026-12-12 — **M360: REVIEW-current X1 extension — `aperiodic` adopts the single-source TILINGS pattern via an 11-variant `Built` enum; the old census IDS already sat in register order and is set-only consumed, so col-0 derivation preserves it exactly (fast-tier landing `3f387bc` from the review-x1aperiodic worktree at base `7572e13`, rebased onto M359 `e88a1b0` — clean; `families/aperiodic.rs` +147/−37).**
  A plain fn-pointer tuple cannot hold the eleven distinct unit-struct constructors, so a `Built` enum with one variant per direct implementor (hat, cap, turtle, spectre, taylor-socolar, jeandel-rao, half-hex, domino, period-doubling, thue-morse, period-tripling) plus eleven wrappers applies; `pub(crate) const TILINGS` carries the 11 rows in old register order with a two-column shape (no lattice label; the family contributes nothing to lattice culling — documented), `register()` loops it with an exhaustive 11-arm match, and census ids derive from column 0 with the uniform five-assert guard set (`aperiodic` prefix, count 11 hand-pinned). The brief's "14 census IDS" was re-derived live as **11** (stale) and documented; no test-only const remains (no cfg_attr carve-out). VERIFICATION at merged tip: `families::aperiodic` **138 passed / 0 failed** (37 in the family file + 101 member modules; 2,040 filtered, 8.39 s), `family_census_matches` **11/0 at 106.54 s**, `registry_fingerprint_stability_sensitivity_order_sensitivity` **1/0 at 85.60 s**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 11.78 s. Byte identity PRE cold-base vs POST (`1200×900 scale 2.0 rot 0 pattern`): `list` 366 lines md5 `d96cba0a…`, `hat` 14 tiles `7f941557…`, `spectre` 22 tiles `6b15b434…`, `turtle` 16 tiles `6ef12653…` — **all cmp-identical**. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/APERIODIC-X1-REPORT.md`.
- 2026-12-12 — **M361: REVIEW-current E3 — the core `Tiling` trait-surface policy is recorded in `AGENTS.md` and `docs/DESIGN.md` and enforced by a source-scan guard: the trait stays at generate + metadata, the four existing overlay hooks (`suppressed_seeds`, `extra_walls`, `tile_marks`, `prototile_insets`) are legacy carve-outs, and a new overlay/render feature must use the id-keyed `medallion_layer_specs` table or a dedicated `OverlayTiling` sub-trait rather than a fifth core method (frontier-tier landing `0a5e805` from the review-e3policy worktree at base `7572e13`, rebased onto M360 `9a5300c` — clean; `AGENTS.md` +19, `DESIGN.md` +33, `tiling.rs` +113).**
  The guard `tiling_trait_surface_is_exactly_the_documented_inventory` (`#[cfg(test)] mod trait_surface_policy` in `tess-core/src/tiling.rs`) scans `include_str!("tiling.rs")` at test time, anchors on the trait declaration, collects every `fn` declaration, and asserts the inventory equals the 11-method `CORE_SURFACE` plus the 4 `LEGACY_OVERLAY_HOOKS`; its failure message names the policy and both sanctioned alternatives. Mutation proof: injected `fn fifth_overlay_hook` → guard FAILED with the full-policy panic, file restored byte-identically (`cmp` clean, sha256 unchanged), re-ran green. Policy text names the `medallion_layer_specs` table (`MedallionLayerSpec`, merged by `medallion_wiring`) and deviation 2 in `docs/medallion-third-layer-design.md`. VERIFICATION: guard **1 passed / 0 failed** (255 filtered, 0.00 s); full docs-guard set **12 passed / 0 failed at 443.99 s** (2,166 filtered; both AGENTS- and DESIGN-reading guards green, anchors unique); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 12.07 s. Minor harness slip recorded in the report: the main gate's first docs-filter batch matched only 3 guard names and the full 12-name set was re-run separately green. Suite +1. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/E3-POLICY-REPORT.md`.
- 2026-12-12 — **M362: REVIEW-current X1 extension — `quasiperiodic` adopts the single-source TILINGS pattern via an 18-variant `Built` enum; its census IDS order is byte-for-byte register order so col-0 derivation preserves the pinned order, and the historical set-only caveat is documented as a backup (worker-tier landing `721ff3a` from the review-x1quasi worktree at base `7572e13`, rebased onto M361 `ed31c8f` — clean; `families/quasiperiodic.rs` +204/−48).**
  All 18 constructors are direct unit-struct types, so the pentagons/arrangements `Built` precedent applies (18 one-line wrappers + `TILINGS: &[(&str, &str, fn() -> Built)]` with `""` label column documented as no lattice consumer exists — the arrangements family-wide exclusion situation); `register()` loops TILINGS with an 18-arm match; census ids derive from col 0 with uniform's five-assert guard set (`quasiperiodic` prefix, count 18 hand-pinned) and no test-only const arose (cfg_attr vacuous). VERIFICATION: `families::quasiperiodic` **222 passed / 0 failed** (matches the pre-edit module-tree #[test] census exactly), `family_census_matches` **11/0**, fingerprint order-sensitivity **1/0**, `lattice_culling_matches_brute_force` **1/0**, `lattice_area_identity_over_the_lattice_class` **1/0** (live class 146); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Byte identity PRE cold-base vs POST (`1200×900 scale 1.0 rot 0 pattern`): `list` ×2 runs 366 lines md5 `d96cba0a…`, `penrose` 1234 tiles `37c858cf…`, `ammann-beenker` 726 tiles `da56fb21…`, `girih-14-fold` 257 tiles `47fd34c9…` — **all cmp-identical**. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/QUASIPERIODIC-X1-REPORT.md`.
- 2026-12-12 — **M363: REVIEW-current E1 residue + M2 GUI residual — the duplicated GUI `line_bbox_endpoints` is retired onto the promoted `tess_core::svg::line_bbox_endpoints`, and the three production float-sort comparator chains in `tess-gui/src/ui/assembly.rs` move from `partial_cmp().unwrap()` to `f64::total_cmp`; both changes carry verbatim-law parity batteries (strong-tier landing `16e2aeb` from the review-uidup worktree at base `b03f87b`, rebased onto M362 `14d183a` — clean; 4 files +222/−47: `tess-core/src/svg.rs` +110, `ui/assembly.rs` ±34, `ui/mod.rs` −32, `ui/tests.rs` +93).**
  Root cause: a brace-matched extraction proved the GUI copy and the core function byte-identical (same slab-clamp law) before deletion, so no forced unification; the core fn is now `pub` and documents itself as the shared clipping law, `assembly.rs` imports it, and the stale "private copy" comment is updated. Comparator enumeration found exactly 3 production sites in `tess-gui/src` — centers (`x→y→fold`), mirrors (`dir.x→dir.y→scalar`), glides — each moved to `total_cmp` preserving the exact ascending `.then_with` chains; no test-only sites existed in tess-gui. Parity: `svg::tests::line_bbox_endpoints_matches_retired_gui_copy` (10 degenerate/tangent cases + 8,000 LCG samples) and `ui::tests::overlay_comparators_total_cmp_parity` (400-sample finite sets; NaN-no-panic and ±0 strict ordering pinned as documented refinements). VERIFICATION at merged tip: `cargo test -p tess-gui` **100 passed / 0 failed at 905.44 s**; `cargo test -p tess-core --lib svg` **55/0** (54 baseline + parity battery); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 13.63 s; every canvas shape-list/cache and preview/pixel pin green, **none re-cut**; no `RenderOptions` change. Suite +1 (svg battery; GUI suite 99→100). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/UIDUP-REPORT.md`.
- 2026-12-12 — **M364: REVIEW-current M8/F5 sweep twin — `sweep::json_f` now emits distinct non-finite JSON string tokens (`"NaN"`, `"Infinity"`, `"-Infinity"`) instead of conflating every non-finite score with the refusal `null`; finite scores stay byte-identical and `None` still maps to `null` (fast-tier landing `b523a36` from the review-f5sweep worktree at base `7572e13`, rebased onto M363 `f3ad311` — clean; `tess-tilings/src/sweep.rs` +417/−3).**
  Representation arm: `NaN → "NaN"`, `+∞ → "Infinity"`, `−∞ → "-Infinity"`, finite → unchanged `{:.10}`, refusal/absence (`json_str_opt`/`json_bool_opt`) → unchanged `null`. Four research-gated tests added (`json_f_finite_rendering_unchanged`, `json_f_non_finite_tokens_are_distinct_valid_json_strings`, `non_finite_row_json_stays_valid_json`, `leaderboard_json_non_finite_document_stays_valid_json`) plus M355's hand-rolled JSON validator mirrored in (validator body byte-identical to the M355 block; no serde dependency). `csv_f` still maps non-finite to an empty cell — a separate CSV convention, deliberately out of scope and flagged in the report. VERIFICATION at merged tip: `cargo test -p tess-tilings --features research --lib sweep` **26 passed / 0 failed at 516.72 s** (22 baseline + 4 new), `engine_output_contract` **5/0 at 682.18 s**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 12.20 s. Byte identity at base: `explore.json` (18 rows), explore CSV, theta `--out`, and the five gallery SVGs (d15/d20/d25/d45/d90) all `cmp` identical pre/post and match the M346/M355 bank by sha256 (e.g. `dbeea3de…`, `dedebfc6…`); the tess-tui explore lane measured 16/0. Suite +4. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/F5-SWEEP-REPORT.md`.
- 2026-12-12 — **M365: REVIEW-current X1 extension, final lattice family — `islamic` adopts the single-source TILINGS pattern via a 13-variant `Built` enum; 75 rows in historical register order, labels byte-identical, census ids derived from column 0, and the 59-card lattice subset preserved in a pinned `LATTICE_ORDER` with four guards (worker-tier landing `1b96e01` from the review-x1islamic worktree at base `7572e13`, rebased onto M364 `5889f13` — clean; `families/islamic.rs` +462/−285).**
  Design: `Built::Lattice(LatticeTiling)` ×59 cards, 11 unit-struct variants, `AhParam(AhParamCard)` ×5, cfg-gated `RosetteTransformPenrose`; 75 one-line `built_*` wrappers preserve constructor semantics exactly (fn pointers because `LatticeTiling` holds a `Vec`, documented). `register()` is a by-value loop with an exhaustive 13-arm match (rosette arm cfg-gated). There is no `LATTICE_EXCLUDED` (labels ≠ ids, historical order ≠ register order; documented): `LATTICE_ORDER` holds the 59 ids in old order with the `#[cfg_attr(not(test), allow(dead_code))]` precedent shape and lookup-derived `lattice_tilings()`. Census `IDS` is removed and derived from TILINGS column 0 (order-inert, documented); only `EXPECTED_LEN` remains hand-pinned as a 75/74 cfg pair. Guards: uniform's five mirrored with an `islamic` prefix plus four lattice-order guards (stale-free, no duplicate, strict subset, bidirectional `Built::Lattice ⇔ LATTICE_ORDER`). VERIFICATION at merged tip: `families::islamic` **311 passed / 0 failed at 198.42 s** (175 test-fn names byte-identical base↔post; lib total 2,178 = 311 + 1,867), `family_census_matches` **11/0 at 168.66 s**, `lattice_culling_matches_brute_force` **1/0 at 85.40 s**, `lattice_area_identity_over_the_lattice_class` **1/0 at 212.81 s** (live class 146), `registry_fingerprint_stability_sensitivity_order_sensitivity` **1/0 at 77.61 s**; `--no-default-features --features islamic --all-targets` check exit 0 / **0 warnings** (74-row path), and `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 18.05 s. Byte identity PRE cold-base vs POST: `list` 366 lines (`d96cba0a…`) plus girih-shesh-band (`b882ae3a…`), ah-oct-k70 (`bf8215bd…`), girih-decagon-patch (`dd841473…`), hexagram (`675f5cc9…`) — **all cmp-identical**; `families/islamic/` dir 54 files md5-identical. Suite FLAT. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/ISLAMIC-X1-REPORT.md`.
- 2026-12-12 — **M366: REVIEW-current X1 residual — the isohedral census retires its hand-written 81-id `IDS` list and derives ids from the family's single-source `TILINGS` array; a source-extraction battery proved the old order and membership were exactly `TILINGS.iter().map(|t| t.id)` entry-for-entry before the change (fast-tier landing `06ba59f` from the review-ihcensus worktree at base `ed31c8f`, rebased onto M365 `1ff9ad7` — clean; `families/isohedral.rs` +9/−91).**
  Proof: the `isohedral_instance!` macro passes `id: $id:literal` through verbatim, so the 81 module id literals in TILINGS order ARE the runtime `.id` values; the hand-written IDS matched exactly (order AND membership). `const IDS` was removed and `family_census_matches` derives `let ids: Vec<&str> = TILINGS.iter().map(|t| t.id).collect();`. Assertions are semantically identical (len 81, BTreeSet membership equality, per-id classification-arm existence), test name and all three failure messages byte-identical, and the doc comment now states the derivation honestly. `IDS` had no external references (grep-verified). VERIFICATION at merged tip: `family_census_matches` **11 passed / 0 failed** (isohedral census lane green), `families::isohedral` **690 passed / 0 failed — exact pre/post count, suite flat**, `registry_fingerprint_stability_sensitivity_order_sensitivity` **1/0**; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**; `tess-tui list` 366 lines md5 `d96cba0a0d7f81d5cb8c1c2c2ee2b75f`, **cmp byte-identical** pre/post. No pin re-cut, no census/doc changes, no registry movement. `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/IHCENSUS-REPORT.md`.
- 2026-12-12 — **M367: REVIEW-current M8/L10 follow-up — the /64 girih field twins consolidate onto one shared `girih_field` adapter (`GirihCoeff` width-native i64/i128 impls), retiring the duplicate fold/close/kval machinery from `girih_qc.rs`, `girih_decagon_patch.rs` and `medallion/girih_infer.rs`; production API names/signatures stay identical and `andritz_bowtie_hexagon` is recorded as ℤ[ζ₅], not a twin (strong-tier landing `eb82f9a` from the review-l10 worktree at base `66dd666`, rebased onto M366 `c06ff12` — clean; 7 files +721/−103, one new `src/girih_field.rs`).**
  The adapter carries the RED_L10 fold, the verbatim `debug_assert` close64, `kval64` (const basis triple bit-proven against pinned literals and `fields::A10_F`) and four cross-check batteries; consumers are documented in three places (fields.rs module/struct docs, adapter doc, consumer map): `fields::L10` carrier · `girih_m161::Kq` wrapper · the adapter as the single /64 convention · `girih_qc`+`girih_decagon_patch` (i64) · `girih_infer`+`hostgirih` (i128 search heights). NOT twins: `andritz_bowtie_hexagon` (ℤ[ζ₅]/Φ₅ — the FIELDS-AUDIT §2 twin list misclassification is corrected in-tree) and the deg-8 10gon modules. VERIFICATION: targeted lib **105 passed / 0 failed at 69.61 s** at the merged tip — girih_field 4 (fold ≡ `fields::kmul`+RED_L10 on 2,000 random + 6 anchors; close64 should_panic; kval bit-identity vs both pinned legacy exprs + kval10/64; i128 heights-past-i64), fields 60, girih_qc 9, decagon_patch 17, hostgirih 5 (plus matched neighbours); full integration lanes at the pre-rebase tip **20/20**: islamic_browse_schema 1/0, prototile_insets_export 6/0 at 2,700.2 s, shape_separation 4/0, family_tag_survival_census 4/0, per_family_palette_census 5/0; representative re-check at the merged tip islamic_browse_schema 1/0 + shape_separation 4/0; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 11.47 s. Byte identity **7/7 cmp-identical** pre vs post (229/47/229/217/47/351/1838 tiles; md5s in report). Suite +4 (girih_field). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/L10-REPORT.md`.
- 2026-12-12 — **M368: REVIEW-current T2-A certification — the K₁₂ square-class admission gate had already landed as M271 (`537d5d7`), so the frontier review certifies the landed artifact at base `6a95caa` and adds one compliance test instead of a duplicate implementation; production `K12`, `n2`, `n_full`, `q3_sqrt`, `k12_sqrt`, `admits` are unchanged (frontier-tier landing `c13ed0a` from the review-t2a-k12 worktree at base `6a95caa`, rebased onto M367 `4be0094` — clean; `medallion/monster/k12.rs` tests-only +30/−1).**
  Certification findings: `k12.rs` was byte-identical to M271 at base; `pub mod k12;` already declared (`monster/mod.rs` L327); `dod12.rs` already carried the three T2-A gate-consumer tests. The added compliance test pins the spike literal row-8 truncation `1/2+(1/8)√3` beside the true `cos²(π/24)` element: the truncated literal has `N₂ = a²` (a Q(√3)-square, so it rejects at the u/v recovery), while the true `cos²(π/24)` rejects at the lower `N₂` level with `N₂ = 19/64+(1/8)√3` and `N_full = 169/4096` (the naive top-norm trap) — verdicts preserved, 5 ACCEPT / 3 REJECT exactly. Drift re-derived honestly at base: Field L54→L76, Zq L190→L212, Qp L300→L322, norm2 L337→L359, qhalf L394; monster field-gap L53–54; `catalog_pairs()` L1199→L1199, `cat.len` L1262; dod12 pin asserts L297–298/309–310/320–321. Pin census 9/9 rotated probes admitted (15°/45°/75° × (12,2)/(12,3)/(12,4)); (12,4) carries the genuine `/8` denominator; 198 B pin map FNV-1a-64 `0x5c2c4789bfc9a8d4`, byte-deterministic ×2. VERIFICATION at merged tip: combined `-- monster::k12 monster::dod12 family_census_matches registry_fingerprint_stability_sensitivity_order_sensitivity` **33 passed / 0 failed at 138.08 s** (13 k12, 8 dod12, 11 census, 1 fingerprint); `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings** at 0.15 s (cached). Registry **+0**: `tess-tui list` 366 lines md5 `d96cba0a0d7f81d5cb8c1c2c2ee2b75f` cmp-identical, and two islamic exports byte-identical at base (`girih-star-cross` 4,395 B `3fedc106…`, `hankin-3-12-12` 17,640 B `512b71cd…`). Suite +1 (k12 compliance test, 12→13). `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Reports: `.scratch/frontier-queue/T2-A-REVIEW.md` (full) and `.scratch/frontier-queue/T2-A-REPORT.md` (addendum).
- 2026-12-12 — **M369: STATUS-AUDIT-4 lane hygiene — the M367 `girih_field` adapter is feature-gated to its consumers (`cfg(any(feature = "islamic", feature = "quasiperiodic"))`), closing the nine dead-code warnings that a feature-less build carried (orchestrator landing at base `deb924f`; `tess-tilings/src/lib.rs` cfg + comment only).**
  M367 declared `mod girih_field;` unconditionally while every consumer sits behind the `islamic` (girih_qc, girih_decagon_patch) or `quasiperiodic` (girih_infer, hostgirih) feature; `cargo check -p tess-tilings --no-default-features` emitted nine warnings (GirihCoeff, A/A2/A3, kadd/ksub/kmul_raw/kmul/kval64), and the STATUS-AUDIT-4 partial-feature lanes surfaced it. The gate is `any(islamic, quasiperiodic)` — the adapter is used by both families' modules, so a single-feature gate would break one lane. VERIFICATION: all five `tess-tilings` feature lanes (`""`, `--no-default-features`, islamic-only, quasiperiodic-only, islamic+quasiperiodic) `CARGO_INCREMENTAL=0 cargo check --all-targets` exit 0 with zero warnings; `cargo check --workspace --all-targets` exit 0 / **0 warnings** at 19.98 s. Default-feature builds compile the adapter exactly as before, so the in-flight insurance evidence at `deb924f` stays valid. Report: `.scratch/review-fixes/STATUS-AUDIT-4.md` (finding 1).
- 2026-12-12 — **M370: pillar-1 uniform enantiomorph — `snub-trihexagonal-mirror`, the mirror enantiomorph of the chiral snub-trihexagonal uniform tiling (3⁴.6, wallpaper group p6, hexagonal lattice), as the 12th uniform card and the registry's first enantiomorph pair (worker landing `2d637c3` from the review-uniformmirror worktree at base `c06ff12`; rebased onto M369 `bb4e314` — clean; 4 worker files +334/−8 plus the orchestrator's census/doc/lattice fold).**
  Construction: exact y → −y reflection of the original nine cell polygons (one hexagon + eight triangles, vertex order preserved) plus the reflected lattice basis `[(5/2, H), (2, −2H)]`, determinant −7√3/2 (the original basis is +7√3/2; the area identity holds on absolute values). Probe-mandated deviation: reflecting one basis vector alone is invalid — `reflect(a1)` is not an integer combination of the original basis and overlapped the cells (edge histogram {1:278, 2:386, 3:84, 4:42} versus the tiling's {1:110, 2:680}); the reflected basis is required and shipped. Chirality proof: p6 contains no reflections, and 0 of 300 rotation-plus-translation p6 motions map the mirror cell set onto the original. Battery: 240/240 boundary vertices close to the vertex figure 3⁴.6, 3825-point fine-grid coverage exactly once, area identity exact (8.9e-16 float residual only), edge histogram identical to the control, chirality sign flip; the smoke export carries 977 tiles whose 6564 coordinate pairs are the original's with every y negated. Category Uniform-only, deliberately not a Wallpaper representative (the p6 slot stays with the original); TILINGS row label `3.3.3.3.6 mirror` is unique; census 11→12; suite +4 tests (families::uniform 38/38).
  Registry deltas folded by the orchestrator: built-ins 285→286, memberships 380→381, Uniform tab 11→12, lattice-culling class 146→147 (the documented data-table class), docs/tilings 285→286 files, and the new per-tiling doc's metadata tokens p6/hexagonal against the declared symmetry. Re-synced surfaces: README (three census lines + the family table row), docs/INDEX (per-doc total + uniform family count), docs/TAXONOMY (Uniform tab + memberships/total), docs/DESIGN (lattice class), docs/families/aperiodic (live M168 census line), app_ui and TUI tab-bar counts, the GUI full-registry sweep pin, the tess-core experimental census note, and family_tag_survival_census's UNIFORM id set 11→12 with tagged cards 123→124. VERIFICATION at the folded merged tip: `census_surface_docs_match_registry` 1/0 at 146.88 s; the combined registry_groups/readme/docs-metadata/family-docs/lattice-area/det/families::uniform/fingerprint/family-census run 56/0 at 151.33 s; family_tag_survival_census 4/0 at 91.70 s; shape_separation 5/0 at 78.31 s; per_family_palette_census 4/0 at 88.94 s; TUI tab tests 4/0 at 151.04 s and the marked-tab test 1/0 at 89.22 s; GUI `card_generation_sweep_covers_full_registry` 1/0 at 200.30 s; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Byte identity: `tess-tui list` 366→367 with exactly one insertion (`6a7`), square/hexagon/snub-trihexagonal exports cmp-identical; `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/UNIFORM-MIRROR-REPORT.md`.
- 2026-12-12 — **M371: pillar-1 islamic composition — `rosette-transform-ammann-beenker`, Kaplan's rule-2 rosette transform (truncated perpendicular bisectors) applied per substrate face to the Ammann–Beenker A5 square/rhomb patch — the SURVEY §22 residual, dissection Fig. 3.42d — as the 76th Islamic-family card and the registry's first Ammann–Beenker-derived ornament transform (strong-tier landing `685a89d` from the review-342d worktree at base `bb4e314`; rebased onto M370 `908c0b5` — clean as `afd1ed1`; 4 worker files +1263/−7 plus the orchestrator's census fold).**
  Construction: exact bisector transform per surviving substrate face — each unit square → 4 quadrant squares of side s/2 (4 bisector intersections concur at the centre, cluster 1); each 45° rhomb → 2 convex vertex quads (area (√2−1)/4 each) + one non-convex central octagon (area exactly ½; axis ratio 1+√2 > √3, only 2/6 bisector intersections in tile, 22.5° tips reflex); each lone boundary half-square (45-45-90, circumcentre on its hypotenuse — the brief's "AB has no triangles" premise measured wrong, 16 boundary half-squares at ±8, 0 interior) → 4 similar quarter-triangles (area ⅛). Area closure exact (difference 0.0); default-window census 2628 faces / 3733 verts / 6360 edges with Σdeg = 2E and **0 T-junctions at every window** measured (conformal — the Penrose sibling's 572 deliberately not imported); strapwork δ=60: Fill refuses 2344 odd-degree vertices, Interlace 3096 open wall ends, Outline passes. Category Experimental-primary (M254 registry category) pending user evaluation, Islamic family membership via classify; the Islamic TAB stays 65.
  Registry deltas folded by the orchestrator: built-ins 286→287, memberships 381→382, Experimental tab 3→4, Islamic family 75→76, docs/tilings 286→287 files, ISLAMIC_IDS 75→76 with the scope gate renamed, islamic_browse_schema 76 (full-family §1 partition 8→9; on-tab partition [6,6,48,5,0] and tab 65 unchanged), shape_separation COLLAPSED 72→73 with `(rosette-transform-ammann-beenker, 3, 4)`, family_tag_survival registry-size 286→287 (tagged cards 124 unchanged), GUI full-registry sweep 286→287, and README/INDEX/TAXONOMY/aperiodic/core-experimental census lines re-synced (docs/DESIGN unchanged — no lattice-class movement; the INDEX Arcs column stays 28 — no new numbered build arc; TAXONOMY's extra-secondaries arithmetic stays 95). VERIFICATION at the folded tip: `census_surface_docs_match_registry` 1/0 at 151.48 s; registry_groups 1/0 at 81.30 s; scope gate 1/0 at 69.89 s; tiling_docs_match_registry 1/0 at 138.56 s; family_docs 1/0 at 70.79 s; metadata tokens 1/0 at 68.86 s; islamic_browse_schema 1/0 at 81.02 s; shape_separation 4/0 at 88.50 s; family_tag_survival_census 4/0 at 88.00 s; per_family_palette_census 5/0 at 86.38 s; TUI 177/0 at 386.85 s (the Experimental-roster test folded to the four card ids); GUI sweep 1/0 at 269.80 s; `CARGO_INCREMENTAL=0 cargo check --workspace --all-targets` exit 0 / **0 warnings**. Byte identity: `tess-tui list` 367→368 with exactly one insertion (row 206; column-width padding shift only), 287→288 unique ids; eight representative exports (square, hexagon, snub-trihexagonal-mirror, girih-star-cross, penrose, ammann-beenker plus the pre-existing hankin-3-12-12 and rosette-transform-penrose dumps) cmp-identical; `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/review-fixes/342D-REPORT.md` (and `.scratch/22e-residual/REPORT.md`).
- 2026-12-12 — **M373: pillar-1 reptiles — `right-isosceles-rep-4`, the classic midpoint rep-4 subdivision of the legs-1 right-isosceles triangle (λ = 2) on the integer square grid — as the 11th Nonperiodic-family card (worker landing `292b9a8` from the review-reptiletri worktree at base `0eb809c`; rebased onto M372 `33adbea`, count conflicts folded by the orchestrator).**
  Construction and honesty (exact integer arithmetic; octave-anchored emission, EXTENT_UNIT 6, unit-scale tiles, seed = rotation class + 1, proto 0): exhaustive exact census of the legs-2 parent measures 6 candidate legs-1 triangles and exactly **2** exact covers — the published descending-diagonal midpoint dissection (orientation multiset {0,0,0,2}) and an ascending-diagonal alternative ({0,0,1,3}); the canonical published choice is pinned in the test and the two-cover fact recorded as an honest deviation (uniqueness is not literal). Orientation matrix on the reachable classes {1,3} is [[3,1],[1,3]] (doubly stochastic, det 8, PF 4 = λ²), achiral rotation-only; seed block is the 2×2 square split by the ascending diagonal into classes 1/3. Edge-to-edge (T-junction census 0 at scales 2/4 and generations 0–4); growth battery g=4 emits 2·4^g tiles with 4^g per class and 2× area conserved every generation; measured shape distinctness floor vs the ten existing reptiles 0.0450 (sphinx closest), test floor pinned > 0.04; determinism FNV-1a tile serialization `13f7b1fdf1813845` hard-asserted; default-view render FNVs `f6e97933cf9be4f6` (proto) / `eefac95ac614114a` (pattern). Docs: `docs/tilings/right-isosceles-rep-4.md` and the reptiletri family heading/row/bullet.
  Registry deltas folded by the orchestrator (post-M372 counts): built-ins 289→290, memberships 384→385, Nonperiodic tab 19→20 (family census 10→11), docs/tilings 289→290 files, lib.rs registry/doc-anchor/metadata-tier pins 290, per-tab census [12,20,112,17,15,81,67,8,23,6,20,4], INDEX reptiles row 11|11 and 290 files (Arcs stay 28), TAXONOMY Nonperiodic 20 / 385 over 290 (95 extra unchanged), aperiodic M168 status line 290/385, README counts 290/385 + Nonperiodic prose 20 + family row 11 (Experimental prose stays 4 — M372 already repaired it), app_ui 385/Nonperiodic (20), family_tag_survival registry-size 290 (tagged 124 unchanged — FamilyTag::None), GUI sweep 290, core experimental census note, prototile-insets shaped list 15 (19 eligible Nonperiodic cards; DESIGN lattice class stays 149). VERIFICATION at the folded tip: `families::reptiles` 154/154 incl. 13 module tests; census_surface_docs_match_registry 1/0; readme_matches_registry 1/0; family_docs_match_registrations 1/0; tiling_docs_match_registry 1/0; tiling_docs_metadata_tokens_match_registry 1/0; registry_groups 1/0; classification completeness 1/0; family_tag_survival_census 4/0; prototile_insets_export 6/0 (release, 624 s at branch tip); TUI registry/tab-bar counts 1/0 each; GUI sweep 1/0; `cargo check --workspace --all-targets` exit 0 / 0 warnings. Byte identity: five reptiletri exports cmp-identical pre/post (chair, octiamond-reptile, sphinx, pentiamond-ac-factor-2, armchair); tess-tui list +1 row exactly (insertion only); `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/reptiles-right-iso/REPORT.md`.
- 2026-12-12 — **M374: pillar-1 uniform stars — three published periodic star tilings from G&S *Tilings and Patterns* Table 12.3.1 (p. 640) / Grünbaum–Miller–Shephard 1981 / McNeill's 22-form catalogue: `star-dodecagonal` (4\*π/3 star & dodecagon, config 12.12.4\*π/3, square lattice ⟨2+√3, 0⟩⟨0, −(2+√3)⟩, covolume 7+4√3, p4m), `star-octagonal` (4\*π/4 star & octagon, (8.4\*π/4)², square lattice rotated 45° side √(4+2√2), covolume 4+2√2, p4m) and `hexagram-hexagon-triangle` ({6/2} hexagram + 3 hexagons + 2 triangles, config 3.6.6\*π/3.6, hexagonal lattice side 4, covolume 8√3, p6m) — registered via `families/uniform.rs` with `TilingCategory::Experimental` (hollow isotoxal star tiles are unconventional and pending user evaluation; Uniform remains the documented closed Archimedean set) (worker landing `3300625` from the review-uniformstars worktree at base `33adbea`; rebased onto M373 `1ac4f3d`, count conflicts folded by the orchestrator).**
  Construction and honesty: exact ℚ(√3)/ℚ(√2) closed-form seeds from the recon's Commons-SVG-verified models (o 50/50 tiles worst vertex deviation 1.59e-05; l 100/100, 2.92e-05; f 127/127, 1.76e-05); per-cell area identities ≤1e-9 and Σ(census·area) = covolume exact (o 1 star + 1 dodecagon; l 1 star + 1 octagon; f 3 hex + 2 tri + 1 hexagram, 8√3); vertex censuses deg3(60.150.150)×4 + deg2(150.210)×4 / deg4(45.45.135.135)×2 + deg2(135.225)×4 / deg4(60.60.120.120)×6 + deg2(120.240)×6; group orbit-closures verify P4m/P4m/P6m and Square/Square/Hexagonal; shifted-patch coverage batteries ≥50/≥100/≥127 tiles at three shifts each; two-render determinism pinned; 21 per-card tests (7 each) plus the shared test-only `star_testkit` (integer millidegree + 1e-5-unit census keys mirroring the battery's rounding order exactly). REFUSED with documented reasons: dense true-star forms {8/3,8}/{12/5,12} (no periodic realization — GMS 1981, density + coverage-contract argument) and j = (6.6\*π/3)² (exact duplicate of the islamic hexagram card at T = 1/2). Honest deviations: `f64::sqrt` not const → card l hardcodes round-trippable f64 literals with closed forms in comments and 1e-9 area pins; card o's notch coordinates are (±½, ±½) with notch radius √2/2 along diagonals (first draft overlapped, caught by the coverage trio).
  Registry deltas folded by the orchestrator (post-M373 counts): built-ins 290→293, memberships 385→388, Experimental tab 4→7 (the three stars first in experimental id-order; Uniform tab stays 12, uniform family census 12→15), lattice class 149→152, docs/tilings 290→293 files, lib.rs per-tab census [12,20,112,17,15,81,67,8,23,6,20,7], INDEX 293 files + uniform row 15 (Arcs stay 28), TAXONOMY Experimental 7 / 388 over 293 (95 extra unchanged), DESIGN "All 152 lattice tilings", README counts 293/388 + Experimental prose (7, three stars named) + uniform family row 15, app_ui 388/293 + Experimental (7) tab rows/id-order, family_tag_survival registry-size 293 (tagged 124 unchanged — FamilyTag::None), GUI sweep 293, core experimental census note, aperiodic M168 line 293/388, uniform.md heading/table/doc-links 15, prototile insets unchanged (no Nonperiodic movement), and shape_separation COLLAPSED 74→75 with `("star-octagonal", 1, 2)` measured (the hollow 4-tip star outline and the regular octagon are both 8-gons under the retired vertex-count key; the census doc header 72→75 re-synced — a merged-tip gate catch, folded as a doc-pin-only follow-up in the same M374 commit). VERIFICATION at the folded tip: `families::uniform` 59/59; lattice_area_identity 1/0 at 152 lattice tilings; seven doc guards 1/0 each (readme/census-surface/family-docs/tiling-docs/metadata-tokens/registry-order/M-ledger); family_tag_survival_census 4/0; tess-core experimental 18/0; tess-tui app_ui 54/0; tess-gui tests 100/0; shape_separation 4/0 at 280.34 s after the star-octagonal fold; `cargo check --workspace --all-targets` exit 0 / 0 warnings. Byte identity: six representative exports cmp-identical pre/post (square, snub-trihexagonal-mirror, trihexagonal, ah-oct-sp-cb-50-70, rosette-transform-penrose, herringbone); tess-tui list +3 rows exactly (registry positions 13–15, insertion only); `hankin.rs` md5 frozen `e88a7030e7ef732e19b23403420de286`. Report: `.scratch/uniform-stars/REPORT.md` (+ `verify_stars.py`, `battery_output.txt`, `exports/{base,new}`).
