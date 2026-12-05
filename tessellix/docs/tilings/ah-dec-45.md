# Extended-ray Hankin θ-field on the girih decagon grid (45)

`ah-dec-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cmm` · centered lattice

The registered girih decagon grid (10.6.10: regular side-1 decagons with forced bowtie infill, centered rectangular lattice, |det| = 2a³ − 5a/2 with a = 2cos 18°) with every DECAGON edge midpoint firing its Hankin rays **extended across the substrate** (the bowtie cells fire no rays): each ray runs until it meets a ray from an adjacent decagon. Uniform engine field angle θ = 45° (δ = 0) — the self-conjugate register (θK = 45° = θe).

## Specification

- **Substrate.** The registered `girih-decagon` prototile table, bit-reused (borrowed from `girih_decagon()`, never copied). Per lattice cell: decagon 7.694208842938133 + bowtie 1.314327780297834 = |det| = 9.008536623235967 exactly; vertex figure 144° + 72° + 144° = 360°.
- **The extended ray law.** Identical to [`ah-dec-20`](ah-dec-20.md): decagon-only emission, global greedy pairing, engine entry `hankin::build_cells_ray_lines`; COMPLETE at the closing patches.
- **θ convention.** Engine angle θe = 45° from the edge normal; Kaplan's θK = 90° − θe = 45°, δ = 0.

## Verification

- Scaffold completeness on the in-cell decagon: 20 rays, 10 pairs, 11 faces, COMPLETE, exact partition.
- Orbit census: 8 orbit faces per lattice cell — four {90,126,198} hexagons 0.482583307333039, two {90,126,162} hexagons 0.252470400308965, one {90,126,234} octagon 0.765960562215779, one 20-gon cog {90°×10, 234°×10} 5.807302031070095; Σ = |det| within 2 ulp (kit `orbit_census`).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs the three sister registers, the landed ah-oct set, hankin-4-8-8-rosette, girih-star-cross / girih-quasiperiodic and the no-extension uniform baseline at θ = 45° (kit `distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition using existing machinery in combination (user taxonomy (b)): as [`ah-dec-20`](ah-dec-20.md) — the substrate table and extended-ray engine are inherited; the register choice and emission law are this card's own. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister cards, other θ registers: [`ah-dec-20`](ah-dec-20.md) · [`ah-dec-72`](ah-dec-72.md) (flagship) · [`ah-dec-85`](ah-dec-85.md)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-45 --mode pattern --out ah-dec-45.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*