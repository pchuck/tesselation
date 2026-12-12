# Zellij Star-8 and Saft Patch (finite)

`zellij-star8-saft-patch` · family [Islamic](../families/islamic.md) (`islamic`) · primary tab **Nonperiodic**

finite Moroccan zellij example region — the one rendered evaluation
surface of the 22h(a) piece-library foundation
(`medallion::zellij_kit`): **one unit 8-point star** (the two
overlapping squares of Kaplan 2022 / Castéra 2010, circumradius R = 1,
cusp radius √(2−√2) = 0.7653668647301795, 16-gon of alternating tips
and cusps, every side √2−1 = 0.4142135623730951) plus **eight safts**
(square + two isosceles triangles, the Castéra 2010 shape class; long
edge s = 2−√2, wing height h = s/2 — **proportions undocumented in
the open sources, pinned here as a derived choice**), two per
cardinal-axis star tip. **Nine tiles**, exact over Q(√2) ⊂ K16
(vertices carried as gcd-reduced `Kq16`; floats only at the emission
boundary), edge-to-edge: a topological disk with **52 unique segments,
12 shared (8 star–saft diagonal legs + 4 saft–saft long edges), 40
boundary segments**, and exact area **80 − 52√2 = 6.4608947565990…**

## Region and assembly

The kit's pinned example region (REGION-SPIKE §1–§3, stdlib-verified):

- **1 × star8** at the origin: tips at k·45° (radius 1) and cusps at
  k·45° + 22.5° (radius √(2−√2)); the 8 diagonal edges flank the four
  cardinal-axis tips and the 8 cardinal edges flank the four
  diagonal-axis tips.
- **8 × saft** (saft0…saft7, kit placement order): two flanking each
  cardinal-axis star tip (0°, 90°, 180°, 270°), one on each of the two
  diagonal star edges meeting that tip. The 4 tip-pairs mate along the
  safts' shared horizontal long edge.

Edge-mate semantics (the kit's declared `EdgeKey`):

- star–saft mates use the saft's **diagonal leg** (length √2−1, class
  45°/135°-line) — same class and length as every star edge; 8 such
  mates.
- saft–saft mates use the saft's **long edge** (length 2−√2, class
  0°/90°-line); 4 such mates.
- every shared segment is traversed in opposite directions by the two
  pieces (each piece is CCW).

## Algorithm

Data-table `Tiling` (not a `LatticeTiling`): the nine piece polygons are
built once from `zellij_kit::pieces::region_pieces()` (exact `Kq16`
vertices) and cached; `generate` transforms them by the similarity map
(scale + rotation params, `SIMILARITY_PARAMS`) and emits exactly those
whose aabb meets the query box. The domain IS the patch — views beyond
the rim return no tiles (the `jeandel-rao` / [`girih-decagon-patch`](girih-decagon-patch.md)
precedent); a view around the rim renders all nine tiles. Colouring:
star8 → 0, every saft → 1 (`proto` mode default).

## Verification

The kit's exact batteries (`g1_piece_invariants`, `g2_region_edge_mates`,
`g3_float_crosschecks`) certify, at the numbers quoted above: every
shared edge mates (same length class + orientation class), the boundary
is a closed 40-edge polygon, no two pieces overlap (0 strictly-inside
violations, 0 proper edge crossings), and the sum of the nine piece
areas equals the boundary polygon area **exactly** in Q(√2) (80 − 52√2,
with 50-digit Decimal cross-checks). The card's own tests re-run those
batteries and add: the nine-tile census (1 star + 8 safts, 16-gon star,
6-gon safts), an emitted-float shoelace-area identity to < 1e-9, the
standard `check_covers` / `check_rotated` / `check_deterministic` trio on
windows inside the patch, an empty-beyond-the-rim check, and a
byte-identical two-run determinism gate. At the canonical δ = 60° the
strapwork `Fill` mode refuses honestly (`odd` gate; 128 odd-degree
vertices on the ±5 census region) — never a panic, never a silent paint
(`NEVER_CLEAN_60`, recorded).

## Sources

- Kaplan, C.S. et al. (2022), "Generative Zellij", Bridges 2022,
  pp. 285–288 — the 8-point/45° star-and-saft skeleton family:
  <https://archive.bridgesmathart.org/2022/bridges2022-285.pdf>
- Castéra (2010), "From the Angle of Quasicrystals", Bridges 2010,
  pp. 215–222 — the octagonal-star + saft ("square combined with two
  isosceles triangles") motif class and the 45°-edge norm:
  <https://castera.net/entrelacs/public/articles/Palais_nb.pdf>

Both papers are qualitative: neither publishes saft proportions, a
piece inventory, or vertex coordinates. The named fill-pieces ("Zellij
basic repertory") are not enumerated by name in any open source.

## Honest origin (verbatim, BRIEF §0)

*"Source-anchored 8-point/45° skeleton family (Kaplan 2022, Castéra
2010); fill pieces derived, not transcribed; saft proportions
undocumented — pinned here as a derived choice. This is a piece-library
**foundation**, not Castéra's inventory and not a 22h(a) card."*

Provenance classes:

- **Source-anchored** — the 8-point star (two overlapping squares), the
  saft shape class, the 45° edge-orientation norm, the finite
  non-periodic character.
- **Derived** — the star cusp radius √(2−√2) (two-square intersection
  arithmetic), the tip→cusp side (√2−1)·R, and the saft proportions
  (**undocumented** in the open sources; pinned as a derived choice
  s = 2−√2, h = s/2).
- **Never claimed** — Castéra's inventory, its exact vertex coordinates,
  or its scale system (out-of-print book, ACR 1999; do not fabricate).

## See also

- The piece-library machinery: `crates/tess-tilings/src/medallion/zellij_kit/`
  (`pieces` / `edges` / `batteries`)
- Finite-patch precedent: [`girih-decagon-patch`](girih-decagon-patch.md)
- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling zellij-star8-saft-patch --mode proto --out zellij-star8-saft-patch.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
