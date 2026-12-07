# Interior-gated Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (5)

`ah-dod-b-5` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

The 4.6.12 dodecagon grid — regular side-1 dodecagons separated by unit squares and unit hexagons, dodecagon-centre lattice ⟨(3+√3, 0), ((3+√3)/2, (3+√3)·√3/2)⟩, |det| = 9 + 6√3 = 19.392304845413264 — with **every dodecagon edge midpoint firing its Hankin rays extended across the substrate** (the square and hexagon gaps fire nothing) at the shallow uniform engine field angle **θe = 5°** (Kaplan contact angle θK = 85°, δ = 0). Sister of [`ah-dod-5`](ah-dod-5.md) on the second dodecagon grid: the dodecagon interiors carry the identical 24-gon star (the rosette depends on θe alone), while the cell's other eleven faces — three quadrilaterals, two hexagons, six octagons — are a different strapwork from the (A) grid's eight hexagons, summing with the star to |det| = 19.392305, well beyond one dodecagon's 11.196152, so they cross tile edges freely.

## Specification

- **Substrate.** One unit dodecagon per lattice cell, `TILE_DOD` bit-identical (at identical vertex index) to the dodecagon cell of the registered uniform cards [`truncated-hexagonal`](truncated-hexagonal.md) and [`truncated-trihexagonal`](truncated-trihexagonal.md) (4.6.12), on the basis `LAT_B` bit-identical to the registered Hankin substrate card [`hankin-4-6-12`](hankin-4-6-12.md). Gap budget closes to the kit's 1e-12·|det| tolerance with residual 0.0 in double — dodecagon 3(2+√3) + 3 unit squares + 2 unit hexagons (3√3/2 each) = |det| — and the site structure is pinned: both basis translations have length 3+√3 = 2 apothems + 1 (neighbours across a unit square) and share **no** vertex with the origin dodecagon, i.e. dodecagons never touch on this grid (kit `substrate_is_bit_identical_and_exact`).
- **The DOD-ONLY extended ray law.** 12 midpoints × 2 sides = 24 rays per dodecagon, run globally by greedy pairing with midpoint-slot dedup, extended across the substrate; the square and hexagon gaps emit no rays.
- **Angle.** θe = 5°, δ = 0 → θK = 85°; ray lines meet at 2θ = 10° and 170°.
- **Anatomy.** Twelve orbit faces per lattice cell: three quadrilaterals **0.043744332** (10°×2 + 170°×2), two hexagons **0.187384406** (10°×3 + 230°×3), six octagons **2.688407434** (40°×2 + 130°×1 + 170°×4 + 190°×1) and the 24-gon **2.755858431** (10°×12 + 320°×12) dodecagon interior — bit-level the same rosette as `ah-dod-5`, since the interior depends on θe alone. Σ orbit areas = |det| at **−8 ulp** (ΔΣ = −2.842e-14, ~700× inside the engine's 1e-12·|det| closure witness; the kit pins the SIGNED ulp exactly, so the drift is a measured fact rather than a tolerance absorbed).
- **Closure through the interior-completeness gate — the card's premise.** DEFAULT whole-box entry and its budget-k≤8 variant both panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3`. The card closes through `hankin::build_cells_ray_lines_interior` at k = 3 with scaffold COMPLETE (24 rays / 12 pairs / 13 faces, dodecagon partition 11.19615242270662847 vs exact 11.19615242270663202); k = 8 reproduces the closing bit-for-bit.

## Verification

- Substrate/lattice bit-identity + exact gap budget + never-touch site structure; orbit census 12 faces, Σ = |det| at −8 ulp; scaffold 24/12/13 COMPLETE (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table pinned to 9 decimal places, every angle a multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `B_U5_FACES`).
- Symmetry declaration `p6m` / Hexagonal, measured: R60, R120, R180 and all six mirrors through the dodecagon centre hold at zero mismatch; a 7.5° mirror and an off-centre R60 do not (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 95319 B / FNV-1a-64 0x85c03ea31172a4c7 (CLI plain-export route, `Pattern` mode).
- Distinctness at 480×480: min **0.8435** against the five siblings (`ah-dod-5`) and **0.7244** against other registered cards (`ah-oct-k70`) (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-b-16/b-45` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **960** odd vertices (±5 census region).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: **clean** — 4 similarity classes on 4 colors in the measured window (317 tiles, corner hist 4:70, 6:44, 8:176, 24:27), no collapse under the old key; this card appears in neither `shape_separation` list.

## Origin

Pillar-3 original construction (dod-rescue job, 2026-12-05): the second dodecagon grid carried by the extended-ray machinery, registered through the engine's interior-completeness entry after the whole-box gate was measured to refuse it. Machinery inherited (ray pairing, patch closure, orbit census); the substrate pair, the DOD-ONLY emission rule and the measured rescue premise are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Substrate sibling: [`ah-dod-5`](ah-dod-5.md) · parity sister: [`ah-dod-b-25-45`](ah-dod-b-25-45.md) · tricolor sister: [`ah-dod-b-tri-20-30-45`](ah-dod-b-tri-20-30-45.md)
- Substrates: [`truncated-trihexagonal`](truncated-trihexagonal.md) · [`hankin-4-6-12`](hankin-4-6-12.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-b-5 --mode pattern --out ah-dod-b-5.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
