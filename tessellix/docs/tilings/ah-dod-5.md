# Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 5°)

`ah-dod-5` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

> **Wave-2 consolidation (2026-12-15).** This card was CONVERTED to a
> parametric carrier (id unchanged; engine entry
> `hankin_dod_rescue::cells_uniform_interior` at the interior-completeness
> gate k = 3): parameter `theta` (uniform engine field angle θe, declared
> over the MEASURED interior-gate closing corridor θe ∈ [0.5°, 90°] at
> 0.5° steps, default 5° — the 2026-12-15 sweep battery's 0.5° ladder
> measured 179 of 180 points closing; the single measured refusal is
> θe = 60.0°, an exact-lattice-direction degeneracy flanked by closers at
> 59.5°/60.5°). No register was absorbed; the default θ = 5° renders
> byte-identically to the pre-conversion card (pinned by the `ah_param`
> identity test). Any angle the interior gate refuses — θe = 60.0° on the
> ladder, or any off-ladder refusal — answers with the honest message and
> the lattice kept, never a panic.

The 3.12.12 dodecagon grid — regular side-1 dodecagons edge-sharing around unit triangles, dodecagon-centre lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩, |det| = 6 + 7√3/2 = 12.062177826491070 — with **every dodecagon edge midpoint firing its Hankin rays extended across the substrate** (the unit triangle gaps fire nothing) at the shallow uniform engine field angle **θe = 5°** (Kaplan contact angle θK = 85°, δ = 0). The rays of neighbouring dodecagons cross in the triangle gaps, so the field is a strapwork of the whole grid, not a per-tile rosette: a 24-gon star closes at each dodecagon centre and the cell's other eight faces are hexagons — star plus hexagons sum to |det| = 12.062178, more than one dodecagon's own 11.196152, so they run across the dodecagon edges instead of staying inside a tile. The card exists because the whole-box completeness gate will not accept this field at any closing budget it is given (measured to k = 8), while the engine's interior-completeness entry closes it at the first permitted patch.

## Specification

- **Substrate.** One unit dodecagon per lattice cell, `TILE_DOD` bit-identical (at identical vertex index) to the dodecagon cell of the registered uniform cards [`truncated-hexagonal`](truncated-hexagonal.md) (3.12.12) and [`truncated-trihexagonal`](truncated-trihexagonal.md) (4.6.12), on the basis `LAT_A` bit-identical to the registered Hankin substrate card [`hankin-3-12-12`](hankin-3-12-12.md). Gap budget closes to the kit's 1e-12·|det| tolerance (residual ≈1.8e-15, one ulp of |det|): dodecagon 3(2+√3) = 11.196152422706632 + 2 unit triangles √3/2 = |det| (kit `substrate_is_bit_identical_and_exact`, which also pins unit edges, circumradius (1/2) csc 15°, and that both basis translations are edge-sharing, |a| = 2 + √3, one shared edge each).
- **The DOD-ONLY extended ray law.** Each of the dodecagon's 12 edge midpoints fires a ray pair on each side (24 rays), run globally by greedy pairing with midpoint-slot dedup, extended across the substrate with no tile clipping; gap triangles emit no rays and are traversed freely.
- **Angle.** θe = 5°, δ = 0 → θK = 85°: the shallowest register on this substrate, ray lines meeting at 2θ = 10° and 170°.
- **Anatomy.** Nine orbit faces per lattice cell: two sliver hexagons **0.020820490** (10°×3 + 230°×3), six hexagons **1.544113069** (40°×2 + 130°×1 + 170°×3) and one 24-gon **2.755858431** (10°×12 + 320°×12) — the dodecagon interior star, identical to the one `ah-dod-b-5` carries (the interior rosette depends on θe alone). Σ orbit areas = |det| at **+2 ulp** (inside the engine's 1e-12·|det| closure witness; stated, not smoothed).
- **Closure through the interior-completeness gate — the card's premise.** The DEFAULT whole-box entry AND its budget-k≤8 variant both panic verbatim: `hankin: extended-ray pairing incomplete at closing patch k = 3`. The card is built through `hankin::build_cells_ray_lines_interior` at k = 3, where the scaffold is COMPLETE: 24 rays / 12 pairs / 13 faces per class, the dodecagon partitioned to 11.19615242270662847 against its exact area 11.19615242270663202. Deepening the budget to k = 8 reproduces the closing bit-for-bit, so k = 3 is the geometry and not a shallow-budget artifact (kit `deeper_budget_reproduces_the_closing_bit_exactly`).

## Verification

- Substrate/lattice bit-identity + gap budget + site structure; orbit census 9 faces, Σ = |det| at +2 ulp, scaffold 24/12/13 COMPLETE (kit `substrate_is_bit_identical_and_exact`, `orbit_census_covers_the_supercell`).
- Face table: the (n, area, signed-angle-run) multiset pinned to 9 decimal places, every angle an exact multiple of 5°, every face summing to (n−2)·180° (kit `face_tables_match_measured_anatomy`, table `A_U5_FACES`).
- Symmetry declaration `p6m` / Hexagonal, measured: origin generators R60, R120, R180 and all six mirrors through the dodecagon centre hold at zero mismatch; a 7.5° mirror and an off-centre R60 do not (generator battery log, 2026-12-05).
- Determinism: two renders byte-identical; SVG pinned 105265 B / FNV-1a-64 0x0047b611f060d54a through the CLI plain-export route, `Pattern` mode (kit `determinism_byte_and_fnv_pins`).
- Distinctness at 480×480: min **0.8435** against the five siblings (`ah-dod-b-5`) and **0.4938** against other registered cards (the θK 80 register — now [`ah-oct-k70`](ah-oct-k70.md) at `--param theta_k=80`; the 2026-12-06 parametric consolidation folded the separate θK registers into that card), floors recorded beside measured values (kit `distinctness_matrix`). Cross-batch separation from the sibling batch's `ah-dod-16/45/72/b-16/b-45` cards is a landing-rebase item — those cards are not registered on this tip.
- Never clean at δ = 60: Fill refuses with the odd-degree gate at the measured **1180** odd vertices (±5 census region; kit `all_six_cards_refuse_delta60_fill_with_measured_counts`).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.
- Shape-mode palette note: 3 similarity classes in the measured window (347 tiles) — within the 8-slot palette, but the old vertex-count key collapsed the 6- and 24-gon faces into one slot; recorded in `shape_separation` COLLAPSED (2 old classes vs 3 shapes).

## Origin

Pillar-3 original construction (dod-rescue job, 2026-12-05): the dodecagon-grid θ-field is a new substrate choice for the extended-ray law — a single-template grid (dodecagons only, gaps silent) carried by the existing Hankin machinery, registered through the engine's interior-completeness entry after the whole-box gate was measured to refuse it. The machinery (ray pairing, patch closure, orbit census) is inherited; the substrate, the DOD-ONLY emission rule and the measured rescue premise are this job's contribution. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Substrate sibling: [`ah-dod-b-5`](ah-dod-b-5.md) · parity sisters: [`ah-dod-25-45`](ah-dod-25-45.md) · [`ah-dod-b-25-45`](ah-dod-b-25-45.md)
- Tricolor sisters: [`ah-dod-tri-25-45-65`](ah-dod-tri-25-45-65.md) · [`ah-dod-b-tri-20-30-45`](ah-dod-b-tri-20-30-45.md)
- Substrates: [`truncated-hexagonal`](truncated-hexagonal.md) · [`hankin-3-12-12`](hankin-3-12-12.md)
- Octagon-grid sisters (same rescue pattern): [`ah-oct-k70`](ah-oct-k70.md) (the θK 80 sister is now `--param theta_k=80` on that parametric card — the 2026-12-06 consolidation folded the separate θK registers into it)
- Render it: `cargo run -p tess-tui -- export --tiling ah-dod-5 --mode pattern --out ah-dod-5.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
