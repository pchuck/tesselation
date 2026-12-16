# Extended-ray Hankin θ-field on the octagon checkerboard (parametric θa/θb, defaults 50°/70°)

`ah-oct-50-70` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

> **Wave-2 consolidation (2026-12-15).** This card was CONVERTED to a
> parametric carrier (id unchanged; engine entry `hankin_oct_field_cb::cells`):
> parameters `theta_a`/`theta_b` (the two per-class engine field angles,
> declared 0°–90° at 5° steps at conversion time, defaults 50°/70°). No
> register was absorbed;
> the default pair renders byte-identically to the pre-conversion card
> (pinned by the `ah_param` identity test). The closing corridor is MEASURED
> (2026-12-15 sweep battery, the full 19×19 5° grid, engine-certified
> complete + partitioned): **18 of 361 pairs close** — the far-corner region
> {(25,80), (25,85), (25,90), (30,80), (30,85), (30,90), (35,90)} and its
> class-swap mirror {(80,25), (80,30), (85,25), (85,30), (90,25), (90,30),
> (90,35)}, plus the registered pair's 5°-neighbourhood {(50,70), (55,70),
> (70,50), (70,55)}. The set is symmetric under θa ↔ θb as the
> construction's class-swap translation symmetry requires (a consistency
> check on the measurement). Every other pair answers with the card's honest
> refusal — zero tiles, lattice kept, never a panic (the engine's own
> closure gates are caught at the card layer). The declared bounds stayed
> wide at conversion time per the COL_PARAMS precedent: the corridor was a
> measurement, not a clamp — superseded by the narrowing below.

> **Slider narrowing (2026-12-16, user directive).** The visual evaluator
> explored both octagon-grid cards and re-checked the range: the declared
> angle ranges are narrowed to **48..57 × 68..72 at 1° steps** — the
> user-confirmed envelope of the measured 1° closing corridor (44 of the
> rectangle's 50 pairs close; the 6 measured interior refusers take the
> named honest refusal — enumerated under Parameters) — the SAME range as
> the columns card `ah-oct-col-50-70`. The registered default (50, 70)
> sits inside the range; the default export is byte-identical.
> Out-of-bounds requests clamp to the bounds; interior pairs the engine's
> closure gate rejects still answer with the named honest message (the
> honest-refusal contract covers interior refusers). The 2026-12-15
> far-corner clusters lie OUTSIDE the narrowed sliders (they remain
> engine-level facts, recorded above); the 1°-resolution card-layer map
> of the declared rectangle is enumerated under Parameters.

The orthogonal octagon grid (the truncated-square tiling 4.8.8) **two-colored by `(m + n) mod 2`** — a genuine two-coloring of its edge-adjacency graph, which is the square lattice itself and therefore bipartite. Class-0 octagons fire Hankin rays at engine field angle θ = 50°, class-1 octagons at θ = 70° (δ = 0); the rays are extended across the substrate exactly as in the uniform `ah-oct-*` series (each ray runs until it meets a ray from an adjacent octagon). Because the two classes meet at every axis edge, the two fields interlace and no continuous strap passes through a shared midpoint: eight directed arms cross there. The emitted cells are the faces of the global arrangement merged one per orbit of the parity lattice.

## Parameters

- `theta_a` — engine field angle of the class-0 octagons, range **48..57**, step 1, **default 50** (Kaplan θK = 90° − θa).
- `theta_b` — engine field angle of the class-1 octagons, range **68..72**, step 1, **default 70**.
- `scale` / `rotation` — the standard similarity pair.

The declared bounds 48..57 × 68..72 are the user-confirmed envelope of the measured 1° closing corridor (2026-12-16 narrowing; the same range as the columns card). The measured rectangle is **44 closers / 6 interior refusers** — the six refusers are (54°, 72°), (55°, 72°), (56°, 72°), (57°, 72°), (56°, 71°), (57°, 71°), and they still answer with the named honest message, zero tiles, and the lattice (the honest-refusal contract covers interior refusers; the bounds land as the user ruled). The corridor also extends BEYOND the declared bounds: the wide-window card-layer sweep (bounding window θa 46..60 × θb 65..75, pre-narrowing card) closed θa 46–47 for every θb 68–75, θa 58–60 at θb 68–69, and θa 48–51 at θb 73–75 — those pairs are unreachable by design. Values are read clamped to the declared bounds (non-finite values fall back to the defaults 50°/70°).

The 1°-resolution card-layer map of the declared rectangle (fresh card per pair, 2026-12-16 battery; rows = θb descending, columns = θa ascending 48..57; `C` = closes with tiles, `r` = the named honest refusal):

```
θa     48 49 50 51 52 53 54 55 56 57
θb 72 | C  C  C  C  C  C  r  r  r  r |
θb 71 | C  C  C  C  C  C  C  C  r  r |
θb 70 | C  C  C  C  C  C  C  C  C  C |
θb 69 | C  C  C  C  C  C  C  C  C  C |
θb 68 | C  C  C  C  C  C  C  C  C  C |
```

The columns sibling `ah-oct-col-50-70` measured the IDENTICAL rectangle map (44/6, same six refusers).

## Specification

- **Substrate.** Regular octagons, side 1, on the square lattice ⟨(L, 0), (0, L)⟩ with L = 1+√2 (the 4.8.8 grid); the class-0 octagon is byte-reused from `hankin-4-8-8`. Octagon `(m, n)` is colored `(m + n) mod 2`: axis-edge neighbours are always opposite-class; the four diagonal gap-square neighbours are same-class; class density 1/2.
- **Period cell.** A coloring-preserving translation `(u, v)` needs `u + v` even, so the parity sublattice `{(u, v) : u + v even}` has index 2 in `L·Z²`. Its basis **⟨(2L, 0), (L, L)⟩** (both vectors have even coordinate-sum) is used here: `det = 2L² = 2(3+2√2)`, holding one class-0 and one class-1 octagon (plus two gap squares). The class-1 octagon is the class-0 table translated by `(L, 0)` — an odd-sum shift, hence the opposite class — pinned bit-exact so the shared-edge midpoint slots agree to the engine's 1e-9 tolerance.
- **The mixed-midpoint meeting law (the key feature).** At a midpoint shared by opposite-class octagons (θa ≠ θb) the two owners fire different field angles, so their rays are NOT the colinear negation that lets a uniform shared midpoint merge into one strap ray. Instead **eight directed arms** meet at the point (each owner contributes its line's two directions and both colinear continuations); the arms cross and there is no continuous strap. The eight consecutive angular gaps have the closed form `{ 2·θa (×2), θb − θa (×4), 180° − 2·θb (×2) }`, which for `(θa, θb) = (50°, 70°)` is `{100°, 100°, 40°, 40°, 20°, 20°, 20°, 20°}`.
- **Symmetry (p4m).** The checkerboard ornament retains the octagon grid's p4m point symmetry (the two-coloring is preserved by the lattice translations that keep parity, by the 4-fold rotation about a gap-square centre, and by the substrate mirrors through opposite gap squares); the parity cell is a valid coloring period. Declared p4m / square, matching how the landed AH-7 checkerboard declares its doubled cell.

## Verification

- Orbit census: **28 orbit faces per parity cell** with a COMPLETE global pairing; Σ face areas = 11.656854… = |det| = 2(3+2√2) to ratio 1.000000 (measured ≤ 2 ulp). Corner-count histogram `{4:12, 5:8, 6:4, 8:1, 12:2, 16:1}`.
- Mixed-midpoint arm structure pinned two ways: analytically (the eight-arm gap multiset above) and by the interior-angle census of the emitted faces, in which **20°, 40° and 100° each occur** (the fundamental midpoint is not a vertex of any orbit-merged representative, so the arm structure is read off the angle census).
- Determinism: two renders through the plain-export route byte-identical (kit `determinism_byte_and_fnv_pins`).
- Distinctness vs the uniform register at θ = 70 — [`ah-oct-25`](ah-oct-25.md) at `--param theta=70` (its nearest uniform neighbour — the checkerboard is a genuine two-angle refinement, not a re-basing artifact) — and the rest of the series (kit `distinctness_matrix`; measured against the then-separate `ah-oct-*` registers, which the 2026-12-06 parametric consolidation folded into `ah-oct-25` at those θ values).
- Coverage contract: standard 3-test trio + `lattice_culling_matches_brute_force` via the `lattice_tilings()` roster.

## Origin

Pillar-3(b) creative composition on the user directive 2026-12-03 and the M295 extended-ray machinery: the octagon grid's own bipartite axis-edge adjacency supplies a true two-coloring, a parity period cell carries two field angles, and the two extended ray-fields interlace across the checkerboard. Built entirely from existing substrate + engine machinery (`hankin::build_cells_ray_lines`, the `hankin-4-8-8` octagon class); the checkerboard angle-pair construction and the mixed-midpoint eight-arm law are its own contribution. **Two sibling checkerboards requested in the directive — `(70°, 80°)` and `(30°, 70°)` — genuinely refuse to close** (the global pairing is incomplete at every closing patch, k = 3..=6; the engine refuses, reported never bypassed), so they are not cards. Unproven status: no published validation exists for this card.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Uniform siblings (one field angle): [`ah-oct-25`](ah-oct-25.md) at θ = 30°/45°/60°/70°/80° (`--param theta=30` … `--param theta=80`; the 2026-12-06 parametric consolidation folded the separate θ registers into this one card)
- Two-coloring precedent: the AH-7 hexagon checkerboard trio
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-50-70 --mode pattern --out ah-oct-50-70.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
