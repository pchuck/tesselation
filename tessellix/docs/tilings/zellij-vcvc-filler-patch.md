# Zellij VCVC Filler Patch (finite)

`zellij-vcvc-filler-patch` · family [Islamic](../families/islamic.md) (`islamic`) · primary tab **Nonperiodic**

the second rendered evaluation surface of the 22h(a) Moroccan zellij
piece-library foundation (`medallion::zellij_kit`): Kaplan's published
**GenerativeZellij filler library** entry **VCVC:0** (key `VCVC`,
cluster 0 — the companion library to *"Generative Zellij"*, Bridges
2022), assembled as a finite patch. The published table carries FLOAT
vertices; the exact Q(√2) vertices emitted here are **derived, not
transcribed**: every published vertex was snapped to the exact
45°-family Q(√2) lattice (merge tolerance swept over {0.008, 0.012,
0.020}·lmin, lmin = 17.074 the published minimum edge length; the
snapped table is stable across the whole sweep, max per-piece
deviation 0.0096·lmin). **Twenty tiles**: 4 unit 8-point stars (the
kit star8 — two overlapping squares, R = 1, cusp radius √(2−√2), 16-gon
of all-leg edges √2−1; the four placements are pure translations of
it), 2 hexagon fillers (2 long + 4 unit edges, area 2√2−1), 4 hexagon
fillers (2 √2 + 4 unit edges, area 3), 8 kite fillers (2 leg + 2 unit
edges, area √2−1; the octet realizes all eight 45°-orientations), 2
dart fillers (2 long + 2 √2 edges, area 2−√2). Exact over Q(√2) ⊂ K16
(vertices carried as gcd-reduced `Kq16`; floats only at the emission
boundary), edge-to-edge: a topological disk with **100 unique segments,
40 shared, 60 boundary**, **81 vertices** with the **21 interior
vertices at an exact 360° angle sum**, single CCW boundary cycle, and
exact area **38 − 6√2 = 29.5147186257614…**

## Region and assembly

The published VCVC:0 cluster (extracted from the public filler library
`gz-fillers.js` / `gz-index.js`, `k2021.txt` / `kz2022.txt`
provenance — *"shapes taken from a predefined library"*), 20 pieces in
published si order, bbox x ∈ [−(6+3√2)/2, (6+3√2)/2] ≈ ±5.1213, y ∈
[−(6+√2)/2, (2+√2)/2] ≈ [−3.7071, 1.7071]:

- **4 × star8** — pure translations (congruence k = 0) of the kit
  star8; every star–filler mate uses the star's leg edge.
- **2 × hexagon(long+unit)** — 2 long (2−√2) + 4 unit edges.
- **4 × hexagon(√2+unit)** — 2 √2 + 4 unit edges.
- **8 × kite(leg+unit)** — 2 leg + 2 unit edges; congruences realize
  all eight 45°-rotations (k = 0…7).
- **2 × dart(long+√2)** — 2 long + 2 √2 edges.

Shared-edge class census (40): leg 16, long 4, √2 4, unit 16. Pair
census: star8–kite 16, hexagon(long+unit)–kite 8,
hexagon(√2+unit)–kite 8, dart–hexagon(long+unit) 4,
dart–hexagon(√2+unit) 4. Boundary class census (60): leg 48, √2 4,
unit 8. Angle-sum histogram (45° units): {2: 20, 3: 8, 5: 24, 6: 8,
8: 21} — the 21 eight-unit (360°) vertices are exactly the interior
vertices; boundary incidence {valence 1: 52, valence 3: 8}.

Length classes: the two kit classes **leg** = √2−1 (length² = 3−2√2,
the star-edge/saft-leg class) and **long** = 2−√2 (length² = 6−4√2,
the saft-long class), plus the two new classes the filler module
declares: **unit** (length² = 1) and **√2** (length² = 2).

## Algorithm

Data-table `Tiling` (not a `LatticeTiling`): the twenty piece polygons
are built once from `zellij_kit::fillers::vcvc0_pieces()` (exact `Kq16`
vertices; the four filler classes are derived `Piece`s of the kit, the
star8 placements reuse the kit star8 shape) and cached; `generate`
transforms them by the similarity map (scale + rotation params,
`SIMILARITY_PARAMS`) and emits exactly those whose aabb meets the
query box, tagged proto 0…4 (star8 / hexagon(long+unit) /
hexagon(√2+unit) / kite / dart), `FamilyTag::None`, seed = proto,
level 0. The domain IS the patch — views beyond the rim return no
tiles (the `jeandel-rao` / `girih-decagon-patch` /
[`zellij-star8-saft-patch`](zellij-star8-saft-patch.md) precedent); a
view around the rim renders all twenty tiles. Colouring: `proto` mode
default (five prototiles).

## Verification

The filler module's exact batteries (`f1_filler_piece_invariants_exact`,
`f2_vcvc0_region_exact`, `f3_float_crosschecks_1e9`) certify, at the
numbers quoted above: every filler class is a simple CCW polygon with
45°-family angles and kit-convention edge classes; the region's 100
unique segments pair into 40 shared edges (opposite traversal, same
length class) + a closed 60-segment boundary; no two pieces overlap;
the 21 interior vertices close at an exact 360°; and the sum of the
twenty piece areas equals the boundary polygon area **exactly** in
Q(√2) (38 − 6√2, with Decimal cross-checks). The card's own tests
re-run those batteries and add: the twenty-tile census (4/2/4/8/2 per
class, 16-/6-/4-gon vertex counts, published si emission order), an
emitted-float shoelace-area identity to < 1e-9, the standard
`check_covers` / `check_rotated` / `check_det` trio on windows inside
the patch (covers window BBox((−1,−2),(1,0)); rotated window scale
0.7 + rotation 22.5°), an empty-beyond-the-rim check, a whole-patch
view check, and a byte-identical two-run determinism gate. At the
canonical δ = 60° the strapwork `Fill` mode refuses honestly (`odd`
gate — the patch boundary carries odd-degree vertices; `NEVER_CLEAN_60`,
recorded) — never a panic, never a silent paint.

## Sources

- Kaplan, C.S. et al. (2022), "Generative Zellij", Bridges 2022,
  pp. 285–288 — the filler-library machinery and the 8-point/45°
  skeleton family:
  <https://archive.bridgesmathart.org/2022/bridges2022-285.pdf>
- The public GenerativeZellij filler library (`gz-fillers.js`,
  `gz-index.js`, `k2021.txt`, `kz2022.txt`) — the VCVC:0 float vertex
  table extracted here (key `VCVC`, cluster 0).

The published library gives FLOAT vertices only: no exact coordinates,
no field membership, no proof obligations are published with it. The
Q(√2) snapping is this registry's derivation (tolerance sweep
{0.008, 0.012, 0.020}·lmin, stable; max per-piece deviation
0.0096·lmin), and the exactness claims above are proved here, not
inherited.

## Honest origin

- **Inherited (published)** — the filler design: the VCVC:0 assembly,
  the four filler shape classes (two hexagons, kite, dart), their
  combinatorial placement, and the star8 skeleton family (Kaplan 2022,
  Castéra 2010).
- **Derived** — every exact vertex: the 45°-family Q(√2) lattice snap
  of the published float table (merge tolerance swept, table stable
  across the sweep), the K16-carried exact geometry, and the kit
  batteries that certify the snapped region.
- **Never claimed** — that Kaplan published exact vertex coordinates
  for these fillers (he does not — the library is floats), or that the
  filler proportions are Castéra's inventory.

## See also

- The piece-library machinery: `crates/tess-tilings/src/medallion/zellij_kit/`
  (`pieces` / `edges` / `batteries` / `fillers`)
- First rendered region of the same library:
  [`zellij-star8-saft-patch`](zellij-star8-saft-patch.md)
- Finite-patch precedent: [`girih-decagon-patch`](girih-decagon-patch.md)
- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling zellij-vcvc-filler-patch --mode proto --out zellij-vcvc-filler-patch.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*