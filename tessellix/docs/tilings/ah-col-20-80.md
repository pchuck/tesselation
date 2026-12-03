# Hankin theta-field extreme columns (6³, 20/80)

`ah-col-20-80` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p2` · rectangular lattice

Two-angle contact-angle field on the regular hexagonal (6³) substrate — the extreme-columns member of the 6³ theta-field family. Column coloring c(m,n) = m mod 2: even columns at Kaplan contact angle θK = 20° (engine θe = 90° − 20° = 70°), odd columns at θK = 80° (engine θe = 90° − 80° = 10°), single-point contacts (δ = 0.0). Supercell basis ⟨(3, √3), (0, √3)⟩ with two hexagons per unit cell — class 0 at in-cell (0, 0), class 1 at in-cell (3/2, √3/2) (world offsets (0,0) and (3/2, √3/2)); each class built by the ported Hankin inference engine on its own shifted unit hexagon. The render is **ray-only** (substrate-suppression directive 2026-12-02): the paired rays of every instance are arranged jointly and the substrate hexagon boundary curves are dropped, so stitch faces that shared a hexagon edge merge across the substrate. The per-class stitch faces are construction scaffolding: class 0 — 6 quads (area 0.075192 each, angles 120°/20°/200°/20°) + one 12-gon core (area 2.146925, alternating 160°/140°); class 1 — 6 quads (area 0.331707 each, angles 120°/80°/80°/80°) + one 12-gon core (area 0.607834, alternating 20°/280°). What is emitted per supercell (det 3√3) is exactly 6 ray-face orbits: the 12-gon cores 2.146925 and 0.607834, 2 hexagons 0.738606 (two class-1 quads + one class-0 quad merged), 2 hexagons 0.482091 (two class-0 quads + one class-1 quad merged), filling the cell exactly once (Σ areas = |det|, engine-asserted). Seeds are congruence clusters (4 shape colors, the classic Hankin presentation). Both classes complete with partition-exact scaffold faces (Σ areas = tile area to < 1e-9 at each angle). Wallpaper group P2 (180° rotation about each hexagon centre — probed true for both classes; mirrors probed false); rectangular lattice kind (the supercell basis ⟨(3, √3), (0, √3)⟩ measures as Rectangular: orthogonal certificate u = (3, 0), v = (0, √3), |u|² = 9 ≠ |v|² = 3, and no equal-length 60°/120° basis exists in the lattice; the 2-hex supercell is a rectangular supercell over the underlying hexagonal (6³) substrate). Scaffold min face area 7.519187e-2 (class 0) / 3.317070e-1 (class 1), min interior angle 20.0° — no slivers at either angle.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Nearby two-point/motif siblings: [docs/tilings/hankin-hex-two-point.md](hankin-hex-two-point.md), [docs/tilings/hankin-hex-motifs.md](hankin-hex-motifs.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-col-20-80 --mode proto --out ah-col-20-80.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
