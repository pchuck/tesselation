# 8*π/12 heavy star, 4*π/3 star & triangles

`heavy-star-tetrastar-triangle` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p4m` · square lattice

Uniform star tiling 3.3.8*π/12.4*π/3.8*π/12 (config c, topological 4.8.8): 8*_{π/12} "heavy" stars with 4*_{π/3} stars and unit triangles on the square lattice of side 1+√2 — the second square-lattice heavy-star member of the McNeill 22-form uniform-star catalogue (wave 4). The catalogue's `4^(**)π/3` factor is the `4*_{π/3}` star seen at its notch.

**Origin (honest):** published construction, not original work of this
program. Grünbaum & Shephard, *Tilings and Patterns* (1987), Table
12.3.1, p. 640; primary source Grünbaum, Miller & Shephard 1981,
"Uniform Tilings with Hollow Tiles", *The Geometric Vein: The Coxeter
Festschrift*, Springer, pp. 17–64; figure transcribed from the McNeill
22-form catalogue. Unproven in this registry: no independent
validation beyond the catalogue figure itself; the card is registered
under the Experimental browse tab (M254 staging) pending user
evaluation.

## Exact construction

All coordinates live in Q(√2,√3,√6); the code seeds are exact closed
forms (s = 1+√2):

- Lattice ⟨(0,−s), (s,0)⟩ — square, side s = 1+√2, covolume s² =
  3+2√2 (the same lattice as `heavy-star-square-triangle`).
- `8*_{π/12}` heavy star at the origin: unit edge, tips at 22.5°+45k
  with coordinates (±s/2, ±1/2) and (±1/2, ±s/2) (radius² =
  (2+√2)/2; tip angle 15°), notches at 45k with radius
  (1+√2−√3)/2 (notch wedge 60°, interior angle 300°); area exactly
  2(1+√2−√3).
- `4*_{π/3}` star centered (s/2, s/2): unit edge, notches √2/2 on the
  axes (0/90/180/270; wedge 150°, interior angle 210°), tips
  (1+√3)/2 on the diagonals (45°+90k; per-coordinate offset
  (√6+√2)/4 = cos15°; tip angle 60°); area exactly 1+√3 (=
  4·sin105°·sin30°/sin45°, the G&S star-area formula with
  sin105° = cos15°).
- 4 notch-filling triangles at the heavy star's axis notches
  (0/90/180/270): the two tips flanking each notch and the notch
  itself — unit equilateral, area √3/4 each. The heavy star's
  diagonal notches are met by the `4*_{π/3}` star's tips (60° tip
  angle into the 60° notch wedge — a deg2 (60°, 300°) vertex either
  way).
- Per-cell area identity: 2(1+√2−√3) + (1+√3) + 4·(√3/4) = 3+2√2 =
  covolume, exact over Q(√2,√3) (asserted to 1e-9 in
  `exact_area_identities`).

Vertex census per cell domain: deg2 (60°, 300°) ×8 (four axis notches
filled by triangles + four diagonal notches filled by `4*_{π/3}`
tips) + deg5 (15°, 15°, 60°, 60°, 210°) ×4 — the catalogue's
3.3.8*π/12.4*π/3.8*π/12 reading (15+15+60+60+210 = 360 at the ≥3-valent
vertices: two heavy-star tips + two triangles + one `4*_{π/3}` notch).

## Verification

- Commons SVG cross-check (`.scratch/uniform-star-wave4/verify_bce.py`):
  150/150 dedup tiles matched (the raw SVG carries 150 polygons — no
  duplicates), worst vertex deviation 1.39e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave4/verify_bce.py`, green):
  60-digit exact area identities, shoelace areas, Σ = covolume, SVG
  cross-match, vertex census, orbit closures, shifted-coverage floors.
- In-repo mirrors
  (`families/uniform/heavy_star_tetrastar_triangle.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on the widened (−15,15)² window at three shifts, ≥150
  tiles/patch (the catalogue's dedup window for this form);
  vertex-config census over [−3,3]²; symmetry orbit-closures (x-mirror,
  diagonal mirror and rot90 through the heavy-star center → p4m);
  two-render byte-identity determinism; declared metadata (p4m /
  square / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Wave-4 siblings: [heavy-star-square-triangle](heavy-star-square-triangle.md), [heavy-star-octagon-square-triangle](heavy-star-octagon-square-triangle.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling heavy-star-tetrastar-triangle --mode proto --out heavy-star-tetrastar-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*