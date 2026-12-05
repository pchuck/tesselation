# Extended-ray Hankin θ-field on the girih decagon grid (20)

`ah-dec-20` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cmm` · centered lattice

The registered girih decagon grid (10.6.10: regular side-1 decagons with forced bowtie infill, centered rectangular lattice ⟨(0, −2(S72+S36)), (1/2+3C36, S72+2S36)⟩, |det| = 2a³ − 5a/2 with a = 2cos 18°) with every DECAGON edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the bowtie cells, which fire no rays of their own) until it meets a ray from an adjacent decagon. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit, seeded by congruence cluster. Uniform engine field angle θ = 20° (δ = 0). The first of the four AH-DEC registers (20 / 45 / 72 / 85).

## Specification

- **Substrate.** The registered `girih-decagon` prototile table, bit-reused (the module borrows `girih_decagon()`'s cells and lattice — never copied). Per lattice cell: one decagon (area (5/2)·cot 18° = 7.694208842938133) + one bowtie (area 1.314327780297834); Σ = |det| = 9.008536623235967 exactly over K = Q(2cos 18°). Vertex figure 10.6.10: 144° + 72° + 144° = 360°. Measured edge adjacency of the decagon class: exactly ONE shared edge with each of the translates +a₁, −a₁ and +(a₁+a₂); none with ±a₂ or +(a₁−a₂).
- **The extended ray law.** Every decagon edge midpoint emits its two Hankin rays (±θe about the edge normal) plus colinear outward continuations; the classic greedy cost law is applied **globally** (no tile half-plane filter), each segment running until it meets a ray. The bowtie class stays silent (two-class emission pairs never close on this substrate — probe evidence). Engine entry: `hankin::build_cells_ray_lines`. The orbit-closure witness patches grow k = 3..=6; θ = 20° closes with a COMPLETE pairing.
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 70° here, δ = 0.

## Verification

- Scaffold completeness on the in-cell decagon: 20 rays, 10 pairs, 11 faces, COMPLETE, face partition Σ = decagon area 7.694208842938133.
- Orbit census: 8 orbit faces per lattice cell — four {76,140,148} hexagons 0.869454442283927, two {40,176,212} hexagons 0.118925221359717, one {76,140,184} octagon 1.227686339364897, one 20-gon cog {40°×10, 284°×10} 4.065182072015932; Σ = |det| within 1 ulp (kit `orbit_census`).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs the three sister registers, the landed ah-oct set, hankin-4-8-8-rosette, girih-star-cross / girih-quasiperiodic and the no-extension uniform baseline at θ = 20° (kit `distinctness_matrix`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition using existing machinery in combination (user taxonomy (b)): the girih-decagon 10.6.10 substrate table and the M295 extended-ray engine are inherited; the θ-register selection on this substrate and the decagon-only emission law are this card's own contribution. The two-angle (checkerboard) ladder on this substrate — cb(72,45), cb(45,72), cb(20,72), cb(72,20), cb(85,20) — was probed and genuinely refuses at the k = 3 closing patch (reported, not built). Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister cards, other θ registers: [`ah-dec-45`](ah-dec-45.md) · [`ah-dec-72`](ah-dec-72.md) (flagship) · [`ah-dec-85`](ah-dec-85.md)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-20 --mode pattern --out ah-dec-20.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*