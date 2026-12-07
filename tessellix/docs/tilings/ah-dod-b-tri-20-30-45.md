# Tricolor three-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid

`ah-dod-b-tri-20-30-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p3m1` · hexagonal lattice

The 4.6.12 dodecagon grid (unit dodecagons separated by unit squares and hexagons, substrate basis b₁, b₂ bit-identical to [`hankin-4-6-12`](hankin-4-6-12.md)) classed by the same tricolor formula c(m, n) = (m + 2n) mod 3, now running the shallower ladder **θe = 20° / 30° / 45°** (Kaplan θK = 70° / 60° / 45°, δ = 0). The field is periodic on the index-3 supercell ⟨3b₁, b₁+b₂⟩, |det| = 27 + 18√3 = 58.176914536239792 — the largest cell of the six cards — and its rays kink by **10° / 15° / 25°** across the three ordered class boundaries. Together with [`ah-dod-tri-25-45-65`](ah-dod-tri-25-45-65.md) it is the registry's first pair of **tricolor** θ-field cards on a dodecagon grid (the 6³ sisters [`ah-3col-30-45-60`](ah-3col-30-45-60.md) and [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md) precede them on the hexagonal substrate), and it is the only one of the six whose orbit areas sum to |det| EXACTLY.

## Specification

- **Class rule.** c(m, n) = (m + 2n) mod 3, period lattice the kernel ⟨3b₁, b₁+b₂⟩, index 3, |det| = 3(9 + 6√3) = 27 + 18√3 BIT-EXACTLY three times the substrate determinant (kit `substrate_is_bit_identical_and_exact`; integer kernel ⟨(3,0), (1,1)⟩ pinned by `coloring_witnesses_are_exact`).
- **Propriety is vacuous here.** On this grid dodecagons never share an edge (kit `substrate_is_bit_identical_and_exact` pins that a translated dodecagon shares no vertex with any neighbour), so the formula's role is purely the periodic three-valued class assignment — no proper/improper claim is made, in contrast to the (A)-grid card where the same formula IS a proper coloring of a contact graph that admits no 2-coloring.
- **The three-class ray law.** Dodecagons only: 24 extended Hankin rays per dodecagon at θe = 20°/30°/45° for classes 0/1/2, run globally with midpoint-slot dedup and no tile clipping; the square and hexagon gaps fire nothing.
- **Anatomy.** Forty-two orbit faces per supercell — corner histogram 3:6, 4:15, 7:6, 8:6, 10:6, 24:3 — the families all multiples of 6 (or 3) around the surviving 3-fold symmetry: six triangles **0.180039404**, quadrilaterals 0.223237794 / 0.266846171 / **0.366025404** (×3 each) and 0.546029172 (×6), six octagons **1.144020923**, six heptagons **1.621020213**, six decagons **1.955995848**, and the three 24-gon dodecagon interior stars **6.448711731 / 7.647114317 / 8.830127019** — one per class angle, so the three register depths are legible in the interior rosettes alone. Σ orbit areas = |det| at **0 ulp** (ΔΣ = 0.000e0, exact in float).
- **Closure through the interior-completeness gate.** DEFAULT whole-box entry and its budget-k≤8 variant panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3`; the card closes through `hankin::build_cells_ray_lines_interior` at k = 3 with COMPLETE scaffold on all three classes (24 rays / 12 pairs / 13 faces each), k = 8 bit-identical.

## Verification

- Supercell bit-identity + BIT-EXACT |det| + card lattice = field period; orbit census 42 faces, Σ = |det| exactly; scaffold 24/12/13 COMPLETE on all three classes (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table pinned to 9 decimal places, every angle a multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `B_TRI_FACES`).
- Symmetry declaration `p3m1` / Hexagonal, measured: R120 and the three mirrors at 0°, 60° and 120° hold at zero mismatch while R60 and R180 fail (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 93556 B / FNV-1a-64 0xb6025c64b8d0d1b9 (CLI plain-export route, `Pattern` mode).
- Distinctness at 480×480: min **0.8479** against the five siblings (`ah-dod-5`) and **0.8206** against other registered cards (`hankin-4-6-12`, its own substrate) (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-b-16/b-45` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **770** odd vertices (±5 census region) — the smallest refusal count of the six.
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: **over-capacity** — 11 similarity classes over the 8-slot palette (measured window: 339 tiles in ±10, corner hist 3:44, 4:116, 7:50, 8:50, 10:52, 24:27), the old vertex-count key collapsing to 5; pinned in `shape_separation` OVER_CAPACITY (11 signatures, 8 slots) + COLLAPSED.

## Origin

Pillar-3 creative composition (dod-rescue job, 2026-12-05): the (B)-grid tricolor mate of `ah-dod-tri-25-45-65`, contributing its own shallower three-angle ladder (20/30/45), the per-class rosette reading, and the exact-coverage datum; ray machinery, closure gate and census inherited. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same-grid sisters: [`ah-dod-b-5`](ah-dod-b-5.md) (uniform) · [`ah-dod-b-25-45`](ah-dod-b-25-45.md) (parity)
- (A)-grid tricolor mate: [`ah-dod-tri-25-45-65`](ah-dod-tri-25-45-65.md)
- Hexagonal-substrate tricolor precedents (same class rule, per-tile rosettes): [`ah-3col-30-45-60`](ah-3col-30-45-60.md) · [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md)
- Substrates: [`truncated-trihexagonal`](truncated-trihexagonal.md) · [`hankin-4-6-12`](hankin-4-6-12.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-b-tri-20-30-45 --mode pattern --out ah-dod-b-tri-20-30-45.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
