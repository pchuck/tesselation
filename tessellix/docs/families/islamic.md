# Islamic-geometric family

Islamic-geometric constructions: star-and-cross, girih strapwork, the PIC/Hankin inference engines and their substrate tables, khatam, najm — plus the quasiperiodic members (girih Darb-i Imam, the decagon documentary patch, the Andritz fivefold substitutions, and the rosette-transformed Penrose P3 and Ammann–Beenker A5) and the periodic rosette-transformed trihexagonal 3.6.3.6.

Code: `crates/tess-tilings/src/families/islamic/` — cargo feature `islamic` (default-on).
Adding a tiling here touches only this family: `families/islamic.rs`
(module decl, one `TILINGS` table row — id, culling label, constructor —
plus the classification arm, the family census count, and the
`LATTICE_ORDER` entry for a lattice card) and the new module with its
doc row below: `register` and the census ids derive from the table, the
culling entries from the pinned `LATTICE_ORDER` roster (review X1). The
registry-wide census pins (`census.rs` + `lib.rs`, the UI/integration
test totals, README/INDEX/TAXONOMY prose) are orchestrator-owned — not
part of this edit.
Work briefs: `docs/briefs/TEMPLATE.md`; fleet protocol: `tessellix/AGENTS.md`.

## Implemented (85 tilings)

> **Wave-2 consolidation (2026-12-15, job ahcons2).** Thirteen fixed-register
> θ-field cards were merged into eight parametric `AhParamCard` carriers (and
> `ah-oct-50-70` / `ah-dod-5` converted to parametric form): every absorbed
> register is reproduced bit-identically by its carrier at the register's
> angles (pinned by the `ah_param` identity tests), and every default register
> renders byte-identically to its pre-consolidation card. The carrier table
> rows below carry the parametric names; the absorbed ids no longer exist in
> the registry (see each carrier's per-tiling doc for its absorbed registers
> and declared θ ranges).

### 1. Classic compositions

| id | motif | group | notes |
|---|---|---|---|
| `star-cross` | {8/3} star and cross | p4m | one-parameter star radius: gapped → kissing (khatam) |
| `star-cross-8-2` | {8/2} star and cross (two-square compound) | p4m | the classical two-squares-rotated-45° reading of the star-and-cross: 16-gon stars (90° points, notch/tip √(2−√2) = cos45/cos22.5 = 0.765367, notches exactly on the skip-2 tip chords) kissing at cell-edge midpoints + 90°-pointed concave crosses in every gap; rigid exact Q(√2) geometry (denominator 4), edge-to-edge with all 32 prototile edges (√2−1)/2, areas (2−√2) + (√2−1) = |det| exactly; vertex figures 90.90.90.90 / 90.270 / 135.225; no shape parameter (kissing radius forced) — sibling of the measured-ornamental `{8/3}` card above, discrimination pinned both ways (A4 "implement both") |
| `hexagram` | hexagram and hexagon ({6/2}) | p6m | one-parameter star tip radius: gapped → kissing hexagram-and-hexagon tiling; stars on the hexagonal lattice, interstice split into two hexagons at the kissing radius |
| `khatam-girih` | khatam ({8/3}) girih-tile decomposition | p4m | classical kissing star-and-cross cut into 8 rhombi + square + 4 pentagons per cell; exact Q(√2) kitab (M36) |
| `dodecagon-hexagram-honeycomb` | dodecagon + {6/2} hexagram medallion cell on the honeycomb net | p6m | composition family (24d instance 1): dodecagons (circumradius 1/2, vertices 30k°) at the hexagon centers + kissing hexagrams (tip radius 1/2, rot30 of the `hexagram_62` record frame) at the net vertices, interstices filled edge-to-edge by one reflex-hexagon class (6/site, 2 dodecagon + 4 star edges, area √3/6 − 1/8); star tips land on the dodecagon vertices at center–vertex midpoints and kiss tip-to-tip at the net-edge (= dual-edge) midpoints, so the circumcentric dual passes vertex-to-vertex through the partition (dual-net fill; glue sites = hexagon long diagonals); 9 tiles/cell, Σ = 3√3/2 = |det| exact over Q(√3) on the (p+r√3, q+s√3)/12 grid; vertex figures 60.60.120.120 / 60.75.75.150 / 120.240 / 150.210; hole-inference reading deferred (24b) (§82) |
| `girih-w85` | 12-pointed girih star interlace | p6 | Wichmann data18/W85 (Alhambra Mexuar): exact Q(√3) strap-line grid (L = 283.92, strap 9, all vertices (p+q√3)/50), 42 tiles per hexagonal cell; motif is *632 but the drawn over/under interlace is chiral → p6 (M52) |
| `rosette-transform-trihexagonal` | rosette-transformed trihexagonal (3.6.3.6) | p6m | Kaplan rosette transform (diss. §3.8) on the periodic trihexagonal 3.6.3.6 substrate — the periodic sibling of the two quasiperiodic rosette-transform cards above (both rules fire, so no rule suffix): each hexagon → rule 1 (regular geometry: inner hexagon rotated 30°, radius √3/3, + 6 pentagons with spokes = s′/2 = √3/6; 0 intersections, no cluster), each triangle → rule 2 (truncated perpendicular bisectors: all 3 bisectors concur at the centroid — Kaplan's cluster heuristic, triangle 3→1 — yielding 3 kites per triangle around the centroid cluster, area √3/12 each); 13 faces per ⟨(2,0),(1,√3)⟩ cell (1 inner hexagon √3/2 + 6 pentagons √3/6 + 6 kites), Σ = 2√3 = \|det\| exact over Q(√3) with all vertices on the (p+q√3)/12 grid (q ≡ 0 — the substrate is mirror-symmetric about the hexagon-centre y-axis), 0 T-junctions (conformal); exact /12-grid face table machine-emitted and pinned; Experimental-primary staging (M371 lane), unproven pending user evaluation (§83) |

### 2. Girih tiles

| id | motif | group | notes |
|---|---|---|---|
| `girih-shesh-band` | girih strapwork band | p2 | single shesh-band hexagon, centered rectangular lattice (M76: kind corrected from oblique) |
| `girih-star-cross` | 10-pointed girih star-and-cross strapwork (periodic) | cmm | measured classical panel; 545-tile cell data table on the (77,45)/(0,90) centered-rectangular basis (M35; M76: group pmm → cmm, lattice kind → centered rectangular) |
| `girih-bowtie` | girih bowtie (papillon) prototile tiling | cmm | the concave equilateral girih hexagon (216°,72°,72°,216°,72°,72°, unit edges) tiles the plane by translation alone on the centered rectangular lattice ⟨(cos36°+cos72°, sin36°−sin72°), (1+cos36°, sin36°)⟩; det = tile area exact over Q(√5); vertex figure 72.72.216 at every interior vertex; tile mirrors along both rectangle axes give cmm |
| `girih-decagon` | girih decagon prototile tiling | cmm | the regular girih decagon (144°, unit edges) cannot tile alone; its primitive periodic edge-to-edge arrangement is the two-tile cell of one decagon plus one forced bowtie infill on the centered rectangular lattice ⟨(0, −2(sin72°+sin36°)), (1/2+3cos36°, sin72°+2sin36°)⟩; det = decagon+bowtie area exact over Q(√5); vertex figure 10.6.10 (two decagons + one bowtie close 144+72+144); two perpendicular mirror families with interleaved glides give cmm |
| `girih-pentagon` | girih pentagon prototile tiling | cm | the regular girih pentagon (108°, unit edges) cannot tile alone; its primitive periodic edge-to-edge arrangement is the seven-tile cell of a pentagon pair + two shesh-band hexagons + three girih rhombi on the centered rectangular lattice ⟨(−cos36°, −2sin72°−sin36°), (2+√5, 0)⟩; det = the seven tile areas exact over Q(√5); vertex figure 5.5.4.4 (two pentagons + two rhombi close 108+108+72+72); one mirror family with interleaved glides and no rotations gives cm |
| `girih-rhombus` | girih rhombus prototile tiling | cmm | the thin equilateral girih rhombus (72°,108°,72°,108°, unit edges) tiles the plane by translation alone on the centered rectangular lattice ⟨(1,0), (cos72°, sin72°)⟩ spanned by two adjacent edge directions; det = sin 72° = tile area exact over Q(√5); vertex figure 72.72.108.108 at every interior vertex; the diagonally orthogonal basis (diagonals U0±U2) with tile D2-mirrors along both rectangle axes gives cmm |

| id | motif | notes |
|---|---|---|
| `girih-quasiperiodic` | girih star-and-cross {10/3} (quasiperiodic) | quasiperiodic; Darb-i Imam 3-prototile substitution (Lu & Steinhardt 2007, IF = 2φ³); exact 10-fold seed rosette, edge-to-edge at every generation |
| `girih-decagon-patch` | two-level girih decagon-and-bowtie patch (finite) | the classic LS07 documentary figure: the seed decagon + its 10 edge-adjacent large bow-ties, each large tile infilled by its closed Darb-i Imam cluster (real children + boundary edge trios) — 611 small tiles (270 bobbin + 220 bow-tie + 121 decagon), assembled from `girih_qc`'s certified tables, exact Q(2cos 18°); duplicate-free topological disk (χ = 2, boundary 530 edges), 0 T-junctions, exact 10-fold symmetry, every large-tile outline covered exactly once (33 976-sample coverage battery, 0 gaps/overlaps); strapwork bands not shipped (the {10/3}-star weave exceeds the exact-partition contract) |
| `girih-isfahan-portal` | two-level girih Isfahan portal band (finite) | the second LS07 documentary panel (SOM Fig. S7B): the Friday Mosque of Isfahan NW-iwan portal band as a staggered two-column strip of 14 large tiles (7 decagons + 7 bow-ties, row pitch d = (a³−a)/2), each large tile infilled by its closed Darb-i Imam cluster (real children + boundary edge trios) — 1682 small tiles (706 bobbin + 658 bow-tie + 318 decagon), assembled from `girih_qc`'s certified tables, exact Q(2cos 18°); duplicate-free topological disk (χ = 2, boundary 528 edges), 0 T-junctions, exact midline-mirror symmetry (half-turn and vertical mirror genuinely broken by the stagger), every large-tile outline covered exactly once (150 927-sample coverage battery, 0 gaps/overlaps); strapwork bands not shipped (the {10/3}-star weave exceeds the exact-partition contract) |
| `zellij-star8-saft-patch` | zellij 8-point star + saft finite patch | the 22h(a) Moroccan piece-library foundation's one rendered example region (`medallion::zellij_kit`, finite patch): one unit 8-point star (two overlapping squares, R = 1, cusp radius √(2−√2)) plus eight safts (square + two isosceles triangles, s = 2−√2, h = s/2 pinned as a derived choice), two per cardinal-axis star tip; 9 tiles, exact Q(√2) edge-to-edge topological disk (52 unique segments, 12 shared, 40 boundary), area 80 − 52√2; Nonperiodic-primary; provenance: source-anchored 8-point/45° skeleton family (Kaplan 2022, Castéra 2010), saft proportions undocumented — derived, not transcribed |
| `zellij-vcvc-filler-patch` | zellij VCVC filler finite patch | the second rendered region of the same piece library: Kaplan's published GenerativeZellij filler library entry VCVC:0 (key VCVC, cluster 0; Generative Zellij, Bridges 2022) snapped to exact Q(√2) — 4 unit 8-point stars + 2 hexagon (2 long + 4 unit) + 4 hexagon (2 √2 + 4 unit) + 8 kite (2 unit + 2 leg, all eight 45° orientations) + 2 dart (2 long + 2 √2) = 20 tiles, edge-to-edge topological disk (100 unique segments, 40 shared, 60 boundary; 21 interior vertices at exact 360°), area 38 − 6√2; Nonperiodic-primary; provenance: published float table lattice-snapped (tolerance sweep {0.008, 0.012, 0.020}·lmin, stable) — derived, not transcribed |

### 3. Hankin constructions

| id | motif | group | notes |
|---|---|---|---|
| `pic-4-8-8` | Hankin PIC fourfold khatam (median) | p4m | polygons-in-contact strapwork on the 4.8.8 substrate at δ = 45°: rays run edge-midpoint to edge-midpoint ({8/2} two-square octagram per octagon, midpoint chords per square), face-to-face partition into octagon + small square + 4 house pentagons + 8 star tips, 14 faces per A·Z² cell (A = 1+√2), exact Q(√2) with all vertices (p+q√2)/4; un-interlaced, mirrors and glide probe verified (M53) |
| `pic-3-6-3-6` | Hankin PIC sixfold khatam | p6m | polygons-in-contact strapwork on the trihexagonal 3.6.3.6 substrate at δ = 60°: rays run edge-midpoint to edge-midpoint ({6/2} hexagram per hexagon, midsegments per triangle), face-to-face partition — the wall network *is* a half-scale 3.6.3.6 — into 4 hexagram-core hexagons + 6 hexagram tips + 2 midsegment triangles, 12 faces per ⟨(2,0),(1,√3)⟩ cell, Σ = 2√3 = |det| exact over Q(√3) with all vertices on the (p+q√3)/4 grid; un-interlaced, rot60/rot120/rot180 + five mirrors probe verified (M54) |
| `pic-3-12-12` | Hankin PIC twelvefold khatam | p6m | polygons-in-contact strapwork on the truncated-hexagonal 3.12.12 substrate at δ = 60°: the tangent-chord theorem closes a midpoint ray onto another midpoint only at δ = 180°·k/n, so δ = 60° is the single angle that closes both polygons — 12 chords `M_i→M_{i+4}` per dodecagon (the {12/4} rosette, four overlaid triangles) plus the triangle midsegments; face-to-face partition into 45 faces per ⟨(3/2+√3, 1+√3/2),(0,2+√3)⟩ cell in six orbits (1 rosette-core dodecagon + 6 vertex pentagons + 12 band quads + 2 medial triangles + 12 inner quads + 12 star notches), Σ = 6 + 7√3/2 = |det| exact over Q(√3) with all vertices on the (p+q√3)/24 grid and corners only 30–150°; un-interlaced, rot60/rot120/rot180 + three mirrors probe verified and 7 negative probes pin the group to p6m (M56) |
| `pic-4-8-8-90` | Hankin PIC δ=90° spoke partition (4.8.8) | p4m | polygons-in-contact on the 4.8.8 substrate at δ = 90°: rays depart edge midpoints along the inward perpendicular, concurring at each tile centre (Kaplan cluster reading — distinct from the `sweep.rs` full-chord reading, which resolves δ = 90° onto the registered tetrakis-square, M175). Walls = centre-to-midpoint spokes; partition faces are the vertex quads between adjacent spokes — 8 octagon kites (45-90-90-135°, area (1+√2)/4) + 4 true squares (area 1/4), 12 faces per A·Z² cell, Σ = 3+2√2 = |det| exact over Q(√2) with all vertices on the (p+q√2)/4 grid, corners only {45°, 90°, 135°}; the M170 leaderboard's δ = 90° headline row, exact-pinned here under the cluster reading; positive and negative symmetry probes pin p4m |
| `pic-3-6-3-6-90` | Hankin PIC δ=90° spoke partition (3.6.3.6) | p6m | the δ = 90° cluster reading on the 3.6.3.6 substrate (distinct from the full-chord resolution onto the registered rhombille, M175). Vertex quads per cell — 6 hexagon kites (60-90-90-120°, area √3/4) + 6 similar triangle kites (same shape class at scale 1/√3, area √3/12): one geometric kite class over two seed classes, 12 faces per ⟨(2,0),(1,√3)⟩ cell, Σ = 2√3 = |det| exact over Q(√3) with all vertices on the (p+q√3)/12 grid (the least common denominator of the centroids' /3 and the midpoints' /4), corners only {60°, 90°, 120°}; positive and negative symmetry probes pin p6m |
| `pic-square-45` | Hankin PIC δ=45° midpoint-diagonal partition (4.4.4.4) | p4m | the δ = 45° reading on the square substrate: rays from every edge midpoint exit at adjacent-edge midpoints (chord length² = 1/2, 45° to the edge; neighbour chords are point reflections, walls run straight through) — the wall network is the midpoint-diagonal grid x±y ∈ ½+Z, 0 T-junctions. Partition faces per Z² cell: the inscribed midpoint diamond (square, side √2/2, area 1/2) + four corner 45-45-90 triangles (legs 1/2, area 1/8), 5 faces, Σ = 1 = |det| exact over the dyadic rationals with all vertices on the ½·Z grid, corners only {45°, 90°} (census 8/8 per cell; lattice vertices 4.4.4.4, midpoints degree 6); the M170 square sweep's δ = 90° row resolves onto a bijective exact 1/2-scale of the registered `square` (6400-tile measurement, identical vertex figure) and owes no card (M175 precedent); positive and negative symmetry probes pin p4m |
| `hankin-4-8-8-rosette` | Hankin inference fourfold rosette | p4m | M94 inference on 4.8.8 (θK = 67.5°, δ = 0): 8-petal rosette + core octagon per octagon, 4-pointed star + core diamond per diamond; exact Q(√2) (§44 config A) |
| `hankin-4-6-12` | Hankin inference twelvefold | p6m | M94 inference on 4.6.12 (θK = 60°, δ = 0): 12-petal dodecagon rosette, 4-pointed stars in the squares, 6-petal hexagon rosettes; exact Q(√3) (§44 config B) |
| `hankin-3-12-12` | Hankin twelvefold khatam (3.12.12) | p6m | M99 inference on 3.12.12 (θK = 45°, δ = 0): 24-gon star core + 12 petals per dodecagon, 4-pointed stars + hexagon tips per triangle orbit; exact Q(√3) (§53) |
| `hankin-3-6-3-6` | Hankin sixfold hexagram (3.6.3.6) | p6m | M100 inference on the trihexagonal 3.6.3.6 substrate (θK = 60°, δ = 0): each hexagon → regular hexagram — 12-gon core with 60° tips and 240° notches (vertices alternating on circles of radius 1/2 and √3/2) + six 60°-lozenge rhombi (7 faces); the two equilateral triangle tiles pair with no contact rays and stay single faces — 9 faces per cell ⟨(2,0),(1,√3)⟩ (det 2√3), exact Q(√3); θK = 60° chosen over 30°/45° (no star: core tips 120°/90°) and 67.5°/90° (sharper variant / star collapse) for the classical {6/2} hexagram; p6m verified on a ±5-lattice window (§57) |
| `hankin-3-4-6-4` | Hankin sixfold rhombitrihex motif (3.4.6.4) | p6m | M100 inference on the rhombitrihexagonal 3.4.6.4 substrate (θK = 60°, δ = 0): each hexagon → the regular hexagram (12-gon core + six 60°-lozenge rhombi), the three unit squares pair with no contact rays and stay single faces, each equilateral triangle in the side-1/2 4-subdivision limit (star tips reach the edge midpoints exactly — 4 faces) — 18 faces per cell ⟨(1.5+√3/2, √3/2+1/2),(0,1+√3)⟩ (det 4√3/2+3), exact Q(√3); θK = 60° chosen over 30° (30° slivers), 45° (no hexagon star), 67.5° (45° tips), and 90° (star collapse); p6m verified on a ±5-lattice window (§58) |
| `hankin-3-3-3-4-4` | Hankin elongated-triangular motif (3.3.3.4.4) | cmm | M107 inference on the elongated-triangular 3.3.3.4.4 substrate (θK = 60°, δ = 0; all-CCW in-cell table — the CW down-triangle and CW square emit outward rays and pair with nothing at every probed angle): both triangle tiles in the side-1/2 4-subdivision limit (4 equilateral faces each), the square as four corner quadrilaterals + central octagon — 13 faces per cell ⟨(1,0),(1/2,1+√3/2)⟩ (det 1+√3/2), exact Q(√3); cmm verified exactly on a 551-face window (§63) |
| `hankin-3-3-4-3-4` | Hankin snub-square motif (3.3.4.3.4) | p4g | M111 inference on the snub-square 3.3.4.3.4 substrate (θK = 60°, δ = 0; all twelve instances stored CCW in their in-cell positions): each square in its five-face motif (four corner quadrilaterals + central octagon), each triangle in the side-1/2 4-subdivision limit (4 equilateral faces each) — 52 faces per cell ⟨(1+√3,0),(0,1+√3)⟩ (det 4+2√3); tiles and lattice in Q(√3), all face vertices in (ℤ+ℤ√3)/4 (√2 and √6 coefficients identically zero in the full Q(√2,√3) audit; √2 only as the 45° glide-ray direction); p4g verified exactly on a 6292-face window: face-set translations the centered lattice Λ′ = ⟨(L/2,L/2),(L/2,−L/2)⟩ with L = 1+√3, 4-fold centers {(L/4,L/4+½),(L/4,3L/4+½),(3L/4,L/4+½),(3L/4,3L/4+½)}, 2-folds = those ∪ {(0,½),(0,(L+1)/2),(L/2,½),(L/2,(L+1)/2)}, glides on 45° lines y−x ≡ L/4+½, 3L/4+½ and 135° lines y+x ≡ L/4+½, 3L/4+½ with ¼-period shifts ±(L/4,∓L/4) — off the L/8 grid; no mirrors (§66, provisional) |
| `hankin-hex-two-point` | Hankin two-point weave | p6m | M94 two-point inference on the unit hexagon (θK = 45°, δ = 0.5): 12 bracket-and-diamond faces around a central dodecagon; Kaplan Fig 3.6 (§44 config C) |
| `hankin-square-two-point` | Hankin two-point square weave (4.4.4.4) | cmm | M99 two-point inference on the unit square (θK = 45°, δ = 0.5): decagonal star per tile — 4 corner triangles + 2 pentagons + 10-gon core (§54) |
| `hankin-4-8-8-rosette-transform` | Hankin rosette-transform khatam | p4m | Kaplan rosette transform (diss. §3.8) on the 4.8.8 substrate at θK = 45°, δ = 0: each octagon → concentric inner octagon (r′ = r·cos(π/8)/(1+sin(π/8)), rotated π/8, spokes = half the inner side) + 8 pentagons; each square → 4 half-squares of side 1/2 (all four bisectors pass through the centre — Kaplan's cluster heuristic fires: 4 of the 6 bisector-pair intersections, one cluster) — 93-tile transformed table per ⟨(1+√2,0),(0,1+√2)⟩ cell (16 triangles, 36 quads, 32 pentagons, 8 hexagons, one 16-gon), edge-to-edge (0 unpaired, 0 T-junctions, w = 4), area census |det| = 3+2√2, exact Q(√2); then M94 inference at θE = 45°; transformed table p4m-exact to 6.5e-16 (M99) |
| `hankin-4-8-8-motifs` | Hankin motif khatam (4.8.8) | p4m | Kaplan §3.5 design elements on the 4.8.8 substrate (hankin_motifs library, table reused from hankin-4-8-8-rosette): ideal rosette θ = π/8, h = 1, depth s = 3 on the octagon — 8 hexagonal petals + 32-gon core (32 segments); extension operator at realized outer angle 3π/8, s = 2 on the diamond — child angle π/8, fit factor F = cos θ/cos(π/n − θ), 4 quads + octagonal core (8 segments); every child arm line lands exactly on a parent-edge midpoint (spur identity −F·cos θ + cos(θ − π/n) = 0, pinned to 1e-13); 14 faces per ⟨(1+√2,0),(0,1+√2)⟩ cell, Σ areas = |det|; p4m exact on the torus segment multiset (rot90 at both centres, mirrors y = 0, y = x; rot45, half-translations, rot60 fail) |
| `ah-col-35-60` | Hankin theta-field mid columns (6³, parametric θK pair, defaults 35°/60°) | pmm | Two-angle column field on the flat-top 6³ substrate: even columns at Kaplan contact angle θK = 35° (engine θe = 55°), odd columns at θK = 60° (θe = 30°), δ = 0 (one-point construction); ray-only presentation (substrate suppression 2026-12-02 — the paired rays of all instances are arranged jointly, hexagon boundaries dropped): 6 merged ray-face orbits per cell (12-gon cores 1.850132/1.299038 + 2 hexagons 0.557670 + 2 hexagons 0.465821, Σ = |det|), seeds = congruence cluster; supercell ⟨(3, √3), (0, √3)⟩ (2 hexagons, |det| = 3√3); class-0 35° scaffold faces land in the 12-gon (truncated 12-gon) regime; pmm by the class-assignment-breaks-6³-symmetry argument (same mechanism as hankin-hex-motifs; rot60/rot120 swap classes, rot90 fails, mirrors x = 3/2·k and y = k·√3/2 preserve parity — the torus probe was not re-run here) |
| `hankin-hex-motifs` | Hankin motif hex weave (6³) | pmm | Kaplan §3.5 design elements on the regular hexagonal substrate, rectangular 2-hex cell ⟨(√3,0),(0,3)⟩ (|det| = 3√3): rosetted hexagon (ideal θ = π/6, s = 2; 6 hexagonal petals + 24-gon core, 24 segments) at the origin + extended-star hexagon (realized outer angle π/3, s = 1; child angle π/6, 6 quads + 12-gon core, 12 spurs) at (√3/2, 3/2); the class assignment breaks the substrate's 6-fold symmetry — rot60 maps hexagon A onto class-B centres, swapping rosettes and stars — so the pattern group is pmm: mirrors x = 0, y = 0, x = √3/2, y = 3/2 and rot180 at the hexagon centre and the shared-edge midpoint, exact on the torus segment multiset (rot60/rot120, the 30° mirror, rot90 and half-diagonal translations all fail) |
| `ah-3col-45-60-67p5` | Hankin theta-field tricolor stars (6³, parametric θK triple, defaults 45°/60°/67.5°) | p3m1 | θ-FIELD: per-class greedy angles θK 45°/60°/67.5° (δ = 0) over the same tricoloring — three star registers (truncated 12-gon / {6/2} hexagram / 45°-notch star), gentlest kinks 7.5°/15°/22.5°; ray-only presentation (substrate suppression 2026-12-02): 9 merged ray-face orbits per supercell ⟨(3,0),(1.5,3√3/2)⟩ (12-gon cores 1.647114/1.299038/1.085314 + 6 hexagons 0.627127, Σ = |det|), seeds = congruence cluster; p3m1 measured (class-tagged D6 probe) |
| `ah-col-45-60` | Hankin theta-field duotone columns (6³, parametric θK pair, defaults 45°/60°) | pmm | θ-FIELD: per-class greedy angles θK 45°/60° (δ = 0) over the m mod 2 column coloring — straight straps up the vertical shared edges, 15° kinks at every slanted inter-column midpoint; ray-only presentation (substrate suppression 2026-12-02): 6 merged ray-face orbits per rectangular supercell ⟨(3,0),(0,√3)⟩ (det 3√3: 12-gon cores 1.647114/1.299038 + 2 hexagons 0.591506 + 2 hexagons 0.533494, Σ = |det|), seeds = congruence cluster; pmm measured (class-tagged D6 probe) |
| `ah-check-45-60` | Hankin θ-field tricolor two-tone checkerboard (6³, parametric θK pair, defaults 45°/60°) | p6m | θ-FIELD (checkerboard) as ONE parametric card (2026-12-06 consolidation of ah-check-30-60/45-60/20-80 — every removed register's geometry stays reachable at the parameter grid): two-angle mapping of the (m+2n) mod 3 tricoloring — class 0 (islands) at editable Kaplan θK `theta_k_island` and classes 1, 2 at editable `theta_k_ring` (each 0..90, step 5, defaults 45°/60° = engine θe 45°/30°), δ = 0 (one-point construction); ray-only presentation (substrate suppression 2026-12-02 — the paired rays of all three classes at every lattice instance are arranged jointly, hexagon boundaries dropped): at defaults 9 merged ray-face orbits per supercell ⟨(3,0),(1.5,3√3/2)⟩ (det 9√3/2: 12-gon core 1.647114 + 2 dodecagon cores 1.299038 + 6 hexagons 0.591506, Σ = |det|), seeds = congruence cluster; scaffold per class (defaults): complete pairing, 12 rays, 6 pairs, 7 faces (Σ = tile area exactly); every class-1/2 ring strictly alternates θa/θb, every class-0 hexagon is a θa island at every grid angle; p6m measured (class-tagged D6 probe: all 12 point elements preserve the two-tone tag); measured 2026-12-07 over the full 5° grid (361 pairs, corners included): every pair closes — this card never reaches the refusal path, whose contract (named honest message, zero tiles, lattice kept, never a panic) is pinned live on the column and orthogonal-hexagon cards |
| `ah-hsq-60-60` | Hankin θ-field orthogonal hexagons + complementary squares (parametric θK pair, defaults 60°/60°) | pmm | Hankin theta-field orthogonal hexagons on the rectangular 6³ substrate (stitch architecture) as ONE parametric card (2026-12-06 consolidation of ah-hsq-60-60/60-90 — every removed register's geometry stays reachable at the parameter grid): stretched flat-top hexagons in a rectangular grid with complementary rotated-45° squares filling the corner interstices; the hexagon class fires editable Kaplan θK `theta_k_hex` and the square class `theta_k_sq` (each 0..90, step 5, defaults 60°/60° = engine θe 30°/30°, δ = 0, one-point construction); ray-only presentation (substrate suppression 2026-12-02 — all paired rays of both classes arranged jointly, substrate boundaries dropped): at defaults 5 merged ray-face orbits per supercell (2 hexagons 1.020912 + 2 octagons 0.950962/0.549038 + 1 dodecagon 1.654329, Σ = 3√3), seeds = congruence cluster; supercell ⟨(3, 0), (0, √3)⟩ (1 hexagon + 1 square, |det| = 3√3; hexagon area 3√3 − 3/2 + square area 3/2 = 3√3 exact); class 0 scaffold (hexagon): 12 rays, 6 pairs, 7 faces; class 1 scaffold (square): 8 rays, 4 pairs, 5 faces (defaults, complete); pmm by the substrate-mirror argument (translations (3,0)/(0,√3); vertical mirrors x = 1.5 + 3k; horizontal mirrors y = √3/2·m; 2-fold rotations) — the symmetry belongs to the substrate, not the angles; the refusal boundary is measured (full 5° grid): the field closes for every hexagon angle θK hex ≤ 70° at any square angle and refuses whenever θK hex ≥ 75°, with the named honest message and the lattice, never a panic (refusals cache their sentinel) |

| `ah-oct-50-70` | Extended-ray Hankin θ-field on the octagon checkerboard (parametric θa/θb, defaults 50°/70°) | p4m | the 4.8.8 octagon grid two-colored by (m+n) mod 2 on its bipartite axis-edge adjacency, on the parity period cell ⟨(2L,0),(L,L)⟩ (L = 1+√2, det = 2(3+2√2)); class 0 octagons fire at engine field angle θ = 50°, class 1 at θ = 70° (δ = 0), gap squares carry no rays of their own; θa/θb NARROWED 2026-12-16 (user directive) to the user-confirmed envelope of the measured 1° closing corridor 48..57 × 68..72 at 1° steps — the same range as the columns card (2026-12-16 1° card-layer map: 44 closers / 6 interior refusers ((54..57,72),(56..57,71)) — the columns sibling measured the identical rectangle); the default (50, 70) sits inside the range, out-of-bounds requests clamp to the bounds, interior refusers take the named honest message; at a midpoint shared by opposite-class octagons the two inward rays are NOT colinear — eight directed arms cross, consecutive-gap multiset {2θa×2, (θb−θa)×4, (180°−2θb)×2} = {100°×2, 40°×2, 20°×4}, no continuous strap; twenty-eight orbit faces per parity cell, Σ = |det| exactly, global greedy pairing complete at the closing patch; p4m (the checkerboard keeps the octagon grid's p4m point symmetry) |
| `ah-oct-k70` | Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (parametric θK, default 70°) | p4m | the `ah-oct` extended-ray law on the KAPLAN register as ONE parametric card (2026-12-06 consolidation of ah-oct-k70/k80 — the removed register's geometry stays reachable at θK = 80°): editable Kaplan contact angle `theta_k` (70..80, step 10, default 70° = engine field angle θe = 20°; the `k` prefix keeps the two conventions from being conflated): wide X crossings at every shared axis midpoint (the ray lines meet at 2θ = 40°/140°) and a clipped gap-square 8-gon; at the default six orbit faces per cell (16-gon 2.25834, 4 × hexagon 0.82581, 8-gon 0.26685), Σ = |det| exactly; the orbit census closes at every patch k while the DEFAULT global-completeness gate refuses on a constant 16-ray rim-layer stranding — the card closes through the engine's interior-completeness entry at k = 3; never clean at δ=60; measured 2026-12-07: θK 70/72.5/75/77.5/80 all close through the interior entry, so no in-range refusal is reachable here; a refusal (the shared wrapper's contract, pinned live on the column and orthogonal-hexagon cards) carries the named honest message, never a panic |
| `ah-oct-25` | Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°) | p4m | the uniform extended-ray octagon ladder as ONE parametric card (2026-12-06 consolidation of the 13 registers ah-oct-25/30/35/40/45/50/55/60/65/70/75/80/85 — every removed register's geometry stays reachable at its grid angle): editable uniform engine field angle `theta` (25..85, step 5, default 25°; Kaplan θK = 90° − θe); orthogonal octagon grid (side-1 regular octagons, square lattice ⟨(1+√2,0),(0,1+√2)⟩, |det| = 3+2√2) = the 4.8.8 truncated-square substrate (octagon class byte-reused from `hankin-4-8-8`), 45°-rotated gap squares carrying NO rays of their own; every octagon edge midpoint fires its Hankin rays plus colinear OUTWARD continuations, each ray running (global greedy pairing, no tile clipping) until it meets a ray — engine entry `build_cells_ray_lines`; at a shared axis midpoint the neighbor's inward ray is the exact colinear negation of our outward continuation → midpoint-slot dedup merges it into ONE continuous strap; at the default θ = 25° a wide X (2θ = 50°/130°); six orbit faces per lattice cell, Σ = 3+2√2 = |det| exactly (oct-sweep witness 4.572e-16); scaffold on the in-cell octagon 16 rays / 8 pairs / 9 faces COMPLETE at every grid angle; p4m by the substrate-mirror argument; never clean at δ=60 (odd: 1600 odd vertices at ±5 at the default); measured 2026-12-07: every angle of the 25..85 ladder and the off-grid probes close — no in-range refusal on this substrate; a refusal (the shared wrapper's contract, pinned live on the column and orthogonal-hexagon cards) carries the named honest message, never a panic |
| `ah-oct-col-50-70` | Extended-ray Hankin θ-field on the octagon columns (parametric θa/θb, defaults 50°/70°) | pmm | the octagon COLUMN field as ONE parametric card (2026-12-06 consolidation of ah-oct-col-50-70/45-65 — the removed register's geometry stays at engine level; its card-level reachability at θa = 45°, θb = 65° is RETIRED by the 2026-12-16 slider narrowing): the 4.8.8 octagon grid two-colored by the vertical-column parity m mod 2 (x-neighbours opposite class, y-neighbours SAME class), on the index-2 column period cell ⟨(2L,0),(0,L)⟩ (det = 2(3+2√2)); class 0 octagons fire at editable engine field angle `theta_a` and class 1 at `theta_b` (each NARROWED 2026-12-16 to the user-confirmed envelope of the measured 1° closing corridor — θa 48..57, θb 68..72, step 1, defaults 50°/70° = θK 40°/20°; out-of-bounds requests clamp to the bounds), δ = 0; the vertical-axis (x-neighbour) midpoints are mixed-class — eight directed arms cross at each, line directions {±θa, ±θb, 180°∓θa, 180°∓θb} = at the defaults {50°, 70°, 110°, 130°}, consecutive-gap multiset {20°×4, 40°×2, 100°×2} — while the horizontal-axis (y-neighbour) midpoints are same-class: the two owners fire identical ray sets {90±θ}, only two lines pass through, continuous straps with no kink (unique to the column coloring; the checkerboard has none); at the defaults twenty-eight orbit faces per column cell, Σ = |det| exactly, global greedy pairing complete at the closing patch; pmm (probed: horizontal mirrors y = kL/2, vertical mirrors x = (2j+1)L/2, R180 at their intersections; no diagonal mirrors, no 4-fold — the column coloring breaks p4m); rectangular lattice; never clean at δ=60; the declared envelope tracks the measured closing corridor (2026-12-16 1° card-layer map: 44 closers / 6 interior refusers ((54..57,72),(56..57,71)) — the checkerboard sibling measured the identical rectangle; 2026-12-14 2°-phase history: 39 closers / 195 refusals over θa odd 25..59 × θb even 60..84, densest 47–59 × 68–72; the per-tiling doc enumerates the map) — interior refusers carry the named honest message and keep the lattice, never a panic, and a refused pair caches its sentinel |
| `ah-oct-sp-cb-50-70` | Extended-ray Hankin θ-field on the spaced octagon checkerboard (50/70) | p4m | the landed checkerboard substrate re-pitched to p = L + g (L = 1+√2, silent gap band g = 0.25 into which the extended rays cross; bands carry no rays of their own), two-colored by (m+n) mod 2, period cell ⟨(2p,0),(p,p)⟩ (det = 2p² = 14.196067811865474, square lattice ⟨(p,p),(p,−p)⟩); class 0 fires θe = 50° (θK 40°), class 1 θe = 70° (θK 20°), δ = 0; every mixed band X-crossing realizes the extended-field X-law A(50,70) = g²/(cot 50° + cot 70°) = 0.051950432635066 (4/4 four-gon kites, same-pair predictions 0); sixteen orbit faces, Σ = |det| (rel 1.001e-15), corner histogram {4×4, 8×10, 16×2}, pairing complete at default k = 3; SYMMETRY MEASURED (grid-free data-driven scan, matcher calibrated 16/16): p4m with the gap band shifting the axis mirror cosets to (k+½)p − g/2 and the diagonal families y − x ≡ 0, x + y ≡ −g (mod p); quarter-turn centers ((k+½)p − g/2, (m+½)p − g/2) lie on all four mirror families (p4m, not p4g), half-turns additionally at the edge-midpoint coset (ip − g/2, jp − g/2); translations = the construction lattice exactly (τ(p,0), τ(0,p), τ(p/2,±p/2) all FALSE); never clean at δ=60 (odd: 1744) |
| `ah-oct-sp-tri-50-70-50p0001` | Extended-ray Hankin θ-field on the spaced octagon tricolor kernel (50/70/50.0001) | cm | the spaced tricolor register: the 4.8.8 grid at pitch p = L + g (g = 0.25), 3-colored by c(m,n) = (m+2n) mod 3 (the spaced tricolor kernel ⟨(3,0),(1,1)⟩ equals the unspaced grid's — INTER-11 §1), period cell ⟨(3p,0),(p,p)⟩ (det = 3p² = 21.294101717798212), coset reps (0,0),(1,0),(0,1); classes fire θe = 50°/70°/50.0001° (θK 40°/20°/39.9999°) — THE ε-SPLIT, stated honestly: the exact (50,70,50) refuses at every gate (exact-angle-equality degeneracy at the class-0/class-2 midpoints), the 10⁻⁴ split closes at the default gate k = 3; six four-gon kites realize the three mixed-pair X-law areas in exactly 2+2+2 ownership (A(50,70) = 0.051950432635066, A(70,50.0001) = 0.051950561065572, A(50,50.0001) = 0.037242365771396); twenty-four orbit faces, Σ = |det| (rel 3.337e-16), corner histogram {4×6, 8×15, 16×3} (3×16-gon core, 53.4% of the cell); SYMMETRY MEASURED: ONE mirror family x + y ≡ −g (mod p) (the ±45°/±135° encodings are one family's double-cover), rotations ZERO (0/45 half-turn, 0/43 quarter-turn, 0/192 half-lattice-shift candidates), translations = the construction lattice exactly incl. the centering vector (2p,−p); centered-rectangular lattice {(x,y)p : x ≡ y (mod 3)} (rect basis ⟨(p,p),(3p,−3p)⟩ + center (2p,−p)); point group m on centered-rect = cm, the cm glide = mirror ∘ centering (glide length 3p/√2) — the first cm card in the extended-ray octagon register; never clean at δ=60 (odd: 1754) |
| `ah-dod-5` | Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 5°) | p6m | the DOD-ONLY extended-ray law on the 3.12.12 dodecagon grid (basis bit-identical to `hankin-3-12-12`, |det| = 6+7√3/2 = 12.062178) at the SHALLOW uniform engine field angle θe = 5° (Kaplan θK = 85°, δ = 0; the gap triangles fire nothing); nine orbit faces — two sliver hexagons 0.020820, six large hexagons 1.544113, one 24-gon dodecagon interior 2.755858 — Σ = |det| to 2 ulp; scaffold 24 rays / 12 pairs / 13 faces COMPLETE; the DEFAULT whole-box gate refuses the same field verbatim (`pairing incomplete at closing patch k = 3`, persistent to budget k ≤ 8) — the card closes through the engine's interior-completeness entry at k = 3; the kmax = 8 census is bit-identical to k = 3; never clean at δ=60 (1180 odd vertices) |
| `ah-dod-b-5` | Interior-gated Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (5) | p6m | the same θe = 5° uniform register (θK = 85°) on the 4.6.12 dodecagon grid (basis bit-identical to `hankin-4-6-12`, |det| = 9+6√3 = 19.392305; the gap squares and hexagons fire nothing); twelve orbit faces — three quadrilaterals 0.043744, two hexagons 0.187384, six octagons 2.688407, one 24-gon dodecagon interior 2.755858 — Σ = |det| to 8 ulp (ΔΣ = −2.842e-14, ~700× inside the engine's 1e-12·|det| witness; the kit pins the signed ulp exactly — stated, not smoothed); same interior-gate closure at k = 3 and the same verbatim DEFAULT refusal; scaffold 24/12/13 COMPLETE; never clean at δ=60 (960 odd vertices) |
| `ah-dod-25-45` | Parity two-class Hankin θ-field on the truncated-hexagonal dodecagon grid | pmm | the (A) dodecagons classed by PARITY of (m, n), the field periodic on the supercell ⟨2a₁, a₂−a₁⟩ (index 2, |det| = 12+7√3 = 24.124356): class 0 θe = 25° (θK 65°), class 1 θe = 45° (θK 45°), δ = 0 — the strap bends 20° crossing a class-changing dodecagon edge and runs straight within a class; 32 orbit faces (triangle/quadrilateral slivers up through a 14-gon 1.077360, octagon 4.355050, dodecagon 6.477974), Σ = |det| to 5 ulp; the COMPOSITE register refuses the DEFAULT entry verbatim (k ≤ 8) and closes through the interior gate at k = 3; HONEST COLORING: parity is an IMPROPER sub-lattice split — the (A) contact graph contains triangles, which no 2-coloring resolves; never clean at δ=60 (1654 odd vertices) |
| `ah-dod-b-25-45` | Parity two-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid | pmm | the same parity two-class field on (B): supercell ⟨2b₁, b₂−b₁⟩, |det| = 18+12√3 = 38.784610, class 0 θe = 25° (θK 65°), class 1 θe = 45° (θK 45°), δ = 0; 38 orbit faces — 24 quadrilaterals (including a square of exact area 1/2) plus 7-, 8-, 9-gons and two 28-gons 6.344634 / 8.431181 — Σ = |det| to 1 ulp; DEFAULT entry refuses verbatim (k ≤ 8), interior gate closes at k = 3; on (B) dodecagons never share an edge, so the proper/improper vocabulary is vacuous and propriety is not claimed; never clean at δ=60 (1152 odd vertices) |
| `ah-dod-tri-25-45-65` | Tricolor three-class Hankin θ-field on the truncated-hexagonal dodecagon grid | p3m1 | the (A) dodecagons classed by the PROPER tricoloring c(m, n) = (m + 2n) mod 3 (the six edge-steps ±a₁, ±a₂, ±(a₁−a₂) shift c by ±1 or ±2, never 0 — dodecagons sharing an edge always differ), the field periodic on ⟨3a₁, a₁+a₂⟩ (index 3, |det| = 18+21√3/2 = 36.186533): classes 0/1/2 run θe = 25°/45°/65° (θK 65°/45°/25°), δ = 0 — kink magnitudes 20°/40° by ordered class pair, the card asymmetric by construction; 63 orbit faces (sixfold class-symmetric families down to a lone 3.837877 hexagon and two 12-gons 7.022263), Σ = |det| to 12 ulp (inside the engine's 1e-12·|det| witness — stated, not smoothed); DEFAULT entry refuses verbatim (k ≤ 8), interior gate closes at k = 3; the first tricolor θ-field on a DODECAGON grid together with `ah-dod-b-tri-20-30-45` (the 6³ sisters `ah-3col-30-45-60`/`ah-3col-45-60-67p5` precede them); never clean at δ=60 (1972 odd vertices) |
| `ah-dod-b-tri-20-30-45` | Tricolor three-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid | p3m1 | the proper tricolor class assignment on (B) (propriety vacuous — dodecagons never share an edge; the formula's role is the periodic class assignment), supercell ⟨3b₁, b₁+b₂⟩, |det| = 27+18√3 = 58.176915, classes 0/1/2 run θe = 20°/30°/45° (θK 70°/60°/45°), δ = 0, kink magnitudes 10°/15°/25°; 42 orbit faces — triangles 0.180039 ×6 through decagons 1.955996 ×6 and the three 24-gon dodecagon interiors 6.448712 / 7.647114 / 8.830127 (one per class angle) — Σ = |det| EXACTLY (0 ulp); DEFAULT entry refuses verbatim (k ≤ 8), interior gate closes at k = 3; never clean at δ=60 (770 odd vertices) |
| `ah-dod-45` | Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 45°) | p6m | same substrate and extended-ray law at θ = 45° (Kaplan θK = 45°) — the anchor angle of the landed `hankin-3-12-12` substrate card, now carrying the extended ray law; nine orbit faces per cell (central 24-gon 8.830127 {90,240} + 6 hexagons 0.485844 {90,120,210} + 2 hexagons 0.158494 {90,150}), Σ = |det|; the central face is congruent to the (B) θ = 45° central face (the TILE_0-local finding — bounded solely by the dodecagon's own midpoint line-pairs); scaffold 24/12/13 COMPLETE; p6m; never clean at δ=60 |
| `ah-dod-b-45` | Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (parametric θ, default 45°) | p6m | same (B) substrate and extended-ray law at θ = 45° (Kaplan θK = 45°) — the landmark register: THREE orbit faces of area exactly 1/2 (the gap-square diagonal bisection); twelve orbit faces per cell (3 squares 1/2 {90} + 2 hexagons 1.426443 {90,150} + 6 octagons 1.034882 {90,120,210,270} + central 24-gon 8.830127 — congruent to the (A) θ = 45° central face), Σ = |det|; scaffold 24/12/13 COMPLETE; p6m; never clean at δ=60 |
| `ah-dec-72` | Extended-ray Hankin θ-field on the girih decagon grid (parametric θ, default 72°) | cmm | FLAGSHIP register at θ = 72° (θK = 18°): the central face closes into a REGULAR DECAGON (ten 144° angles, every side sin 72° = 0.9510565162951535, area (5/2)·cot 18°·sin² 72° = 6.959477277572542) ringed by its {10/3} girih rosette companions — 2× gnomon triangle {36,36,108} + 4× kite {36,36,36,252} + 2× hexagon {72,108,108,144,144,144} — nine orbit faces per lattice cell, Σ = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60 (odd: 1040) |
| `ah-dec-20-72` | Extended-ray Hankin θ-field on the girih decagon checkerboard (parametric θa/θb, defaults 20°/72°) | pmm | the 10.6.10 girih decagon substrate two-colored on the 2× supercell ⟨2a₁, a₂⟩ (|det| = 2(2a³ − 5a/2) = 18.017073246471934): class 0 fires extended rays at θ = 20° (θK 70°), class 1 at θ = 72° (θK 18°), δ = 0, no tile clipping; 31 orbit faces per supercell (8 triangles, 10 quadrilaterals, 6 pentagons, 4 hexagons, 1 octagon, 1 decagon, 1 icosagon), Σ = |det| within 0 ulp; signature survivals at full supercell multiplicity — the ah-dec-20 20-gon cog 4.065182 AND the ah-dec-72 gnomon triangles ×4 (0.164291) — plus a NEW decagon 0.767253; the ah-dec-72 flagship regular-decagon face does NOT survive two-angle mixing; scaffold 20/10/11 COMPLETE on both classes; interior-gate closure at k = 3 (the global gate refuses); never clean at δ=60 (1762 odd vertices) |
| `ah-dec-k75` | Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (parametric θK, default 75°) | cmm | the ah-dec extended-ray law at the KAPLAN contact angle θK = 75° = engine θe = 15° (δ = 0): wide X crossings at every shared decagon-edge midpoint, extended across the substrate (no clipping); eight orbit faces per cell (two sliver hexagons 0.091724, four large hexagons 0.995394, one octagon 1.366086, one 20-gon cog {30°×10, 66°×10} 3.477425), Σ = |det| within 0 ulp; the default global-completeness gate refuses this shallow register (a constant rim layer strands while the orbit census closes exactly) — the card closes through the engine's interior-completeness entry at k = 3; scaffold 20/10/11 COMPLETE; never clean at δ=60 (1408 odd vertices) |

| `hankin-hex-gap-grid` | Spaced hexagon Hankin gap-grid (g=1, θ=45°, δ=0.25 cross) | p6m | spaced regular hexagons (side 1) on the triangular centre lattice, gap g = 1.0, outward-only Hankin rays at θ = 45°, cross two-point split δ = 0.25; 12 orbit faces per cell (one 18-gon 2.598076, six triangles 0.015625, three quads 0.28125, two 18-gons 1.464263), Σ = \|det\| = 6.4641016151377535; additive outward gap-grid entry, closes at k = 3; Experimental-primary (M436), unproven pending visual evaluation |
| `hankin-hex-gap-grid-d0-g1` | Spaced hexagon Hankin gap-grid (g=1, δ=0, θ=57.526°) | p6m | spaced hexagons at the δ = 0 family crossover: gap g = 1.0, θ = 57.526341° (θ*(g,δ)−0.1° boundary-defining pick, exact 57.526340873°); 6 orbit faces per cell (one 12-gon 2.598076, two 12-gons 0.785640, three diamonds 0.754553), Σ = \|det\| = 6.4641016151377535; closes at k = 3; Experimental-primary (M436), unproven pending visual evaluation |
| `hankin-hex-gap-grid-g1p5-d0p45-cross` | Spaced hexagon Hankin gap-grid (g=1.5, δ=0.45 cross, θ=56.970°) | p1 | spaced hexagons, gap g = 1.5, θ = 56.970432° (θ*(g,δ)−0.1° boundary-defining pick), cross two-point split δ = 0.45; 12 orbit faces per cell (one 18-gon 2.598076, six triangles 0.032913, three quads 1.121219, two 18-gons 1.443709), Σ = \|det\| = 9.046633369868303; closes at k = 3; symmetry declared as P1 placeholder (unmeasured); Experimental-primary (M436), unproven |
| `hankin-dod-gap-grid` | Spaced dodecagon Hankin gap-grid, triangular (g=0.6, θ=45°, δ=0) | p6m | spaced regular dodecagons (side 1) on the triangular centre lattice, edge-to-edge gap g = 0.6 (pitch P = 2a + g = 4.332051), outward-only rays at θ = 45°; 12 orbit faces per cell (one 24-gon 11.196152, two hexagons 0.767109, six octagons 0.497006, three squares 0.18), Σ = \|det\| = 16.25240794093612; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-dod-gap-grid-sq` | Spaced dodecagon Hankin gap-grid, square (g=0.6, θ=45°, δ=0) | p4m | spaced dodecagons on the square centre lattice, gap g = 0.6 (pitch P = 4.332051), θ = 45°; 12 orbit faces per cell (one 24-gon 11.196152, one 16-gon 3.856462, four octagons 0.497006, two squares 0.18, four quads 0.341506), Σ = \|det\| = 18.766664199358168; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-dod-gap-grid-tri-g1` | Spaced dodecagon Hankin gap-grid, triangular (g=1, θ=51.638°, δ=0) | p1 | spaced dodecagons on the triangular centre lattice, gap g = 1.0 (pitch P = 4.732051), θ = 51.638034° (θ_c(g)−0.1° boundary-defining pick); 12 orbit faces per cell (one 24-gon 11.196152, two hexagons 1.643703, three squares 0.631704, six octagons 0.502272), Σ = \|det\| = 19.392304845413264; closes at k = 3; symmetry declared as P1 placeholder (unmeasured); Experimental-primary (M436), unproven |
| `hankin-dod-gap-grid-centred` | Spaced dodecagon Hankin gap-grid, centred-square (θ=40°, δ=0) | p4m | spaced dodecagons on the centred-square lattice, vertex gap 0.6 (half-step s = 3.156315, basis (2s,0),(0,2s), two templates at (0,0) and (s,s)), θ = 40°; 24 orbit faces per cell (two 24-gons 11.196152, two 8-gons 3.038383, eight 8-gons 0.806910, four 8-gons 0.532588, eight squares 0.349323), Σ = \|det\| = 39.849294392926076; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-oct-gap-grid` | Spaced octagon Hankin gap-grid (g=0.25, θ=45°, δ=0) | p4m | spaced regular octagons (side 1) on the square centre lattice, gap g = 0.25 (pitch p = 1+√2+g = 2.664214), θ = 45°; 8 orbit faces per cell (one 16-gon 4.828427, one quad 0.916053, four heptagons 0.322763, two small squares 0.03125), Σ = \|det\| = 7.098033905932737; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-oct-gap-grid-g1` | Spaced octagon Hankin gap-grid (g=1, θ=45°, δ=0) | p1 | spaced octagons, gap g = 1.0 (pitch p = 3.414214), θ = 45°; 8 orbit faces per cell (one 16-gon 4.828427, one quad 2.914214, four heptagons 0.728553, two small squares 0.5), Σ = \|det\| = 11.65685424949238; closes at k = 3; symmetry declared as P1 placeholder (unmeasured); Experimental-primary (M436), unproven |
| `hankin-hex-oriented-gap-grid` | Oriented spaced hexagon Hankin gap-grid (φ=20°, g=1, θ=61.2°) | p6 | oriented spaced hexagons (vertices at φ + 60°k, φ = 20°) on the triangular centre lattice, pitch P = 2cos(30°−φ)+g = 2.969616, θ = 61.2°; 6 orbit faces per cell (one 12-gon 2.598076, two 6-gons 1.586203, three 8-gons 0.622221), Σ = \|det\| = 7.637145701862; closes at k = 3; rotations only (p6); Experimental-primary (M436), unproven |
| `hankin-hex-oriented-gap-grid-phi25` | Oriented spaced hexagon Hankin gap-grid (φ=25°, g=1, θ=60.3°) | p6 | oriented spaced hexagons, φ = 25°, pitch P = 2.992389, θ = 60.3°; 6 orbit faces per cell (one 12-gon 2.598076, two 6-gons 1.853185, three 8-gons 0.483429), Σ = \|det\| = 7.754732937909; closes at k = 3; p6; Experimental-primary (M436), unproven |
| `hankin-hex-oriented-gap-grid-phi30-cross` | Oriented spaced hexagon Hankin gap-grid (φ=30°, g=1, δ=0.25 cross) | p6m | oriented spaced hexagons, φ = 30°, pitch P = 3.0, θ = 39.0°, cross two-point split δ = 0.25; 12 orbit faces per cell (one 18-gon 2.598076, three 12-gons 1.134525, two 6-gons 0.838403, six triangles 0.019295), Σ = \|det\| = 7.794228634060; closes at k = 3; p6m; Experimental-primary (M436), unproven |
| `hankin-hex-uniform-gap-grid` | Uniform spaced hexagon Hankin gap-grid (g=0.5, θ=45°, δ=0) | p6m | universal member: spaced hexagons (vertices at 30°+60°k) on the triangular centre lattice, pitch P = √3+g = 2.232051, θ = 45°; 6 orbit faces per cell (one 12-gon 2.598076, two 12-gons 0.670753, three diamonds 0.125), Σ = \|det\| = 4.314582562299425; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-oct-uniform-gap-grid` | Uniform spaced octagon Hankin gap-grid (g=0.5, θ=45°, δ=0) | p4m | universal member: spaced octagons (vertices at 22.5°+45°k) on the square centre lattice, pitch P = 1+√2+g = 2.914214, θ = 45°; 8 orbit faces per cell (one 16-gon 4.828427, one square 1.457107, four heptagons 0.489277, two diamonds 0.125), Σ = \|det\| = 8.492640687119284; closes at k = 3 (168 collinear head-on corridor pairs handled by the colinear-endpoint correction); Experimental-primary (M436), unproven |
| `hankin-dodec-tri-uniform-gap-grid` | Uniform spaced dodecagon Hankin gap-grid, triangular (g=0.5, θ=45°, δ=0) | p6m | universal member: spaced dodecagons (vertices at 15°+30°k) on the triangular centre lattice, pitch P = 2+√3+g = 4.232051, θ = 45°; 12 orbit faces per cell (one 24-gon 11.196152, two 6-gons 0.633975, six 8-gons 0.445272, three diamonds 0.125), Σ = \|det\| = 15.510734985006053; closes at k = 3; Experimental-primary (M436), unproven |
| `hankin-dodec-sq-uniform-gap-grid` | Uniform spaced dodecagon Hankin gap-grid, square (g=0.5, θ=45°, δ=0) | p4m | universal member: spaced dodecagons on the square centre lattice, pitch P = 4.232051, θ = 45°; 12 orbit faces per cell (one 24-gon 11.196152, one 16-gon 3.316987, four 8-gons 0.445272, four quads 0.341506, two diamonds 0.125), Σ = \|det\| = 17.910254037844382; closes at k = 3; Experimental-primary (M436), unproven |

### 4. Najm templates

| id | motif | group | notes |
|---|---|---|---|
| `najm-63-2e-0-3e-ac` | Najm template ([6,3]; 2e, 0, 3e; AC) | p6m | najm-generator substrate (diss. §3.6.1 Fig. 3.21): dodecagons + enneagons sharing equal chords, x = 2/(cot 15° + cot 20°), concave equilateral bowties (70°/220°) at the 2-fold points; 6 tiles/cell, |det| = 3√3/2 (M99) |
| `najm-44-3e-0-0-a` | Najm template ([4,4]; 3e, 0, 0; A) | p4m | najm-generator substrate (diss. §3.6.1 Fig. 3.22): dodecagons r = √6−√2 on 2Z² sharing chords across odd grid lines + concave equilateral 4-pointed stars (side 4−2√3, 60° tips, 210° notches); exact Q(√2,√3) (M99) |
| `najm-44-2e-0-3e-ac` | Najm template ([4,4]; 2e, 0, 3e; AC) | p4m | najm-generator substrate (diss. §3.6.1 Fig. 3.22, {8,12} strange-star row): case-3 AC on \|AC\| = 1 — octagons r_A = x/√(2−√2) at the 2Z² corners + dodecagons r_C = x(√6+√2)/2 at the half-lattice points, x = 2/(3+√2+√3) = (5√2+4√3−6−3√6)/2 (60-digit pins; r_A rides f64), plus a NEW hand-pinned concave equilateral hexagon filler (all six edges x, 75°×4 + 210°×2) at the two 2-fold edge midpoints (the 4-pointed-star first candidate was refuted — SPIKE-812 §7); 4 tiles/cell, \|det\| = 2, area census 2√2·r_A² + 3·r_C² + 2·A_hex = 2; vertex figures 135.75.150 ×8 + 210.150 ×4 |
| `najm-63-3v-0-3e-ac` | Najm template ([6,3]; 3v, 0, 3e; AC) | p6m | najm-generator substrate (diss. §3.6.1 Fig. 3.21, {9,18} strange-star row): case-B AC on \|AC\| = 1 — 18-gons r_A = 2 sin 20° at the 6-fold corners + enneagons r_C = 2 sin 10° = b₉²−2 (K9-exact) at the 3-fold corners, x = 2/(cot 10° + cot 20°) = 4 sin 10° sin 20° (60-digit pins; r_A rides f64), plus a NEW hand-pinned concave equilateral octagon filler (all eight edges x, 60°×4 + 200°×2 + 220°×2) at the three 2-fold edge midpoints (the naive 680° hexagon first candidate was refuted — SPIKE-918 §4); 6 tiles/cell, \|det\| = 3√3/2, area census 36 sin³20° + 2·18 sin²10° sin40° + 3·A_oct = 3√3/2; vertex figures 160.140.60 ×12 + 160.200 ×6 + 140.220 ×6 |
| `najm-63-motifs` | Najm motif plate ([6,3]; 2e, 0, 3e; AC) | p6m | Kaplan §3.5 design elements on the najm-63-2e-0-3e-ac substrate (six cell polygons reused verbatim): ideal rosette θ = π/12, depth s = 3 on the dodecagon — 12 hexagonal petals + 48-gon core (48 segments); star ring θ = 35°, s = 2 on each enneagon — 9 quads + 18-gon core (18 segments; chosen over the ideal 20° whose s ≤ 1 star is a 3–6 px rim band, 20°'s degenerate doubled chords and 40°'s measured collinear overlaps, 0.236-deep at 1e-16 perpendicular distance, which the engine rejects); bowties kept plain via Motif::None (single faces); 36 faces per ⟨(√3,0),(√3/2,3/2)⟩ cell, Σ areas = |det|; p6m exact on the torus segment multiset (rot60/rot120 and mirrors at 0°/30° through the dodecagon centre; rot60 at the enneagon centre and half-lattice translations fail) |

### Andritz σ-frame walks (quasiperiodic substitutions — outside the four sections above)

These four cards are Andritz 2016 fivefold σ-frame-walk substitutions — they fit none of the four sections above and are kept grouped at the tail.

| id | motif | notes |
|---|---|---|
| `andritz-bowtie-hexagon` | bow-tie + elongated-hexagon girih (quasiperiodic) | quasiperiodic; Andritz 2016 fivefold substitution (Tilings Encyclopedia, Feb 2016), IF = φ², matrix [[2,3],[3,5]] with PF = φ⁴; exact Z[ζ₅] σ-frame walk from a 27-tile seed core, walk reproduces the decoded Bielefeld reference patch pose-for-pose, edge-to-edge at every level |
| `andritz-bowtie-hexagon-10gon-1` | bow-tie + elongated-hexagon + regular-decagon girih (quasiperiodic) | quasiperiodic; Andritz 2016 fivefold substitution 10gon-1 (Tilings Encyclopedia, Feb 2016), IF = φ², matrix [[2,3,0],[2,2,1],[5,0,6]] with PF = φ⁴; exact Z[ζ₂₀] σ-frame walk (rotating Ψ(r) frames, absolute decagon flower) from a 14-tile seed core, walk reproduces the decoded Bielefeld reference patch pose-for-pose, edge-to-edge at every level |
| `andritz-bowtie-hexagon-10gon-2` | bow-tie + elongated-hexagon + regular-decagon girih (quasiperiodic) | quasiperiodic; Andritz 2016 fivefold substitution 10gon-2 (Tilings Encyclopedia, Feb 2016), σ-frame map z ↦ τ − λz with λ = 3 + 2φ, cluster census [[11,14,2],[12,22,4],[35,35,26]] with PF = 43.151 (a shared covering: clusters share boundary tiles, so generation is by the verified walk, not a disjoint inflation); exact Z[ζ₂₀] σ-frame walk with a fitted per-slot orientation law from a 13-tile seed core, walk reproduces the decoded Bielefeld reference patch pose-for-pose, edge-to-edge at every level |
| `andritz-bowtie-hexagon-10gon-3` | bow-tie + elongated-hexagon + regular-decagon girih (quasiperiodic) | quasiperiodic; Andritz 2016 fivefold substitution 10gon-3 (Tilings Encyclopedia, Feb 2016), σ-frame map z ↦ μz + τ with μ = φ⁴·e^{72°i}, cluster census [[19,19,7],[26,29,9],[60,45,31]] mined from the decoded 957-tile patch by unanimous union votes, region-killed to slots landing inside the inflated parent (|w|/2 ≤ φ⁴·circ) and configuration-killed against far-field overlaps (a shared covering: 42.7 % of tiles are claimed by several parents, so generation is by the verified walk, not a disjoint inflation); exact Z[ζ₂₀] σ-frame walk with frames Ψ_HEX = (8 − 8r) and Ψ_BOW = (4 − 8r) mod 20 from a 21-tile seed core, walk reproduces all 957 reconstructed tiles pose-for-pose by level 2 with zero false claims, edge-to-edge at every level |

### Rosette transform (quasiperiodic)

| id | motif | notes |
|---|---|---|
| `rosette-transform-penrose` | rosette-transformed Penrose P3 rhomb (quasiperiodic) | aperiodic; Kaplan rosette transform (diss. §3.8, rule 2 — truncated perpendicular bisectors, Fig 3.31) applied per substrate tile to the `penrose` P3 5-D-lattice rhomb (inflation φ): each rhombus → 2 vertex quads + central octagon (4 of 6 bisector-pair intersections, one cluster), each acute 36-72-72 boundary triangle → 3 quads around its circumcenter (all 3 bisectors concur — Kaplan's cluster heuristic, R = s/(2 sin 72°)), each obtuse 36-36-108 boundary triangle → 2 base caps + 2 apex quads (side-bisector chords exit the base at its golden-section points, corner-to-exit = base/φ²); monochrome per substrate tile (seed 0 = thick rhombus / obtuse triangle, seed 1 = thin rhombus / acute triangle); the finite-patch substrate pairing is not conformal, so the transformed patch carries T-junctions on rhombus↔triangle seams (vertex degrees up to 11); strapwork δ=60: fill + interlace refuse the non-Eulerian wall map with an honest `DecorationError`, outline passes |
| `rosette-transform-ammann-beenker` | rosette-transformed Ammann–Beenker A5 (quasiperiodic) | aperiodic; Kaplan rosette transform (diss. §3.8, rule 2 — truncated perpendicular bisectors, Fig 3.31; SURVEY §22 residual, Fig 3.42d) applied per substrate tile to the `ammann-beenker` A5 4-D-lattice patch (unit squares + 45° rhombi, inflation 1+√2): each unit square → 4 quadrant squares of side s/2 (all 4 bisectors concur at the centre — Kaplan's cluster heuristic, intersections 4 / clusters 1), each 45° rhombus → 2 convex vertex quads at the acute 45° corners (area (√2−1)/4 each) + one non-convex central octagon (area exactly ½; axis ratio cot 22.5° = 1+√2 > √3 so only 2 of the 6 bisector-pair intersections land in tile, and the tips at radius sin 22.5° are reflex vertices of the octagon), each lone boundary half-square (45-45-90, circumcentre on its hypotenuse) → 4 similar quarter-triangles (area ⅛ each, similar at ratio ½); monochrome per substrate tile (seed 0 = square / half-square, seed 1 = rhombus); the A5 substrate is edge-to-edge and every unit-length edge is halved at its midpoint, so the transformed patch is conformal — 0 T-junctions (unlike the Penrose sibling's 572); strapwork δ=60: fill refuses 2344 odd-degree vertices, interlace refuses 3096 open wall ends, outline passes |

## Build arcs

Numbered arcs keep their PATTERNS.MD §numbers — code comments and
briefs cite them as `§N`.

### 9. Girih star-and-cross redo ✅ (M18 redo)

- **Motif:** the girih star-and-cross — the quasiperiodic girih pattern
  of Lu & Steinhardt (*Science* **315**, 1106 (2007)) as realized in the
  Darb-i Imam shrine, Isfahan: the classical 10-fold rosette (a decagon
  ringed by bow-tie "petals") at the seed, quasiperiodic order
  throughout. The original M18 entry embedded a static 41-tile patch
  whose individual tiles were valid but whose arrangement was wrong
  (no 10-fold symmetry, no growth); this redo replaces it with the
  genuine **Darb-i Imam 3-prototile substitution**, so the entry now
  generates the actual quasiperiodic tiling.
- **The substitution system (derived from Greg Egan's Darb-i Imam
  applet source, then re-derived exactly):** three unit-edge girih
  prototiles — DEC (regular decagon, circumradius φ), HEX (bobbin
  hexagon), BOW (bow-tie hexagon); 20 orientations in 18° steps;
  inflation factor IF = 2·(2+√5) = 2φ³ ≈ 8.4721. Each parent expands to
  a fixed cluster of unit children placed in the parent's frame scaled
  by IF; clusters protrude across the parent boundary and adjacent
  protrusions are *identical tiles* (this is what meshes the clusters).
  Seams are filled by the **edge rule**: every tile also emits one
  *edge marker* per interior edge of its closed cluster, and each
  marker substitutes to the straddling trio `[HEX, DEC, HEX]` at
  offsets ∓(3φ+1)/2 along the edge. The bookkeeping is exact: the
  markers of a generation are precisely the undirected edge set of
  that generation's patch (verified bijectively at generation 2:
  55 080 markers = 55 080 patch edges, zero duplicates).
- **Exact arithmetic:** positions live in K = Q(a), a = 2cos(π/10)
  (degree 4), stored as integer 4-tuples over (1, a, a², a³) at a
  global denominator 64 — every construction quantity has true
  denominator dividing 8, so the fixed-point representation is closed
  and exact (all generated coefficients stay ≡ 0 mod 8, inductively).
  The child tables were derived by BFS-propagating centres through
  exact edge-contact equations and cross-checked against Egan's
  doubles to ≤ 1.1e-14; rotations multiply exactly in K
  (a⁴ = 5a² − 5). Table counts: HEX parent → 57 children + 210
  markers, BOW → 25 + 114, DEC → 181 + 660.
- **Verification (Python prototype, then re-run in Rust):**
  generation 1 = 211 tiles (90 HEX, 80 BOW, 41 DEC) + 660 markers;
  generation 2 = 16 531 tiles (7 350, 6 740, 2 441) + 55 080 markers;
  for both: every edge unit (exact dot product), zero duplicate tiles,
  every interior edge matched by opposite orientations, zero
  T-junctions, legal vertex fans (disjoint sectors; interior vertices
  one closed 20-class cycle), Euler characteristic 2, exact 10-fold
  rotational symmetry (canonical per type: DEC 36°, HEX/BOW 180°).
  Frozen core: P₂ = P₃ exactly up to radius 79 (P₃ = P₄ to ≈ 643) —
  inside the core the tiles are depth-independent. Parent clusters
  cover their parents (dense sampling, all 3 types), which makes the
  covered-disk growth structural: measured ι₂ = 111.30, ι₃ = 910.01
  (ratio 8.18×/generation).
- **Generation for a view:** one global lineage from a seed unit
  decagon at the origin (plus its 10 boundary edges as markers).
  Depth selection from a conservative covered-radius table
  (111·8^(k−2), k ≤ 12 ⇒ covered radius ≈ 1.2e11), then the patch is
  built top-down with an **S-box window cascade** (each level keeps
  only objects whose children can reach the view; child offsets are
  bounded by 13.31 in child units, so an inter-level margin of
  13.31/IF ≈ 1.571 suffices — the cascade was proven equal to the
  full lineage exactly at generations 2 and 3, on- and off-origin).
  Acceptance is exact clipped-area equality against the view box
  (valid to ~1e5 in tiling coordinates; beyond that the depth-12
  patch is verified structurally — at rcorr ≈ 7.2e10 the position
  coefficients reach ~1e13 and kmul intermediates stay below
  ~3e16, two orders inside i64). Emission is unit-edge at every
  depth; zooming deepens the patch; the frozen core is
  depth-independent, so nested views are bit-identical there.
- **Implementation:** `girih_qc.rs` (feature `girih`), 3 prototiles
  (proto 0 = DEC, 1 = HEX, 2 = BOW; seed = proto). 12 Rust tests: the
  exact K arithmetic (unit edges, exact rotation tables), the
  substitution-table closure (markers == interior edges, bijective,
  offset bounds), generations 1–2 full structural battery, cascade ==
  full lineage, core depth-stability, view coverage at depths 2–5,
  depth-12 structural validity, view guards, and the standard trio
  plus distant-view coverage. TUI export visually verified against the
  Python prototype's render (10-fold rosette, tile-for-tile).
- **Status:** committed (M18 redo). 33 tilings, 197 tests.


> Follow-up: measured ornamental panel — ✅ complete (M35)
>


### 10. Girih star-and-cross, 10-fold periodic (measured) ✅ (M35)

- **Motif:** the classical *periodic* 10-pointed girih star-and-cross
  strapwork: 10-pointed stars on an oblique lattice, joined by chord
  straps with bobbin (elongated hexagon) motifs between the stars and
  small square/diamond ground faces at the diagonal positions — the
  well-known strapwork wallpaper that the quasiperiodic Darb-i Imam
  entry (`girih-quasiperiodic`, M18) is the aperiodic cousin of. Unlike
  M18's exact substitution system, this entry reproduces a measured
  classical panel as a data table: the artwork is decoded from a
  reference image and re-emitted as a `LatticeTiling` cell.
- **Decoded geometry:** reference panel registered at 1 px/unit;
  fundamental cell `[-38.5, 38.5] × [-45, 45]` (area 6930) on the
  oblique lattice `a1 = (77, 45)`, `a2 = (0, 90)`; star centres at the
  index lattice, bobbin centres at the half-lattice holes; wallpaper
  group **pmm** (mirror axes through the stars, confirmed numerically:
  mirror residuals 0.008–0.02 vs 0.005 noise baseline). Cell contents:
  99 white ground faces (the central 10-pointed pinwheel ≈ 443 u²,
  4 diagonal faces ≈ 320 u², 4 petals, 2 side corridors, 4 corners,
  small squares/diamonds) and 446 ink strap pieces.
- **Measurement pipeline (Python, shapely/scikit-image):** strap band
  families fitted to the ink (perpendicular dark-run profiles with
  ridge-snapped centrelines — the snapping objective is the
  threshold-crossing midpoint, not the peak, because JPEG blur makes
  the darkness profile asymmetric), duplicate-band merging
  (union-find on near-collinear candidates), square end-caps trimmed
  against neighbouring bands and the raster ink, band union clipped to
  the (dilated) raster ink polygon, residual ornament ink covered by
  skeleton-traced bands; white faces = exact complement of the emitted
  ink tiles (ink pieces themselves = medial-skeleton partition of the
  ink region, skeleton branches extended along their direction until
  they exit the ink, hole-containing cells freed by thin-corridor cuts
  into simple polygons), and a final conformalization pass (every tile
  edge split at foreign vertices, zero-length edges dropped) so shared
  boundaries have identical vertex sequences. Tiles classified into
  D2 orbit classes (IoU ≥ 0.8 under the cell's point group over the
  3×3 lattice patch): the big faces fall into clean orbits (pinwheel;
  4 diagonals; 4 petals; 2 corridors; 4 corners; …) with median
  within-orbit area spread 0.13 u²; pattern colors use the two-way
  white/ink semantic (M15 precedent).
- **Verification (on the exact shipped data, Python):** sum of cell
  areas = 6930 to 3.9e-16 relative; every interior edge shared by
  exactly 2 tiles (98 border edges once, 0 interior violations); every
  interior vertex angle sum = 360° exactly (0 violations at 1822
  interior vertices); fine grid over the ±3×±3 lattice patch covered
  exactly once (27 720/27 720 sample points); 3 000-point random
  partition test zero-gap/zero-overlap. Rust: the standard trio plus
  `lattice_culling_matches_brute_force` re-emission match.
- **Implementation:** `girih_sc.rs` (feature `girih_sc`), one
  `LatticeTiling` data table — 545 cells, coordinates as 4-decimal
  literals bit-identical to the verified JSON; seed 0 = white ground
  faces, 1 = ink strap pieces. First measured-panel entry (AGENTS.md
  convention amended: decimal data tables allowed with documented
  pipeline + exact partition verification). TUI export visually
  verified cell-against-cell against the reference panel (pinwheel,
  petals, chord straps, bobbin motifs, corner structures all
  correspond).
- **Status:** committed (M35). 37 tilings. (The test tally this line used
  to carry was stale — dropped at M254 rather than re-numbered, since a
  per-arc test count is not a guarded census: the live per-family sizes
  are pinned by `family_docs_match_registrations` against the register
  slices, and the suite total belongs to the CHANGELOG entry.)


> Follow-up: khatam decomposition — ✅ complete (M36)
>


### 11. Khatam girih decomposition (8-point) ✅ (M36)

- **Motif:** the classical *khatam* ({8/3} star-and-cross, "khatam" =
  the 8-pointed star of two squares, one rotated 45°) decomposed
  girih-style: the kissing arrangement (M15's `star-cross` at
  `T = 1/2`) cut into a small prototile kitab, the way classical zellige
  panels cut the star-and-cross into piece molds. Sibling of M15 (the
  undivided one-parameter family) and of the girih entries M18/M35 on
  the 10-fold side.
- **The decomposition (exact, all angles multiples of 22.5°):**
  * each {8/3} star is cut by the 8 segments joining its centre to its
    notches into **8 congruent rhombi** (45°/135°) with vertices
    centre–notch–tip–notch; every side equals the notch radius
    ρ = √(4−2√2)/4 (in lattice units, star tip radius 1/2);
  * each interstice cross (the concave 16-gon between four kissing
    stars) splits into the **central square** through the four diagonal
    star-tip apexes (side (2−√2)/2) plus **4 congruent pentagons**
    (angles 135°, 90°, 90°, 112.5°, 112.5°; four sides ρ and one square
    side), each bounded by 4 star edges and 1 square edge.
  Per unit cell: 8 rhombi + 1 square + 4 pentagons = 13 tiles; areas
  8·(√2−1)/8 + (3−2√2)/2 + 4·(1/8) = **1 exactly**.
- **Edge-to-edge across the plane:** every edge is a full edge on both
  sides (no T-junctions, no gaps); vertex figures **4⁸** at the star
  centres, **90.135.135** at the star notches, **45.45.135.135** at the
  kissing points, **45.90.112.5.112.5** at the diagonal tips — exactly
  four vertex orbits. Wallpaper group **p4m** (square lattice; the cut
  is invariant under all its mirrors).
- **Verification (Python, stdlib, ±3×±3 patch = 637 tiles):** per-cell
  area sum = 1 to 1.1e-16; every emitted tile has exactly the claimed
  sides and angles; all 448 interior edges shared by exactly 2 tiles;
  all 257 interior vertex angle sums = 360° in exactly the four orbits
  above; a 29 580-point irrational-offset grid over [−2,2]² covered
  exactly once; the patch set invariant under the p4m mirror and 90°
  rotation. All vertices built from exact Q(√2) const expressions
  (no decimals). Rust: the standard trio plus
  `lattice_culling_matches_brute_force` (list extended); suite green.
- **Implementation:** `khatam_girih.rs` (feature `khatam_girih`), one
  `LatticeTiling` — 13 cells built programmatically from the exact
  constants (`t2 = 1/4`, `tn = (√2−1)/4`, `ts = √2/4`, 45° rotation in
  Q(√2)); each shared vertex computed once so edge partners are
  bit-identical. Seeds: 0 = pentagons (largest, 1/8), 1 = square,
  2 = rhombi (pattern view: gray crosses with blue square centres, red
  rhombus stars). TUI export verified against M15's `star-cross` at
  T = 1/2: identical silhouettes, cut lines added inside.
- **Status:** committed (M36). 38 tilings, 230 tests.


### 44. Hankin motif-inference tilings ✅ (M94)

- **Method:** the *inference* half of Hankin's polygons-in-contact
  method (Kaplan dissertation §3.4) — the part that turns a substrate
  + contact angle into a finished star-pattern tiling, as opposed to
  the strapwork *layer* engine of M53–M57 (candidate 14's line
  rendering): from every substrate-edge contact, two rays lean into
  the tile (Kaplan contact angle θK measured from the edge; the
  engine uses the conjugate angle θe = 90° − θK so that the ray
  formula is `sin(θe)·t + cos(θe)·n` with t the unit edge direction
  and n the inward normal); every ray grows until it meets another
  ray; pairs are chosen greedily in order of total induced segment
  length, same-contact rays never pair (their crossing is shared),
  and colinear head-on rays join into one straight segment. The
  two-point variant splits each contact along the edge by ±δ/2 with
  the rays leaning so same-contact rays cross (dissertation Fig 3.5);
  neighbour tiles compute the same split points on shared edges, so
  motifs line up for any global δ. The paired segments are arranged
  against the substrate boundary (full planar arrangement, curves
  split at every crossing) and the bounded faces are the tiling.
- **Engine:** `hankin::build_cells` in `hankin.rs` (feature
  `hankin_ext`) — f64 port of a 40-dps mpmath prototype with the
  port-faithfulness argument measured, not assumed: greedy
  order-invariance under candidate tie permutations (the constructions
  are highly symmetric; mathematically equal costs tie exactly), with
  distinct cost classes ≥ 0.13 apart ≫ f64 noise; minimum accepted
  ray parameter 3.5e-2, minimum arrangement piece 2.5e-1, minimum
  half-edge angular gap 7.9e-1, minimum face area 6.3e-2, minimum
  canonical sort-key gap 1.8e-1 — each ≥ 7 orders above the 1e-9
  tolerances. Canonicalization (snap |v| < 1e-12 → 0, CCW,
  min-vertex-first with a 1e-12 comparison tolerance so ulp-level
  mirror ties resolve identically on both engines, faces sorted by
  (vertex count, vertices)) is applied identically in the prototype's
  transcription step and the engine, and the pattern seeds are
  congruence clusters (vertex count + area within 1e-9,
  first-appearance order). Emitted per-configuration modules
  (`hankin_4_8_8.rs`, `hankin_4_6_12.rs`, `hankin_hex.rs`) carry
  machine-transcribed constants — zero hand-copied numbers.
- **Validation battery (per configuration):** pairing complete and
  tie-invariant; per-tile face partition exact (Σ face areas = tile
  area, < 1e-25 in the prototype); 400-point planar coverage exact;
  torus fold of ONE fundamental cell's segment multiset (endpoint
  fold mod the lattice, re-wrapped after rounding) with valence
  census and closure of every strand; X-consistency at valence-4
  vertices only (valence-2 split-point bends carry no colinearity
  requirement — that IS the Kaplan semantics of Fig 3.5);
  wallpaper-group determination on the torus segment multiset
  (finite patches shed their boundary faces).
- **A. `hankin-4-8-8-rosette` (p4m, square):** 4.8.8 substrate
  (octagon + diamond), θK = 67.5° (θe = 22.5°), δ = 0 — the classic
  fourfold rosette: 8-petal rosette + core octagon in each octagon
  (9 faces), 4-pointed star + core diamond in each diamond (5
  faces); 14 cells, 4 seed orbits, per cell ⟨(1+√2,0),(0,1+√2)⟩,
  det = 3+2√2 exact in Q(√2). Torus: 4 strands × 12 segments,
  valences {4:6, 2:12}; symmetry p4m (rot90 + 2 mirrors) verified on
  the torus multiset. Matches Kaplan Fig 3.3 column 3. Not a
  duplicate of `pic-4-8-8` (that is the reflection-variant {8/2}
  midpoint-chord wall at δ = 45°; this is the greedy rosette at
  θK = 67.5° — different construction, different partition).
- **B. `hankin-4-6-12` (p6m, hexagonal):** 4.6.12 substrate
  (dodecagon + 3 squares + 2 hexagons), θK = 60° (θe = 30°), δ = 0 —
  12-petal rosette + core dodecagon (13 faces), 4-pointed stars in
  the three squares (5 each), 6-petal rosettes + core hexagons (7
  each); 42 cells, 6 seed orbits, per cell
  ⟨s(1,0), s(1/2,√3/2)⟩ with s = 3+√3, det = 9+6√3 ≈ 19.3923 exact
  in Q(√3). Torus: 12 strands × 12 segments, valences {4:18, 2:36};
  symmetry p6m (rot60 + mirror). Not a duplicate of
  `pic-3-12-12` (3.12.12 substrate; this is the true 4.6.12 — the
  dodecagon's 12-petal greedy rosette with the squares participating).
- **C. `hankin-hex-two-point` (p6m, hexagonal):** 6³ substrate (unit
  hexagon), θK = 45° (θe = 45°), δ = 0.5 two-point — the
  bracket-and-diamond weave: 12 interlaced faces around a central
  dodecagon, 13 cells, 3 seed orbits, per cell
  ⟨(3/2,√3/2),(0,√3)⟩, det = 3√3/2. Torus: 4 strands × 6 segments,
  valences {2:12}; symmetry p6m. Figure-verified against Kaplan
  Fig 3.6 row 1: (c) two-point weave (programmatic cross-correlation,
  F1 plateau 0.38–0.39 over θK ∈ [45°, 47.5°], δ ∈ [0.5, 0.58]; the
  δ = 0 weave of the same substrate matches column (b)).
- **D. `hankin-3-12-12` (p6m, hexagonal):** 3.12.12 substrate
  (dodecagon + 2 triangle orbits), θK = 45° (θe = 45°), δ = 0 — the
  shining twelve-pointed khatam: a 24-gon star core plus 12 petals
  (13 faces) in each dodecagon, a 4-pointed star with a hexagon tip
  (4 faces) in each triangle orbit; 21 cells, 4 seed orbits, per cell
  ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩, det = 6+7√3/2 exact in Q(√3).
  θK = 45° chosen over 30°/60°: all three pair completely, but 30°
  is the flat limit (24-gon core closes at 120° tips, no points) and
  60° is spiky (60° tips) — 45° gives the classical star (90° tips,
  150° notches) at the mid-"shine" range of the §22a star heuristic
  (s = 2 for n > 6 with θ > 2π/n, i.e. θK > 30°). No 40-dps Python
  prototype for this substrate: the expected-face constants were
  machine-emitted from the Rust engine itself (self-consistency pin),
  and p6m was verified on a ±4-lattice window face multiset (1701
  faces, all 12 D6 elements, 0 mismatches at 1e-6 quantization).
  Details in §53. (M99)
- **Tests:** 19 new (4 engine tests — output equivalence against the
  machine-transcribed prototype expectations at 1e-9 per vertex for
  all three configurations, θe/θK conjugacy, engine reports; 15
  registry tests — covers/rotated-scaled/deterministic/structure
  (seed layout, Σ face areas = |det| at 1e-9)/symmetry-metadata per
  configuration) + 6 for D (1 engine self-consistency test, 5
  registry tests). Census at D: 89 → 90 tilings, 101 → 102
  memberships, 626 → 632 tests.
- **Status:** landed (M94; D landed M99).


### 53. Hankin twelvefold khatam (3.12.12) ✅ (M99)

- **Motif:** the fourth configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the first on the
  truncated-hexagonal 3.12.12 substrate and the first hankin entry
  carrying the twelvefold khatam on a substrate that also has a PIC
  strapwork twin (`pic-3-12-12`, M56). Contact angle θK = 45°
  (θe = 45°, symmetric like the two-point entry), δ = 0 single-point
  contacts: from every substrate-edge midpoint two rays lean into
  the tile at 45° to the edge, greedy min-cost pairing (Kaplan §3.4),
  planar arrangement against the tile boundary, bounded faces = the
  khatam partition.
- **Angle choice (θK ∈ {30°, 45°, 60°} probed):** all three pair
  completely on every tile class ((24 rays, 12 pairs) on the
  dodecagon, (6, 3) on each triangle orbit). θK = 30° is the flat
  limiting case — the seed-1 star core (a 24-gon) closes at 120° tips
  and the dodecagon shows no points; θK = 60° is spiky — 60° tips
  with chaotic triangle petals. θK = 45° gives the classical shining
  twelve-pointed star: 90° tips and 150° notches on the 24-gon core
  (minimum interior angle 90.0° measured on the emitted cells), the
  mid-"shine" range of the §22a star heuristic (s = 2 for n > 6 with
  θ > 2π/n, i.e. θK > 30°; θK = 45° sits mid-way between the 30°
  threshold and the spiky 60° end).
- **Cell structure:** per cell ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩
  (dodecagon edge 1, both vectors of length 2+√3, 60° apart; the
  substrate's own lattice, `archimedean.rs::truncated_hexagonal`)
  with per-cell area 3(2+√3) + √3/2 = 6 + 7√3/2 = |det|: 13 dodecagon
  faces (12 quads + the 24-gon core), 4 + 4 triangle faces (three
  quads + one hexagon tip each orbit) — 21 cells, 4 seed orbits
  {0: 12 dodecagon petals, 1: one 24-gon core, 2: 6 triangle petals,
  3: two triangle tips}.
- **Rust:** `hankin_3_12_12()` in `hankin_3_12_12.rs`, registered
  after `hankin_hex_two_point`. Honest deviation from the M94 trio:
  no 40-dps Python prototype existed for this substrate, so the
  template tiles and EXPECTED_* constants were machine-emitted from
  the Rust engine itself — the engine battery is a self-consistency
  pin, not an independent cross-check (documented in the module
  header). 6 new tests (1 engine: face equivalence against the
  emitted arrays at 1e-9 + per-class ray/pair censuses + the θe/θK
  conjugacy pin; 5 registry: covers_region / rotated_scaled /
  deterministic / unit_structure (21 cells, seed layout, det =
  6+7√3/2, Σ areas = det at 1e-9) / symmetry_metadata).
- **Symmetry:** p6m verified position-aware on a ±4-lattice window —
  the 1701-face multiset (403 interior faces of the radius-8 disk)
  is invariant under all 12 D6 elements (rot k·60° + M_0 mirrors),
  0 key mismatches at 1e-6 quantization (keys orientation-normalized
  to survive mirror reversal and f64 noise). The sixfold centers are
  the dodecagon centers; the triangle edges sit on alternating
  dodecagon edges, mirrors at the 30°·k axes.
- **Census:** 89 → 90 tilings, 101 → 102 memberships (Islamic 12 →
  13), 626 → 632 tests.
- **Status:** landed (M99). Full bar green.


### 54. Hankin two-point square weave (4.4.4.4) ✅ (M99)

- **Motif:** the fifth configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the two-point
  (`δ = 0.5`) variant on the square 4.4.4.4 substrate. Contact angle
  θK = 45° (θe = 45°, symmetric like the two-point hex entry), two-point
  truncation δ = 0.5 edge lengths: from each edge's split pair of
  points the rays lean in at 45° to the edge and cross, greedy
  min-cost pairing (Kaplan §3.4), planar arrangement against the tile
  boundary, bounded faces = the partition.
- **Angle choice (θK ∈ {30°, 45°, 60°} probed):** all three pair
  completely on the square (8 rays, 4 pairs per tile). θK = 30° is the
  flat limiting case — the seed-2 core (an 8-gon) closes at 90° tips
  with quad petals; θK = 60° is spiky — 60° tips, nine faces per tile.
  θK = 45° gives the classical decagonal star: a 10-gon core with 90°
  tips plus two pentagonal petals and four corner triangles — the
  mid-"shine" range, symmetric θK = θE. Measured on the emitted
  cells: seed-2 core minimum interior angle 90.0° at θK = 45°
  (90.0° at θK = 30°, 60.0° at θK = 60°).
- **Cell structure:** per cell ⟨(1,0),(0,1)⟩ (unit square, det 1,
  area 1) four corner triangles (seed 0), two pentagonal petals
  (seed 1), one 10-gon star core (seed 2) — 7 cells, 3 seed orbits
  {0: 4 triangles, 1: two pentagons, 2: one 10-gon core}.
- **Rust:** `hankin_square_two_point()` in
  `hankin_square_two_point.rs`, registered after `hankin_3_12_12`.
  Honest deviations: (a) no 40-dps Python prototype for this
  substrate, so the template tile and the EXPECTED_* constants were
  machine-emitted from the Rust engine itself — the engine battery is
  a self-consistency pin, not an independent cross-check (documented
  in the module header); (b) this substrate is defined by
  `square::spec` (the Uniform family), not the Archimedean substrate
  family in `archimedean.rs`. 6 new tests (1 engine: face
  equivalence against the emitted arrays at 1e-9 + per-class
  ray/pair censuses + the θe/θK conjugacy pin; 5 registry:
  covers_region / rotated_scaled / deterministic / unit_structure
  (7 cells, seed layout, det = 1, Σ areas = det at 1e-9) /
  symmetry_metadata).
- **Symmetry:** cmm (2*22) verified position-aware — the 4-fold
  hypothesis (p4m) is falsified: 4-fold probes at the corner, edge
  midpoint, and cell-center orbits all fail, and the axis-parallel
  mirrors do not hold. The two diagonal mirror families (lines
  x − y = k and x + y = k, k ∈ ℤ) each pass on two instances; 2-fold
  points verified on-mirror at (0,0) and (0.5,0.5) (the family
  intersections) and off-mirror at (0.5,0) and (0,0.5) (edge
  midpoints). 10-element battery on radius-4 invariant disks,
  0 unexpected outcomes, 1e-6 quantization.
- **Census:** 90 → 91 tilings, 102 → 103 memberships (Islamic 13 →
  14), 632 → 638 tests.
- **Status:** landed (M99). Full bar green.


### 55. Hankin rosette-transform khatam (4.8.8, θK = 45°) ✅ (M99)

- **Motif:** first registry landing of roadmap §22. The Kaplan
  rosette transform (diss. §3.8, PROPOSED.md §22c) is a
  tiling-to-tiling operation — a Najm tiling becomes the
  corresponding Hankin tiling — and ships as the standalone module
  `rosette_transform.rs` (`hankin_ext`) that maps a substrate cell
  table (+lattice) to a transformed cell table without touching the
  M94 inference engine: regular n-gons (n ≥ 5, radius r) become an
  inner n-gon rotated π/n with radius r′ = r·cos(π/n)/(1+sin(π/n)) —
  algebraically identical to
  r′ = r(cos(π/n) − sin(π/n)tan(π(n−2)/4n)) — plus n trapezoid
  spokes, each exactly half the inner side length; irregular tiles
  (n ≤ 4) become perpendicular-bisector faces, their intersections
  clustered (Kaplan's cluster-averaging heuristic) when several
  bisector pairs coincide at one point.
- **Construction:** on the 4.8.8 substrate at θK = 45°, δ = 0 the
  octagon maps to inner octagon + 8 pentagons and each square
  (n = 4 < 5) to 4 half-squares of side 1/2 — the square's four
  bisectors all pass through its centre, only the 4 non-parallel of
  the 6 bisector pairs intersect, and all 4 intersections coincide,
  so the cluster heuristic fires (intersections = 4, clusters = 1).
  The transformed table has 93 tiles per ⟨(1+√2,0),(0,1+√2)⟩ cell —
  census 16 triangles, 36 quads, 32 pentagons, 8 hexagons, one
  16-gon (seed orbits: 8 octagon-derived groups of [4,4,4,5,5,5,5,6],
  8 inner-octagon quads + one 16-gon, 4 square-derived [3,3,3,3,4]
  groups) — and is edge-to-edge (0 interior unpaired edges, 0
  T-junctions at w = 4) with per-tile area closing to |det| = 3+2√2.
  θ = 45° chosen over 30° (`build_cells` incomplete: unpaired rays)
  and 60° (the pentagon rings collapse into a square star-web); 45°
  preserves the 32 pentagons and reads closest to Kaplan Fig 3.33(d).
  The M94 inference then runs on the transformed table unchanged
  (θE = 45°, δ = 0).
- **Verification:** 13 new tests — both r′ forms agree ≤ 1e-12 for
  n = 5…12 (identical in f64 at n = 5, 8, 12; anchors at r = 1:
  0.5095254494944288, 0.6681786379192989, 0.7673269879789604 for
  n = 5, 8, 12) with spoke = half inner side to machine precision;
  octagon → inner octagon + 8 pentagons; square → 4 half-squares
  with all 9 map points used; area census |det|; edge-to-edge at
  w = 4; fine-grid exactly-once (dual.rs house pattern);
  covers/rotated_scaled/deterministic at the house regions; per-cell
  EXPECTED_SEEDS/EXPECTED_LENS transcription machine-verified against
  the 17-digit dump; and the transformed cell table is p4m-exact to
  6.497e-16 (all 7 point-group elements about (A/2, A/2) with 9
  lattice translations; assert ≤ 1e-9).
- **Census:** 91 → 92 tilings, 103 → 104 memberships, Islamic 14 →
  15, tab bar `[11,11,15,17,12,15,5,8,6,4]`, suite 638 → 651 tests
  (landed on main after the two config-level M99 hankin entries; the
  fork's own step numbers were 89→90/101→102/626→639 on its base).
- **Status:** landed (M99) — transform module + first tiling; the
  11/13-pointed-star angle-mismatch instances ride on 22b/22e
  substrates, and 22d's θ(x) strips stay a rendering feature.


### 56. Najm template substrates — ([6,3]; 2e, 0, 3e; AC), ([4,4]; 3e, 0, 0; A), ([4,4]; 2e, 0, 3e; AC) and ([6,3]; 3v, 0, 3e; AC) ✅ (M99 + the strange-stars-812 and strange-stars-918 AC substrates)

- **Motif:** the two substrate tilings of the Najm construction
  (Kaplan diss. §3.6.1, Fig. 3.21 / Fig. 3.22 second row), produced by
  the first **template-tiling generator** (roadmap 22b) instead of
  hand-coded coordinates. The notation `([p,q]; m_A o_A, m_B o_B,
  m_C o_C; inflation)` places a p·m_A-gon at the p-fold vertex A, a
  2·m_B-gon at the right-angle vertex B and a q·m_C-gon at the q-fold
  vertex C of the [p,q] orbifold triangle, oriented so the designated
  ray (A→AB, B→BC, C→CA) meets the named feature (v/e; features recur
  every π/n and alternate type), sized by one of four inflation cases.
  Reflecting the triangle tiles the plane; the polygons' union leaves
  the bowtie/star hole tiles.
- **Generator (`najm.rs`, feature `najm`):** `NajmSpec` (notation) →
  `radii()` (f64): case 3 (diad pair) closed form
  x = |edge|/(g_u + g_v), g = 1/(2 sin(π/n)) (vertex extent) or
  1/(2 tan(π/n)) (edge-midpoint extent); case 4 (ABC) by bisection on
  r_A (the BC gap is monotone); cases 1/2 as a sequential step list
  (touch-along-shared-edge and reach-the-opposite-edge constraints,
  minimum wins). Validation: m_B = 1 forbidden, every nonzero polygon
  sized exactly once, triangle edges must carry features. All world
  coordinates in the entries are *derived* from the solved radii by
  trig — no pasted tables.
- **Deviation from the diss. text:** the extracted case-3 formula
  reads `T(l) = T(x)/sin(π/n)`, i.e. l = x/sin(π/n), which exceeds the
  polygon's own circumradius x/(2 sin(π/n)) — Fig. 3.21 could not
  close. Independent re-derivation (and 60-digit chord-coincidence
  verification, agreement < 1e-55): **l = x/(2 sin(π/n))** vertex-type,
  **x/(2 tan(π/n))** edge-type — the text is missing a factor ½. The
  apothem reading of edge extents in cases 1/2 (l = r cos(π/n)) is
  likewise documented there.
- **`najm-63-2e-0-3e-ac` (p6m, hexagonal):** dodecagons at the 6-fold
  points of Λ = ⟨(√3,0),(√3/2,3/2)⟩ (phase 15°, chord midpoints at
  30k), enneagons at both C-orbits with **different absolute
  orientations** (phases 190° at C0 = (√3/2,½) and 250° at
  C1 = (√3,1) — the orientation rule applies per triangle copy; the
  rot180 about the 2-fold point B0 = (√3/2,0) maps one class onto the
  other translated by −a2, 190° + 180° ≡ 250° mod 40°), concave
  equilateral bowties (angles {70×4, 220×2}) at the three 2-fold
  points per cell. Case-3 AC with |AC| = 1:
  x = 2/(cot 15° + cot 20°) = 0.30866…, r_A = x/(2 sin 15°) =
  0.59629392…, r_C = x/(2 sin 20°) = 0.45123723… (cot 20° is cubic —
  this entry is floating-point, solved to < 1e-55 at 60 working
  digits). 1 doz + 2 enne + 3 bowties per cell; area census
  3r_A² + 9r_C² sin 40° + 3A_bowtie = 3√3/2 = |det| exact; vertex
  figures 150.140.70 ×12 and 140.220 ×6.
- **`najm-44-3e-0-0-a` (p4m, square):** dodecagons r_A = 1/cos 15° =
  √6−√2 (case-2 inflation on the [4,4] triangle, leg-scaled to |AB| =
  1) centered on 2Z²; the ±15° vertices land exactly on the odd grid
  lines, so horizontal/vertical neighbors share full chords through
  the 2-fold points. The interstice at (1,1) is a concave equilateral
  4-pointed star: tips on the axes at radius √3−1 (60°), reflex
  notches at the diagonal dodecagon vertices, offset 2−√3 (210°);
  side 4−2√3 = the dodecagon side. Exact in Q(√2,√3); areas 24−12√3
  + 12√3−20 = 4 = |det| exactly; vertex figures 60.150.150 ×4 and
  150.210 ×4.
- **`najm-44-2e-0-3e-ac` (p4m, square):** the {8,12} strange-star row
  of Fig. 3.22 — case-3 AC on |AC| = 1 with m_A = 2e (octagons on the
  4-fold points) and m_C = 3e (dodecagons on the half-lattice points),
  m_B = 0: x = 2/(cot 22.5° + cot 15°) = 2/(3+√2+√3) =
  (5√2+4√3−6−3√6)/2 = 0.32540090689572506176…; r_A = x/√(2−√2) =
  0.42515677368714029257… (not in Q(√2,√3) — rides f64, pinned by
  1e-14 identities), r_C = x(√6+√2)/2 = 0.62862627973693081763…
  (Q(√2,√3,√6)-exact). The m_B = 0 hole is a hand-pinned concave
  equilateral hexagon (all six edges x; interior angles 75°×4 +
  210°×2; |area| = 0.15161268642060287793…): the 4-pointed-star first
  candidate was refuted (SPIKE-812 §7). Dodecagon phase 240° (a single
  phase — translation preserves orientation), octagon phase 22.5°.
  1 octagon + 1 dodecagon + 2 fillers per cell; 2√2·r_A² + 3·r_C² +
  2·A_hex = 2 = |det| (closed at 7.8e-62); vertex figures 135.75.150
  ×8 (degree 3) + 210.150 ×4 (degree 2). p4m witnesses: rot90
  multiset invariance of the 4-cell table about the origin up to a
  lattice translation, and about the dodecagon centre C = (√2/2,
  √2/2) — vertex-for-vertex on the octagons and the two hexagon
  fillers; the six hexagon closure identities (every hexagon vertex
  coincides with a surrounding octagon/dodecagon vertex) hold against
  the emitted table geometry at < 1e-14 (Rust battery `najm_44ac_*`,
  six tests).
- **`najm-63-3v-0-3e-ac` (p6m, hexagonal):** the {9,18} strange-star
  row of Fig. 3.21 — case-3 AC on |AC| = 1 with m_A = 3v (18-gons on
  the 6-fold points, Case B: vertex on the AB ray) and m_C = 3e
  (enneagons on the 3-fold points), m_B = 0: x = 2/(cot 10° + cot
  20°) = 4 sin 10° sin 20° = 0.23756469845553882520…; r_A = 2 sin
  20° = 0.68404028665133746608… (degree 6 — not in K9, rides f64,
  pinned by 1e-14 identities), r_C = 2 sin 10° = b₉² − 2 (b₉ = 2
  cos(2π/9), K9-exact) = 0.34729635533386069770…. The m_B = 0 hole
  is a hand-pinned concave equilateral octagon (all eight edges x;
  interior angles 60°×4 + 200°×2 + 220°×2; |area| =
  0.15333130841782217114…): the naive 680° hexagon first candidate
  was refuted (SPIKE-918 §4). One 18-gon + 2 enneagons + 3 octagon
  fillers per cell; 36 sin³20° + 2·18 sin²10° sin40° + 3·A_oct =
  3√3/2 = |det| (closed at 0.0); vertex figures 160.140.60 ×12
  (degree 3) + 160.200 ×6 (degree 2) + 140.220 ×6 (degree 2). p6m
  witnesses: rot60 about the origin, rot120 about a C0 enneagon
  centre, and rot180 about the bm octagon centre — multiset
  invariance of the 6-cell table up to a lattice translation (the
  (a2−a1)/2 octagon maps to itself + 2a1 − a2, so the ±2 window is
  load-bearing); the eight octagon closure identities (every octagon
  vertex coincides with a surrounding 18-gon/enneagon vertex) hold
  against the emitted table geometry at < 1e-14 (Rust battery
  `najm_63_3v_*`, seven tests).
- **Verification (spikes `t22b_spike.py` mpmath-60 + sympy,
  SPIKE-812 and SPIKE-918; Rust `najm_tests`, 24 tests):** all four
  substrates verified edge-to-edge (588/588 and 192/192 torus edge
  pairings for the two M99 entries; SPIKE-812's 196-tile patch with 0
  triple-shared edges and 40000-point exact coverage for the AC (4,4)
  substrate; SPIKE-918's 9×9 patch with all 412 interior edges
  exactly 2-way and 20000-point exact coverage for the AC (6,3)
  substrate), exactly-once coverage on 130²/140² grids, area
  censuses closed exactly (sympy; the AC (4,4) substrate at 7.8e-62 in
  f64, the AC (6,3) substrate at 0.0), shared-chord identities
  < 1e-55, bowtie/star/hexagon/octagon equilateral + angle multisets
  (the AC (6,3) octagon: all eight edges = x at 1e-14, D2-symmetric
  about its three centres), rot180 orientation witness, solver
  fidelity against two extra dissertation examples ([6,3];4e,3v,3e ABC
  and [4,4];3e,2e,3v;A=0.6 sequential). Rust tests: covers/rotated/
  deterministic per entry, radii vs emitted f64 constants (1e-14),
  regularity/equilateral/angle checks, area census vs |det|,
  primitive-lattice witness (dodecagon centers = exactly the declared
  lattice over a generated patch), the AC (4,4) substrate's 60-digit
  closure identities and p4m rot90 witnesses, and the AC (6,3)
  substrate's 60-digit closure identities with p6m witnesses (rot60 at
  the origin, rot120 at an enneagon centre, rot180 at an octagon
  centre). M76 symmetry-legality test passes both bases
  (p6m/Hexagonal via the 60° equal pair, p4m/Square via the
  orthonormal pair).
- **Status:** landed (M99). 89 → 91 tilings, 101 → 103 memberships,
  Islamic 12 → 14, 626 → 637 tests. The generator covers Euclidean
  [4,4]/[6,3] instances; hole decomposition is per-entry (22a/22c
  consume substrates), spherical/hyperbolic instances belong to 22f.


### 57. Hankin sixfold hexagram (3.6.3.6) ✅ (M100)

- **Motif:** the sixth configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the first on the
  trihexagonal 3.6.3.6 substrate (unit flat-top hexagons plus two
  equilateral triangles per cell, lattice ⟨(2,0),(1,√3)⟩, det 2√3).
  Single-point contacts (δ = 0), contact angle θK = 60° (θe = 30°):
  rays from each hexagon edge midpoint lean in at 60° to the edge,
  greedy min-cost pairing (Kaplan §3.4), planar arrangement against
  the tile boundary.
- **Angle choice (θK ∈ {30°, 45°, 60°, 67.5°, 90°} probed):** the
  hexagon tile pairs completely at every probed angle (12 rays, 6
  pairs); the two equilateral triangle tiles pair with nothing (6
  rays, 0 pairs — their contact rays never cross for θK < 90°), so
  their motif stays the original single-face triangle. Measured
  minimum interior angle of the hexagon's central core face: θK =
  30° → 120.0° (a plain hexagon core — no star); θK = 45° → 90.0°
  (truncated-hexagon 12-gon — no star); **θK = 60° → 60.0° (the
  classical regular {6/2} hexagram: a 12-gon core with 60° tips and
  240° notches, vertices alternating on circles of radius 1/2 and
  √3/2, numerically verified)**; θK = 67.5° → 45.0° (a sharper star
  variant — probed, not registered); θK = 90° is degenerate (the
  star core collapses; the hexagon splits into 6 quadrilaterals
  plus a central equilateral triangle — rejected). 60° is chosen:
  the largest minimum interior angle among the star candidates (no
  razor-thin slivers) and the regular hexagram. Per the §22a star
  heuristic (s = 2 when n > 6 and θ > 2π/n), n = 6 is not a
  formal star-trigger polygon: the hexagon star first appears at the
  critical angle 60° = 2π/6, whose regular {6/2} endpoint is this
  configuration.
- **Cell structure:** 9 faces per lattice cell — 6 lozenge rhombi
  plus the 12-gon hexagram core from the hexagon class (7 faces,
  seed 0), one unpaired triangle face each from classes 1 and 2.
  Per-class face / ray / pair censuses {7,1,1} / {12,6,6} /
  {6,0,0}; per-class completeness {true,false,false} — the
  whole-cell report is therefore not "complete" and the engine test
  asserts per-class completeness instead.
- **Rust:** `hankin_3_6_3_6()` in `hankin_3_6_3_6.rs`, registered
  after `hankin_square_two_point`. Honest deviation: no 40-dps
  Python prototype for this substrate — the template tiles and the
  EXPECTED_* constants were machine-emitted from the Rust engine
  itself, so the engine battery is a self-consistency pin, not an
  independent cross-check (documented in the module header).
  Distinct from `pic-3-6-3-6`: same 3.6.3.6 substrate, different
  construction (greedy inference vs. the δ = 60° reflection-chord
  strapwork rule) and a different partition. 6 new tests (1 engine
  self-consistency: face equivalence against the emitted arrays at
  1e-9 + per-class ray/pair censuses + the θe/θK conjugacy pin; 5
  registry: covers_region / rotated_scaled / deterministic /
  unit_structure (9 cells, seed layout {0×6, 1, 2×2}, det = 2√3,
  Σ areas = det at 1e-9) / symmetry_metadata).
- **Symmetry:** p6m verified position-aware — the ±5-lattice window
  (1089 faces) with the radius-8 interior disk (517 faces) is
  invariant under all 12 D6 elements (rot k·60° + M_0 mirrors), 0
  key mismatches at 1e-6 quantization. (The ±4 window with R = 6 or
  8 shows 1–2 mirror mismatches — a boundary artifact; ±4 with
  R ∈ {4,5} is clean, 127/199 faces.)
- **Census:** 91 → 92 tilings, 103 → 104 memberships (Islamic 14 →
  15), 638 → 644 tests.
- **Status:** landed (M100). Full bar green.


### 58. Hankin sixfold rhombitrihex motif (3.4.6.4) ✅ (M100)

- **Motif:** the seventh configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the first on the
  rhombitrihexagonal 3.4.6.4 substrate (unit pointy-top hexagons
  plus 3 unit squares and 2 equilateral triangles per lattice cell
  ⟨(1.5+√3/2, √3/2+1/2),(0,1+√3)⟩, det 4√3/2+3 exact in Q(√3)).
  Single-point contacts (δ = 0), contact angle θK = 60° (θe =
  30°): rays from each edge midpoint lean in at 60° to the edge,
  greedy min-cost pairing (Kaplan §3.4), planar arrangement against
  the tile boundary.
- **Angle choice (θK ∈ {30°, 45°, 60°, 67.5°, 90°} probed):** the
  hexagon tile pairs completely at every probed angle (12 rays, 6
  pairs); the three square tiles pair with nothing for θK ∈
  {30°, 45°, 60°, 67.5°} (8 rays, 0 pairs — at 45° the
  adjacent-edge rays are exactly parallel or meet exactly at an
  edge midpoint, and the engine rejects zero-length crossings; at
  90° they pair head-on into 2 pairs / 2 faces), so their motif
  stays the original square. The two equilateral triangle tiles:
  at θK = 30°/45°/67.5° they carry a proper three-pointed star
  (6 rays, 3 pairs, 4 quadrilateral faces) — but the two
  instances break congruence (the greedy tie-break gives the two
  orientations different motifs, one a 6-gon, the other 4-gons,
  which is not D6-compatible); at θK = 60° all three pairs sit
  exactly on the edge midpoints: the star collapses into the
  classical 4-subdivision (four side-1/2 equilateral triangles
  each — orientation-invariant, both instances congruent); at
  θK = 90° the triangle pairs head-on into 2 pairs / 2 faces and
  the hexagon's star core collapses (6 faces instead of 7).
  Measured minimum interior angle over all 18 cell faces: 30.0°
  at θK = 30° (the hexagon splits into six thin sliver triangles),
  45.0° at 45°, **60.0° at 60° (no slivers — the regular
  hexagram tips and the side-1/2 equilateral triangles)**, 45.0°
  at 67.5° (sharper hexagram, 45° tips), degenerate at 90° (no
  hexagon star; 13 faces). 60° is chosen: the most classical
  sixfold star on this substrate — a regular {6/2} hexagram per
  hexagon (12-gon core with 60° tips and 240° notches, vertices
  alternating on circles of radius 1/2 and √3/2, numerically
  verified) — and the largest minimum interior angle among the
  star candidates (60° at 60° vs 45° at 67.5°). It is also the
  only probed angle whose all-motif configuration is
  orientation-invariant (D6-compatible).
- **Cell structure:** 18 faces per lattice cell — 6 lozenge
  rhombi plus the 12-gon hexagram core from the hexagon (7 faces,
  seed 0 / seed 1), the three unpaired squares (seed 2), and 8
  side-1/2 equilateral triangles from the two triangle tiles (4
  each, seed 3). Per-instance face / ray / pair censuses
  [7,1,1,1,4,4] / [12,8,8,8,6,6] / [6,0,0,0,3,3]; per-instance
  completeness [true,false,false,false,true,true] — the whole-cell
  report is therefore not "complete" and the engine test asserts
  per-instance completeness instead.
- **Rust:** `hankin_3_4_6_4()` in `hankin_3_4_6_4.rs`, registered
  after `hankin_3_6_3_6`. Honest deviation: no 40-dps Python
  prototype for this substrate — the template tiles and the
  EXPECTED_* constants were machine-emitted from the Rust engine
  itself (the angle choice was likewise made on the Rust engine's
  own emitted cells), so the engine battery is a self-consistency
  pin, not an independent cross-check (documented in the module
  header). Distinct from `rhombitrihexagonal`: same 3.4.6.4
  substrate, different construction (greedy inference vs. the
  Archimedean tiling) and a different partition. 6 new tests (1
  engine self-consistency: face equivalence against the emitted
  arrays at 1e-9 + per-instance ray/pair censuses + the θe/θK
  conjugacy pin; 5 registry: covers_region / rotated_scaled /
  deterministic / unit_structure (18 cells, seed layout {0×6, 1,
  2×3, 3×8}, det = 4√3/2+3, Σ areas = det at 1e-9) /
  symmetry_metadata).
- **Symmetry:** p6m verified position-aware — the ±5-lattice
  window (2178 faces) with the radius-8 interior disk (553 faces,
  319 at R = 6) about a hexagon center is invariant under all 12
  D6 elements (rot k·60° + M_0 mirrors — the 90° + 60k mirror
  families of this tiling, since the squares sit on the 30°/150°/
  270° hexagon edges), 0 key mismatches at 1e-6 quantization.
- **Census:** 92 → 93 tilings, 104 → 105 memberships (Islamic 15 →
  16), 644 → 650 tests.
- **Status:** landed (M100). Full bar green.


### 63. Hankin elongated-triangular motif (3.3.3.4.4) ✅ (M107)

- **Motif:** the eighth configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the first on the
  elongated-triangular 3.3.3.4.4 substrate (alternating rows of
  unit equilateral triangles and unit squares, cmm; one lattice
  cell ⟨(1,0),(1/2,1+√3/2)⟩ = two triangles + one square, det
  1+√3/2 exact in Q(√3)). Single-point contacts (δ = 0), contact
  angle θK = 60° (θe = 30°): rays from each edge midpoint lean in
  at 60° to the edge, greedy min-cost pairing (Kaplan §3.4), planar
  arrangement against the tile boundary. The down-triangle instance
  runs CCW in the engine's table: the archimedean module stores it
  CW, and a CW tile emits outward-pointing rays that pair with
  nothing at every probed angle (1 face, 0 pairs), so the all-CCW
  in-cell table is the one that produces a paired motif.
- **Angle choice (θK ∈ {30°, 45°, 60°, 67.5°, 90°} probed, on the
  all-CCW in-cell table):** the two triangle tiles pair completely
  at 30°–67.5° (6 rays, 3 pairs, 4 faces — measured minimum
  interior angle 30.0° / 45.0° / 60.0° / 45.0°; at 90° the 3
  spokes meet at the incenter and the pairing degenerates to
  2 pairs / 2 faces, incomplete). The square pairs completely at
  30°–67.5° (8 rays, 4 pairs, 5 faces — four corner quadrilaterals
  + central octagon); at 90° the star collapses to 4 faces. The
  CW square and CW down-triangle never pair (outward rays, 0 pairs
  at every probed angle — documented reject). 60° is chosen: the
  largest minimum interior angle among the complete candidates
  (60° — both triangles sit in the classical side-1/2
  4-subdivision limit, orientation-invariant, both instances
  congruent).
- **Cell structure:** 13 faces per lattice cell — 8 side-1/2
  equilateral triangles (area √3/16 each, seed 0 — both
  subdivision orbits share the (3-gon, √3/16) seed signature), 4
  square corner quadrilaterals (area (3−√3)/8 each, seed 1), 1
  central octagon (area (√3−1)/2, seed 2); Σ = 1+√3/2 = |det|
  exact. Per-instance face/ray/pair censuses [4,4,5] / [6,6,8] /
  [3,3,4]; all three instances pair completely, so the whole-cell
  report is "complete". All face vertices lie in Z[1/24] +
  Z[1/48]·(√3/2) (a/24 + b√3/96, (a,b) ∈ ℤ² unique), verified
  exactly on a ±9-lattice window of 4693 faces.
- **Rust:** `hankin_3_3_3_4_4()` in `hankin_3_3_3_4_4.rs`,
  registered after `hankin_3_4_6_4`. Honest deviation: no 40-dps
  Python prototype for this substrate — the template tiles and the
  EXPECTED_* constants were machine-emitted from the Rust engine
  itself (the angle choice and the θK survey were made on a faithful
  f64 port of the engine plus an exact Q(√3) symmetry battery), so
  the engine battery is a self-consistency pin, not an independent
  cross-check (documented in the module header). Distinct from
  `elongated-triangular`: same 3.3.3.4.4 substrate, different
  construction (greedy inference vs. the Archimedean tiling) and a
  different partition. 6 new tests (1 engine self-consistency: face
  equivalence against the emitted arrays at 1e-9 + per-instance
  ray/pair censuses + the θe/θK conjugacy pin; 5 registry:
  covers_region / rotated_scaled / deterministic / unit_structure
  (13 cells, seed layout {0×8, 1×4, 1×2}, det = 1+√3/2, Σ areas =
  det at 1e-9) / symmetry_metadata (cmm, centered rectangular,
  Islamic)).
- **Symmetry:** cmm verified exactly (exact Q(√3) face-maps —
  faces re-canonicalized to CCW / minimum-vertex before keying,
  rigid images re-canonicalized the same way; the 551-face disk
  about the square center C = (1, H+1/2) with adaptive R² =
  24882743452934203698152347053/10²⁶ — two face centroids sit at
  exactly distance 5, so the probe radius is the strict midpoint of
  the nearest in/out squared distances): all 20 cmm elements
  0-mismatch on the face multiset — translations ⟨a1 = (1,0),
  a2 = (1/2,1+H)⟩; two-fold orbits {C+L} ∪ {C+a1+L} ∪
  {(1/2,H+1/2)+L} (on the mirror lines) ∪ {(±1/4,H/2)+L} ∪
  {(1/4,H/2+1+H)} (on the glides); mirrors x = k/2 (all k) and
  y = −1/2+k(1+H); glides y = H/2+k(1+H) of shift a1/2. Negative
  controls fail: rot90 about C (exact), rot30/rot60 about the
  triangle centroids, the off-orbit mirror y = H/2, the off-orbit
  glides. The substrate's own cmm group survives the hankin
  partition.
- **Census:** 100 → 101 tilings, 112 → 113 memberships (Islamic 19
  → 20), 690 → 696 tests.
- **Status:** landed (M107, fork-local numbering — renumbered at
  integration). 101 tilings, 113 memberships, 696 tests. Full bar
  green: cargo check + clippy (both target sets) zero warnings,
  cargo test --workspace --all-features 696/696.

### 66. Hankin snub-square motif (3.3.4.3.4) ✅ (M111)

> Numbering note: numbered §66 on the fork (M111, fork-local
> numbering — provisional); renumbered at integration by landing
> order (as §63 was the fork's provisional §65 and §64 the fork's
> provisional §62).

- **Motif:** the ninth configuration of the M94 inference engine
  (`hankin::build_cells`, feature `hankin_ext`) — the first on the
  snub-square 3.3.4.3.4 substrate (the snub of the square tiling: 4
  unit squares in two orientation classes + 8 unit triangles per
  cell, p4g; one lattice cell ⟨(1+√3,0),(0,1+√3)⟩, det (1+√3)² =
  4+2√3 exact in Q(√3)). Single-point contacts (δ = 0), contact
  angle θK = 60° (θe = 30°): rays from each edge midpoint lean in
  at 60° to the edge, greedy min-cost pairing (Kaplan §3.4), planar
  arrangement against the tile boundary. All twelve instances are
  stored CCW in their in-cell positions in the archimedean module;
  the CW pitfall probed in the M107/M111 survey still holds — a
  reversed instance emits rays that point out of the tile interior
  and pair with nothing at every probed angle (1 face, 0 pairs),
  so the all-CCW in-cell table is the one that produces a paired
  motif.
- **Angle choice (θK ∈ {30°, 45°, 60°, 67.5°, 90°} probed, on the
  all-CCW in-cell table):** the four square tiles pair completely
  at 30°–67.5° (8 rays, 4 pairs, 5 faces — measured minimum
  interior angle 30.0° / 45.0° / 60.0° / 45.0°; at 90° the square
  star collapses to 4 faces). The eight triangle tiles pair
  completely at 30°–67.5° (6 rays, 3 pairs, 4 faces — minimum
  30.0° / 45.0° / 60.0° / 45.0°; at 90° the 3 spokes meet at the
  incenter and the pairing degenerates to 2 pairs / 2 faces,
  incomplete). All twelve CW rows never pair (outward rays, 0
  pairs at every probed angle — documented reject). 60° is
  chosen: the largest minimum interior angle among the complete
  candidates (60° — each square in its 5-face motif, each
  triangle in the classical side-1/2 4-subdivision limit).
- **Cell structure:** 52 faces per lattice cell = 4 square tiles ×
  5 faces (four corner quadrilaterals + a central octagon) + 8
  triangle tiles × 4 faces (side-1/2 4-subdivision): 16 square
  corner quadrilaterals (area (3−√3)/8 each, seed 0), 4 central
  octagons (area (√3−1)/2 each, seed 1), 32 side-1/2 equilateral
  triangles (area √3/16 each, seed 2); Σ = 4+2√3 = |det| exact.
  Per-instance face/ray/pair censuses [5,5,5,5,4,4,4,4,4,4,4,4] /
  [8,8,8,8,6,6,6,6,6,6,6,6] / [4,4,4,4,3,3,3,3,3,3,3,3]; all
  twelve instances pair completely. All face vertices lie in
  (ℤ+ℤ√3)/4, verified exactly in the full motif field Q(√2,√3):
  the √2 and √6 coefficients are identically zero (maximum
  coefficient denominator 4) — √2 enters only as the direction of
  the 45° motif/glide rays, no face coordinate carries it.
- **Rust:** `hankin_3_3_4_3_4()` in `hankin_3_3_4_3_4.rs`,
  registered after `hankin_3_3_3_4_4`. Honest deviation: no 40-dps
  Python prototype for this substrate — the expected-face
  constants were machine-emitted by a faithful f64 port of the Rust
  engine (the M111 spike) and cross-audited exactly in the
  Q(√2,√3) coefficient ring, so the engine battery is a
  self-consistency pin, not an independent cross-check (documented
  in the module header). Distinct from `snub-square`: same 3.3.4.3.4
  substrate, different construction (greedy inference vs. the
  Archimedean tiling) and a different partition. 6 new tests (1
  engine self-consistency: face equivalence against the emitted
  arrays at 1e-9 + per-instance face/ray/pair censuses + the
  θe/θK conjugacy pin; 5 registry: covers_region / rotated_scaled
  / deterministic / unit_structure (52 cells, seed layout
  {0×16, 1×4, 2×32}, det = 4+2√3, Σ areas = det at 1e-9) /
  symmetry_metadata (p4g, square, Islamic)).
- **Symmetry:** p4g verified exactly (exact Q(√2,√3) face-maps —
  faces re-canonicalized to CCW / minimum-vertex before keying,
  rigid images re-canonicalized the same way; on the 121-cell
  window of 6292 faces, all distinct, each candidate censused
  0-mismatch on its interior square S(c, 2L)): translations (L,0)
  / (0,L) with L = 1+√3 and the centered (L/2, ±L/2) — 788 faces
  each, 0 mismatch; (L/2, 0) / (0, L/2) fail 788/788 — so the
  face-set translation lattice is the CENTERED lattice
  Λ′ = ⟨(L/2,L/2),(L/2,−L/2)⟩, not L² (conventional p4g cell
  side L/√2). Four-fold centers (769 faces each, two Λ′ orbits of
  two points mod L²): {(L/4, L/4+1/2), (L/4, 3L/4+1/2),
  (3L/4, L/4+1/2), (3L/4, 3L/4+1/2)} ≈ {(0.683, 1.183),
  (0.683, 2.549), (2.049, 1.183), (2.049, 2.549)}. Two-fold
  centers (800 faces each, two Λ′ orbits of two points mod L²):
  the four 4-fold points ∪ {(0, 1/2), (0, (L+1)/2), (L/2, 1/2),
  (L/2, (L+1)/2)} ≈ {(0, 0.5), (0, 1.866), (1.366, 0.5),
  (1.366, 1.866)}. Glides, measured off the L/8 grid the window
  sweep cannot reach: 45° lines y−x ≡ L/4+1/2, 3L/4+1/2 (mod L)
  of shift ±(L/4, L/4), and 135° lines y+x ≡ L/4+1/2, 3L/4+1/2
  (mod L) of shift ±(L/4, −L/4) (785 faces each, 0 mismatch).
  The full-disk census about (5L/4, 5L/4) (2615 faces, adaptive
  exact R² = 377/6 + 98√3/3 ≈ 119.413660 — the strict midpoint of
  the nearest in/out squared centroid distances) confirms the
  orbit structure. Negative controls fail: no mirror line in
  either family (all 18 t = 0 controls, 772–800 faces tested),
  the half-period shifts ±(L/2, ±L/2) on the off-grid lines (their
  squares are the passing centered-lattice translations), rot45
  about a 4-fold center, and the off-orbit L/8 mirrors and glides
  — p4g (glides, no mirrors), consistent with the substrate
  group; the substrate's own p4g survives the hankin partition.
- **Census:** 109 → 110 tilings, 121 → 122 memberships (Islamic 20
  → 21), 729 → 735 tests (fork-local numbers; renumbered at
  integration).
- **Status:** landed on the hankin-snub fork (M111, fork-local
  numbering — renumbered at integration). 110 tilings, 122
  memberships, 735 tests. Full bar green: cargo check + clippy
  (both target sets) zero warnings, cargo test --workspace
  --all-features 735/735.

### 67. Kaplan §3.5 design-element motif library ✅ (M163)

What landed:

- `families/islamic/hankin_motifs.rs` — three §3.5 design elements generated
  per substrate tile plus the per-tile motif-assignment entry point.
  - `Motif::Star` (n, s, θ): one arm per edge contact leaving at angle θ,
    replicated under d_n both chiralities, each arm path cut at its crossings,
    first s subpaths kept.
  - `Motif::Rosette` (n, s, θ, h, φ): arms bend at a knee G on the leg-1 line
    at signed height h·(1−sin(π/n))·|A−M| above the contact radius and leave
    along a ray turned φ from the inward radius; at the ideal angle θ = π/n,
    h = 1, φ = 0 this is Lee's rosette (knee identities pinned to 1e-13,
    Python mpmath 40-dps reference 1.7e-16).
  - `Motif::ExtendedStar` / `ExtendedRosette`: the §3.5.4 extension operator.
    The designer fixes the realized OUTER contact angle θ ∈ (π/n, π/2); the
    child element is the standalone motif at θ′ = θ − π/n, circumradius
    r′ = r·F, F = cos θ/cos(π/n − θ), rotated π/n. Identity
    −F·cos θ + cos(θ − π/n) = 0 makes every child arm line pass exactly
    through a parent edge midpoint (landing radius r·cos(π/n)) — the segment
    child-contact → parent-midpoint is the extension spur. **Erratum**: the
    dissertation prints the child angle as θ/2; that coincides with θ − π/n
    only at θ = 2π/n (battery pins the corrected reading across n = 5..12 ×
    3 angles × star/rosette: F-identity 0.0, landing/angle offsets ≤ 9e-16).
  - Merged figure: the spur is collinear with the child leg-1 line, so the
    emitted figure is spurs ∪ post-knee child rays — emitting the leg segments
    too would hand `hankin::arrangement_faces` collinear overlaps (it panics).
    Extended stars emit spurs only for any s (the leg line IS the spur).
  - Motif circumradius is not free: r = tile circumradius (the §3.5 figures
    all share it). `Motif::None` keeps a tile plain (one face).
- Additive engine hooks in `hankin.rs` (non-breaking):
  `build_cells_with_segments(tiles, segs_per_tile)` (feeds pre-built motif
  figures through the same face-arrangement + seed-clustering tail, extracted
  as `assemble_cells`) and `tile_faces_with_segments`. `build_cells` delegates
  to the same tail; **regression proof**: the cell tables of all ten
  engine-built hankin tilings dumped via a temporary test are byte-identical
  before/after (`.scratch/kaplan22a/cells_before.txt` vs `cells_after.txt`,
  292 lines, zero diff).
- Three showcase instances (`hankin-4-8-8-motifs` p4m, `hankin-hex-motifs`
  pmm, `najm-63-motifs` p6m — catalog rows + per-tiling docs landed).
- **Census:** Islamic 26 → 29; built-ins 159 → 162; memberships 180 → 183.

Hard-won lessons:

- Collinear-overlap-free geometry is mandatory: for regular n-gons two star
  arms are collinear iff 40Δ + (σ₁−σ₂)θ ≡ 0 (mod 180) (θ in degrees); use the
  parity check plus a numerical overlap probe before shipping any (n, θ, s).
  This killed θ = 40° on the enneagon (nine 0.236-deep overlaps) and forced
  the 35° star ring.
- The landing test for extended motifs must be tile-centre-relative —
  origin-relative arithmetic silently passes for origin-centred tiles and
  fails on offset ones.
- Wallpaper verification via exact fold tests on the torus segment multiset
  (±2-cell window folded to the lattice, multiset compared before/after):
  a 2-colour motif assignment can drop the pattern group below the substrate's
  (hex: p6m → pmm under rosette↔star class swap by rot60).
- Expectation tables must be transcribed from the Rust build, not Python:
  trig-evaluation ulps (4.4e-16 vs exact-literal tiles) would poison a
  zero-tolerance pin (all tables here match Python to ≤ 4.5e-16 and ship the
  Rust values at 1e-9 tolerance).

### 68. Hexagram-and-hexagon-and-hexagon ({6/2}) ✅ (M42)

- **Motif:** PROPOSED.md #2 — the hexagram-and-hexagon-and-hexagon tiling (`hexagram`, `hexagram.rs`, feature `hexagram`; family islamic): the {6/2} six-pointed stars on the hexagonal lattice, one-parameter tip radius T ∈ [0.05, 1/2] (default 1/2 = the kissing hexagram-and-hexagon tiling).
- **Key facts:** the interstice is one 16-vertex polygon for T < 1/2 and splits into two regular hexagons H(C1), H(C2) (area √3/8 each, touching at the cell centre) at the kissing radius; per-cell area identity exact (√3·T² + √3/2 − √3·T² = √3/2); T = 1/3 (tips on the Voronoi ring) is the only critical value and does not change the 16-gon combinatorics; p6m group probe on the star layer (the interstice is its complement); kissing vertex figures 60.120.60.120 / 60.60.120.120; sweep covers gapped + critical + kissing radii (see CHANGELOG M42).

### 69. Wichmann 12-pointed star interlace panel (W85) ✅ (M52)

- **Motif:** the Wichmann data18/W85 panel (Alhambra, Mexuar patio; SPA 1914 / Wade, Lee's Kharraqan 1067–8, Bonner's Uljaytu, Topkapı scroll) as an exact-Q(√3) line-grid data table (`girih-w85`, `girih_w85.rs`, feature `girih_ext`; family islamic) — hexagonal lattice a1 = (283.92, 0), a2 = rot60(a1), strap width 9; six band families at 30°·k with a regular-vertex 12-pointed star at every lattice point; 42 tiles per cell (star 1, kite 12, pentagon 6, triangle 2, rectangle 3, sheared quad 6, reflex ink hexagon 12), all vertices on the (p + q√3)/50 grid.
- **Key fact:** Wichmann classifies the motif as *632 (p6m), but the drawn over/under interlace is **chiral** — the exact Q(√3) symmetry probe confirms rot60 at the stars + rot180 at the three lattice-edge midpoints + rot120 at (a1+a2)/3 hold while all six mirror axes and both 30° rotations fail, so the drawn face-to-face tiling is **p6** (the only proper overgroup of p6 is p6m, ruled out) (see CHANGELOG M52).

### 70. PIC fourfold khatam (4.8.8 substrate) ✅ (M53)

- **Motif:** the generative strapwork engine's first deliverable (`pic-4-8-8`, `pic_4_8_8.rs`, feature `hankin_ext`; family islamic) — Hankin polygons-in-contact at contact angle δ = 45° (median opening) on the truncated-square 4.8.8 substrate; the partner of §44 (Hankin motif-inference tilings, M94) — same substrate family, different construction (inference vs. the strapwork layer engine).
- **Key fact:** at δ = 45° every ray runs edge-midpoint to edge-midpoint, so the walls are exactly the opposite-midpoint chords — the {8/2} two-square octagram (Rub el Hizb) inside each octagon, the four midpoint chords inside each substrate square — head-to-head at shared midpoints (angle census {45°, 90°, 135°}, no T-junctions); 14 faces per square A·Z² cell (A = 1+√2) summing to 3+2√2 = |det| **exactly over Q(√2)**; group **p4m** (see CHANGELOG M53).

### 71. PIC sixfold khatam (3.6.3.6 substrate) ✅ (M54)

- **Motif:** the sixfold engine of the same strapwork generator (`pic-3-6-3-6`, `pic_3_6_3_6.rs`, feature `hankin_ext`; family islamic) — Hankin polygons-in-contact at contact angle **δ = 60°** on the trihexagonal 3.6.3.6 substrate, the hexagonal twin of §70 (M53); same engine family, cross-ref §44.
- **Key fact:** δ = 60° is *derived*, not chosen — the next midpoint's ray closes onto exactly depth √3/4 only at δ = 60° (δ = 30° spans four steps; δ = 90° drives rays along normals through vertices); the walls are therefore the {6/2} hexagram plus three midsegments per triangle — a trihexagonal tiling of edge ½ holding **12 faces in three seeds** per cell, Σ = 2√3 = |det Λ| exactly over Q(√3), every vertex on the (p+q√3)/4 grid; group **p6m** (see CHANGELOG M54).

### 72. PIC twelvefold khatam (3.12.12 substrate) ✅ (M56)

- **Motif:** the twelvefold engine of the same strapwork generator (`pic-3-12-12`, `pic_3_12_12.rs`, feature `hankin_ext`; family islamic) — Hankin polygons-in-contact at contact angle **δ = 60°** on the truncated-hexagonal 3.12.12 substrate, the third member of the PIC family after §70 (M53) and §71 (M54); cross-ref §44.
- **Key fact:** δ = 60° is the one contact angle that closes both dodecagon (15°/30°/45°/60°/75°/90°) and triangle (only 60°); the walls are the 12 chords Mᵢ → Mᵢ₊₄ per dodecagon — the {12/4} star, four overlaid equilateral triangles, the classic twelvefold rosette — plus the three midsegments per triangle; 18 walls per cell, face-to-face (882 walls of a 49-cell patch → V = 2266, E = 4410, F = 2146, χ = 2, 0 T-junctions); 45 faces in six seeds per cell, Σ = 6 + 7√3/2 = |det Λ| exactly over Q(√3); group **p6m** (see CHANGELOG M56).

### 73. Girih bowtie (72.72.216) ✅ (M131)

- **Motif:** the classical concave girih bowtie (papillon; unit edges on the 36° girih frame, interior angles 216°, 72°, 72° ×2) tessellating the plane alone — single-tile cmm CenteredRectangular lattice table (`girih-bowtie`, family islamic), interior vertex figure 72/72/216; det(t1,t2) = area(tile) ≈ 1.314328 exact over K = Q(2cos π/10).
- **Key fact:** 7×7-patch battery: shoelace area == det < 1e-15, interior edge occurrences shared exactly 2 (6-digit keys), vertex wedges closed-or-boundary, irrational-offset grid coverage (see CHANGELOG M131; the cluster completes M131–M134 with §74–§76 below).

### 74. Girih rhombus (72.72.108.108) ✅ (M132)

- **Motif:** the classical thin girih rhombus (72°/108°, unit edges on the 36° frame) tessellating the plane alone — single-tile cmm CenteredRectangular lattice table ⟨(1,0),(cos72°,sin72°)⟩ (`girih-rhombus`, family islamic), |det| = sin72° = tile area exact over K = Q(2cos π/10).
- **Key fact:** 7×7-patch battery: 84 interior / 28 boundary edge occurrences of 196 (shared exactly 2), wedges closed-or-boundary, coverage once per sample (see CHANGELOG M132; cf. §73 bowtie).

### 75. Girih decagon (10.6.10) ✅ (M133)

- **Motif:** the classical regular girih decagon cannot close a figure alone (144° reflex pairing needs 144+72+144 = 360) — cell = 1 DEC + 1 BOW on a cmm CenteredRectangular lattice ⟨(0,−(1+√5)·S72), (5/4+3√5/4, √5·S72)⟩ (`girih-decagon`, family islamic), det = 2a³−5a/2 ≈ 9.008536623 = DEC+BOW areas, exact over K = Q(2cos 18°); tile-level wallpaper probe → cmm.
- **Key fact:** 7×7-patch battery: 313 interior / 158 boundary of 784 edge occurrences, wedges closed-or-boundary, 1600 irrational-offset samples covered exactly once; assembly cross-check (exact-K): classic rosette DEC + 10 PENT — 0 overlaps, all 10 decagon vertices close at exactly 360° (144+108+108); DEC-cell DEC+BOW shares exactly 1 edge (see CHANGELOG M133; cf. §73 bowtie).

### 76. Girih pentagon (5.5.4.4) ✅ (M134)

- **Motif:** the classical regular girih pentagon leaves 36° gaps alone (108°×5) — cell = 2 PENT (paired on a shared edge) + 2 HEX (shesh-band hexagons) + 3 RHOMB on a cm CenteredRectangular lattice ⟨(−C36, −2·S72−S36), (2+√5, 0)⟩ (`girih-pentagon`, family islamic), det ≈ 10.547378392 = 2·PENT + 2·HEX + 3·RHOMB exact over K = Q(2cos 18°); exactly one mirror family (72°, pentagon-pair axis) with interleaved glides, no rotations → cm.
- **Key fact:** 7×7-patch battery: 765 interior / 136 boundary of 1666 edge occurrences, 1600 irrational-offset samples covered exactly once; cross-table congruence: rhombus-table tile ≅ PENT-cell rhombi, DEC-cell bowtie ≅ bowtie-table tile — the girih-primitive cluster (M131–M134, §73–§76) is now complete (see CHANGELOG M134).

### 77. Andritz bowtie-and-hexagon ✅ (M151)

- **Motif:** the Tilings Encyclopedia "Andritz bowtie and hexagon" entry (Feb 2016) — Andritz 2016 fivefold substitution, two unit-edge girih prototiles (bow-tie + elongated hexagon), inflation φ², substitution matrix [[2,3],[3,5]] with PF = φ⁴ (`andritz-bowtie-hexagon`, family islamic; Quasiperiodic category). First member of the §78–§80 Andritz family — cross-ref §78/§79/§80.
- **Key fact:** exact ℤ[ζ₅] σ-frame walk — the rule derived in an exact Python prototype against the decoded Bielefeld reference patch (646 tiles, 1383 ring-exact vertices), re-verified in Rust: ring-exact unit edges and areas, the exact 253-pose inner patch reproduced pose-for-pose, level growth 27 → 168 → 1160, every interior edge shared by exactly 2 tiles out to radius 8 (level 1) / 20 (level 2); edge-to-edge at every level (see CHANGELOG M151).

### 78. Andritz bowtie-and-hexagon 10gon-1 ✅ (M152)

- **Motif:** the decagon-bearing member of the bowtie-hexagon fivefold family (`andritz-bowtie-hexagon-10gon-1`, family islamic; Quasiperiodic category) — three unit-edge girih prototiles (bow-tie, elongated hexagon, regular decagon), inflation φ², substitution matrix [[2,3,0],[2,2,1],[5,0,6]] with PF = φ⁴; 2nd member after §77 (M151) — cross-ref §77/§79/§80.
- **Key fact:** exact ℤ[ζ₂₀] σ-frame walk — the rule derived from the girih edge graph of the decoded Bielefeld reference patch (edge-BFS over ℤ[ζ₂₀], 3280/3280 shared-edge label agreement), cross-checked by per-instance tuple equality (26/26 bow-tie rows, 10/10 hexagon rows, 16/16 decagon flowers, 22/22 identical taus); the frame rotates with the parent, decagon row is absolute (center + five edge-sharing petals); edge-to-edge at every level; walk sizes [14, 86, 604] (see CHANGELOG M152).

### 79. Andritz bowtie-and-hexagon 10gon-2 ✅ (M153)

- **Motif:** the third member of the bowtie-hexagon fivefold family (`andritz-bowtie-hexagon-10gon-2`, family islamic; Quasiperiodic category) — three unit-edge girih prototiles (bow-tie, elongated hexagon, regular decagon); σ-frame map z ↦ τ − λz with λ = 3 + 2φ, μ = −(3+2φ), τ = (−3,0,20,0,12,0,24,0); 3rd member after §77 (M151) and §78 (M152) — cross-ref §77/§78/§80.
- **Key fact:** exact ℤ[ζ₂₀] σ-frame walk with a FITTED per-slot orientation law; **structural finding (load-bearing): the clusters form a shared covering, not a disjoint inflation** — PF(M) = 43.151 ≠ λ² = 38.889, row areas exceed λ²·A by 7–17 %, 13 % of walk tiles double-claimed consistently; the module/tests therefore treat M as verified frame-claim tables (census rows pinned, growth 41.758 vs PF within 4 %) and MEAN_AREA from the empirical patch census; the walk reproduces the decoded Bielefeld reference patch pose-for-pose both directions, every edge used exactly twice (see CHANGELOG M153).

### 80. Andritz bowtie-and-hexagon 10gon-3 ✅ (M160)

- **Motif:** the fourth member of the bowtie-hexagon fivefold family (`andritz-bowtie-hexagon-10gon-3`, family islamic; Quasiperiodic category) — three unit-edge girih prototiles (bow-tie, elongated hexagon, regular decagon); σ-frame map z ↦ μz + τ with μ = φ⁴·e^{72°i}; last of the family after §77 (M151), §78 (M152) and §79 (M153) — cross-ref §77/§78/§79.
- **Key fact:** exact ℤ[ζ₂₀] σ-frame walk with frames Ψ_HEX = (8 − 8r) and Ψ_BOW = (4 − 8r) mod 20 from a 21-tile seed core; cluster census mined from the decoded 957-tile patch by unanimous union votes, hardened through the region-filter − configuration-kill fix chain (raw tables contained long-reach slots whose child claims escaped σ(parent)); shared covering again (42.7 % of walk tiles multi-claimed), so generation is by the verified walk — 957/957 reproduced with 0 overlaps, walk r ≤ 16/30 → 0 pairs; landed on the M149/M153-adjacent arc (see CHANGELOG M160).

### 81. Girih decagon patch ✅ (M161)

- **Motif:** the classic two-level girih figure of LS07, ROADMAP "Full girih decagon patch" (`girih-decagon-patch`, family islamic; Islamic category) — a finite patch data table assembling one large level-1 decagon plus its 10 edge-adjacent large bow-ties, each large tile replaced by its closed Darb-i Imam cluster read from `girih_qc`'s certified tables (real children + the edge-marker trio on every unique large-tile edge); 611 small tiles = 270 bobbin + 220 bow-tie + 121 decagon (431 cluster children + 60 unique C-edges × 3 trios), 0 duplicate keys (see CHANGELOG M161).
- **Key fact:** exact Q(2cos 18°) certification — 4150 directed edges (1810 interior pairs shared exactly 2, 530 boundary), 0 T-junctions, 1730 legal vertex fans, Euler χ = 2 (topological disk), exact 10-fold symmetry, patch total 1794.340677298660, coverage 33976 samples each exactly once; strapwork bands deliberately NOT shipped (the {10/3}-star weave exceeds the exact-partition contract). Not a LatticeTiling — no culling lines.

### 82. Dodecagon-hexagram medallion composition (honeycomb) ✅ (24d)

- **Motif:** composition-family instance 1 (`docs/briefs/composition-families.md`, REDUCED SCOPE per its Gate-2 clause): dodecagon medallions at the hexagon centers + hexagrams at the vertices of the honeycomb 6.6.6 net, the interstice read off the honeycomb circumcentric dual (`dodecagon-hexagram-honeycomb`, `dodecagon_hexagram_honeycomb.rs`; family islamic; `LatticeTiling` data table). The name is **descriptive, not literature-verified** — no canonical name for this exact composition was found.
- **Key facts:** geometry uniquely determined by contact identities (honeycomb R = 1; dodecagon circumradius = hexagram tip radius = 1/2): star tips land on the dodecagon vertices at the center–vertex midpoints and kiss tip-to-tip at the net-edge midpoints — which are also the dual-edge midpoints, so the dual (triangles at the net vertices) passes vertex-to-vertex through the partition, cutting no tile interior. 9 tiles/cell = 1 dodecagon + 2 hexagrams + 6 reflex interstice hexagons (area √3/6 − 1/8, 2 dodecagon + 4 star edges each, reflex 210° corner wrapping a dodecagon vertex on a dual line); Σ = 3√3/2 = |det(a1, a2)| exact over Q(√3), all vertices emitted as (p + r√3, q + s√3)/12 integer tuples (bit-identical shared vertices). Verification: Python ±3×±3 battery (441 tiles; 1628 interior edges shared exactly 2, 0 T-junctions; vertex figures 60.60.120.120 / 60.75.75.150 / 120.240 / 150.210; 5029-point irrational-offset grid 0 gaps/0 overlaps; p6m probes rot60 + mirror-x 31/31, rot30/rot90/mirror-15 1/31) re-pinned exactly in Rust via the medallion Zq engine (record identities vs `hexagram_62` tips_natural·rot30 and the `rosette_m56` dodecagon similarity invariant edge²/R² = 2 − √3; 36 interstice edges land once each on the 12 + 24 medallion edges mod lattice; cell closure Σ area2 = 3√3). The dual-net fill is the shipped reading; the hole-inference reading is deferred to 24b (its glue-site boundary: hexagon long diagonals along the dual lines). `families/kuniform/dual.rs` read-only.

### 83. Rosette-transformed trihexagonal (3.6.3.6) ✅ (fleet job rosette-transform-next)

- **Motif:** Kaplan §3.8 rosette map applied to the periodic trihexagonal 3.6.3.6 substrate (`rosette-transform-trihexagonal`, `rosette_transform_trihexagonal.rs`; family islamic; `LatticeTiling` data table) — the periodic sibling of the quasiperiodic Penrose P3 and Ammann–Beenker A5 rosette-transform cards (Fig. 3.42d residual family). Both Kaplan rules fire on this substrate (hexagon → rule 1, triangles → rule 2), so the method string carries no rule suffix. Experimental-primary from birth (M371 lane): unproven pending user evaluation.
- **Key facts:** the hexagon (n ≥ 5, CCW) takes rule 1 — regular geometry: inner hexagon rotated 30° at radius √3/3 + 6 pentagons whose Kaplan spokes have length s′/2 = √3/6 (7 faces, 0 intersections, no cluster); each triangle takes rule 2 — truncated perpendicular bisectors, and all 3 bisector-pair intersections concur at the centroid (one cluster; triangle 3→1), yielding 3 kites of area √3/12 each. 13 faces per ⟨(2,0),(1,√3)⟩ cell = 1 inner hexagon (√3/2) + 6 pentagons (√3/6) + 6 kites (√3/12), Σ = 2√3 = |det| exact over Q(√3); all vertices on the (p+q√3)/12 grid with q ≡ 0 (mirror symmetry about the y-axis through the hexagon centre); conformal — 0 T-junctions, parity {2:702, 1:96}, 378 interior vertices each exactly 2π, coverage 400/400, ±2-lattice patch 325 faces = 13/cell × 25 (premise battery: `.scratch/rosette-next/`); the full engine output is pinned as an exact integer /12-grid table (`EXPECTED_FACES`, machine-emitted) in the module tests.

### 84. Spaced-grid Hankin gap-grid family (16 Experimental-primary cards) ✅ (M436)

- **Motif:** outward-only Hankin ray construction on spaced regular base tiles (hexagon, octagon, dodecagon) on periodic centre lattices — the interstitial gap bands close into periodic complementary tilings (`hankin-hex-gap-grid*`, `hankin-dod-gap-grid*`, `hankin-oct-gap-grid*`, `hankin-hex-oriented-gap-grid*`, `hankin-oct-uniform-gap-grid`, `hankin-dodec-tri-uniform-gap-grid`, `hankin-dodec-sq-uniform-gap-grid`; family islamic; all `LatticeTiling` data tables, Experimental-primary from birth M436, unproven pending user evaluation).
- **Key facts:** additive outward-only entry `hankin::build_cells_outward_gap_grid` (`hankin_gap_grid_cards.rs` registers the 16 cards from the prototype modules `hankin_gap_grid{,_dodec,_oct,_oriented,_uniform}.rs`; shipped Hankin functions untouched). Universal member g = 0.5, θe = 45°, δ = 0 works for hex/oct/dodec-tri/dodec-sq (wallpapers p6m/p4m; area residual ≤ 2.29e-16); certified parameter families: hex 14/14, dodec 16/16 triangular/square, oct 8-orbit census closed at g ∈ {0.25, 0.5, 1.0}, oriented hex picks p6/p6m. Honest limits: finite-patch certification (k = 3/4, 64–81×81 sampling), not an infinite-plane proof; boundary θ picks boundary-defining (θ*−0.1°) and sliver-prone; δ > 0 largely unexplored; 12-decimal storage caps exact checks at ~5e-13; rows whose symmetry was not battery-measured in Rust declare the honest P1 placeholder. Evidence: `.scratch/hankin-gap-grid/`.

## Per-tiling documents

Each member's full specification — algorithm, exact geometry, verification, sources — lives in its own document under [docs/tilings/](../tilings/):

- [`star-cross`](../tilings/star-cross.md) — Star and Cross ({8/3})
- [`star-cross-8-2`](../tilings/star-cross-8-2.md) — Star and Cross ({8/2})
- [`hexagram`](../tilings/hexagram.md) — Hexagram and Hexagon ({6/2})
- [`girih-shesh-band`](../tilings/girih-shesh-band.md) — Girih Shesh-Band (6.6.6)
- [`girih-star-cross`](../tilings/girih-star-cross.md) — Girih Star-and-Cross (periodic)
- [`girih-w85`](../tilings/girih-w85.md) — Girih 12-pointed star interlace (W85)
- [`pic-4-8-8`](../tilings/pic-4-8-8.md) — Hankin PIC fourfold khatam
- [`pic-3-6-3-6`](../tilings/pic-3-6-3-6.md) — Hankin PIC sixfold khatam
- [`pic-3-12-12`](../tilings/pic-3-12-12.md) — Hankin PIC twelvefold khatam
- [`pic-4-8-8-90`](../tilings/pic-4-8-8-90.md) — Hankin PIC δ=90° spoke partition (4.8.8)
- [`pic-3-6-3-6-90`](../tilings/pic-3-6-3-6-90.md) — Hankin PIC δ=90° spoke partition (3.6.3.6)
- [`pic-square-45`](../tilings/pic-square-45.md) — Hankin PIC δ=45° midpoint-diagonal partition (4.4.4.4)
- [`hankin-4-8-8-rosette`](../tilings/hankin-4-8-8-rosette.md) — Hankin rosette khatam (4.8.8)
- [`hankin-4-6-12`](../tilings/hankin-4-6-12.md) — Hankin dodecagonal rosette (4.6.12)
- [`hankin-hex-two-point`](../tilings/hankin-hex-two-point.md) — Hankin two-point hex weave (6³)
- [`hankin-3-12-12`](../tilings/hankin-3-12-12.md) — Hankin twelvefold khatam (3.12.12)
- [`hankin-3-6-3-6`](../tilings/hankin-3-6-3-6.md) — Hankin sixfold hexagram (3.6.3.6)
- [`hankin-3-4-6-4`](../tilings/hankin-3-4-6-4.md) — Hankin sixfold rhombitrihex motif (3.4.6.4)
- [`hankin-square-two-point`](../tilings/hankin-square-two-point.md) — Hankin two-point square weave (4.4.4.4)
- [`hankin-4-8-8-rosette-transform`](../tilings/hankin-4-8-8-rosette-transform.md) — Hankin rosette-transform khatam (4.8.8)
- [`hankin-3-3-3-4-4`](../tilings/hankin-3-3-3-4-4.md) — Hankin elongated-triangular motif (3.3.3.4.4)
- [`hankin-3-3-4-3-4`](../tilings/hankin-3-3-4-3-4.md) — Hankin snub-square motif (3.3.4.3.4)
- [`hankin-4-8-8-motifs`](../tilings/hankin-4-8-8-motifs.md) — Hankin motif khatam (4.8.8)
- [`hankin-hex-motifs`](../tilings/hankin-hex-motifs.md) — Hankin motif hex weave (6³)
- [`ah-col-35-60`](../tilings/ah-col-35-60.md) — Hankin theta-field mid columns (6³, parametric θK pair, defaults 35°/60°)
- [`khatam-girih`](../tilings/khatam-girih.md) — Khatam Girih Decomposition (8-point)
- [`dodecagon-hexagram-honeycomb`](../tilings/dodecagon-hexagram-honeycomb.md) — Dodecagon-Hexagram Composition (Honeycomb)
- [`najm-63-2e-0-3e-ac`](../tilings/najm-63-2e-0-3e-ac.md) — Najm template (6,3)
- [`najm-63-motifs`](../tilings/najm-63-motifs.md) — Najm motif plate (6,3 rosette + stars)
- [`najm-44-3e-0-0-a`](../tilings/najm-44-3e-0-0-a.md) — Najm template (4,4)
- [`najm-44-2e-0-3e-ac`](../tilings/najm-44-2e-0-3e-ac.md) — Najm template (4,4) AC
- [`najm-63-3v-0-3e-ac`](../tilings/najm-63-3v-0-3e-ac.md) — Najm template (6,3) 3v AC
- [`girih-bowtie`](../tilings/girih-bowtie.md) — Girih Bowtie (72.72.216)
- [`girih-decagon`](../tilings/girih-decagon.md) — Girih Decagon (10.6.10)
- [`girih-pentagon`](../tilings/girih-pentagon.md) — Girih Pentagon (5.5.4.4)
- [`girih-rhombus`](../tilings/girih-rhombus.md) — Girih Rhombus (72.72.108.108)
- [`girih-quasiperiodic`](../tilings/girih-quasiperiodic.md) — Girih Star-and-Cross (quasiperiodic)
- [`andritz-bowtie-hexagon`](../tilings/andritz-bowtie-hexagon.md) — Andritz Bowtie-and-Hexagon (quasiperiodic)
- [`andritz-bowtie-hexagon-10gon-1`](../tilings/andritz-bowtie-hexagon-10gon-1.md) — Andritz 10gon-1 (quasiperiodic)
- [`andritz-bowtie-hexagon-10gon-2`](../tilings/andritz-bowtie-hexagon-10gon-2.md) — Andritz 10gon-2 (quasiperiodic)
- [`andritz-bowtie-hexagon-10gon-3`](../tilings/andritz-bowtie-hexagon-10gon-3.md) — Andritz 10gon-3 (quasiperiodic)
- [`rosette-transform-penrose`](../tilings/rosette-transform-penrose.md) — Rosette Transform (Penrose P3)
- [`rosette-transform-ammann-beenker`](../tilings/rosette-transform-ammann-beenker.md) — Rosette Transform (Ammann–Beenker)
- [`rosette-transform-trihexagonal`](../tilings/rosette-transform-trihexagonal.md) — Rosette Transform (Trihexagonal)
- [`ah-3col-45-60-67p5`](../tilings/ah-3col-45-60-67p5.md) — Hankin theta-field tricolor stars (6³, parametric θK triple, defaults 45°/60°/67.5°)
- [`ah-col-45-60`](../tilings/ah-col-45-60.md) — Hankin theta-field duotone columns (6³, parametric θK pair, defaults 45°/60°)
- [`ah-check-45-60`](../tilings/ah-check-45-60.md) — Hankin θ-field tricolor two-tone checkerboard (6³, parametric θK pair, defaults 45°/60°)
- [`ah-hsq-60-60`](../tilings/ah-hsq-60-60.md) — Hankin θ-field orthogonal hexagons + complementary squares (parametric θK pair, defaults 60°/60°)
- [`ah-oct-50-70`](../tilings/ah-oct-50-70.md) — Extended-ray Hankin θ-field on the octagon checkerboard (parametric θa/θb, defaults 50°/70°)
- [`ah-oct-k70`](../tilings/ah-oct-k70.md) — Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (parametric θK, default 70°)
- [`ah-oct-25`](../tilings/ah-oct-25.md) — Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°)
- [`ah-oct-col-50-70`](../tilings/ah-oct-col-50-70.md) — Extended-ray Hankin θ-field on the octagon columns (parametric θa/θb, defaults 50°/70°)
- [`ah-oct-sp-cb-50-70`](../tilings/ah-oct-sp-cb-50-70.md) — Extended-ray Hankin θ-field on the spaced octagon checkerboard (50/70)
- [`ah-oct-sp-tri-50-70-50p0001`](../tilings/ah-oct-sp-tri-50-70-50p0001.md) — Extended-ray Hankin θ-field on the spaced octagon tricolor kernel (50/70/50.0001)
- [`ah-dod-5`](../tilings/ah-dod-5.md) — Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 5°)
- [`ah-dod-b-5`](../tilings/ah-dod-b-5.md) — Interior-gated Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (5)
- [`ah-dod-25-45`](../tilings/ah-dod-25-45.md) — Parity two-class Hankin θ-field on the truncated-hexagonal dodecagon grid
- [`ah-dod-b-25-45`](../tilings/ah-dod-b-25-45.md) — Parity two-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid
- [`ah-dod-tri-25-45-65`](../tilings/ah-dod-tri-25-45-65.md) — Tricolor three-class Hankin θ-field on the truncated-hexagonal dodecagon grid
- [`ah-dod-b-tri-20-30-45`](../tilings/ah-dod-b-tri-20-30-45.md) — Tricolor three-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid
- [`ah-dod-45`](../tilings/ah-dod-45.md) — Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 45°)
- [`ah-dod-b-45`](../tilings/ah-dod-b-45.md) — Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (parametric θ, default 45°)
- [`ah-dec-72`](../tilings/ah-dec-72.md) — Extended-ray Hankin θ-field on the girih decagon grid (parametric θ, default 72°)
- [`ah-dec-20-72`](../tilings/ah-dec-20-72.md) — Extended-ray Hankin θ-field on the girih decagon checkerboard (parametric θa/θb, defaults 20°/72°)
- [`ah-dec-k75`](../tilings/ah-dec-k75.md) — Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (parametric θK, default 75°)
- [`girih-decagon-patch`](../tilings/girih-decagon-patch.md) — Girih Decagon Patch (Darb-i Imam, two-level)
- [`girih-isfahan-portal`](../tilings/girih-isfahan-portal.md) — Girih Isfahan Portal (LS07 Fig. S7B)
- [`zellij-star8-saft-patch`](../tilings/zellij-star8-saft-patch.md) — Zellij Star-8 and Saft Patch (finite)
- [`zellij-vcvc-filler-patch`](../tilings/zellij-vcvc-filler-patch.md) — Zellij VCVC Filler Patch (finite)
- [`hankin-hex-gap-grid`](../tilings/hankin-hex-gap-grid.md) — Spaced Hexagon Hankin Gap-Grid (g=1, θ=45°, δ=0.25 cross)
- [`hankin-hex-gap-grid-d0-g1`](../tilings/hankin-hex-gap-grid-d0-g1.md) — Spaced Hexagon Hankin Gap-Grid (g=1, δ=0, θ=57.526°)
- [`hankin-hex-gap-grid-g1p5-d0p45-cross`](../tilings/hankin-hex-gap-grid-g1p5-d0p45-cross.md) — Spaced Hexagon Hankin Gap-Grid (g=1.5, δ=0.45 cross, θ=56.970°)
- [`hankin-dod-gap-grid`](../tilings/hankin-dod-gap-grid.md) — Spaced Dodecagon Hankin Gap-Grid, Triangular (g=0.6, θ=45°, δ=0)
- [`hankin-dod-gap-grid-sq`](../tilings/hankin-dod-gap-grid-sq.md) — Spaced Dodecagon Hankin Gap-Grid, Square (g=0.6, θ=45°, δ=0)
- [`hankin-dod-gap-grid-tri-g1`](../tilings/hankin-dod-gap-grid-tri-g1.md) — Spaced Dodecagon Hankin Gap-Grid, Triangular (g=1, θ=51.638°, δ=0)
- [`hankin-dod-gap-grid-centred`](../tilings/hankin-dod-gap-grid-centred.md) — Spaced Dodecagon Hankin Gap-Grid, Centred-Square (θ=40°, δ=0)
- [`hankin-oct-gap-grid`](../tilings/hankin-oct-gap-grid.md) — Spaced Octagon Hankin Gap-Grid (g=0.25, θ=45°, δ=0)
- [`hankin-oct-gap-grid-g1`](../tilings/hankin-oct-gap-grid-g1.md) — Spaced Octagon Hankin Gap-Grid (g=1, θ=45°, δ=0)
- [`hankin-hex-oriented-gap-grid`](../tilings/hankin-hex-oriented-gap-grid.md) — Oriented Spaced Hexagon Hankin Gap-Grid (φ=20°, g=1, θ=61.2°)
- [`hankin-hex-oriented-gap-grid-phi25`](../tilings/hankin-hex-oriented-gap-grid-phi25.md) — Oriented Spaced Hexagon Hankin Gap-Grid (φ=25°, g=1, θ=60.3°)
- [`hankin-hex-oriented-gap-grid-phi30-cross`](../tilings/hankin-hex-oriented-gap-grid-phi30-cross.md) — Oriented Spaced Hexagon Hankin Gap-Grid (φ=30°, g=1, δ=0.25 cross)
- [`hankin-hex-uniform-gap-grid`](../tilings/hankin-hex-uniform-gap-grid.md) — Uniform Spaced Hexagon Hankin Gap-Grid (g=0.5, θ=45°, δ=0)
- [`hankin-oct-uniform-gap-grid`](../tilings/hankin-oct-uniform-gap-grid.md) — Uniform Spaced Octagon Hankin Gap-Grid (g=0.5, θ=45°, δ=0)
- [`hankin-dodec-tri-uniform-gap-grid`](../tilings/hankin-dodec-tri-uniform-gap-grid.md) — Uniform Spaced Dodecagon Hankin Gap-Grid, Triangular (g=0.5, θ=45°, δ=0)
- [`hankin-dodec-sq-uniform-gap-grid`](../tilings/hankin-dodec-sq-uniform-gap-grid.md) — Uniform Spaced Dodecagon Hankin Gap-Grid, Square (g=0.5, θ=45°, δ=0)

---

*Map: [docs/INDEX.md](../INDEX.md) · Changelog: [docs/history/CHANGELOG.md](../history/CHANGELOG.md) · Queue: [docs/ROADMAP.md](../ROADMAP.md)*
