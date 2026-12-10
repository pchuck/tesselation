# Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (θK 80)

`ah-dec-k80` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cmm` · centered lattice

Girih decagon grid — the registered `girih-decagon` prototile substrate (regular side-1 decagons with forced bowtie infill, 10.6.10 vertex figure, centered rectangular lattice, |det| = 2a³ − 5a/2 with a = 2cos 18° = 9.008536623235967) — with every decagon edge midpoint firing its Hankin rays **extended across the substrate** (the bowtie cells fire no rays) at the **Kaplan contact angle θK = 80°** = engine field angle **θe = 10°** (δ = 0). One step down the family-A ladder from [`ah-dec-k75`](ah-dec-k75.md): splayed X crossings at every shared decagon-edge midpoint (the ray lines meet at 2θ = 20° and 160°).

## Specification

- **Substrate.** Bit-identical borrow of the registered `girih-decagon` basis (kit pins the borrow at the bit level); per lattice cell: 1 decagon (area (5/2)·cot 18° = 7.694208842938133) + 1 bowtie; Σ = |det| exactly; vertex figure 144° + 72° + 144° = 360°.
- **The extended ray law.** Identical to the uniform `ah-dec` family: each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, midpoint-slot dedup, no tile clipping). The family-A cog's {2θe ×10, (324−2θe) ×10} = {20°×10, 304°→56°×10} angle signature (folded convention) is census-verified.
- **Anatomy.** Eight orbit faces per lattice cell — two sliver hexagons **0.063261670650**, four large hexagons **1.158521778254**, one octagon **1.541281563325**, one 20-gon cog {20°×10, 56°×10} **2.706644605595**. Σ orbit areas = |det| within **1 ulp** (budget 4.5 ulp). The ladder continues: cog 3.4774 (θe 15) → 2.7066 (θe 10) → 1.6323 (θe 5); large hexagons and octagon move the other way.
- **Closure through the interior-completeness gate.** The DEFAULT global-completeness gate refuses this shallow register with `hankin: extended-ray pairing incomplete at closing patch k = 3` (rim-layer stranding, measured by dec-probe2 to live outside the inner ±(k−1) box while the orbit census closes exactly). The card closes through `hankin::build_cells_ray_lines_interior` at patch k = 3, same anatomy and closure as [`ah-dec-k75`](ah-dec-k75.md). Scaffold 20 rays / 10 pairs / 11 faces COMPLETE with an exact partition.

## Verification

- Orbit census: 8 faces {6:6, 8:1, 20:1}; Σ = |det| within 1 ulp; angle census pinned bucket-for-bucket (kit `orbit_census_covers_the_cell_exactly`, `face_censuses_match_measured_anatomy`).
- Determinism: two renders byte-identical; SVG pinned 125935 B / FNV-1a-64 0x55a59abff3136098 (kit `determinism_byte_and_fnv_pins`).
- Distinctness: 0.8920–0.9525 vs the cb cards, 0.1656 vs `ah-dec-k75` (the shallow-register sibling pair — floor 0.05 recorded beside the measured value), 0.2211 vs `ah-dec-k85` (floor 0.15), 0.7781 vs `girih-decagon` at 480×480 (kit `distinctness_matrix`).
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured 1410 odd vertices (±5 census region; NEVER_CLEAN_60 + kit `all_six_cards_refuse_delta60_fill_with_measured_counts`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: 4 geo-classes fit the 8-slot preview palette, but one orbit tone is shared between two distinct shape classes in the window — recorded as a count-pinned `PALETTE_COLLISIONS` exemption (1 shared tone; the deeper sibling `ah-dec-k75` carries the matching pin).

## Origin

Pillar-3 creative composition (dec-rescue job, 2026-12-05): the second Kaplan rung of the extended-ray girih-decagon series, closed by the interior-completeness entry built on dec-probe2's rim-stranding measurement. The ray law, greedy pairing and arrangement pipeline are inherited Hankin/Kaplan machinery; the register ladder extension and the card are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Kaplan-register sisters: [`ah-dec-k75`](ah-dec-k75.md) · [`ah-dec-k85`](ah-dec-k85.md)
- cb siblings: [`ah-dec-20-72`](ah-dec-20-72.md) · [`ah-dec-45-72`](ah-dec-45-72.md) · [`ah-dec-85-20`](ah-dec-85-20.md)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Octagon-grid Kaplan precedent: [`ah-oct-k80`](ah-oct-k80.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-k80 --mode pattern --out ah-dec-k80.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
