# Extended-ray Hankin θ-field on the girih decagon checkerboard (85/20)

`ah-dec-85-20` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

The girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill, centered rectangular lattice, |det| = 2a³ − 5a/2 with a = 2cos 18° = 9.008536623235967) two-colored on its 2× rectangular supercell ⟨2a₁, a₂⟩ (|det| = 18.017073246471934, bit-exact doubling): one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell; the bowtie infill stays silent. Class 0 fires every decagon edge midpoint's Hankin rays **extended across the substrate** (no tile clipping) at engine field angle θ = 85° (θK 5°), class 1 at θ = 20° (θK 70°), δ = 0.

## Specification

- **Supercell lattice.** [2a₁, a₂] with the substrate basis borrowed bit-for-bit from the registered `girih-decagon` table; ×2 is a power of two, so the supercell basis and its determinant are bit-exact (kit `substrate_is_bit_identical_and_exact`). One class-0 + one class-1 decagon per cell.
- **The extended ray law.** Identical to the uniform `ah-dec` family: each ray runs globally (greedy pairing, midpoint-slot dedup, no tile clipping) until it meets a ray of an adjacent decagon; the bowtie cells fire no rays.
- **Anatomy — the sparsest of the ladder.** Twenty-four orbit faces per supercell cell: 10 quadrilaterals, 6 hexagons, 4 octagons, 2 decagons, 1 dodecagon, 1 icosagon. Σ orbit areas = |det| within **1 ulp** (budget 4.5 ulp). Signature survivals: the θe = 20 family-A 20-gon cog **4.065182072016** AND the `ah-dec-20` octagon **1.227686339365** AND the θe = 85 quadrilateral cluster **0.043779709375 ×8** (2× the `ah-dec-85` quad pin at supercell multiplicity); NEW dodecagon **0.641954801169** and two NEW decagons **0.989578556566**.
- **The absent 154-cog.** The θe = 85 class's family-C 154-cog (area 7.481532879081 in the uniform `ah-dec-85` anatomy) is **ABSENT** — its faces redistribute into the 20-class-dominated anatomy. The angle census still carries the folded family-C signature **10.00°×20 / 154.00°×20** (kit `face_censuses_match_measured_anatomy` pins the census).
- **Closure through the interior-completeness gate.** The OLD global-completeness gate refuses this card; it closes through `hankin::build_cells_ray_lines_interior` at patch k = 3. Scaffold COMPLETE on both classes (20 rays / 10 pairs / 11 faces each, exact partition).
- **Order-swap note.** cb(20, 85) was not measured as a separate ordering; the registered pair is (85, 20) as briefed. The kit pins the measured cb(20,72)/cb(45,72) swaps only.

## Verification

- Orbit census + Σ = |det| within 1 ulp; scaffold 20/10/11 COMPLETE both classes; corner histogram and 0.01°-bucketed angle census pinned (kit `orbit_census_covers_the_cell_exactly`, `face_censuses_match_measured_anatomy`).
- Determinism: two renders byte-identical; SVG pinned 155042 B / FNV-1a-64 0x96bd3ec234902484 (kit `determinism_byte_and_fnv_pins`).
- Distinctness: min 0.7142 vs the other five cards and 0.8916 vs `girih-decagon` at 480×480 (kit `distinctness_matrix`; floors recorded beside measured values).
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured 1780 odd vertices (±5 census region; NEVER_CLEAN_60 + kit `all_six_cards_refuse_delta60_fill_with_measured_counts`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: 10 geo-classes exceed the 8-slot preview palette — recorded in `shape_separation` OVER_CAPACITY + PALETTE_COLLISIONS (6 shared tones, count-pinned).

## Origin

Pillar-3 creative composition (dec-rescue job, 2026-12-05): a two-angle checkerboard composition on the registered girih-decagon substrate, built with the existing Hankin extended-ray machinery plus the interior-completeness entry; the 85/20 pairing and the redistribute-not-survive reading of the θe = 85 class are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Uniform sisters: [`ah-dec-k75`](ah-dec-k75.md) · [`ah-dec-k80`](ah-dec-k80.md) · [`ah-dec-k85`](ah-dec-k85.md)
- cb siblings: [`ah-dec-20-72`](ah-dec-20-72.md) · [`ah-dec-45-72`](ah-dec-45-72.md)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-85-20 --mode pattern --out ah-dec-85-20.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
