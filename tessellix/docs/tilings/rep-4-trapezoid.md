# Trapezoid (rep-4, 3-triangle)

`rep-4-trapezoid` · family [Nonperiodic](../families/reptiles.md) (`reptiles`)

limit-periodic λ=2 rep-4 substitution; tiles in up to 12 orientations; rule dissection edge-to-edge, block interfaces non-edge-to-edge

## Algorithm

**(1,1,1,2) 3-triangle trapezoid** (`rep_4_trapezoid.rs`) — the
isosceles trapezoid with side lengths (1, 1, 1, 2) made of three unit
triangles of the triangular lattice: lattice outline `(0,0),(1,0),(1,1),(0,2)`
(world area `3√3/4 = 3H/2`, `H = √3/2`). It is the classic published
rep-tile: the Wikipedia rep-tile article (citing Niţică 2003,
"Rep-tiles revisited") lists the three trapezoids among the shapes that
are rep-*n*² for every *n*; this card implements the rep-4 (λ = 2) rule.

**The rule is forced.** An exhaustive exact-integer enumeration (the
Python batteries in `.scratch/reptile-batch2/`, mirrored by the module's
census test) of every exact cover of the inflated side-2 parent by four
side-1 trapezoi, across all 12 lattice orientation classes and all
anchor positions, finds **18 distinct placed trapezoi** inside the
parent — each with exactly **two realizations**, pairing a class `g`
with its mirror pair `compose(g, 8)` (the trapezoid is achiral, so
mirror placements are the same shape) — and **exactly one cover**: the
children at classes `{3, 6, 7, 9}`, anchors `(2,0),(0,4),(0,0),(0,1)`
at half scale, conjugated by the parent's orientation. The canonical
pin takes the largest-class realization of each of the four mirror
pairs (`{2,3}`, `{0,6}`, `{1,7}`, `{8,9}`).

**Limit-periodic, honestly.** The substitution mixes orientations: the
children of a class-`c` parent are `compose(c, {3,6,7,9})`, the
orientation set grows (one deflation from the seed block reaches 6
classes `{2,4,5,6,7,8}`, two reach all 12), and the shape-class
(mirror-orbit) substitution matrix is `2·N` with `N` integral,
irreducible and primitive (`N²` all-positive) — emphatically not `4·I`
as in the rhombus hexiamond's pure-translation rule. The honest
translational classification is therefore **"limit-periodic"**: the
`rep_tile()` default stands, with `periodic: None` and
`WallpaperGroup::P1` (the sphinx convention).

**Chirality.** The trapezoid is achiral (isosceles — mirror axis
through the parallel-side midpoints). Every placed child cell set has
exactly two realizations, a mirror pair; the canonical pin takes the
largest-class realization of each pair. `reflected` is always false (an
achiral tile has no reflected copies to emit).

**T-junction census (measured, not assumed).** The rule dissection
itself is edge-to-edge: 0 (edge, foreign corner) incidences for all
twelve parent classes at scales 2 and 4, and 0 for a single block at
every generation 0–4. Across the block lattice the picture is mixed:
the vertical block interfaces (the lines `q = k·u` between horizontally
adjacent blocks) carry T-junction incidences — 2·2^g per interface
(two-block window, g = 0..2), 12·2^g on a 3×3 window — while the
horizontal interfaces (`r = 3k·u`) are edge-to-edge (0). The generated
pattern is therefore *not* globally edge-to-edge; the symmetry notes
say so.

**Seed block.** Two trapezoids per block, on the block lattice
`⟨u·e1, 3u·e2⟩` (`u = 2^g`): the side-`u` tiles (class 2, anchor
`(u, 3u)`) and (class 8, anchor `(0, 2u)`) tile the lattice rectangle
`[0,u]×[0,3u]` exactly — a unique 2-tile cover, verified at
`u ∈ {1,2,4,8}`. Per block the census is `2·4^g` tiles; the block's
area is conserved at every generation, and the final tiles land at
unit scale (area `3√3/4`).

Generation is exact integer arithmetic on the triangular lattice (the
12-symmetry table shared with `sphinx.rs`, identity at index 9).
Blocks are anchored through the origin and the seed scale is quantized
to powers of 2 measured from the region *extent* (the repo's finite-depth
approximant convention), so panning never changes the octave. Unlike
the rhombus hexiamond, the emitted set is *not* depth-invariant — the
orientation classes grow with depth — so the octave only moves the
`level` tag and the refinement granularity; the within-octave patch
stability test pins the culling-window behavior. Monohedral, so
`proto` is always 0; `seed` is the orientation class + 1 (1..=12),
which makes the growing orientation set visible in "pattern" mode.

Thirteen Rust tests: the symmetry table is the triangular group; the
canonical cells are three unit triangles (side-`s` census `3s²`); the
exhaustive rep-4 census (18 placed trapezoi, mirror-pair realizations,
one unique cover equal to the pinned children); the children rule tiles
a parent of every class at scales 2/4/8 exactly; the seed block tiles
`[0,u]×[0,3u]` exactly; the growth battery (`2·4^g` per block, conserved
area, the same perfect unit-cell census at every generation, final unit
scale); the orientation set grows (6 classes, then all 12); the
shape-class matrix is the measured mixed, irreducible, primitive
matrix; the block lattice tiles a plane window exactly once; the
T-junction census (0 in the rule dissection and the single-block
ladder; 2·2^g per vertical block interface, 0 per horizontal one);
bit-exact identity under grow/pan/zoom within an octave; unit-scale
emission (area `3H/2`, seeds inside 1..=12); determinism (FNV-1a
pinned); and outline-raster distinctness from all twelve existing
reptile cards — plus the standard trio.

## See also

- Family doc (catalog table + build arcs): [docs/families/reptiles.md](../families/reptiles.md)
- Sibling trapezoidal rep-tile: [Octiamond reptile](octiamond-reptile.md) — the rep-9 trapezoid (λ = 3)
- Pure-translation sibling: [Rhombus hexiamond](rhombus-hexiamond-rep-4.md) — the other rep-4 rule shape on the same lattice
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling rep-4-trapezoid --mode proto --out rep-4-trapezoid.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*