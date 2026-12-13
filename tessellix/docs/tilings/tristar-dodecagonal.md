# 3*π/6 tri-star & dodecagon

`tristar-dodecagonal` · family [Uniform](../families/uniform.md) (`uniform`) · wallpaper group `p6m` · hexagonal lattice

Uniform star tiling 3*π/6 (config (12.3*π/6)², topological 3.6.3.6): 3-tip tri-stars with regular dodecagons — the hexagonal-lattice member of the McNeill 22-form uniform-star catalogue (wave 2).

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

All coordinates live in Q(√2,√3); the code seeds are exact closed
forms (t = (√6+√2)/2):

- Lattice ⟨(−t, t√3), (−t, −t√3)⟩ — hexagonal, side 2t = √6+√2
  (120° between basis vectors), covolume 2√3·t² = 6+4√3.
- `3*_{π/6}` tri-star at the origin: tips (3√2+√6)/6 at
  30°/150°/270°, notches (3√2−√6)/6 at 90°/210°/330° (tip angle 30°,
  notch angle 210°, per the G&S star notation 3*_{π/6}); area exactly
  √3/2 (shoelace over Q(√2,√3) coordinates).
- Regular dodecagon at (0, (3√2+√6)/3) = (0, 2t/√3): circumradius t,
  vertices at 30k; area 3t² = 3(2+√3).
- Second tri-star at (t, t/√3) = (t, (3√2+√6)/6): the rot-60 image
  orbit of the first (tips at 90°/210°/330°, settled by the recon's
  radius-aware orientation census); area √3/2.
- Per-cell area identity: 2·(√3/2) + 3(2+√3) = 6+4√3 = covolume,
  exact over Q(√2,√3) (asserted to 1e-9 in `exact_area_identities`).

Vertex census per cell domain: deg2 (150°, 210°) ×6 + deg4 (30°, 30°,
150°, 150°) ×3 — the catalogue's (12.3*π/6)² reading (150+30+150+30 =
360 at the ≥3-valent vertices).

## Verification

- Commons SVG cross-check (recon `verify_gn.py`): 181/181 dedup tiles
  matched (the raw SVG carries 301 polygons — a Flac duplication
  artifact, deduped first), worst vertex deviation 3.88e-05. The SVG
  is the cross-check; the in-repo tests stay exact-algebra.
- Python battery (`.scratch/uniform-star-wave2/verify_gn.py`, green):
  shoelace areas, Σ = covolume, vertex census, orbit closures.
- In-repo mirrors (`families/uniform/tristar_dodecagonal.rs` tests +
  shared `star_testkit`): exact area identities ≤1e-9; standard trio
  (`check_covers` / `check_rotated` / `check_det`); shifted-patch
  coverage on the widened (−15,15)² window at three shifts, ≥181
  tiles/patch (the catalogue's dedup window for this form);
  vertex-config census over [−3,3]²; symmetry orbit-closures (vertical
  mirror through the dodecagon center D, rot120 about the tri-star
  center, rot60 through D → p6m); two-render byte-identity
  determinism; declared metadata (p6m / hexagonal / Experimental / no
  secondary tabs).

## See also

- Family doc (catalog table + build arcs): [docs/families/uniform.md](../families/uniform.md)
- Companion star cards: [star-dodecagonal](star-dodecagonal.md), [star-octagonal](star-octagonal.md), [hexagram-hexagon-triangle](hexagram-hexagon-triangle.md), [star-square-hexagon](star-square-hexagon.md), [dodecagram-triangle](dodecagram-triangle.md), [dodecagram-triangle-square-hexagon](dodecagram-triangle-square-hexagon.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling tristar-dodecagonal --mode proto --out tristar-dodecagonal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*