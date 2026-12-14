# 8*π/12 heavy star, octagon, squares & triangles

`heavy-star-octagon-square-triangle` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p4m` · square lattice (45°-rotated)

Uniform star tiling 3.4.8.3.8*π/12 (config e, topological 4.8.8): 8*_{π/12} "heavy" stars with regular octagons, unit squares and unit triangles on the 45°-rotated square lattice of side 2+√2 — the rotated-lattice heavy-star member of the McNeill 22-form uniform-star catalogue (wave 4).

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

All coordinates live in Q(√2,√3) (the √3 terms cancel in the area
identity); the code seeds are exact closed forms (s = 1+√2):

- Lattice ⟨(−s, s), (s, s)⟩ — square, side s·√2 = 2+√2, rotated 45°
  w.r.t. the forms b/c axes, covolume (2+√2)² = 6+4√2.
- `8*_{π/12}` heavy star at the origin: unit edge, tips at 22.5°+45k
  with coordinates (±s/2, ±1/2) and (±1/2, ±s/2) (radius² =
  (2+√2)/2; tip angle 15°), notches at 45k with radius
  (1+√2−√3)/2 (notch wedge 60°, interior angle 300°); area exactly
  2(1+√2−√3).
- 8 notch-filling triangles: the two tips flanking each notch of the
  heavy star — unit equilateral (unit edge length), area √3/4 each
  (the triangle corner exactly fills the 60° notch wedge; star +
  triangle then form a deg2 (60°, 300°) vertex).
- 2 unit squares (area 1 each): diamond orientation, circumradius
  1/√2, centers (s/2, s/2) and (s/2, −s/2).
- 1 regular octagon (area 2(1+√2) = 2√2·Rt²): center (s, 0),
  circumradius Rt = √((2+√2)/2) — the heavy star's tip radius —
  vertices at 22.5°+45k, i.e. exactly the star's tip offsets;
  interior angle 135°.
- Per-cell area identity: 2(1+√2−√3) + 8·(√3/4) + 2 + 2(1+√2) =
  6+4√2 = covolume, exact over Q(√2) — the √3 terms cancel (asserted
  to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg2 (60°, 300°) ×8 (all eight
heavy-star notches filled by triangle corners) + deg5 (15°, 60°, 60°,
90°, 135°) ×8 — the catalogue's 3.4.8.3.8*π/12 reading (15+60+60+90+135
= 360 at the ≥3-valent vertices: one heavy-star tip + two triangles +
one square corner + one octagon corner).

## Verification

- Commons SVG cross-check (`.scratch/uniform-star-wave4/verify_bce.py`):
  384/384 dedup tiles matched (the raw SVG carries 384 polygons — no
  duplicates), worst vertex deviation 1.85e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave4/verify_bce.py`, green):
  60-digit exact area identities, shoelace areas, Σ = covolume, SVG
  cross-match, vertex census, orbit closures, shifted-coverage floors.
- In-repo mirrors
  (`families/uniform/heavy_star_octagon_square_triangle.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on the widened (−15,15)² window at three shifts, ≥384
  tiles/patch (the catalogue's dedup window for this form);
  vertex-config census over [−3,3]²; symmetry orbit-closures (x-mirror,
  diagonal mirror and rot90 through the heavy-star center → p4m; the
  rot-45 lattice maps (−s,s) ↦ (−s,−s) = 0·(−s,s) − 1·(s,s), so all
  three generators preserve it); two-render byte-identity determinism;
  declared metadata (p4m / square / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Wave-4 siblings: [heavy-star-square-triangle](heavy-star-square-triangle.md), [heavy-star-tetrastar-triangle](heavy-star-tetrastar-triangle.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling heavy-star-octagon-square-triangle --mode proto --out heavy-star-octagon-square-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*