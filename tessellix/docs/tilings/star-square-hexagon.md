# 4*π/6 star, squares & hexagons

`star-square-hexagon` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p4m` · square lattice

Uniform star tiling 4*π/6 (config 4.6.4*π/6.6, topological 4.4.4.4): 4-tip stars with unit squares and unit hexagons — the square-lattice 4-star member of the McNeill 22-form uniform-star catalogue (wave 2).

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

All coordinates live in Q(√3); the code seeds are exact closed forms:

- Lattice ⟨(1+√3, 0), (0, −(1+√3))⟩ — square, side 1+√3, covolume
  (1+√3)² = 4+2√3.
- `4*_{π/6}` star at the origin: tips √6/2 at 45°/135°/225°/315°
  (coordinates (±√3/2, ±√3/2)), notches (√3−1)/2 at 0°/90°/180°/270°
  (tip angle 30°, notch angle 240°, per the G&S star notation
  4*_{π/6}); area exactly 3−√3 (shoelace over Q(√3) coordinates).
- Hexagon A at ((1+√3)/2, 0): circumradius 1, vertices at 60k; area
  3√3/2.
- Unit square at ((1+√3)/2, (1+√3)/2): side 1, vertices ±1/2 about the
  center; area 1.
- Hexagon B at (0, −(1+√3)/2): circumradius 1, vertices at 30°+60k —
  hexB is rotated 30° relative to hexA (the two hexagon orbits of the
  p4m cell, settled by the recon's radius-aware orientation census);
  area 3√3/2.
- Per-cell area identity: (3−√3) + 2·(3√3/2) + 1 = 4+2√3 = covolume,
  exact over Q(√3) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg2 (120°, 240°) ×4 + deg4 (30°, 90°,
120°, 120°) ×4 — the catalogue's 4.6.4*π/6.6 reading (30+90+120+120 =
360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (recon `verify_gn.py`): 121/121 tiles
  matched, worst vertex deviation 1.71e-05. The SVG is the
  cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave2/verify_gn.py`, green):
  shoelace areas, Σ = covolume, vertex census, orbit closures.
- In-repo mirrors (`families/uniform/star_square_hexagon.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on (−10,10)² at three shifts, ≥121 tiles/patch (the
  catalogue's patch for this form); vertex-config census over [−3,3]²;
  symmetry orbit-closures (x-mirror, diagonal mirror, rot90 → full
  D4 → p4m, anchored at the star center); two-render byte-identity
  determinism; declared metadata (p4m / square / Experimental / no
  secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling star-square-hexagon --mode proto --out star-square-hexagon.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*