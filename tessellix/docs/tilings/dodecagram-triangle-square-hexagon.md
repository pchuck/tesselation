# {12/5} dodecagram, triangles, squares & hexagons

`dodecagram-triangle-square-hexagon` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p6m` · hexagonal lattice

Uniform star tiling 3.4.6.3.12*π/6 (config 3.4.6.3.12*_{π/6}, topological 4.6.12): {12/5} dodecagrams with unit triangles, squares and hexagons — the hexagonal-lattice member of the McNeill 22-form uniform-star catalogue (wave 3).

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
(s = 3+√3):

- Lattice ⟨(−s√3/2, s/2), (s√3/2, s/2)⟩ — hexagonal, side s = 3+√3
  (120° between basis vectors), covolume s²√3/2 = 9+6√3.
- `12*_{π/6}` dodecagram ({12/5}) at the origin: unit edge, tips
  (√6+√2)/2 at 15°+30k, notches 1 at 30k (tip angle 30°, notch angle
  300°, per the G&S star notation 12*_{π/6}); area exactly 6
  (12·R_tip·sin15°).
- 12 valley triangles: the two tips flanking each notch of the
  dodecagram — unit equilateral (unit edge length), area √3/4 each.
- 3 unit squares (area 1 each): centers (s/2)·u(90°+120k) — a rot120
  orbit about the origin; vertices at 45°+30k+90m about each center
  (side 1, Q(√3) offsets (√3±1)/4).
- 2 unit hexagons (circumradius 1, area 3√3/2 each): centers
  (1+√3)·u(−60°) and (1+√3)·u(120°) — a rot180 pair about the origin;
  vertices at 30°+60k about each center.
- Per-cell area identity: 12·(√3/4) + 3·1 + 2·(3√3/2) + 6 = 9+6√3 =
  covolume, exact over Q(√3) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg2 (60°, 300°) ×12 + deg5 (30°, 60°,
60°, 90°, 120°) ×12 — the catalogue's 3.4.6.3.12*π/6 reading
(60+90+120+60+30 = 360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (`.scratch/uniform-star-wave3/verify_ad.py`):
  523/523 dedup tiles matched (the raw SVG carries duplicate polygons
  — a Flac artifact, deduped first), worst vertex deviation 3.03e-05.
  The SVG is the cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave3/verify_ad.py`, green):
  shoelace areas, Σ = covolume, SVG cross-match, vertex census, orbit
  closures, shifted-coverage floors.
- In-repo mirrors
  (`families/uniform/dodecagram_triangle_square_hexagon.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on the widened (−15,15)² window at three shifts, ≥523
  tiles/patch (the catalogue's dedup window for this form);
  vertex-config census over [−3,3]²; symmetry orbit-closures (x- and
  y-mirrors through the dodecagram center, rot60/rot120/rot180 about
  the center → p6m); two-render byte-identity determinism; declared
  metadata (p6m / hexagonal / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle](dodecagram-triangle.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling dodecagram-triangle-square-hexagon --mode proto --out dodecagram-triangle-square-hexagon.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*