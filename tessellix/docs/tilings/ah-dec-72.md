# Extended-ray Hankin θ-field on the girih decagon grid (parametric θ, default 72°)

`ah-dec-72` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cmm` · centered lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated girih-decagon field (engine entry
> `hankin_dec_field::cells_for_angle`): parameter `theta` (uniform engine
> field angle θe, declared 20°–85° at 1° steps — the registered 72 is off
> the 5° grid, hence the 1° step — default 72°). Measured 2026-12-15
> (sweep battery, 1° ladder): 65 of 66 points close; the single refusal
> is θe = 36.0° (flanked by closers at 35°/37°), answered with the honest
> message. It ABSORBS the former
> `ah-dec-20`, `ah-dec-45` and `ah-dec-85` registers: the carrier reproduces
> each bit-identically at its θe (pinned by the `ah_param` identity tests),
> and the default register renders byte-identically to the pre-consolidation
> card.

**FLAGSHIP** register of the AH-DEC family: the registered girih decagon grid (10.6.10, centered rectangular lattice, |det| = 2a³ − 5a/2 with a = 2cos 18°) with every DECAGON edge midpoint firing its Hankin rays **extended across the substrate** (the bowtie cells fire no rays), at uniform engine field angle θ = 72° (δ = 0). The central face closes into a **regular decagon** — ten 144° angles, every side sin 72°, area (5/2)·cot 18°·sin² 72° — ringed by its {10/3} girih rosette companions.

## Specification

- **Substrate.** The registered `girih-decagon` prototile table, bit-reused (borrowed from `girih_decagon()`, never copied). Per lattice cell: decagon 7.694208842938133 + bowtie 1.314327780297834 = |det| = 9.008536623235967 exactly; vertex figure 144° + 72° + 144° = 360°.
- **The extended ray law.** Identical to the former `ah-dec-20` register (absorbed wave-2; this carrier's θe = 20°): decagon-only emission, global greedy pairing, engine entry `hankin::build_cells_ray_lines`; COMPLETE at the closing patches.
- **θ convention.** Engine angle θe = 72° from the edge normal; Kaplan's θK = 90° − θe = 18°, δ = 0.
- **The flagship closure.** The central orbit face is a regular decagon of side sin 72° = 0.9510565162951535 (measured spread 3.3e-16) and area (5/2)·cot 18°·sin² 72° = 6.959477277572542 (measured diff 2.7e-15) — the kit's exact-arithmetic gate (`flagship_theta72_closes_a_regular_decagon`). Its {10/3} girih rosette companions: 2× gnomon triangle {36°, 36°, 108°} area 0.164290972537229, 4× kite {36°, 36°, 36°, 252°} area 0.203074810145566, 2× hexagon {72°, 108°, 108°, 144°, 144°, 144°} area 0.454089080003352.

## Verification

- Scaffold completeness on the in-cell decagon: 20 rays, 10 pairs, 11 faces, COMPLETE, exact partition.
- Orbit census: 9 orbit faces per lattice cell (the regular decagon + 2 gnomons + 4 kites + 2 hexagons); Σ = |det| within 1 ulp (kit `orbit_census` + `flagship_theta72_closes_a_regular_decagon`).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs the three sister registers, the landed ah-oct set, hankin-4-8-8-rosette, girih-star-cross / girih-quasiperiodic and the no-extension uniform baseline at θ = 72° (kit `distinctness_matrix`; the 72-vs-85 pair carries a calibrated 0.05 floor — both registers are dominated by a large similar-area central face).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition using existing machinery in combination (user taxonomy (b)), strongest form: the substrate table and extended-ray engine are inherited, but the θe = 72° register on this substrate was selected for its exact regular-decagon closure — a novel derivation on inherited machinery, pinned to exact arithmetic. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister registers: this carrier's θe = 20°, 45°, 85° (the former `ah-dec-20` / `ah-dec-45` / `ah-dec-85` cards, absorbed wave-2)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-72 --mode pattern --out ah-dec-72.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*