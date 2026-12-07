# Parity two-class Hankin θ-field on the truncated-hexagonal dodecagon grid

`ah-dod-25-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

The 3.12.12 dodecagon grid (unit dodecagons edge-sharing around unit triangles, substrate basis a₁, a₂ bit-identical to [`hankin-3-12-12`](hankin-3-12-12.md)) with its dodecagons split into two classes by the **parity of (m, n)** — the dodecagon at cell (m, n) firing at engine field angle **θe = 25°** when m + n is even and **θe = 45°** when m + n is odd (Kaplan θK = 65° / 45°, δ = 0). The field is periodic on the index-2 supercell ⟨2a₁, a₂−a₁⟩, |det| = 12 + 7√3 = 24.124355652982139: two dodecagons per cell, one per class. Where a ray crosses a class-changing dodecagon edge it **kinks by 20°**; inside a class band it runs straight, so the strapwork reads as alternating wide and narrow X crossings on a 2× checkerboard of the (A) grid.

## Specification

- **Supercell.** ⟨2a₁, a₂−a₁⟩ — the kernel of (m + n) mod 2, index 2, |det| = 2(6 + 7√3/2) = 12 + 7√3, BIT-EXACTLY twice the substrate determinant (kit `substrate_is_bit_identical_and_exact`). The sublattice p ≡ q (mod 2) has the orthogonal basis ⟨a₁+a₂, a₁−a₂⟩, which is what the `Rectangular` lattice kind states; the pattern's own mirrors sit along those two directions.
- **The two-class ray law.** Dodecagons only: every edge midpoint of a class-0 dodecagon fires its Hankin rays at θe = 25°, every midpoint of a class-1 dodecagon at θe = 45°, extended across the substrate with no tile clipping; the unit triangle gaps fire nothing. The engine builds one field, not two: rays from opposite classes meet and pair in the gaps, which is what produces the 20° kinks.
- **Anatomy.** Thirty-two orbit faces per supercell — corner histogram 3:4, 4:12, 6:4, 7:4, 8:1, 10:4, 12:1, 14:2; areas from the sliver quadrilateral **0.002377247** (70° + 90° + 100°×2) up through the octagon **4.355049844** (50°×4 + 190°×2 + 250°×2) and the dodecagon **6.477974161** (50°×4 + 90°×2 + 230°×4 + 250°×2), with a 14-gon **1.077360393** closing the class boundary. Σ orbit areas = |det| at **−5 ulp** (ΔΣ = −1.776e-14, inside the engine's 1e-12·|det| closure witness; stated, not smoothed).
- **Honest coloring note.** Parity here is an **improper** 2-coloring of the dodecagon contact graph: on the 3.12.12 grid three dodecagons meet at every vertex, so the contact graph contains triangles and no 2-coloring separates every adjacent pair — the dodecagons at (0,0), (1,0), (0,1) are pairwise edge-touching and (1,0)/(0,1) share the same parity. The card does not claim a proper two-coloring: it uses parity as a periodic **class assignment** (kit `coloring_witnesses_are_exact` pins both the kernel ⟨(2,0), (−1,1)⟩ and the same-class edge witness).
- **Closure through the interior-completeness gate.** The DEFAULT whole-box entry AND its budget-k≤8 variant panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3` — the composite register strands on the class boundary. The card closes through `hankin::build_cells_ray_lines_interior` at k = 3 with COMPLETE scaffold on both classes (24 rays / 12 pairs / 13 faces each, exact per-tile partition), and k = 8 reproduces the closing bit-for-bit.

## Verification

- Supercell bit-identity + BIT-EXACT |det| + card lattice = field period; orbit census 32 faces, Σ = |det| at −5 ulp; scaffold 24/12/13 COMPLETE on both classes (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table pinned to 9 decimal places, every angle a multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `A_PAR_FACES`).
- Symmetry declaration `pmm` / Rectangular, measured: R180 and the mirrors at 60° and 150° (the orthogonal sublattice directions) hold at zero mismatch; R60, R120 and the other four mirror directions fail (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 141122 B / FNV-1a-64 0x8cd85b63e65e5302 (CLI plain-export route, `Pattern` mode).
- Distinctness at 480×480: min **0.7234** against the five siblings (`ah-dod-tri-25-45-65`, the same grid with a third class) and **0.7290** against other registered cards (`hankin-3-12-12`, its own substrate) (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-16/45/72` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **1654** odd vertices (±5 census region).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: **over-capacity** — 14 similarity classes over the 8-slot palette (measured window: 575 tiles in ±10, corner hist 3:68, 4:204, 6:70, 7:70, 8:23, 10:80, 12:22, 14:38), and the old vertex-count key collapses them to 6 slots; both pinned in `shape_separation` OVER_CAPACITY (14 signatures, 8 slots) + COLLAPSED.

## Origin

Pillar-3 creative composition (dod-rescue job, 2026-12-05): a two-angle class field on a single-template dodecagon grid, the class rule (parity of the cell index) and the resulting kinked band anatomy being this job's contribution; the ray machinery, patch-closure gate and orbit census are inherited. The improper-coloring status is stated rather than smoothed. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same-grid sisters: [`ah-dod-5`](ah-dod-5.md) (uniform) · [`ah-dod-tri-25-45-65`](ah-dod-tri-25-45-65.md) (tricolor)
- (B)-grid twin: [`ah-dod-b-25-45`](ah-dod-b-25-45.md)
- Two-angle precedent on the hexagonal substrate (per-tile rosettes, column rule): [`ah-col-45-60`](ah-col-45-60.md)
- Substrates: [`truncated-hexagonal`](truncated-hexagonal.md) · [`hankin-3-12-12`](hankin-3-12-12.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-25-45 --mode pattern --out ah-dod-25-45.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
