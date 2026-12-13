# Rhombus hexiamond (3×1 parallelogram)

`rhombus-hexiamond-rep-4` · family [Nonperiodic](../families/reptiles.md) (`reptiles`)

periodic λ=2 rep-4 substitution; tiles in 1 orientation; edge-to-edge

## Algorithm

**3×1 rhombus hexiamond** (`rhombus_hexiamond_rep_4.rs`) — the
six-triangle parallelogram of the triangular lattice with lattice
corners `(0,0),(3,0),(3,1),(0,1)` (sides `3·e1` and `e2`, world area
`3√3/2`). One of only two rep-4 hexiamonds — the sphinx's own census
(`sphinx.rs`, M32/M358) found that of the 12 hexiamonds exactly the
3×1 rhombus and the sphinx are rep-4 — and this card implements the
rhombus. The 2× parent, the lattice parallelogram `[0,6]×[0,2]` (24
unit triangles), is dissected into four side-1 rhombi.

**The rule is forced — and it is pure translation.** An exhaustive
exact-integer enumeration (`.scratch/reptiles-rhombus/rhombus_census.py`,
mirrored by the module's census test) of every exact cover of the
inflated parent by four side-1 rhombi, across all 12 lattice
orientation classes and all anchor positions, finds **14 distinct
placed rhombi** — the 8 right-shear forms (orientation realizations
`{2, 9}`: identity and 180° rotation, the same shape by central
symmetry) and the 6 mirror-form realizations (`{0, 11}`) — and
**exactly one cover**: the trivial 2×2 "brick", four *translated*
copies of the parent's own orientation (class 9) at anchors
`(0,0),(3,0),(0,1),(3,1)`. The mirror-form rhombi fit inside the
parent but never extend to a cover.

**Consequence: the substitution is a pure translation.** Every child
of a class-`c` parent is class `c∘9 = c` (the orientation matrix is
`4·I` over the 12 classes), so the generated tiling is depth-invariant:
at every octave the emitted tiles are exactly the unit rhombi anchored
at the lattice points `(3k, l)`, `k,l ∈ Z` — a **periodic** lattice
tiling with period lattice `⟨3e1, e2⟩` (wallpaper group p2: the
translations plus a 180° rotation about every `(3k/2, l/2)` point; no
mirrors or glides, a reflection would need the left-shear tiles that
the tiling never contains). The honest translational classification is
therefore **"periodic"**, not "limit-periodic" — the classification arm
overrides the `rep_tile()` default accordingly. The card stays in the
Nonperiodic category per the program mandate, with the periodic fact
declared on the card itself.

**Chirality.** The 3×1 rhombus is chiral: the right-shear and mirror
forms are related only by reflection (the directed edge-angle sequence
of the outline is a rotation invariant, and no rotation maps one form
to the other). The unique cover uses only the right-shear form, so the
tiling is homochiral — no reflected copies are emitted.

**Edge-to-edge.** The brick dissection is edge-to-edge (the children's
long edges are exactly the parent's long-edge halves, their short edges
exactly the parent's short edges), and the emitted unit lattice is
edge-to-edge too; the T-junction census is 0 in the rule dissection,
the seed ladder, and the emitted lattice (all asserted).

Generation is exact integer arithmetic on the triangular lattice (the
12-symmetry table of `sphinx.rs`, identity at index 9). The prototile
itself is the seed block: one rhombus per block on the block lattice
`⟨3e1, e2⟩·2^g` anchored through the origin, each block deflated
exactly `g` times by the brick rule (octave quantized from the view
extent, like chair), so final tiles always land at unit scale (area
`3√3/2`) regardless of the view. Per block the census is `4^g` tiles;
the block's area is conserved at every generation. Monohedral, so
`proto` is always 0; `seed` is the orientation class + 1, and the only
class the rule reaches is the identity (class 9 → seed 10).

Twelve Rust tests: the symmetry table is the triangular group; the
exhaustive rep-4 census (14 placed rhombi, one unique brick cover,
realization multiplicities `{2,9}`/`{0,11}`); the brick rule tiles a
parent of every class at scales 2/4/8 exactly; the rule's own
dissection equals the measured census cover; the growth battery
(`4^g` per block, conserved area, the same perfect unit-cell census at
every generation, final unit scale); the block lattice tiles a plane
window exactly once; T-junctions are 0 everywhere; bit-exact identity
under grow/pan/zoom within *and across* octaves (depth invariance);
unit-scale emission with seed 10 only; determinism (FNV-1a pinned);
and outline-raster distinctness from all eleven existing reptile cards
(measured minimum 0.3745 vs the pregnant chair, floor pinned at 0.04
in the landing report) — plus the standard trio.

## See also

- Family doc (catalog table + build arcs): [docs/families/reptiles.md](../families/reptiles.md)
- Sibling hexiamond rep-4: [Sphinx](sphinx.md) — the other rep-4 hexiamond
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling rhombus-hexiamond-rep-4 --mode proto --out rhombus-hexiamond-rep-4.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*