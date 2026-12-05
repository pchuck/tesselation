# Extended-ray Hankin θ-field on the octagon columns (50/70)

`ah-oct-col-50-70` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

The orthogonal octagon grid (the truncated-square tiling 4.8.8) **two-colored by the vertical-column parity `m mod 2`** — vertical columns of octagons alternate class 0 / class 1, so x-neighbours are opposite-class and y-neighbours are SAME-class. Class-0 octagons (even columns) fire Hankin rays at engine field angle θe = 50° (Kaplan contact θK = 40°), class-1 octagons (odd columns) at θe = 70° (θK = 20°), δ = 0; the rays are extended across the substrate exactly as in the uniform `ah-oct-*` series and in the checkerboard sibling `ah-oct-50-70`. The emitted cells are the faces of the global ray-segment arrangement merged one per orbit of the column lattice. This is the first COLUMN-arrangement member of the octagon field series — the sibling checkerboard `ah-oct-50-70` reads the same substrate along the other axis.

## Specification

- **Substrate.** Regular octagons, side 1, on the square lattice ⟨(L, 0), (0, L)⟩ with L = 1+√2 (the 4.8.8 grid); the class-0 octagon and the class-1 translate are byte-reused from the checkerboard module's tile table (class 1 = class 0 + (L, 0)). Octagon `(m, n)` is colored by the COLUMN parity `m mod 2`: x-edge neighbours are always opposite-class, y-edge neighbours are same-class, the four diagonal gap-square neighbours are same-class; class density 1/2.
- **Period cell.** A coloring-preserving translation `(u, v)` (in units of `L`) needs `u` even, so the column sublattice `{(u, v) : u even}` has index 2 in `L·Z²`. Its basis **⟨(2L, 0), (0, L)⟩** is used here: `det = 2L² = 2(3+2√2)`, holding one class-0 and one class-1 octagon (plus two gap squares). The basis is orthogonal with `|2L| ≠ |L|` → rectangular lattice kind.
- **The meeting law (the key feature — it differs from the checkerboard's at BOTH midpoint families).** At a midpoint shared by OPPOSITE-class octagons (the vertical-axis, x-neighbour midpoints — vertical shared edge, horizontal normal) the two owners fire different field angles, so their rays are NOT colinear: **eight directed arms** cross at each such point, the four line directions being {±θa, ±θb} = {50°, 70°, 110°, 130°} with consecutive-gap multiset {20°×4, 40°×2, 100°×2} (sum 360°). At a midpoint shared by SAME-class octagons (the horizontal-axis, y-neighbour midpoints — unique to the column coloring; the checkerboard has none) the two owners fire identical ray sets {90±θ}: only TWO lines pass through the midpoint, a **continuous strap** with no kink, exactly as a uniform shared midpoint merges in the `ah-oct-*` series. The diagonal octagon edges also fire rays (at 45° ± θe and 135° ± θe — for this field {5°, 85°, 95°, 175°} from class 0 and {25°, 65°, 115°, 155°} from class 1); they carry no rays of their own through the gap squares but cross them, and their intersections with the axis families complete the face-angle census below.
- **Symmetry (pmm).** Probed by brute force over (face, face, lattice-shift) triples with per-face shift matching (tolerance 1e-7; the matcher recovers all 17 mirror hits — diagonal families included — and 16 R180 hits of the landed p4m checkerboard card). The column field keeps the axis mirrors and kills the diagonals and the 4-fold: horizontal mirrors at y = kL/2 for all integers k; vertical mirrors at x = (2j+1)L/2 — odd multiples of L/2 only (a vertical mirror flips the column index, which preserves `m mod 2` exactly when the mirror sits at an odd multiple of L/2); 180° rotations at the mirror intersections (probe: 16 centers, the full 4×4 grid of mirror intersections in the probe window). No diagonal mirror and no 90° rotation: a diagonal reflection sends (0, L) ↦ (−L, 0), which is not a vector of the translation lattice ⟨(2L,0),(0,L)⟩. Point group {e, R180, σh, σv} = pmm.

## Verification

- Orbit census: **twenty-eight orbit faces per column cell** with a COMPLETE global pairing; Σ face areas = 11.656854249492374 against |det| = 11.656854249492380, relative deviation 4.6e-16 (measured ≤ 2 ulp). Corner-count histogram `{3:4, 4:8, 5:8, 8:5, 10:2, 16:1}` (160 corners).
- Interior-angle census (measured, degrees × count): 15°×8, 20°×8, 30°×8, 40°×14, 65°×8, 80°×10, 100°×18, 115°×8, 130°×4, 140°×14, 145°×16, 150°×16, 165°×8, 170°×4, 175°×16 — every value a pairwise difference of the eight line families above (the mixed-midpoint arms {50°, 70°, 110°, 130°}, the two strap families {40°, 140°} / {20°, 160°}, and the diagonal-edge rays {5°, 85°, 95°, 175°} / {25°, 65°, 115°, 155°}).
- Closure sweep: of the sixteen angle pairs swept on this lattice, only (50°, 70°) and (45°, 65°) close — the global pairing is incomplete at every other pair (the engine refuses, reported never bypassed). δ = 60 is a never-clean regime for this card (2832 odd-degree vertices in the ±5 census region, every one degree-1 — the extended field's dangling ray ends at the mixed vertical-axis midpoints; Fill refuses with the named "odd-degree" error).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs `ah-oct-50-70` (the checkerboard reading of the same field — the column coloring is a genuine rearrangement, not a re-basing artifact), vs `ah-oct-col-45-65`, and vs the rest of the series (kit `distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3(b) creative composition on the user directive 2026-12-05 ("non-checkerboard with new angle combinations") and the M295 extended-ray machinery: the octagon grid's vertical-column coloring supplies the two-coloring, the index-2 column sublattice carries the two field angles, and the mixed/same-class midpoint split gives the card its strap family — a structure the checkerboard coloring cannot produce. Built entirely from existing substrate + engine machinery (`hankin::build_cells_ray_lines`, the checkerboard module's octagon tile table); the column angle-pair construction and the two-midpoint-family meeting law are its own contribution. **Unproven status: no published validation exists for this card.**

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Checkerboard sibling (same field, other coloring axis): [`ah-oct-50-70`](ah-oct-50-70.md)
- Column sibling (the other closing pair): [`ah-oct-col-45-65`](ah-oct-col-45-65.md)
- Uniform siblings (one field angle): [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-60`](ah-oct-60.md) · [`ah-oct-30`](ah-oct-30.md) · [`ah-oct-70`](ah-oct-70.md) · [`ah-oct-80`](ah-oct-80.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-col-50-70 --mode pattern --out ah-oct-col-50-70.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*