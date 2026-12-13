# Right-isosceles triangle (rep-4)

`right-isosceles-rep-4` · family [Nonperiodic](../families/reptiles.md) (`reptiles`)

aperiodic limit-periodic λ=2 substitution; tiles in 2 rotation classes; edge-to-edge

## Algorithm

**Right-isosceles triangle** (`right_isosceles_rep_4.rs`) — the classic
midpoint rep-4 subdivision of the right-isosceles triangle with legs 1
(hypotenuse √2, area 1/2) on the integer square grid. The legs-2 parent
`(0,0),(2,0),(0,2)` splits at its three leg midpoints `(1,0),(0,1),(1,1)`
into four legs-1 children:

- A `(0,0),(1,0),(0,1)` — right angle (0,0), legs +x/+y (rotation class 0)
- B `(2,0),(1,0),(1,1)` — right angle (1,0), legs +x/+y (rotation class 0)
- C `(0,2),(0,1),(1,1)` — right angle (0,1), legs +y/+x (rotation class 0)
- central `(1,0),(0,1),(1,1)` — right angle (1,1), legs −x/−y
  (rotation class 2 = 180°)

Every edge is shared edge-to-edge (the central child's hypotenuse is
exactly A's hypotenuse; its legs are exactly B's and C's legs), so the
rule's own dissection carries **0** T-junctions, measured at every
generation. The orientation deltas are 0, 0, 0 and 2: the substitution
touches only the parent's rotation class and its 180° class, and
chirality never enters (the triangle is congruent to its own mirror
image — achiral). The rule is rotation-only, so the module emits the
canonical outline rotated by 90°·class CCW with vertex index 0 always
the right-angle anchor — all four classes keep the i↔i vertex alignment
the per-prototile triangulation cache needs.

**Uniqueness is measured, not literal.** An exhaustive exact-integer
enumeration of every legs-1 right-isosceles triangle with integer
lattice vertices inside the legs-2 parent finds **six** candidates and
exactly **two** exact 4-tile covers:

- the canonical descending-diagonal cover — A, B, C and the 180°-
  rotated central child — orientation multiset `{0,0,0,2}` (pinned);
- the alternative ascending-diagonal cover of the unit square at
  `(0,0)` — orientation multiset `{0,0,1,3}`.

Both tile the parent exactly; the pinned rule is the published
midpoint dissection, and the census test asserts `=== 2` measured
covers and names both multisets, so the choice is explicit.

**Orientation matrix.** Restricted to the two rotation classes the seed
reaches (classes 1 and 3), the substitution has `M = [[3,1],[1,3]]` —
doubly stochastic, rows and columns sum to 4, PF eigenvalue 4 = λ²,
limit balanced. The full 4-class matrix is circulant with the same
structure (three self-class children and one 180°-away child per parent
class).

**Seed block.** The canonical 2×2 square block `[0,2]²` is split by its
ascending diagonal `(0,0)–(2,2)` into two legs-2 parents:

- T1 `(0,0),(2,0),(2,2)` — right angle (2,0), legs −x/+y → rotation
  class 1;
- T2 `(0,0),(2,2),(0,2)` — right angle (0,2), legs −y/+x → rotation
  class 3.

The octave-g seed is the same block scaled homothetically: a
`2^g × 2^g` square split by the same diagonal into two legs-`2^g`
parents (classes 1 and 3), on the block lattice `⟨(2^g,0),(0,2^g)⟩`.
Each parent is deflated exactly `g` times by the midpoint rule, so the
final tiles land at unit scale (legs 1, area 1/2) regardless of the
view; per block the census is `2·4^g` tiles, with `4^g` of each class.

**Emission** follows the repo's finite-depth approximant convention
(chair/octiamond): blocks are anchored through the origin and the seed
scale is quantized to powers of 2 measured from the region *extent*,
not its position, so panning and zooming within one octave only move
the culling window over one fixed global tiling (bit-identical tiles);
crossing an octave selects a finer global tiling with a doubled period.
Deflating exactly the octave depth lands every emitted tile on unit
legs.

**Coloring.** Monohedral, so `proto` is always 0; `seed` is the
rotation class + 1 (classes 1 and 3 → seeds 2 and 4), making the two
classes that occur visible in "pattern" mode.

## Verification

Exact integer arithmetic end to end (floats only at emission). Tests
assert: every emitted outline is a CCW right-isosceles triangle of
exact area `s²/2` with vertex 0 at the right-angle anchor; the four
classes' vertex lists are rotation-aligned (i↔i); the canonical
dissection and the measured alternative both tile the legs-2 parent
exactly; the pinned rule tiles a parent of every class at scales 2/4/8
exactly (unit-cell census); the seed block's literal coordinates and
its exact census of all ascending-half unit cells (independently
derived); the growth battery (`2·4^g` per block, uniform `4^g` class
counts, conserved 2× area, the same perfect census at every generation,
final legs exactly 1); the block lattice tiles a plane window exactly
once; T-junctions are 0 at every scale and generation (edge-to-edge);
bit-exact identity under grow/pan/zoom within an octave; unit-scale
emission with seeds 2 and 4; determinism; and outline-raster
distinctness from all ten existing reptile cards (measured minimum
0.0450 vs the sphinx, floor pinned at 0.04 in the landing report).

## See also

- Family doc (catalog table + build arcs): [docs/families/reptiles.md](../families/reptiles.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling right-isosceles-rep-4 --mode proto --out right-isosceles-rep-4.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
