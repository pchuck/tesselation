# Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (parametric θK, default 75°)

`ah-dec-k75` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `cmm` · centered lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated girih-decagon Kaplan field (engine entry
> `hankin_dec_field::cells_for_angle_shallow`, interior gate k = 3):
> parameter `theta_k` (Kaplan contact angle, engine θe = 90° − θK, declared
> 75°–85° at 2.5° steps, default 75°). It ABSORBS the former `ah-dec-k80`
> and `ah-dec-k85` registers: the carrier reproduces each bit-identically at
> its θK (pinned by the `ah_param` identity tests), and the default register
> renders byte-identically to the pre-consolidation card.

Girih decagon grid — the registered `girih-decagon` prototile substrate (regular side-1 decagons with forced bowtie infill, 10.6.10 vertex figure, centered rectangular lattice ⟨(0, −2(S72+S36)), (1/2+3C36, S72+2S36)⟩, |det| = 2a³ − 5a/2 with a = 2cos 18° = 9.008536623235967) — with every decagon edge midpoint firing its Hankin rays **extended across the substrate** (the bowtie cells fire no rays) at the **Kaplan contact angle θK = 75°** = engine field angle **θe = 15°** (δ = 0). This is the shallow complement of the family's θe-labeling: the Kaplan reading θK = 75° is the engine angle θe = 15°; the `k` prefix on the id is what keeps the two conventions from ever being conflated.

## Specification

- **Substrate.** Bit-identical borrow of the registered `girih-decagon` basis (kit pins the borrow at the bit level); per lattice cell: 1 decagon (area (5/2)·cot 18° = 7.694208842938133) + 1 bowtie; Σ = |det| exactly; vertex figure 144° + 72° + 144° = 360°.
- **The extended ray law.** Identical to the uniform `ah-dec` family: each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, midpoint-slot dedup, no tile clipping). At θe = 15° the two ray lines through a shared midpoint meet at 2θ = 30° and 180° − 2θ = 150° — wide X crossings; the family-A cog's {2θe ×10, (324−2θe) ×10} = {30°×10, 294°→66°×10} angle signature (folded convention) is census-verified.
- **Anatomy.** Eight orbit faces per lattice cell — two sliver hexagons **0.091724469364**, four large hexagons **0.995394290341**, one octagon **1.366085606302**, one 20-gon cog {30°×10, 66°×10} **3.477424916844**. Σ orbit areas = |det| within **0 ulp** (exact — the tightest census of the dec-rescue battery). The family-A monotone ladder extends down to θe = 5; this is its θe = 15 rung.
- **Closure through the interior-completeness gate.** The DEFAULT global-completeness gate refuses this shallow register with `hankin: extended-ray pairing incomplete at closing patch k = 3` — the CLASS-A rim stranding measured by dec-probe2 is genuinely RIM stranding (every stranded ray lives outside the inner ±(k−1) box, while the orbit census closes exactly). The card closes through `hankin::build_cells_ray_lines_interior` at patch k = 3, inner-box pairing complete, loud refusal if any interior ray ever strands. Scaffold 20 rays / 10 pairs / 11 faces COMPLETE with an exact partition.

## Verification

- Orbit census: 8 faces {6:6, 8:1, 20:1}; Σ = |det| exactly (0 ulp); angle census pinned bucket-for-bucket (kit `orbit_census_covers_the_cell_exactly`, `face_censuses_match_measured_anatomy`).
- Determinism: two renders byte-identical; SVG pinned 123511 B / FNV-1a-64 0xb2795b3660f2a2e2 (kit `determinism_byte_and_fnv_pins`).
- Distinctness: 0.8834–0.9368 vs the cb cards, 0.1656 vs `ah-dec-k80` (the shallow-register sibling pair — floor 0.05 recorded beside the measured value), 0.8074 vs `girih-decagon` at 480×480 (kit `distinctness_matrix`).
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured 1408 odd vertices (±5 census region; NEVER_CLEAN_60 + kit `all_six_cards_refuse_delta60_fill_with_measured_counts`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: 4 geo-classes fit the 8-slot preview palette, but one orbit tone is shared between two distinct shape classes in the window — recorded as a count-pinned `PALETTE_COLLISIONS` exemption (1 shared tone; the shallow sibling `ah-dec-k80` carries the matching pin).

## Origin

Pillar-3 creative composition (dec-rescue job, 2026-12-05): the Kaplan-register rung of the extended-ray girih-decagon series, closed by the interior-completeness entry built on dec-probe2's rim-stranding measurement. The ray law, greedy pairing and arrangement pipeline are inherited Hankin/Kaplan machinery; the register ladder extension and the card are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Kaplan-register sisters: this carrier's θK = 80° and θK = 85° (the former `ah-dec-k80` / `ah-dec-k85` cards, absorbed wave-2)
- cb sister: [`ah-dec-20-72`](ah-dec-20-72.md) (whose (θa, θb) registers absorbed the former `ah-dec-45-72` / `ah-dec-85-20` cards)
- Substrate: [`girih-decagon`](girih-decagon.md)
- Octagon-grid Kaplan precedent: [`ah-oct-k80`](ah-oct-k80.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dec-k75 --mode pattern --out ah-dec-k75.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
