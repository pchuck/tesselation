# IH38 triangle (p31m)

`ih38-p31m-triangle` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p31m` · hexagonal lattice

Kaplan isohedral template IH38 — the 1-isohedral triangle tiling on the V3.12.12 vertex config (net [3.122], dual: the truncated hexagonal), wallpaper group p31m, hexagonal lattice, six aspects, 3-vertex prototile, 2 edge orbits (J, I — J freeform, I straight (baseline)). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (422 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves.  TODO(STAGE-2 name review): the proposal-grade name `IH38 triangle (p31m)` reads tersely (the triangle family reads tersely; mathematically correct; DERIVATION.md §proposal-grade field list).

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih38-p31m-triangle --mode pattern --out ih38-p31m-triangle.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*