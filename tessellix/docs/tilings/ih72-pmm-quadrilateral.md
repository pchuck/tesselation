# IH72 quadrilateral (pmm)

`ih72-pmm-quadrilateral` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `pmm` · rectangular lattice

Kaplan isohedral template IH72 — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmm, rectangular lattice, one aspect, 4-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). Shipped: 1 freeform parameter(s) pinned as exact decimals of the fitted Tactile default(s), max residual 8.882e-17. Verified by the shipped battery: the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 lattice window (80 interior pairings, bit-exact up to direction), the exact pairing-D census, aspect-symmetry, and transcription spot-checks to 1e-9. Category: primary Isohedral, secondary Laves.

## Relationship

At shipped (default) params this card renders the identical 484-cell frame as
[`ih76-p4m-quadrilateral`](ih76-p4m-quadrilateral.md): uniform gray fill, 0/484
fill-diff, identical 83,469-byte render (distinct sha256). The cards differ in what
they ARE, not how they are drawn: wallpaper-group attribution (pmm vs p4m),
shape-parameter count (np=1 vs np=0), and lattice kind (rectangular vs square).
Per the 2026-11-30 registry dedup ruling (KEEP + DOCUMENT), both remain registered
— the pmm-vs-p4m distinction is registry content, not a rendering defect. Identity
is verified at default params only (the Tactile fit that collapses this card onto
the np=0 frame is not guaranteed at non-default parameters).

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih72-pmm-quadrilateral --mode pattern --out ih72-pmm-quadrilateral.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*