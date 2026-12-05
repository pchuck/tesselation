# Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 80)

`ah-oct-k80` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate** at the **Kaplan contact angle θK = 80°** = engine field angle **θe = 10°** (δ = 0): the shallowest closed register of the series. This is the shallow complement of [`ah-oct-80`](ah-oct-80.md): that card's label is the *engine* angle θe = 80° (Kaplan θK = 10°); this card is the *Kaplan* reading θK = 80°, which the family's θe-labeling writes θe = 10°. The `k` prefix on the id is what keeps the two conventions from ever being conflated.

## Specification

- **Substrate.** Identical to `ah-oct-45`/`ah-oct-80`: regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2, byte-reused from the registered `hankin-4-8-8` substrate. Per lattice cell: 1 octagon + 1 gap square; Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Identical to `ah-oct-45` (global greedy pairing, midpoint-slot dedup, continuous straps through the axis edges, no tile clipping). Engine field angle θe = 10° from the edge normal: the two ray lines through a shared midpoint meet at 2θ = 20° and 180° − 2θ = 160° — a strongly **splayed X** (the complementary θe-label `ah-oct-80` register is the near-normal 160°/20° reading). The gap square is clipped hard: its orbit 8-gon is a thin 0.14990.
- **Closure through the interior-completeness gate.** Same anatomy as [`ah-oct-k70`](ah-oct-k70.md): the orbit census closes EXACTLY at every witness patch k = 3..=8 while the DEFAULT global-completeness gate refuses on a constant 16-ray rim-layer stranding two sampling layers outside the emitted-face box (finite-box greedy artifact — engine-rescue probe log, 2026-12-04). The card closes through `hankin::build_cells_ray_lines_interior` at k = 3, inner-box pairing complete, exact witness identity, loud refusal if any interior ray ever strands.

## Verification

- Orbit census: 6 orbit faces per lattice cell — centred 16-gon 1.44170, four axis hexagons 1.05921, clipped gap 8-gon 0.14990; Σ = 3+2√2 = |det| exactly (kit `hankin_oct_kaplan` `k_cards_close_with_exact_census`).
- Refusal battery (kit `default_entry_still_refuses_the_shallow_registers`): the default entry panics `hankin: extended-ray pairing incomplete at closing patch k = 3` at θe = 10; the interior entry still refuses the six open checkerboard channels with the verbatim final-budget panic.
- Zero drift (engine + kit): on every register that closed under the default gate (θe 30/45/60/70/80) the interior entry reproduces the default emission bit-for-bit.
- Determinism: two renders through the plain-export route byte-identical; SVG pinned 153082 B / FNV-1a-64 0x99ea64f9afa7621c (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs `ah-oct-80` 0.7525 at 480×480 (kit `distinctness_matrix`); k70 vs k80 0.2534 is the tightest pair of the register (both shallow, both splayed).
- Never clean at δ = 60: odd-degree vertices at the X crossings; Fill refuses honestly (NEVER_CLEAN_60 + kit `cards_refuse_delta60_fill`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: in the preview window the hexagon and 16-gon representatives share one orbit tone — recorded as a count-pinned `PALETTE_COLLISIONS` exemption.

## Origin

Pillar-3 creative composition (engine-rescue job, user directive lineage 2026-12-03/04): the shallowest Kaplan register of the extended-ray octagon-grid series, closed by new engine machinery (the interior-completeness entry) built on this job's measurement of the rim-stranding anatomy. The ray law, greedy pairing cost and arrangement pipeline are inherited Hankin/Kaplan machinery; the closure argument (rim-layer anatomy → inner-box completeness) and the card are original to this job. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- θe-label sisters: [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-60`](ah-oct-60.md) · [`ah-oct-30`](ah-oct-30.md) · [`ah-oct-70`](ah-oct-70.md) · [`ah-oct-80`](ah-oct-80.md)
- Kaplan-register sibling: [`ah-oct-k70`](ah-oct-k70.md)
- Checkerboard (two-angle) sibling: [`ah-oct-50-70`](ah-oct-50-70.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-k80 --mode pattern --out ah-oct-k80.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
