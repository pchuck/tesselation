# {6/2} hexagram, hexagons & triangles

`hexagram-hexagon-triangle` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p6m` · hexagonal lattice

Uniform star tiling 3.6.6*π/3.6: the {6/2} hexagram with three unit hexagons and two triangles — the p6m representative of the McNeill 22-form uniform-star catalogue.

**Origin (honest):** published construction, not original work of this
program. Grünbaum & Shephard, *Tilings and Patterns* (1987), Table
12.3.1, p. 640; primary source Grünbaum, Miller & Shephard 1981,
"Uniform Tilings with Hollow Tiles", *The Geometric Vein: The Coxeter
Festschrift*, Springer, pp. 17–64; figure transcribed from the McNeill
22-form catalogue. Unproven in this registry: no independent
validation beyond the catalogue figure itself; the card is registered
under the Experimental browse tab (M254 staging) pending user
evaluation.

**Not** a duplicate of the islamic hexagram card (`hexagram.rs`, the
(6.6*π/3)² = `(6.6*_{π/3})²` form): that card has NO triangles and a
different cell. The catalogue's `j` form is that duplicate and is
excluded from this landing; `f` — hexagram + hexagons + triangles on
the 120° hexagonal lattice — is distinct.

## Exact construction

All coordinates live in Q(√3); the code seeds are exact closed forms:

- Lattice ⟨(−2, 2√3), (2, 2√3)⟩ — hexagonal (120° between basis
  vectors), side 4, covolume |det| = 8√3.
- {6/2} hexagram at the origin: tips √3 at 30°+60k, notches 1 at
  60°+60k (the star polygon {6/2}: two overlapping unit triangles);
  area 3√3.
- Three unit hexagons (circumradius 1, vertices at 60k) at (2,0),
  (1,√3), (−1,√3); area 3√3/2 each.
- Two triangles (circumradius 1/√3, side 1) at (2,−2√3/3) pointing
  down and (2,2√3/3) pointing up; area √3/4 each.
- Per-cell area identity: 3√3 + 3·(3√3/2) + 2·(√3/4) = 8√3 =
  covolume, exact over Q(√3) (asserted to 1e-9 in
  `exact_area_identities`).

Vertex census per cell domain: deg4 (60°, 60°, 120°, 120°) ×6 + deg2
(120°, 240°) ×6 — the catalogue's 3.6.6*π/3.6 reading (60+120+60+120 =
360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (recon `verify_models.py`): 127/127 tiles
  matched, worst vertex deviation 1.76e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-stars/verify_stars.py`, green):
  shoelace areas, Σ = covolume, vertex census, orbit closures.
- In-repo mirrors (`families/uniform/hexagram_hexagon_triangle.rs`
  tests + shared `star_testkit`): exact area identities ≤1e-9;
  standard trio (`check_covers` / `check_rotated` / `check_det`);
  shifted-patch coverage on (−9,9)² at three shifts, ≥127 tiles/patch;
  vertex-config census over [−2,2]²; symmetry orbit-closures
  (y-mirror, rot60 → D6 → p6m); two-render byte-identity determinism;
  declared metadata (p6m / hexagonal / Experimental / no secondary
  tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- The islamic hexagram card (a different tiling): [hexagram](hexagram.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling hexagram-hexagon-triangle --mode proto --out hexagram-hexagon-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*