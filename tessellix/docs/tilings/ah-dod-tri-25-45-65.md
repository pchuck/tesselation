# Tricolor three-class Hankin θ-field on the truncated-hexagonal dodecagon grid

`ah-dod-tri-25-45-65` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p3m1` · hexagonal lattice

The 3.12.12 dodecagon grid (unit dodecagons edge-sharing around unit triangles, substrate basis a₁, a₂ bit-identical to [`hankin-3-12-12`](hankin-3-12-12.md)) with its dodecagons classed by the **proper tricoloring** c(m, n) = (m + 2n) mod 3 — dodecagons sharing an edge ALWAYS get different classes, because the six edge-adjacency steps ±a₁, ±a₂, ±(a₁−a₂) shift c by ±1 or ±2, never 0 mod 3 — running the three engine field angles **θe = 25° / 45° / 65°** (Kaplan θK = 65° / 45° / 25°, δ = 0). The field is periodic on the index-3 supercell ⟨3a₁, a₁+a₂⟩, |det| = 18 + 21√3/2 = 36.186533479473212, three dodecagons per cell. A ray kinks by **20°** crossing a boundary between classes that differ by 1 and by **40°** between classes that differ by 2, so the strapwork has three distinct crossing widths and is asymmetric by construction. The first **tricolor** θ-field on a dodecagon grid, with [`ah-dod-b-tri-20-30-45`](ah-dod-b-tri-20-30-45.md); the hexagonal-substrate sisters [`ah-3col-30-45-60`](ah-3col-30-45-60.md) and [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md) carry the same (m + 2n) mod 3 class rule over per-tile Kaplan rosettes, so the novelty here is the rule driving the EXTENDED-ray law on a grid whose contact graph cannot be 2-colored.

## Specification

- **Class rule, with proof.** c(m, n) = (m + 2n) mod 3; the six edge-adjacency vectors of the (A) dodecagon contact graph (±a₁, ±a₂, ±(a₁−a₂), all of length 2 + √3 — the edge-sharing neighbours) shift c by ±1 for ±a₁, by ±2 for ±a₂ and by ∓1 for ±(a₁−a₂) — never 0 mod 3, so no two edge-sharing dodecagons share a class. The field's period lattice is the kernel of c: ⟨3a₁, a₁+a₂⟩, index 3, |det| = 3(6 + 7√3/2) = 18 + 21√3/2 BIT-EXACTLY three times the substrate determinant (kit `coloring_witnesses_are_exact` pins both the kernel basis and the six-step properness check; kit `substrate_is_bit_identical_and_exact` pins the supercell arithmetic).
- **The three-class ray law.** Dodecagons only: every edge midpoint of a class-c dodecagon fires 24 Hankin rays at θe = 25°/45°/65° for c = 0/1/2, extended across the substrate with no tile clipping; the unit triangle gaps fire nothing. Rays from dodecagons of different classes pair across the gaps, producing the 20°/40° kinks.
- **Anatomy.** Sixty-three orbit faces per supercell — corner histogram 3:6, 4:21, 5:6, 6:13, 8:12, 10:3, 12:2 — from the sliver triangles **0.002639557** (50° + 60° + 70°) up through the three 10-gons **0.922960392**, a lone hexagon **3.837876749** and the two largest faces, both 12-gons, **7.022263225**. Multiplicities come in sixes where the three classes present a face in equivalent ways and drop to threes (and to the single hexagon) where the three-class boundary distinguishes them — which is why the total is 63, not a multiple of 6. Σ orbit areas = |det| at **+12 ulp** (ΔΣ = 8.527e-14), the largest drift of the six cards: still two orders inside the engine's 1e-12·|det| closure witness, stated rather than smoothed.
- **Closure through the interior-completeness gate.** DEFAULT whole-box entry and its budget-k≤8 variant panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3`. The card closes through `hankin::build_cells_ray_lines_interior` at k = 3 with COMPLETE scaffold on all three classes (24 rays / 12 pairs / 13 faces each, exact per-tile partition); k = 8 reproduces the closing bit-for-bit.

## Verification

- Supercell bit-identity + BIT-EXACT |det| + card lattice = field period; orbit census 63 faces, Σ = |det| at +12 ulp; scaffold 24/12/13 COMPLETE on all three classes (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table pinned to 9 decimal places, every angle a multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `A_TRI_FACES`).
- Coloring witnesses exact: kernel basis ⟨(3,0), (1,1)⟩ and the six-step properness check, both pinned at the integer level (kit `coloring_witnesses_are_exact`).
- Symmetry declaration `p3m1` / Hexagonal, measured: R120 and the three mirrors at 30°, 90° and 150° hold at zero mismatch while R60 and R180 fail — the 3-fold (not 6-fold) signature the tricolor class assignment forces (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 165961 B / FNV-1a-64 0xfd3240d3b300c1f8 (CLI plain-export route, `Pattern` mode).
- Distinctness at 480×480: min **0.7234** against the five siblings (`ah-dod-25-45`, the same grid with the parity two-class law) and **0.8872** against other registered cards (`hankin-4-6-12`) (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-16/45/72` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **1972** odd vertices (±5 census region) — the largest refusal count of the six.
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: **over-capacity** — 13 similarity classes landing on 7 palette slots in the measured window (734 tiles in ±10, corner hist 3:64, 4:238, 5:66, 6:158, 8:138, 10:42, 12:28), the old vertex-count key collapsing to 6; pinned in `shape_separation` OVER_CAPACITY (13 signatures, 7 slots) + COLLAPSED.

## Origin

Pillar-3 creative composition (dod-rescue job, 2026-12-05): the three-class extension of the dodecagon θ-field, this job's contribution being the proper tricolor class rule on a contact graph that cannot be 2-colored, the three-angle law, and the measured 20°/40° kink anatomy; ray machinery, closure gate and census inherited. First tricolor θ-field on a dodecagon grid (the 6³ cards `ah-3col-30-45-60` / `ah-3col-45-60-67p5` hold the same class rule on the hexagonal substrate). Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same-grid sisters: [`ah-dod-5`](ah-dod-5.md) (uniform) · [`ah-dod-25-45`](ah-dod-25-45.md) (parity, improper)
- (B)-grid tricolor mate: [`ah-dod-b-tri-20-30-45`](ah-dod-b-tri-20-30-45.md)
- Hexagonal-substrate tricolor precedents (same class rule, per-tile rosettes): [`ah-3col-30-45-60`](ah-3col-30-45-60.md) · [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md)
- Substrates: [`truncated-hexagonal`](truncated-hexagonal.md) · [`hankin-3-12-12`](hankin-3-12-12.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-tri-25-45-65 --mode pattern --out ah-dod-tri-25-45-65.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
