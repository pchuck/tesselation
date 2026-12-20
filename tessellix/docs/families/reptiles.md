# Rep-tiles family

Rep-tile substitutions (the chair family, sphinx, P-pentomino), each implementing `Tiling` directly with an exact dissection verified by exhaustive enumeration (the right-isosceles-triangle card measures two exact covers and pins the canonical midpoint one).

Code: `crates/tess-tilings/src/families/reptiles/` — cargo feature `reptiles` (default-on).
Adding a tiling here touches only this family: `families/reptiles.rs`
(module decl, one `TILINGS` table row — the family's single registration
source — plus the classification arm and the family census count) and
the new module with its doc row below: `register` and the census ids
derive from the table (review X1; the family contributes nothing to
lattice culling). The registry-wide census pins (`census.rs` + `lib.rs`,
the UI/integration test totals, README/INDEX/TAXONOMY prose) are
orchestrator-owned — not part of this edit.
Work briefs: `docs/briefs/TEMPLATE.md`; fleet protocol: `tessellix/AGENTS.md`.

## Implemented (13 tilings)

### Rep-tiles (nonperiodic / limit-periodic)

| id | motif | notes |
|---|---|---|
| `chair` | Chair (L-tromino) | λ = 2 rep-4 substitution; the inflated chair's dissection is unique (exhaustive enumeration) so the rule is forced; non-edge-to-edge (T-junctions at every scale); limit-periodic; 4×3 seed blocks, one chair per orientation; octave-anchored like pinwheel |
| `armchair` | Armchair (L-tetromino rep-4) | the chair-family line's L-tetromino member (2×3 bbox, area 4): the scale-2 inflated armchair has a unique L-tetromino dissection (exhaustive exact-integer enumeration — one child of each of the four orientations, rule forced); non-edge-to-edge (the canonical side-2 parent carries a T-junction at (2,2); T-junction counts 32/144/656/2736 per generation); limit-periodic — the depth-g block's only translation period is (2^(g+1), 2^(g+1)), measured on the integer grid; 4×4 seed block, one armchair per orientation; octave-anchored like chair (M128) |
| `sphinx` | Sphinx (pentagonal hexiamond) | λ = 2 rep-4 substitution on the triangular lattice; of 12 hexiamonds only the 3×1 rhombus and the sphinx are rep-4, and the sphinx's dissection is unique (rule forced); 12 orientation classes (dissection mixes chiralities), doubly stochastic substitution matrix; non-edge-to-edge; 2×3 rhombus seed (exactly 2 sphinxes, unique); octave-anchored like chair |
| `p-pentomino` | P-pentomino (rep-4 reptile) | λ = 2 rep-4 substitution; exactly two dissections of the inflated 20-cell P (exhaustive enumeration, class multisets {0,1,4,6} and {3,4,4,5}), canonical {0,1,4,6} used; 8 chiral orientation classes, doubly stochastic substitution matrix (rows/columns sum to 4); non-edge-to-edge (5 T-junctions per parent); 5×8 seed block, one tile per class (62 such tilings of the rectangle); octave-anchored like chair (M47) |
| `pregnant-chair` | Pregnant chairs (large + small) | λ = √3 two-prototile substitution (Bielefeld substitution index entry, E. Amezcua): the √3-inflated large chair (area 9√3) is tiled by ONE large + SIX small chairs, and the √3-inflated small chair (area 3√3) is exactly one large chair (area conserved: 3√3·3 = 9√3); rule pinned (C1 = x-mirror of the published Bielefeld figure), non-edge-to-edge (11 T-junctions in the 14-tile depth-1 seed block); limit-periodic — the depth-g block period √3^g·(9, 0) × √3^g·(0, 2√3) grows without bound; 9×2√3 two-chair seed block (two large chairs) on the origin-anchored period lattice; chiral orientation census — m ∈ {0, 2, 6, 7} at every depth ≥ 1, the four other dihedral classes never occur; per-generation (L, S) leaf-count law (L, S) → (L + S, 6L): single seed 7 → 13 → 55 → 133 at depths 1/2/3/4; leaves are always unit scale, so depth changes the L/S mix, not tile size; octave-anchored like armchair (M128) |
| `tangram` | Tangram (classic five-piece dissection) | λ = √2 five-prototile substitution (two small triangles, medium triangle, large triangle, square, parallelogram — Bielefeld substitution index entry): S → {M}; M → {L}; L → {M, Q, P, S×2}; Q → {M, S×2}; P → {M, S×2} — area-conserving (u² areas S 1, M 2, L 4, Q 2, P 2); pinned seed det=2: two S triangles tile a √2×√2 square (second S 180°-rotated), origin-anchored √2^(g+1) block lattice, depth quantized to √2 octaves from the view extent so final tiles always land at natural unit scale; homochiral — P is pinned to the P+ (up-LEFT-slant) class, P− unreachable from the seed (every substitution row is rotation-only); non-edge-to-edge — T-junctions 0, 0, 0, 6, 10, 18 over generations 0–5; limit-periodic; exact ℤ[√2] u-pair arithmetic end to end, floats only at emission; 12 Rust tests (exact substitution census for all prototile×twist, exact T-junction census, growth count/area law, chirality, octave view-stability, unit-scale emission) plus the standard trio |
| `octiamond-reptile` | Octiamond reptile (trapezoidal 8-triomino) | λ = 3 rep-9 substitution on the triangular lattice (Bielefeld substitution index entry, "Folklore" — Info section EMPTY, no references; rule reconstructed from the rule image and pinned by a UNIQUE exhaustive partition of the 3×-inflated 72-cell seed trapezoid into 9 unit octiamonds, cross-confirmed per-component against the Bielefeld rule image, scores 0.911–0.991 vs runners-up ≤ 0.892; the blue-marked child is I+(2,2)); 1 prototile Q = trapezoid (0,0),(3,0),(2,√3),(1,√3) (8 unit triangles, area 2√3); supertile TRAP3Q (72 cells), PF = 9 = λ²; substitution matrix [9] → 9^n tiles per supertile; dissection mixes chirality (children: 4×I, R120, R180, R240, R300, M4 — all 12 orientation classes reachable from the seed; 12×12 class matrix, rows and columns sum to 9); non-edge-to-edge — T-junctions inherent (measured census, sphinx-validated machinery: 8 (edge, foreign corner) incidences in the rule's own depth-1 dissection; 18/226/2202/20286/183974 over seed generations 0–4); 12×6 parallelogram seed block = TRAP3Q ∪ R180 image (18 tiles, 144 cells), tiles the plane under ⟨(12,0),(0,6)⟩; L2 nesting verified under the λ-scaled framing (0 overlaps, 648/648, 81 distinct grandchildren, framing cross-validated on the sphinx rule); the Bielefeld patch's 1142 9-tiled trapezoid panels form 6 table types (frequencies 259/196/186/183/162/156, one per conjugacy orbit of 12), all L1+L2-clean — iterable substitution structure in the patch; aperiodic (no lattice period in any of the 4 patch crops); tri-section-anchored depth quantization, unit-scale emission (M150) |
| `pentiamond-ac-factor-2` | Pentiamonds A + C (2-prototile rep-4, triangular lattice) | Bielefeld substitution index entry "Pentiamond AC factor 2" (discovered: folklore; Info empty — rule image the sole source): λ = 2, A → 3A + 1C, C → 2A + 2C with the achiral C double-labeled (mirror dissections T1 = 8·T0 + (0,6) under pose pairs {g, g∘8}; canonical pin = table 0 for all poses, frame probe 108/108 + label invariance 24/24); M = [[3,2],[1,2]] char poly (x−1)(x−4), PF 4 = λ², primitive index 1, per-A-seed closed form A_d = (2·4^d+1)/3; 3×5 rectangular seed block (4 A poses 3/4/6/9 + 2 C poses 1/5), whole-block homothety on the (3·2^d, 0) × (0, 5·2^d) block lattice; limit-periodic construction, aperiodic limit — zero exact periods in the unit tiling (|v| ≤ 16, top near-miss 0.6953 < 1); chiral A balanced 1:1 at every depth; folkloric 9945-tile patch reproduced exactly by the pinned rule (recon E PASS, coverage 1.0); exact integer cell arithmetic, floats only at emission |
| `pentiamond-ac-factor-3` | Pentiamonds A + C (2-prototile rep-9, triangular lattice) | Bielefeld substitution index entry "Pentiamond AC factor 3" (discovered: folklore; Info empty; header says 3 prototiles but the **D row is absent from the rule image and the patch** — blocker, implemented as 2 prototiles, flagged): λ = 3, A → 6A + 3C, C → 5A + 4C (achiral C double-labeled, mirror pair via (8, (0,9)); canonical pin = table 0 for all poses, frame probe 108/108 + label invariance 24/24); A/C block [[6,5],[3,4]] char poly (x−9)(x−1), PF 9 = λ², primitive index 1 (no sum-9 D column makes the 3×3 primitive — 55-candidate scan), per-A-seed closed form A_d = (5·9^d+3)/8; 2×5 seed block (A poses 4,7 both P2 + C poses 1,4; block charge −2 — the folklore patch's P2-heavy 617:1899 depth-2 census, decaying to 1:1 in the limit, measured 0.9999 by d = 20); whole-block homothety on the (2·3^d, 0) × (0, 5·3^d) block lattice; limit-periodic construction, aperiodic limit — zero exact periods in the unit tiling (|v| ≤ 12, top near-miss 0.5712); folkloric 4024-tile patch reproduced exactly (recon E PASS, coverage 1.0); the A/C block is closed and the seed D-free ⇒ D count 0 at every depth regardless of the missing D row; exact integer cell arithmetic, floats only at emission |
| `pentiamond-ad-factor-2` | Pentiamonds A + D (2-prototile rep-4, triangular lattice) | Bielefeld substitution index entry "Pentiamond AD factor 2" (discovered: folklore; Info empty — rule image the sole source): λ = 2, A → 2A + 2D, D → 2A + 2D (D dissection SELF-MIRROR — single table under both achiral labels); M = [[2,2],[2,2]] = rank-1 (x²−4x), PF 4 = λ², primitive index 1, per-seed (2·4^{d−1}, 2·4^{d−1}); UNIQUE 1×5 seed block (2 D tiles, poses 2 and 8); whole-block homothety on the (1·2^d, 0) × (0, 5·2^d) block lattice; limit-periodic construction, aperiodic limit — zero exact periods in the unit tiling (|v| ≤ 10, top near-miss 0.6270); A balanced 1:1 at every depth; folkloric 9969-tile patch reproduced exactly (recon E PASS, coverage 1.0; the entry is depth-3 nested — the only one of the three); exact integer cell arithmetic, floats only at emission |
| `right-isosceles-rep-4` | Right-isosceles triangle (rep-4) | standard rep-tile tables (classic midpoint subdivision, published): λ = 2 rep-4 on the integer square grid; legs-1 triangle (hypotenuse √2, area 1/2), legs-2 parent (0,0),(2,0),(0,2) splits at the leg midpoints into A/B/C (rotation class 0) plus the 180° central child; exhaustive exact-integer census of the legs-2 parent finds 6 candidate legs-1 triangles and exactly 2 covers — the canonical descending cover {0,0,0,2} (pinned) and an alternative ascending cover {0,0,1,3} (rule choice explicit, not silently unique); rotation-only rule (achiral triangle — congruent to its mirror), 2 classes reachable, substitution M = [[3,1],[1,3]] on {1,3} (doubly stochastic, rows/columns sum to 4, PF 4 = λ², limit balanced); **edge-to-edge** — T-junction census 0 at every scale and generation (the central child's hypotenuse is exactly A's hypotenuse); 2×2 square seed block split by its ascending diagonal (T1 class 1 at (2,0), T2 class 3 at (0,2)), octave-g homothety `2^g` with two legs-`2^g` parents on ⟨(2^g,0),(0,2^g)⟩, g deflations land unit scale, census `2·4^g` tiles per block (`4^g` each class, 2× area conserved); limit-periodic, octave-anchored like chair; exact integer cell arithmetic, floats only at emission |
| `rhombus-hexiamond-rep-4` | Rhombus hexiamond (3×1 parallelogram) | standard rep-tile tables / hexiamond rep-4 census (sphinx.rs enumeration, M358): λ = 2 rep-4 on the triangular lattice; the 3×1 rhombus (6 unit triangles, area 3√3/2) is one of only two rep-4 hexiamonds (with the sphinx); exhaustive exact-integer census of the inflated [0,6]×[0,2] parent (24 cells) finds 14 distinct placed side-1 rhombi — the 8 right-shear forms (orientation realizations {2, 9}: identity / 180°, the same shape by central symmetry) and the 6 mirror-form realizations ({0, 11}) — and exactly ONE cover: the trivial 2×2 brick, four TRANSLATED copies of the parent orientation at anchors (0,0),(3,0),(0,1),(3,1) (the mirror forms never extend to a cover); **pure translation** — orientation matrix 4·I over the 12 classes, so the generated tiling is depth-invariant and PERIODIC (period lattice ⟨3e1, e2⟩; wallpaper group p2, oblique lattice — 180° rotations about every (3k/2, l/2) point, no mirrors/glides): the honest translational tag is "periodic", overriding the rep-tile default "limit-periodic" (the card stays in the Nonperiodic category per the program mandate, with the periodic fact declared on the card); homochiral — the prototile is chiral (right-shear vs mirror form, related only by reflection) but the unique cover uses only the right-shear form (no reflected copies emitted); **edge-to-edge** — T-junction census 0 in the rule dissection, the seed ladder, and the emitted lattice; prototile-as-seed-block on ⟨3e1, e2⟩·2^g anchored through the origin, octave-g homothety (extent-quantized like chair), `4^g` tiles per block, area conserved, g deflations land unit scale; monohedral, seed = class + 1 with only class 9 reachable (seed 10); exact integer cell arithmetic, floats only at emission |
| `rep-4-trapezoid` | Trapezoid (3-triangle, 1,1,1,2) | standard rep-tile tables (rep-n² trapezoid family; Niţică 2003, "Rep-tiles revisited") / rep-4 unique-dissection census (exhaustive enumeration): λ = 2 rep-4 on the triangular lattice; the (1,1,1,2) isosceles trapezoid of three unit lattice triangles (outline (0,0),(1,0),(1,1),(0,2), world area 3√3/4 = 3H/2); exhaustive exact-integer census of the inflated side-2 parent (12 cells) finds 18 distinct placed side-1 trapezoi — each with exactly two realizations forming a mirror pair {g, g∘8} (the tile is achiral, so mirror placements are the same shape) — and exactly ONE cover: children at classes {3, 6, 7, 9}, anchors (2,0),(0,4),(0,0),(0,1) at half scale, conjugated by the parent's orientation (the canonical pin takes the largest-class realization of each mirror pair); **mixed orientations** — the orientation set grows (6 classes after one deflation from the seed, all 12 after two), the shape-class (mirror-orbit) substitution matrix is 2·N with N integral, irreducible and primitive (N² all-positive), NOT 4·I — so the generated tiling is LIMIT-PERIODIC (the rep-tile default stands; sphinx convention, periodic: None); achiral — `reflected` is never emitted; rule dissection edge-to-edge (T-junction census 0 for all 12 parent classes at scales 2/4 and for the single-block ladder, generations 0–4) but the block-lattice interfaces are NOT: vertical interfaces q = k·u carry 2·2^g incidences per two-block interface (12·2^g on a 3×3 window), horizontal interfaces r = 3k·u are edge-to-edge; two-trapezoid seed block on ⟨u·e1, 3u·e2⟩ (unique 2-tile cover of [0,u]×[0,3u], u = 2^g, verified at u ∈ {1,2,4,8}), `2·4^g` tiles per block, area conserved, g deflations land unit scale; monohedral, seed = class + 1 (1..=12, depth-dependent — the orientation set grows with depth); exact integer cell arithmetic, floats only at emission |

## Build arcs

Numbered arcs keep their PATTERNS.MD §numbers — code comments and
briefs cite them as `§N`.

> Follow-up: chair tiling — ✅ complete (M30)
>
> Pulled from the proposed queue (a classic, and the pedagogical
> monohedral contrast to the pinwheel). One commit with the standard
> battery.


### 5. Chair tiling (L-tromino) ✅ (M30)

- **Motif:** the chair (L-tromino, 2×2 block of squares minus one
  quadrant), rep-4 rep-tile at λ = 2: a chair of square side s splits
  into 4 chairs of side s/2 — in the parent's frame at bbox origins
  (0,0), (s/2,s/2), (s,0), (0,s) with orientation deltas 0,0,1,3,
  rotated by 90°·o for a parent of orientation o and re-aligned to the
  parent bbox. Working orientation labels 0..3 = missing quadrant
  UR/UL/LL/LR; everything on the integer grid.
- **Rule is forced:** exhaustive enumeration of all L-tromino tilings
  of the inflated chair (12-cell region, exact integers,
  `chair_verify.py`) finds **exactly one** dissection, orientation
  multiset (0,0,1,3). No labelling search needed.
- **Non-edge-to-edge, provably:** the forced dissection lands a child
  vertex strictly inside a sibling's edge at every scale (canonical
  side-2 parent: LL child's reentrant vertex (2,1) in the middle of the
  center child's bottom edge; T-junction census 0, 12, 64, 256 over
  generations 0–3). Like the pinwheel, documented and asserted, not
  fixed. The correct invariants are stronger anyway: refined edge
  census (split every edge at foreign vertices → every refined segment
  shared by exactly 2 chairs or exactly on the patch boundary, lone
  segments totalling exactly the perimeter).
- **Verification (exact integers, `chair_verify.py`):** dissection cell
  census for all 4 orientations; seed enumeration (4×3 rectangle has 4
  L-tromino tilings, 2 use all orientations; chosen seed among them);
  growth g0–g3 from the 4×3 seed block: perfect cell tiling of the same
  rectangle every generation, refined edge-to-edge, exact area, count
  law 4^(g+1), orientations uniform (4^g each).
- **Implementation:** `chair.rs` (feature `chair`), integer `Chair
  {o, x, y, s}` grid (exact i64 arithmetic, f64 only at emit), seed =
  4×3 blocks (one chair per orientation, the all-orientation tiling of
  the enumeration) on the origin-anchored block lattice, per-step
  culling, depth quantized to powers of 2 from the view extent
  (octave-anchored like pinwheel; final chairs always land at unit
  scale, area 3·scale²). `proto` always 0; `seed` = orientation + 1
  (1..=4) for pattern mode. Notes: aperiodic, limit-periodic,
  non-edge-to-edge. 12 Rust tests: substitution-tiles-parent (exact
  cell census, all orientations), seed block, counts/area law,
  per-generation perfect tiling, the inherent T-junction, octave
  view-stability (bit-exact tiles under grow/pan/zoom), unit-scale
  emission, emitted-outline shape, rotation-aligned vertex lists
  (keeps all four classes sharing one gui triangulation-cache entry),
  and the standard battery.


> Follow-up: rep-tile sprint — 🚧 in progress (M32+)
>
> The monohedral substitution track after the chair (M30): more rep-tiles
> reusing the exact-integer playbook (derive the rule computationally,
> verify in exact Python before Rust, octave-anchored generation).


### 6. Sphinx tiling (pentagonal hexiamond) ✅ (M32)

- **Motif:** the sphinx — a pentagonal hexiamond (6 unit triangles of
  the triangular lattice, 5 boundary sides), rep-4 rep-tile at λ = 2.
- **Everything machine-derived (`sphinx_verify.py`, exact integers on
  the triangular lattice, no literature transcription):**
  - group machinery: the 12 lattice symmetries generated by R (60° CCW)
    and a reflection, each verified to permute the 6 unit edge
    directions (det ±1);
  - enumeration of ALL free polyiamonds up to size 6 by growth
    (counts 1, 1, 1, 3, 4, 12 — the hexiamond family count, a
    self-check);
  - exhaustive rep-4 census: of the 12 hexiamonds exactly two are
    rep-4 — the 3×1 rhombus and the sphinx (the only pentagonal one);
  - the sphinx's dissection is UNIQUE (one exact cover of the inflated
    24-cell region by four side-1 sphinxes in all 12 orientations), so
    the rule is forced; the sphinx is asymmetric (trivial stabilizer),
    so every child transform is unique: children (class, raw anchor) =
    (1,(4,0)), (3,(2,1)), (8,(0,3)), (8,(0,6)) — three reflections and
    one rotation, hence ALL 12 orientation classes occur;
  - the conjugated rule (child class = parent∘k, child anchor =
    parent frame applied to the canonical anchor) tiles the subdivided
    parent for all 12 parent orientations;
  - substitution matrix M is 12×12 with every row AND column summing
    to 4 (uniform class growth from uniform seeds);
  - seed search: rhombi with unit-direction sides, smallest first —
    the 2×3 lattice rhombus (12 cells) is exactly tiled by **two**
    sphinxes (classes 9 = identity at the origin, 2 = 180° rotation at
    lattice (2,3)), the tiling is unique;
  - growth battery g0–g4 from the seed at scale 2^4: perfect
    unit-triangle census of the SAME 32×48-cell rhombus every
    generation (3072 cells), counts 2·4^g, class law = M^g applied to
    the seed distribution, total area invariant, refined edge census
    (every segment shared by exactly 2 sphinxes or on the patch
    boundary), final tiles exactly at unit scale.
- **Non-edge-to-edge, provably:** T-junction incidences per generation
  0, 2, 16, 78, 344 (child corners land strictly inside sibling edges
  at every scale) — the chair/pinwheel situation: documented and
  asserted, not fixed.
- **Implementation:** `sphinx.rs` (feature `sphinx`), integer
  `Sphinx {cls, q, r, s}` on the triangular lattice (exact i64
  arithmetic; world x = q + r/2, y = (√3/2)·r), tabulated 12-symmetry
  group with composition lookup, `CHILDREN` rule table, seed = 2×3
  rhombus blocks on the origin-anchored block lattice, per-step
  culling, depth quantized to powers of 2 from the view extent
  (octave-anchored like chair/pinwheel; final sphinxes always land at
  unit scale, area 3√3/2). `proto` always 0; `seed` = class + 1
  (1..=12) for pattern mode. Mirrored classes emit the transformed
  canonical outline reversed (CCW everywhere); rotation classes keep
  i↔i correspondence. Notes: aperiodic, limit-periodic,
  non-edge-to-edge. 11 Rust tests: group-table closure, emitted
  outlines vs an INDEPENDENT boundary-walk derivation (all 12
  classes), substitution-tiles-parent (exact census, all classes, two
  scales), seed block vs independently constructed rhombus cells,
  growth battery (count/class/area laws + perfect census + unit
  scale), the inherent T-junction (exact gen-1 count 2), octave
  view-stability, unit-scale emission, and the standard battery.
- **Status:** committed (M32). 32 tilings, 176 tests.

### 7. P-pentomino (rep-4 reptile) ✅ (M47)

- **Motif:** the P-pentomino rep-tile (`p-pentomino`, family reptiles; M47) — the chair-family rep-tile line's next member after the chair (§5) and sphinx (§6).
- **Key facts:** λ = 2 rep-4 substitution (`p_pentomino.rs`, feature `reptiles`): the inflated 20-cell P has exactly two dissections (class multisets {0,1,4,6} and {3,4,4,5}); the canonical {0,1,4,6} is used; the P is chiral, so the rule necessarily mixes chiralities — 8 orientation classes with a doubly stochastic substitution matrix (rows and columns sum to 4); non-edge-to-edge (5 T-junctions per parent, verified on maximal segments); 5×8 seed block with one tile per class (62 such tilings of the rectangle exist); octave-anchored integer-grid generation like chair; T-tetromino sibling was dropped, proven not rep-4 (0 tilings of the inflated 16-cell T) (see CHANGELOG M47).

### 8. Armchair (L-tetromino rep-4) ✅ (M128)

- **Motif:** the L-tetromino "armchair" (2×3 bbox, area 4) — the chair-family rep-tile line's next member (`armchair`, family reptiles; M128; §7's reptile sibling).
- **Key facts:** the scale-2 inflated armchair has a unique L-tetromino dissection (exhaustive exact-integer enumeration: one child of each of the four orientations, rule forced); non-edge-to-edge (the canonical side-2 parent carries a T-junction at (2,2) — T-junction counts 32/144/656/2736 per generation); limit-periodic — the depth-g block's only translation period is (2^(g+1), 2^(g+1)), measured on the integer grid; 4×4 seed block, one armchair per orientation; octave-anchored like chair (see CHANGELOG M128).

### 9. Pregnant chair (rep-tile) ✅ (M136)

- **Motif:** the √3-inflation two-prototile rep-tile from the Bielefeld substitution index (E. Amezcua) — the "pregnant chair" (`pregnant-chair`, family reptiles; M136; sibling of §10/M142 tangram and §71/M154 fibonacci-fibonacci in the §23 cold-salvage wave).
- **Key facts:** large chair [0,3]×[0,2√3]∪[3,6]×[√3,2√3], small chair [0,2]×[0,√3]∪[0,1]×[√3,2√3]; the inflated large chair tiles as 1 large + 6 small, the inflated small chair is exactly one large (area-conservative: 3√3·3 = 9√3, so the inflated small chair is exactly the large chair); exact Z[√3] (i,j)-pair arithmetic throughout, floats only at render; finite-depth approximant: two-chair seed blocks on the base period lattice, per-step culling by the orientation-agnostic superset box; depth = octave quantization of the view extent (bit-identical overlapping tiles under panning/zooming); non-edge-to-edge (11 T-junctions in the 14-tile depth-1 seed block, 55L+78S = 133 leaves at d4); chiral orientation census {0,2,6,7} (4 of 8 dihedral classes) (see CHANGELOG M136).

### 10. Tangram (five-prototile dissection) ✅ (M142)

- **Motif:** the classic five-prototile tangram (`tangram`, family reptiles; M142) — the first entry in the M141-era §23d marginal-supersubstitution cluster, the salvage wave's fourth landing.
- **Key facts:** S → {M}; M → {L}; L → {M,Q,P,S,S}; Q → {M,S,S}; P → {M,S,S} — an area-conserving λ = √2 substitution (u²-areas 1/2/4/2/2; no L child); seed pinned by determinant search: two S triangles tile the √2×√2 square (S twist 0 at (0,0), S twist 4 at (√2,√2), det = 2); homochiral P+ (every substitution row is rotation-only, so the P− mirror class is unreachable from the seed — P+ census = c_g[P] at every depth); non-edge-to-edge (T-junctions 0,0,0,6,10,18 over g = 0..5); exact Z[√2] u-pair arithmetic end to end; octave depth quantization with sound AABB culling (children ⊂ parent); 12 Rust tests (exact substitution census over all prototile×twist, T-junction census, growth count/area law, chirality, octave view-stability) (see CHANGELOG M142).

### 11. Octiamond reptile ✅ (M150)

- **Motif:** the Bielefeld "Octiamond Reptile" entry (Folklore; Info section empty — rule reconstructed from the rule image) — one trapezoidal 8-triomino prototile Q = (0,0),(3,0),(2,√3),(1,√3) (8 unit triangles, area 2√3) on the triangular lattice, rep-9 with λ = 3 (`octiamond-reptile`, family reptiles; M150).
- **Key facts:** substitution matrix [9] → 9^n tiles, PF 9 = λ²; the rule was pinned by a UNIQUE exhaustive partition of the 3×-inflated 72-cell seed trapezoid TRAP3Q into 9 unit octiamonds (cross-confirmed per-component against the Bielefeld rule image, scores 0.911–0.991 vs runners-up ≤ 0.892; the blue-marked child is I+(2,2)); all 12 orientation classes reachable (12×12 class matrix, rows AND columns sum to 9); non-edge-to-edge — 8 (edge, foreign-corner) incidences in the rule's own depth-1 dissection, ladder 18/226/2202/20286/183974 over generations 0–4; 12×6 parallelogram seed block (18 tiles, 144 cells) tiles the plane exactly once under ⟨(12,0),(0,6)⟩; aperiodic — no lattice period in any of the 4 patch crops (see CHANGELOG M150).

### 12. Pentiamond AC factor-2 ✅ (M155)

- **Motif:** the Bielefeld "Pentiamond AC factor 2" entry (Folklore; Info empty) — λ = 2 two-prototile reptile on the triangular lattice (`pentiamond-ac-factor-2`, family reptiles; M155; the third member of the reptile trio §12–§14).
- **Key facts:** A → 3A + 1C, C → 2A + 2C with the achiral C double-labeled; M = [[3,2],[1,2]], char poly (x−1)(x−4), PF 4 = λ², primitive index 1, per-A-seed closed form A_d = (2·4^d+1)/3; 3×5 rectangular seed block (4 A poses + 2 C poses), whole-block homothety on the block lattice; limit-periodic construction with aperiodic limit — zero exact periods in the unit tiling (|v| ≤ 16, top near-miss 0.6953); chiral A balanced 1:1 at every depth; folkloric 9945-tile patch reproduced exactly by the pinned rule (recon E PASS, coverage 1.0) (see CHANGELOG M155).

### 13. Pentiamond AC factor-3 ✅ (M156)

- **Motif:** the Bielefeld "Pentiamond AC factor 3" entry (Folklore; Info empty) — λ = 3 reptile (`pentiamond-ac-factor-3`, family reptiles; M156; the trio's middle member, §12/§14 siblings).
- **Key facts:** A → 6A + 3C, C → 5A + 4C (achiral C double-labeled, mirror pair via (8, (0,9))); A/C block [[6,5],[3,4]], char poly (x−9)(x−1), PF 9 = λ², primitive index 1 (no sum-9 D column makes the 3×3 primitive — 55-candidate scan), per-A-seed closed form A_d = (5·9^d+3)/8; 2×5 seed block (both P2; block charge −2 — the folklore patch's P2-heavy 617:1899 depth-2 census, decaying to 1:1 in the limit, measured 0.9999 by d = 20); whole-block homothety on the (2·3^d, 0) × (0, 5·3^d) block lattice; limit-periodic construction, aperiodic limit — zero exact periods (|v| ≤ 12, top near-miss 0.5712); folkloric 4024-tile patch reproduced exactly; **D-row blocker:** the entry header says 3 prototiles but the D row is absent from the rule image AND the patch — implemented as A + C (2 prototiles), flagged in the module header/doc row; the A/C block is closed and the seed D-free, so the limit tiling is D-free at every depth regardless of the missing row (see CHANGELOG M156).

### 14. Pentiamond AD factor-2 ✅ (M157)

- **Motif:** the Bielefeld "Pentiamond AD factor 2" entry (Folklore; Info empty) — λ = 2 reptile (`pentiamond-ad-factor-2`, family reptiles; M157; the trio's last member, §12/§13 siblings).
- **Key facts:** A → 2A + 2D, D → 2A + 2D (D dissection SELF-MIRROR — single table under both achiral labels); M = [[2,2],[2,2]] = rank-1 (x²−4x), PF 4 = λ², primitive index 1, per-seed (2·4^{d−1}, 2·4^{d−1}); UNIQUE 1×5 seed block (2 D tiles, poses 2 and 8); whole-block homothety on the block lattice; limit-periodic construction, aperiodic limit — zero exact periods (|v| ≤ 10, top near-miss 0.6270); A balanced 1:1 at every depth; folkloric 9969-tile patch reproduced exactly (recon E PASS, coverage 1.0; the entry is depth-3 nested — the only one of the three, so its refinement_property carries the genuine cross-depth partition) (see CHANGELOG M157).

## Per-tiling documents

Each member's full specification — algorithm, exact geometry, verification, sources — lives in its own document under [docs/tilings/](../tilings/):

- [`chair`](../tilings/chair.md) — Chair (L-tromino)
- [`armchair`](../tilings/armchair.md) — Armchair (L-tetromino)
- [`sphinx`](../tilings/sphinx.md) — Sphinx (pentagonal hexiamond)
- [`p-pentomino`](../tilings/p-pentomino.md) — P-pentomino (rep-4 reptile, limit-periodic)
- [`pregnant-chair`](../tilings/pregnant-chair.md) — Pregnant Chairs
- [`tangram`](../tilings/tangram.md) — Tangram
- [`octiamond-reptile`](../tilings/octiamond-reptile.md) — Octiamond reptile (trapezoidal 8-triomino)
- [`pentiamond-ac-factor-2`](../tilings/pentiamond-ac-factor-2.md) — Pentiamond AC factor 2 (A + C rep-4)
- [`pentiamond-ac-factor-3`](../tilings/pentiamond-ac-factor-3.md) — Pentiamond AC factor 3 (A + C rep-9)
- [`pentiamond-ad-factor-2`](../tilings/pentiamond-ad-factor-2.md) — Pentiamond AD factor 2 (A + D rep-4)
- [`right-isosceles-rep-4`](../tilings/right-isosceles-rep-4.md) — Right-isosceles triangle (rep-4)
- [`rhombus-hexiamond-rep-4`](../tilings/rhombus-hexiamond-rep-4.md) — Rhombus hexiamond (3×1 parallelogram, rep-4, periodic)
- [`rep-4-trapezoid`](../tilings/rep-4-trapezoid.md) — Trapezoid (rep-4, 3-triangle, limit-periodic)

---

*Map: [docs/INDEX.md](../INDEX.md) · Changelog: [docs/history/CHANGELOG.md](../history/CHANGELOG.md) · Queue: [docs/ROADMAP.md](../ROADMAP.md)*
