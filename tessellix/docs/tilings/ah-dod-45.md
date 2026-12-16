# Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 45°)

`ah-dod-45` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated dodecagon-grid field (engine entry
> `hankin_dod_field::cells_for_angle_a` — global greedy pairing via
> `hankin::build_cells_ray_lines`): parameter `theta` (uniform engine field
> angle θe, declared 16°–85° at 1° steps, default 45°). It ABSORBS the
> former `ah-dod-16` and `ah-dod-72` registers: the carrier reproduces each
> bit-identically at its θe (pinned by the `ah_param` identity tests), and
> the default register renders byte-identically to the pre-consolidation
> card. The declared range is the UI surface; the measured closure corridor
> (2026-12-15 sweep battery, 1° ladder, the carrier's own complete &&
> partition gate): 69 of 70 points close — [16°, 59°] ∪ [61°, 85°], the
> single refusal being the genuine θe = 60.0° parallel-family hole
> (any angle the closure gate rejects answers with the honest message
> and the lattice kept, never a panic).

Truncated-hexagonal dodecagon grid — side-1 regular dodecagons on the 3.12.12 dodecagon-centre lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩ leaving equilateral gap triangles where three dodecagons meet (the truncated-hexagonal tiling 3.12.12) — with every dodecagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap triangles, which fire no rays of their own) until it meets a ray. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit. Uniform engine field angle θ = 45° (δ = 0) — the anchor angle of the landed `hankin-3-12-12` substrate card, now carrying the extended ray law.

## Specification

- **Substrate.** Regular dodecagon, side 1, vertices at 15° + 30°k about the cell centre — the template literal is bit-identical to the landed `hankin-3-12-12` TILE_0 (and, as a vertex set, a cyclic rotation by 11 of the landed `hankin-4-6-12` TILE_0). Lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩, |det| = 6 + 7√3/2 ≈ 12.062177826491070; per cell: 1 dodecagon (area 3(2+√3) = 6+3√3 ≈ 11.196152422706632) + 2 gap triangles (equilateral side 1, area √3/4 each), Σ = 6 + 7√3/2 = |det| exactly. Vertex configuration 3.12.12. DOD-ONLY midpoint policy: the gap triangles carry NO rays.
- **The extended ray law.** At every dodecagon edge midpoint the engine emits the two Hankin rays (interior directions at ±θ from the edge normal) plus their colinear **outward continuations**; pairing is the classic greedy cost law applied **globally** (no tile half-plane filter), each segment running until it meets a ray. Engine entry: `hankin::build_cells_ray_lines`.
- **θ convention.** The card label carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe = 45° here, δ = 0. The two ray lines through a shared midpoint meet at 2θ = 90° and 180° − 2θ = 90° — the orthogonal X register (the same 90°/90° crossing as the `ah-oct-45` and `hankin-3-12-12` anchors).
- **Closing window.** θe = 45° sits inside (A)'s measured closing set. Measured 2026-12-15 (sweep battery, 1° ladder, the carrier's own complete && partition gate): 69 of 70 points close — the closing set is [16°, 59°] ∪ [61°, 85°]; the genuine parallel-family hole is the single refusal θe = 60.0° (59°/61° close on both flanks), and θe = 60° is deliberately NOT a card. (The earlier 55-probe battery's tighter [16°, 55°] ∪ [65°, 85°] reading was superseded by this direct carrier-path ladder.)
- **Symmetry (p6m).** Hexagonal-lattice translations; the substrate's 12-fold local dihedral symmetry at the dodecagon centre with uniform θ; every substrate mirror/rotation maps edge midpoints to edge midpoints with the same θ, hence the global segment set to itself — the full p6m of the 3.12.12 substrate survives. Consistent with the registered `hankin-3-12-12` declaration (p6m, hexagonal lattice).

## Verification

- Scaffold completeness on the in-cell dodecagon (kit `orbit_census_covers_the_cell_exactly`): 24 rays, 12 pairs, 13 faces, COMPLETE, face partition Σ = dodecagon area 3(2+√3) to < 1e-13.
- Orbit census (kit `orbit_areas_and_face_signatures`): 9 orbit faces per lattice cell — central 24-gon **8.830127018922193** (interior-angle runs 90°×12 / 240°×12), six rim hexagons **0.485843918243516** (90°×3 / 120°×2 / 210°×1), two hexagons **0.158493649053891** (90°×3 / 150°×3); Σ = 6 + 7√3/2 = |det| within 1e-12 relative (measured ≤ 2 ulp). The runs are TRUE interior angles (the kit's signed convention): reflex angles >180° occur on the star-shaped faces; each run set sums to (n−2)·180°.
- Cross-substrate central-face finding (kit `central_face_is_tile0_local_across_substrates`): the central 24-gon at θe = 45° is congruent (same 24 vertices up to isometry, same angle runs, areas equal to ≤ 1e-13 — measured 3.6e-15) to the `ah-dod-b-45` central face — the spec's derivation verified bit-identity of the two central faces at 40°/50° where the digits happened to coincide; the kit pins the congruence form (area + angle runs + isometry-invariant vertex-distance census).
- Never-clean @60: Fill refuses with the honest odd-degree gate; recorded in the lib.rs `NEVER_CLEAN_60` census and gated live (kit `all_five_cards_refuse_delta60_fill`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length and FNV-1a-64 pinned (kit `determinism_byte_and_fnv_pins`).
- Distinctness (480×480 raster, per-pixel channel diff > 10; kit `distinctness_matrix`): full mutual matrix among the five `ah-dod-*` cards, vs the landed `ah-oct-*` extended-ray set, vs the REQUIRED same-family comparator `dodecagon-hexagram-honeycomb`, vs `hankin-4-8-8-rosette`, and vs the same-substrate landed anchors `hankin-3-12-12` / `hankin-4-6-12` — every pair clears the 0.2 floor except the honestly-flagged `ah-dod-45`/`ah-dod-72` pair (same substrate, two high registers; floor 0.15 for that pair only). The `ah-dec-*` sisters live in a sibling worktree — that comparison is a documented gap, not a silent pass.
- Coverage contract: standard 3-test trio (`check_coverage`, `check_deterministic`, `check_rotated_scaled`) + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster (lib.rs guards).

## Origin

Pillar-3 creative composition (dodecagon θ-field directive, 2026-12-05): the first extended-ray Hankin θ-fields on the two uniform regular-dodecagon substrates. The ray law and engine entry (`build_cells_ray_lines`) are inherited machinery from the `ah-oct-*` landing; the DOD-ONLY midpoint policy, the (A)/(B) substrate pair, the closing-window taxonomy, and the TILE_0-local central-face congruence finding are this card family's own. Derivation: `.scratch/pane-rebuild/sub-12/REPORT.md` (55-probe battery). Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Sister registers: this carrier's θe = 16° and θe = 72° (the former `ah-dod-16` / `ah-dod-72` cards, absorbed wave-2)
- Other substrate, same law: [`ah-dod-b-45`](ah-dod-b-45.md) (whose θe = 16° absorbed the former `ah-dod-b-16`)
- Substrate anchor: [`hankin-3-12-12`](hankin-3-12-12.md) (the θK = 45° midpoint-chord card on this very lattice)