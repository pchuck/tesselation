# Parity two-class Hankin θ-field on the great-rhombitrihexagonal dodecagon grid

`ah-dod-b-25-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

The 4.6.12 dodecagon grid (unit dodecagons separated by unit squares and hexagons, substrate basis b₁, b₂ bit-identical to [`hankin-4-6-12`](hankin-4-6-12.md)) with its dodecagons split by the **parity of (m, n)** — class 0 at engine field angle **θe = 25°** (Kaplan θK = 65°), class 1 at **θe = 45°** (θK 45°), δ = 0 — periodic on the index-2 supercell ⟨2b₁, b₂−b₁⟩, |det| = 18 + 12√3 = 38.784609690826528. Same two-angle law as [`ah-dod-25-45`](ah-dod-25-45.md), on the roomier grid: because the dodecagons here never touch, each class keeps a much larger private territory and the field develops two enormous 28-gon faces wrapping whole class bands.

## Specification

- **Supercell.** ⟨2b₁, b₂−b₁⟩ — the kernel of (m + n) mod 2 on the (B) cell indexing, index 2, |det| = 2(9 + 6√3) = 18 + 12√3, BIT-EXACTLY twice the substrate determinant (kit `substrate_is_bit_identical_and_exact`). The sublattice p ≡ q (mod 2) has the orthogonal basis ⟨b₁+b₂, b₁−b₂⟩ — the `Rectangular` lattice kind, and the directions the measured mirrors sit along.
- **The two-class ray law.** Dodecagons only: 24 rays per class-0 midpoint set at θe = 25°, 24 per class-1 at θe = 45°, extended across the substrate with no tile clipping; the square and hexagon gaps fire nothing. Rays pair across the gaps, kinking by 20° at each class-changing boundary.
- **Anatomy.** Thirty-eight orbit faces per supercell — corner histogram 4:24, 7:4, 8:4, 9:4, 28:2; from the sliver quadrilateral **0.021395221** (70° + 90° + 100°×2) through a square whose measured area is exactly **0.500000000** (90°×4), the 9-gons **1.494682582**, and up to the two 28-gons **6.344634294** (40°×4 + 50°×10 + 280°×12 + 330°×2) and **8.431180931** (90°×10 + 110°×4 + 230°×2 + 240°×12) that span the class bands. Σ orbit areas = |det| at **+1 ulp** (ΔΣ = 7.105e-15).
- **Propriety is vacuous here.** On the 4.6.12 grid dodecagons never share an edge (kit `substrate_is_bit_identical_and_exact` pins that a translated dodecagon shares no vertex with its neighbour), so no adjacency constraint exists to satisfy or violate: the parity rule is a periodic **class assignment**, and the card makes no proper/improper coloring claim either way.
- **Closure through the interior-completeness gate.** DEFAULT whole-box entry and its budget-k≤8 variant panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3`; the card closes through `hankin::build_cells_ray_lines_interior` at k = 3 with COMPLETE scaffold on both classes (24 rays / 12 pairs / 13 faces each) and k = 8 reproduces the closing bit-for-bit.

## Verification

- Supercell bit-identity + BIT-EXACT |det| + card lattice = field period; orbit census 38 faces, Σ = |det| at +1 ulp; scaffold 24/12/13 COMPLETE on both classes (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table pinned to 9 decimal places, every angle a multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `B_PAR_FACES`).
- Symmetry declaration `pmm` / Rectangular, measured: R180 and the mirrors at 30° and 120° hold at zero mismatch; R60, R120 and the other four mirror directions fail (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 114887 B / FNV-1a-64 0xdc61de770899651a (CLI plain-export route, `Pattern` mode).
- Distinctness at 480×480: min **0.8878** against the five siblings (`ah-dod-b-5`) and **0.9278** against other registered cards (`hankin-4-6-12`, its own substrate) (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-b-16/b-45` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **1152** odd vertices (±5 census region).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: **over-capacity** — 16 similarity classes over the 8-slot palette (measured window: 447 tiles in ±10, corner hist 4:268, 7:50, 8:54, 9:48, 28:27), the old vertex-count key collapsing to 5; pinned in `shape_separation` OVER_CAPACITY (16 signatures, 8 slots) + COLLAPSED.

## Origin

Pillar-3 creative composition (dod-rescue job, 2026-12-05): the (B)-grid mate of `ah-dod-25-45`, same parity class rule and two-angle law, contributing its own band-spanning 28-gon anatomy; ray machinery, closure gate and census inherited. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same-grid sisters: [`ah-dod-b-5`](ah-dod-b-5.md) (uniform) · [`ah-dod-b-tri-20-30-45`](ah-dod-b-tri-20-30-45.md) (tricolor)
- (A)-grid twin: [`ah-dod-25-45`](ah-dod-25-45.md)
- Two-angle precedent on the hexagonal substrate (per-tile rosettes, column rule): [`ah-col-45-60`](ah-col-45-60.md)
- Substrates: [`truncated-trihexagonal`](truncated-trihexagonal.md) · [`hankin-4-6-12`](hankin-4-6-12.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-b-25-45 --mode pattern --out ah-dod-b-25-45.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
