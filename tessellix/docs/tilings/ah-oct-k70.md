# Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 70)

`ah-oct-k70` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate** at the **Kaplan contact angle θK = 70°** = engine field angle **θe = 20°** (δ = 0). This is the shallow complement of [`ah-oct-70`](ah-oct-70.md): that card's label is the *engine* angle θe = 70° (Kaplan θK = 20°); this card is the *Kaplan* reading θK = 70°, which the family's θe-labeling writes θe = 20°. The `k` prefix on the id is what keeps the two conventions from ever being conflated.

## Specification

- **Substrate.** Identical to `ah-oct-45`/`ah-oct-70`: regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2, byte-reused from the registered `hankin-4-8-8` substrate. Per lattice cell: 1 octagon + 1 gap square; Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Identical to `ah-oct-45`: every octagon edge midpoint emits its two Hankin rays plus colinear outward continuations; the classic greedy cost law is applied **globally** (no tile half-plane filter), each segment running until it meets a ray; midpoint-slot dedup merges the colinear neighbour pairs into single rays — continuous straps through the axis edges. Engine field angle θe = 20° from the edge normal: the two ray lines through a shared midpoint meet at 2θ = 40° and 180° − 2θ = 140° — a **wide X** crossing (the θe-label `ah-oct-70` register is the complementary narrow 140°/40° reading on the same substrate).
- **Closure through the interior-completeness gate.** At θe = 20° the orbit census closes EXACTLY at every witness patch k = 3..=8 (six orbit faces, Σ = |det| to ~1e-14, patch-independent maximum meeting cost), but the DEFAULT global-completeness gate refuses: a constant **16-ray rim layer** — two sampling layers outside the emitted-face box — strands at the finite sampling box at every patch, a greedy finite-box artifact, never an interior ray (engine-rescue probe log, 2026-12-04). The engine's interior-completeness entry `hankin::build_cells_ray_lines_interior` measures pairing completeness on the inner box (max(|u.x|,|u.y|) < k−1) instead of the whole finite patch; at k = 3 the interior pairing is complete, so the card closes with the exact witness identity and a loud refusal if any interior ray ever strands. The default gate's behavior on every field that closed before this engine edit is unchanged (verified bit-for-bit).

## Verification

- Orbit census: 6 orbit faces per lattice cell — centred 16-gon 2.25834, four axis hexagons 0.82581, clipped gap 8-gon 0.26685; Σ = 3+2√2 = |det| exactly (kit `hankin_oct_kaplan` `k_cards_close_with_exact_census`).
- Refusal battery (kit `default_entry_still_refuses_the_shallow_registers`): the default entry still panics `hankin: extended-ray pairing incomplete at closing patch k = 3` at θe = 20/10, and the interior entry still refuses the six open checkerboard channels with the verbatim final-budget panic — the gate rescues rim artifacts, never an open census.
- Zero drift (engine + kit): on every register that closed under the default gate (θe 30/45/60/70/80) the interior entry reproduces the default emission bit-for-bit.
- Determinism: two renders through the plain-export route byte-identical; SVG pinned 153082 B / FNV-1a-64 0x5dee641c579c7e44 (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs `ah-oct-k80` 0.2534, vs `ah-oct-70` 0.5159, vs `ah-oct-45` 0.6448 at 480×480 (kit `distinctness_matrix`).
- Never clean at δ = 60: odd-degree vertices at the X crossings; Fill refuses honestly (NEVER_CLEAN_60 + kit `cards_refuse_delta60_fill`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3 creative composition (engine-rescue job, user directive lineage 2026-12-03/04): the Kaplan-register shallow side of the extended-ray octagon-grid series, closed by new engine machinery (the interior-completeness entry) built on this job's measurement of the rim-stranding anatomy. The ray law, greedy pairing cost and arrangement pipeline are inherited Hankin/Kaplan machinery; the closure argument (rim-layer anatomy → inner-box completeness) and the card are original to this job. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- θe-label sisters: [`ah-oct-45`](ah-oct-45.md) · [`ah-oct-60`](ah-oct-60.md) · [`ah-oct-30`](ah-oct-30.md) · [`ah-oct-70`](ah-oct-70.md) · [`ah-oct-80`](ah-oct-80.md)
- Kaplan-register sibling: [`ah-oct-k80`](ah-oct-k80.md)
- Checkerboard (two-angle) sibling: [`ah-oct-50-70`](ah-oct-50-70.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-k70 --mode pattern --out ah-oct-k70.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
