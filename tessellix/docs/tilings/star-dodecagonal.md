# 4*π/3 star & dodecagon

`star-dodecagonal` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p4m` · square lattice

Uniform star tiling 4*π/3 (config 12.12.4*π/3): 4-tip stars with regular dodecagons — the smallest patch of the McNeill 22-form uniform-star catalogue.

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

All coordinates live in Q(√3); the code seeds are exact closed forms
(no trigonometry for the star, the dodecagon center, or the lattice):

- Lattice ⟨(2+√3, 0), (0, −(2+√3))⟩ — square, side 2+√3, covolume
  (2+√3)² = 7+4√3.
- `4*_{π/3}` star at the origin: tips (1+√3)/2 at 0°/90°/180°/270°,
  notches √2/2 at 45°/135°/225°/315° (notch angle 210°, per the G&S
  star notation 4*_{π/3}); area exactly 1+√3 (shoelace over Q(√3)
  coordinates).
- Regular dodecagon at (−(2+√3)/2, (2+√3)/2): circumradius √(2+√3),
  vertices at 15°+30k; area 3(2+√3).
- Per-cell area identity: (1+√3) + 3(2+√3) = 7+4√3 = covolume, exact
  over Q(√3) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg3 (60°, 150°, 150°) ×4 + deg2
(150°, 210°) ×4 — the catalogue's 12.12.4*π/3 reading (150+150+60 =
360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (recon `verify_models.py`): 50/50 tiles
  matched, worst vertex deviation 1.59e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-stars/verify_stars.py`, green):
  shoelace areas, Σ = covolume, vertex census, orbit closures.
- In-repo mirrors (`families/uniform/star_dodecagonal.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on (−10,10)² at three shifts, ≥50 tiles/patch (the
  catalogue's smallest patch); vertex-config census over [−3,3]²;
  symmetry orbit-closures (x-mirror, diagonal mirror, rot90 → full
  D4 → p4m); two-render byte-identity determinism; declared metadata
  (p4m / square / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling star-dodecagonal --mode proto --out star-dodecagonal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*