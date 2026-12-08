# Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (parametric θK, default 70°)

`ah-oct-k70` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

**Parametric card** (consolidated 2026-12-06 from the two Kaplan-register cards `ah-oct-k70`/`ah-oct-k80`): orthogonal octagon grid — side-1 regular octagons on the square lattice ⟨(1+√2, 0), (0, 1+√2)⟩ leaving 45°-rotated gap squares where four octagons meet (the truncated-square tiling 4.8.8) — with every octagon edge midpoint firing its Hankin rays **extended across the substrate** at an editable **Kaplan contact angle θK** (default θK = 70° = engine field angle **θe = 20°**, δ = 0). This is the shallow complement of the uniform [`ah-oct-25`](ah-oct-25.md) series: that card's `theta` parameter carries the *engine* angle θe; this card is the *Kaplan* reading, θe = 90° − θK. The `k` prefix on the id is what keeps the two conventions from ever being conflated.

## Parameters

- `theta_k` — Kaplan contact angle θK in degrees, range **70..80**, step 10, **default 70** (engine θe = 90° − θK, so the grid is θe 20°/10° — the two measured Kaplan registers). Values are read clamped to the declared range (a non-finite value falls back to the default); off-grid values are judged by the interior-completeness gate, not snapped. Measured 2026-12-07 at 70°, 72.5°, 75°, 77.5° and 80°: **no in-range angle refuses** — the shallow family closes through the interior entry across the range. Where the gate does trip (the column and orthogonal-hexagon cards) the card answers with the named honest message, zero tiles and the lattice, never a panic.
- `scale` / `rotation` — the standard similarity pair.

Both removed Kaplan registers' geometries are reachable: the old `ah-oct-k80` is this card at θK = 80° and its render reproduces the removed register byte-for-byte (kit `determinism_byte_and_fnv_pins`).

## Specification

- **Substrate.** Identical to the uniform series: regular octagon, side 1, centred at the cell centre (L/2, L/2) with L = 1+√2, byte-reused from the registered `hankin-4-8-8` substrate. Per lattice cell: 1 octagon + 1 gap square; Σ = 3+2√2 = L² = |det| exactly. Vertex configuration 4.8.8.
- **The extended ray law.** Identical to the uniform series: every octagon edge midpoint emits its two Hankin rays plus colinear outward continuations; the classic greedy cost law is applied **globally** (no tile half-plane filter), each segment running until it meets a ray; midpoint-slot dedup merges the colinear neighbour pairs into single rays — continuous straps through the axis edges. At the default θe = 20° the two ray lines through a shared midpoint meet at 2θ = 40° and 180° − 2θ = 140° — a **wide X** crossing (the uniform card at θ = 70° is the complementary narrow 140°/40° reading on the same substrate).
- **Closure through the interior-completeness gate.** At the shallow grid angles the orbit census closes EXACTLY at every witness patch (six orbit faces, Σ = |det| to ~1e-14, patch-independent maximum meeting cost), but the DEFAULT global-completeness gate refuses: a constant **16-ray rim layer** — two sampling layers outside the emitted-face box — strands at the finite sampling box at every patch, a greedy finite-box artifact, never an interior ray (engine-rescue probe log, 2026-12-04). The engine's interior-completeness entry `hankin::build_cells_ray_lines_interior` measures pairing completeness on the inner box (max(|u.x|,|u.y|) < k−1) instead of the whole finite patch; at k = 3 the interior pairing is complete, so the card closes with the exact witness identity and a loud refusal if any interior ray ever strands. The default gate's behavior on every field that closed before this engine edit is unchanged (verified bit-for-bit). The parametric wrapper validates the per-tile face partition at every grid angle and refuses on any gate trip.

## Verification

- Orbit census at defaults: 6 orbit faces per lattice cell — centred 16-gon 2.25834, four axis hexagons 0.82581, clipped gap 8-gon 0.26685; Σ = 3+2√2 = |det| exactly (kit `hankin_oct_kaplan`).
- Refusal battery (kit `default_entry_still_refuses_the_shallow_registers`): the default entry still panics `hankin: extended-ray pairing incomplete at closing patch k = 3` at θe = 20/10, and the interior entry still refuses the six open checkerboard channels with the verbatim final-budget panic — the gate rescues rim artifacts, never an open census.
- Zero drift (engine + kit): on every register that closed under the default gate the interior entry reproduces the default emission bit-for-bit.
- Determinism: two renders through the plain-export route byte-identical; SVG pinned 153082 B / FNV-1a-64 0x5dee641c579c7e44 at θK = 70 — the landed `ah-oct-k70` register's digits, unchanged — and 153082 B / 0x99ea64f9afa7621c at θK = 80, the landed `ah-oct-k80` register's digits (kit `determinism_byte_and_fnv_pins`).
- Parameter sensitivity: renders at θK = 70 and θK = 80 differ (the parameter is live, not decorative); a 10° parameter sweep never panics (kit `param_sensitivity_and_refusal`, `never_panics_over_a_coarse_angle_grid`).
- Distinctness at 480×480: vs the uniform card at θe = 70 the reading is 0.5159; vs the other Kaplan grid angle 0.2534 (kit `distinctness_matrix`).
- Never clean at δ = 60: odd-degree vertices at the X crossings; Fill refuses honestly (NEVER_CLEAN_60 + kit `cards_refuse_delta60_fill`).
- Coverage contract: the standard 3-test trio over the parametric card's own generate, in the module's tests — `ah_oct_k70_covers_region`, `ah_oct_k70_rotated_scaled`, `ah_oct_k70_deterministic`. The card is not a `lattice_tilings()` roster member (a roster entry is a baked `LatticeTiling`); the emit delegates to that same culling path, which the trio therefore exercises.

## Origin

Pillar-2/pillar-1 consolidation (user directive 2026-12-06): the two Kaplan-register cards of the extended-ray octagon-grid series rebuilt as ONE parametric card whose Kaplan contact angle is an editable `Parameters` field, reusing the identical measured engine entries (class-(a) re-parameterization — registry material, not pane material). The underlying construction — ray law, interior-completeness rescue, register pair — is the pillar-3 work of the 2026-12-03/04 engine-rescue job; the parametric wrapper, caching and honest-refusal path are this consolidation's machinery. Unproven status: no published validation exists for these cards.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Uniform θe parametric sibling: [`ah-oct-25`](ah-oct-25.md)
- Checkerboard (two-angle) sibling: [`ah-oct-50-70`](ah-oct-50-70.md)
- Column parametric sibling: [`ah-oct-col-50-70`](ah-oct-col-50-70.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-oct-k70 --mode pattern --out ah-oct-k70.svg` (`--param theta_k=80` selects the former `ah-oct-k80` register)

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
