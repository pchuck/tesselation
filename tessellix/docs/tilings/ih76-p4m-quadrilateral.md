# IH76 quadrilateral (p4m)

`ih76-p4m-quadrilateral` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p4m` · square lattice

Kaplan isohedral template IH76 — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group p4m, square lattice, one aspect, 4-vertex prototile, 1 edge orbit (I — I straight (baseline)). No parameter freedom (np = 0) — the record realizes at the Tactile defaults. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (80 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9, plus the np=0 engine smoke test. Category: primary Isohedral, secondary Laves.

## Relationship

At shipped (default) params this card renders the identical 484-cell frame as
[`ih72-pmm-quadrilateral`](ih72-pmm-quadrilateral.md): uniform gray fill, 0/484
fill-diff, identical 83,469-byte render (distinct sha256). The cards differ in what
they ARE, not how they are drawn: wallpaper-group attribution (p4m vs pmm),
shape-parameter count (np=0 vs np=1), and lattice kind (square vs rectangular).
Per the 2026-11-30 registry dedup ruling (KEEP + DOCUMENT), both remain registered
— the pmm-vs-p4m distinction is registry content, not a rendering defect. Identity
is verified at default params only (the Tactile fit that collapses the parametric
card onto this card's frame is not guaranteed at non-default parameters).

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih76-p4m-quadrilateral --mode pattern --out ih76-p4m-quadrilateral.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*