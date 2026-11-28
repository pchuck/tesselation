# IH77 triangle (p6m)

`ih77-p6m-triangle` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p6m` · hexagonal lattice

Kaplan isohedral template IH77 — the 1-isohedral triangle tiling on the V4.6.12 vertex config (net [4.6.12], dual: the truncated trihexagonal), wallpaper group p6m, hexagonal lattice, twelve aspects, 3-vertex prototile, 3 edge orbits (I, I, I — I straight (baseline)). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (824 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves, the [4.6.12] net is unique among the 81 isohedral types.

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih77-p6m-triangle --mode pattern --out ih77-p6m-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*