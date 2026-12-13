# {12/5} dodecagram & triangles

`dodecagram-triangle` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p6m` · hexagonal lattice

Uniform star tiling 3.3.3.12*π/6.3.3.12*π/6 (config 3.3.3.12*_{π/6}.3.3.12*_{π/6}, topological 3.12.12): {12/5} dodecagrams with unit triangles — the hexagonal-lattice member of the McNeill 22-form uniform-star catalogue (wave 3).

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
(s = 2+√3):

- Lattice ⟨(−s√3/2, −s/2), (s√3/2, −s/2)⟩ — hexagonal, side s = 2+√3
  (120° between basis vectors), covolume s²√3/2 = (12+7√3)/2.
- `12*_{π/6}` dodecagram ({12/5}) at the origin: unit edge, tips
  (√6+√2)/2 at 15°+30k, notches 1 at 30k (tip angle 30°, notch angle
  300°, per the G&S star notation 12*_{π/6}); area exactly 6
  (12·R_tip·sin15°).
- 12 valley triangles: the two tips flanking each notch of the
  dodecagram — unit equilateral (unit edge length), area √3/4 each.
- 2 interstitial triangles (a rot180 pair): each spans two tips of the
  origin star and a tip of the star one lattice step away (#1: tips
  285°/315° of the origin star + tip 195° of the star at b₂); unit
  equilateral, area √3/4 each.
- Per-cell area identity: 14·(√3/4) + 6 = (12+7√3)/2 = covolume,
  exact over Q(√3) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg2 (60°, 300°) ×12 + deg7 (30°, 30°,
60°, 60°, 60°, 60°, 60°) ×6 — the catalogue's
3.3.3.12*π/6.3.3.12*π/6 reading (3×60+30+2×60+30 = 360 at the ≥3-valent
vertices).

## Verification

- Commons SVG cross-check (`.scratch/uniform-star-wave3/verify_ad.py`):
  433/433 dedup tiles matched (the raw SVG carries duplicate polygons
  — a Flac artifact, deduped first), worst vertex deviation 4.78e-05.
  The SVG is the cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave3/verify_ad.py`, green):
  shoelace areas, Σ = covolume, SVG cross-match, vertex census, orbit
  closures, shifted-coverage floors.
- In-repo mirrors (`families/uniform/dodecagram_triangle.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on the widened (−15,15)² window at three shifts, ≥433
  tiles/patch (the catalogue's dedup window for this form);
  vertex-config census over [−3,3]²; symmetry orbit-closures (x- and
  y-mirrors through the dodecagram center, rot60/rot120/rot180 about
  the center → p6m); two-render byte-identity determinism; declared
  metadata (p6m / hexagonal / Experimental / no secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [tristar-dodecagonal](tristar-dodecagonal.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling dodecagram-triangle --mode proto --out dodecagram-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*