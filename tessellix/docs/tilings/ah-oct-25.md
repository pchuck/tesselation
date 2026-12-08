# Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°)

`ah-oct-25` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

**Parametric card** (consolidated 2026-12-06 from the 13 uniform registers `ah-oct-25/30/35/40/45/50/55/60/65/70/75/80/85`): orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate**: each ray continues past the tile boundary (and past the gap squares, which fire no rays of their own) until it meets a ray from an adjacent octagon. The emitted cells are the faces of the global ray arrangement merged one per lattice orbit, seeded by congruence cluster. The uniform engine field angle θe is an **editable parameter** (δ = 0).

## Parameters

- `theta` — uniform engine field angle θe in degrees, range **25..85**, step 5, **default 25** (Kaplan contact θK = 90° − θ). The 5° grid is the oct-sweep battery's measured ladder: every grid angle closes on the base engine with a COMPLETE pairing. Values are read clamped to the declared range (a non-finite value falls back to the default); off-grid values are judged by the engine's closure gate, not snapped. Measured 2026-12-07 over the full range (the 5° ladder plus off-grid probes at 27.5°/33.3°/44.999°/62.5°/84°): **no in-range angle refuses** on this substrate. Where the θ-field's closure gate does trip — the column and orthogonal-hexagon cards — the card answers with the named honest message, zero tiles and the lattice, never a panic and never silently adjusted geometry.
- `scale` / `rotation` — the standard similarity pair.

Every removed uniform register's geometry is reachable: set `theta` to the register's θe (e.g. the old `ah-oct-70` is this card at θ = 70°) and the render reproduces the removed register byte-for-byte (kit `determinism_byte_and_fnv_pins`).

## Specification

- **Substrate.** Regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2; the octagon class is byte-reused from the registered `hankin-4-8-8` substrate (class-0 tile). The 4 axis-parallel edges are shared edge-to-edge with the N/S/E/W neighbour octagons; the 4 diagonal edges bound the **gap squares**. Per lattice cell: 1 octagon (area 2(1+√2)) + 1 gap square (area 1); Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Every octagon edge midpoint emits its two Hankin rays plus colinear outward continuations; the classic greedy cost law is applied **globally** (no tile half-plane filter), each segment running until it meets a ray. At a shared axis-edge midpoint the neighbour's inward ray is the exact colinear negation of our outward continuation, so the midpoint-slot dedup merges them into ONE ray — continuous straps through the axis edges. Engine entry: `hankin::build_cells_ray_lines` (via the parametric wrapper `ah_param::AhParamCard`, which caches cells per angle and guards the engine's closure gate). The orbit-closure witness patches k = 3..=6; every grid angle closes with a COMPLETE pairing (oct-sweep battery, `.scratch/pane-rebuild/oct-sweep/REPORT.md`).
- **θ convention.** The `theta` parameter carries the **engine** angle θe (measured from the edge normal); Kaplan's θK = 90° − θe. The two ray lines through a shared midpoint meet at 2θ and 180° − 2θ: at the default θ = 25° a wide X of 50°/130°; the deep-contact standouts θ = 75° (contact 15°) and θ = 85° (contact 5°) are grid values.

## Verification

- Scaffold completeness on the in-cell octagon: 16 rays, 8 pairs, 9 faces, COMPLETE, face partition Σ = octagon area 2(1+√2), at every grid angle (kit `orbit_census_covers_the_cell_exactly` + `param_sensitivity_and_refusal`).
- Orbit census: 6 orbit faces per lattice cell — centred 16-gon, four axis hexagons, clipped gap 8-gon; Σ = 3+2√2 = |det| exactly (kit).
- Determinism: two renders through the plain-export route byte-identical at defaults; SVG pinned 153082 B / FNV-1a-64 0x9ce3b0865c81f914 — the landed `ah-oct-25` register's digits, unchanged (kit `determinism_byte_and_fnv_pins`); every removed register's old pin reproduces at its grid angle.
- Refusal is honest (measured 2026-12-07: the octagon ladder closes at every angle, so no in-range refusal is reachable at this card): a refusal returns zero tiles with the named message and the lattice — the wrapper catches the engine's closure-gate panic; the 5° sweep plus the 2.5° off-grid mid points never panic (kit `param_sensitivity_and_refusal`, `never_panics_over_a_coarse_angle_grid`). The live refusal shape is pinned on the cards that do reach it (kits `hankin_oct_field_col`, `hankin_hex_field_ah8`).
- Distinctness vs the no-extension uniform baseline and across grid angles (kit `distinctness_matrix`, `param_sensitivity_and_refusal`).
- Coverage contract: the standard 3-test trio over the parametric card's own generate, in the module's tests — `ah_oct_25_covers_region`, `ah_oct_25_rotated_scaled`, `ah_oct_25_deterministic`. The card is not a `lattice_tilings()` roster member (a roster entry is a baked `LatticeTiling`); the emit delegates to that same culling path, which the trio therefore exercises.

## Origin

Pillar-2/pillar-1 consolidation (user directive 2026-12-06): the 13 uniform registers of the extended-ray octagon θ-field family rebuilt as ONE parametric card whose contact angle is an editable `Parameters` field, reusing the identical measured engine entries (class-(a) re-parameterization — registry material, not pane material). The underlying construction (ray law, engine entry `build_cells_ray_lines`, register ladder) is the pillar-3 work of the 2026-12-03/05 register jobs; the parametric wrapper, caching and honest-refusal path are this consolidation's machinery. Unproven status: no published validation exists for these cards.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Kaplan-register parametric sibling (shallow θK side): [`ah-oct-k70`](ah-oct-k70.md)
- Checkerboard (two-angle) sibling: [`ah-oct-50-70`](ah-oct-50-70.md)
- Column parametric sibling: [`ah-oct-col-50-70`](ah-oct-col-50-70.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-25 --mode pattern --out ah-oct-25.svg` (`--param theta=70` selects a former register)

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
