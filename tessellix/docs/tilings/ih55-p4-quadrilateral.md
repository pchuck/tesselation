# IH55 quadrilateral (p4)

`ih55-p4-quadrilateral` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p4` · square lattice

Kaplan isohedral template IH55 — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4, square lattice, four aspects, 4-vertex prototile, 2 edge orbits (J, J — J freeform). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. The vertex set carries unavoidable extra geometric symmetry (und = 8; exact c1 vertex set); with the canonical letter arc the drawn marking over-realizes (decisive stabilizer 4 against the Kaplan tilesym c1 of order 1), so the card ships a per-class asymmetric variant arc within the letter family (the shipped IH7/IH10 precedent), realizing dec 1 at the pinned defaults (FITTING-PLAN §4 honest-stop 4). Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (360 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves.

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih55-p4-quadrilateral --mode pattern --out ih55-p4-quadrilateral.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*