# IH82 triangle (p4m)

`ih82-p4m-triangle` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p4m` · square lattice

Kaplan isohedral template IH82 — the 1-isohedral triangle tiling on the V4.8.8 vertex config (net [4.82], dual: the truncated square), wallpaper group p4m, square lattice, four aspects, 3-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (280 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves.

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih82-p4m-triangle --mode pattern --out ih82-p4m-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*