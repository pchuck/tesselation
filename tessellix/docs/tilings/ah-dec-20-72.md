# Extended-ray Hankin θ-field on the girih decagon checkerboard (parametric θa/θb, defaults 20°/72°)

`ah-dec-20-72` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated girih-decagon checkerboard (engine entry
> `hankin_dec_field::cells_cb`, interior gate k = 3): parameters
> `theta_a`/`theta_b` (the two class engine field angles, declared 20°–85°
> at 1° steps over both, defaults 20°/72°). Measured 2026-12-15 (sweep
> battery, 5° grid + the register pairs, 199 pairs): 111 close — a
> strongly ASYMMETRIC corridor (θa ≤ 35 closes for θb ≥ 60; θa = 85
> closes for every θb ≤ 80; near-diagonal pairs such as (20, 20),
> (45, 45), (70, 70) refuse); all three registered pairs close; refusals
> answer with the honest message. It ABSORBS the former
> `ah-dec-45-72` and `ah-dec-85-20` registers: the carrier reproduces each
> bit-identically at its (θa, θb) pair (pinned by the `ah_param` identity
> tests), and the default register renders byte-identically to the
> pre-consolidation card.

The girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill, centered rectangular lattice ⟨(0, −2(S72+S36)), (1/2+3C36, S72+2S36)⟩, |det| = 2a³ − 5a/2 with a = 2cos 18° = 9.008536623235967) two-colored on its 2× rectangular supercell ⟨2a₁, a₂⟩ (|det| = 2(2a³ − 5a/2) = 18.017073246471934, bit-exact doubling): one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell — the documented 2-coloring of the decagon's measured edge adjacency; the bowtie infill stays silent. Class 0 fires every decagon edge midpoint's Hankin rays **extended across the substrate** (no tile clipping) at engine field angle θ = 20° (θK 70°), class 1 at θ = 72° (θK 18°), δ = 0.

## Specification

- **Supercell lattice.** [2a₁, a₂] with the substrate basis a₁, a₂ borrowed bit-for-bit from the registered `girih-decagon` table; ×2 is a power of two, so the supercell basis and its determinant are bit-exact (kit `substrate_is_bit_identical_and_exact`). One class-0 + one class-1 decagon per cell.
- **The extended ray law.** Identical to the uniform `ah-dec` family: each ray runs globally (greedy pairing, midpoint-slot dedup, no tile clipping) until it meets a ray of an adjacent decagon; the bowtie cells fire no rays.
- **Anatomy.** Thirty-one orbit faces per supercell cell — 8 triangles, 10 quadrilaterals, 6 pentagons, 4 hexagons, 1 octagon, 1 decagon, 1 icosagon. Σ orbit areas = |det| within **0 ulp** (exact). Signature survivals at full supercell multiplicity: the θe = 20 family-A 20-gon cog **4.065182072016** (the `ah-dec-20` cog pin — the θe = 20 class keeps its family-A cog whole) AND the θe = 72 gnomon triangles **0.164290972537 ×4** (the `ah-dec-72` gnomon pin — 2 gnomons per primitive cell × 2 cells), plus a NEW decagon **0.7672528223424226**.
- **Honest negative.** The θe = 72 uniform's flagship regular-decagon central face (area (5/2)·cot 18°·sin² 72°) does **NOT** survive two-angle mixing — the mixed field re-solves the 72-class rosette around the 20-class anatomy. No flagship claim is made (the kit pins the negative).
- **Closure through the interior-completeness gate.** The OLD global-completeness gate refuses this card (all five ladder orderings measured); it closes through `hankin::build_cells_ray_lines_interior` at patch k = 3. Scaffold COMPLETE on both classes (20 rays / 10 pairs / 11 faces each, exact partition).
- **Order-swap note.** cb(72, 20) is the SAME geometry (class-role relabeling — measured congruence: equal face counts, equal corner histograms, sorted areas within 4.4e-15), so it is not a separate card (kit `order_swaps_are_the_same_geometry`).

## Verification

- Orbit census + Σ = |det| within 0 ulp; scaffold 20/10/11 COMPLETE both classes; corner histogram and 0.01°-bucketed angle census pinned (kit `orbit_census_covers_the_cell_exactly`, `face_censuses_match_measured_anatomy`).
- Determinism: two renders byte-identical; SVG pinned 155935 B / FNV-1a-64 0xe854a1dd9806f2fc (kit `determinism_byte_and_fnv_pins`).
- Distinctness: min 0.7142 vs the other five cards and 0.8369 vs `girih-decagon` at 480×480 (kit `distinctness_matrix`; floors recorded beside measured values).
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured 1762 odd vertices (±5 census region; NEVER_CLEAN_60 + kit `all_six_cards_refuse_delta60_fill_with_measured_counts`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: 13 geo-classes exceed the 8-slot preview palette — recorded in `shape_separation` OVER_CAPACITY + PALETTE_COLLISIONS (6 shared tones, count-pinned).

## Origin

Pillar-3 creative composition (dec-rescue job, 2026-12-05): a two-angle checkerboard composition on the registered girih-decagon substrate, built with the existing Hankin extended-ray machinery plus the interior-completeness entry; the supercell 2-coloring and the signature-survival reading are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Uniform sister: [`ah-dec-k75`](ah-dec-k75.md) (whose θK = 80°/85° absorbed the former `ah-dec-k80` / `ah-dec-k85` cards)
- cb sister registers: this carrier's (θa, θb) = (45°, 72°) and (85°, 20°) (the former `ah-dec-45-72` / `ah-dec-85-20` cards, absorbed wave-2)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-20-72 --mode pattern --out ah-dec-20-72.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
