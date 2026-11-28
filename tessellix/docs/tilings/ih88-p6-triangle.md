# IH88 triangle (p6)

`ih88-p6-triangle` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p6` · hexagonal lattice

Kaplan isohedral template IH88 — the 1-isohedral triangle tiling on the V6.6.6 vertex config (net [63], dual: the hexagonal), wallpaper group p6, hexagonal lattice, six aspects, 3-vertex prototile, 2 edge orbits (J, S — J freeform, S mirror-symmetric). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (412 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves.

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih88-p6-triangle --mode pattern --out ih88-p6-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*