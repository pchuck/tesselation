# 4*π/4 star & octagon

`star-octagonal` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p4m` · square lattice

Uniform star tiling 4*π/4 (config (8.4*π/4)²): 4-tip stars with regular octagons on a 45°-rotated square lattice — the second periodic member of the McNeill 22-form uniform-star catalogue.

**Origin (honest):** published construction, not original work of this
program. Grünbaum & Shephard, *Tilings and Patterns* (1987), Table
12.3.1, p. 640; primary source Grünbaum, Miller & Shephard 1981,
"Uniform Tilings with Hollow Tiles", *The Geometric Vein: The Coxeter
Festschrift*, Springer, pp. 17–64; figure transcribed from the McNeill
22-form catalogue. Unproven in this registry: no independent
validation beyond the catalogue figure itself; the card is registered
under the Experimental browse tab (M254 staging) pending user
evaluation.

**Not** the dense {8/3} octagram: this is the catalogue's edge-to-edge
4*_{π/4} star (notch angle 225°). The dense true-star forms {8/3,8}
and {12/5,12} have no periodic realization (GMS 1981) and are not
buildable here.

## Exact construction

All coordinates live in Q(√2); the code seeds are exact closed forms:

- Lattice ⟨(−s, s), (−s, −s)⟩ with s = √(2+√2) — square (the basis is
  the standard square basis rotated 45°), covolume |det| = 2s² =
  4+2√2.
- `4*_{π/4}` star at the origin: tips √((2+√2)/2) at
  45°/135°/225°/315°, notches √((2−√2)/2) at 0°/90°/180°/270° (notch
  angle 225°, per the G&S star notation 4*_{π/4}); area exactly 2
  (star-polygon area formula 4·sin(112.5°)·sin(22.5°)/sin(45°) = 2).
- Regular octagon at (s, 0): circumradius √((2+√2)/2) (the same value
  as the star's tip radius), vertices at 45k; area 2√2·R² = 2(1+√2).
- Per-cell area identity: 2 + 2(1+√2) = 4+2√2 = covolume, exact over
  Q(√2) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg4 (45°, 45°, 135°, 135°) ×2 + deg2
(135°, 225°) ×4 — the catalogue's (8.4*π/4)² reading (2×(135+45) =
360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (recon `verify_models.py`): 100/100 tiles
  matched, worst vertex deviation 2.92e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-stars/verify_stars.py`, green):
  shoelace areas, Σ = covolume, vertex census, orbit closures.
- In-repo mirrors (`families/uniform/star_octagonal.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on (−9,9)² at three shifts, ≥100 tiles/patch; vertex-config
  census over [−3,3]²; symmetry orbit-closures (x-mirror, rot90 → D4 →
  p4m); two-render byte-identity determinism; declared metadata (p4m /
  square / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling star-octagonal --mode proto --out star-octagonal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*