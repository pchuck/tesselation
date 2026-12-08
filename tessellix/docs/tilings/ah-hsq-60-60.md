# Hankin θ-field orthogonal hexagons + complementary squares (parametric θK pair, defaults 60°/60°)

`ah-hsq-60-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

**Parametric card** (consolidated 2026-12-06 from the two registers `ah-hsq-60-60`/`ah-hsq-60-90`): orthogonal-grid Hankin theta field (stitch — public engine APIs, no edits): stretched flat-top hexagons in a rectangular grid with complementary rotated-45° squares filling the corner interstices — one class per tile type, each class built through the existing public Hankin θ-field engine (`hankin::build_cells_ray_faces`, per-class scaffold + merged ray faces), one supercell tile vector. The Kaplan contact angles of the two classes are **editable parameters** (defaults θK = 60°/60° — one continuous strap system flowing through hexagons and squares alike). **Ray-only presentation** (substrate suppression 2026-12-02): the paired rays of every instance are arranged jointly and the substrate boundaries are dropped — the emitted cells are the merged ray-face orbits, seeded by congruence cluster, filling each ⟨(3, 0), (0, √3)⟩ supercell exactly once (|det| = 3√3; Σ areas = 3√3 engine-asserted at closing angles). δ = 0 (one-point construction).

## Parameters

- `theta_k_hex` — Kaplan contact angle of the hexagon class, range **0..90**, step 5, **default 60** (engine θe = 90° − θK).
- `theta_k_sq` — Kaplan contact angle of the square class, range **0..90**, step 5, **default 60**.
- `scale` / `rotation` — the standard similarity pair.

Values are read clamped (non-finite values fall back to the defaults 60°/60°). At angle pairs where the ray arrangement cannot close — the unreachable orbit-closure witness refuses, the engine's `assert!` caught by the wrapper — the card returns the named honest message with zero tiles and the lattice, never a panic and never silently adjusted geometry. The refusal boundary is measured (2026-12-07, the full 5° grid, 361 pairs): the field **closes for every hexagon angle θK hex ≤ 70°, at any square angle, and refuses whenever θK hex ≥ 75°** — closure depends on the hexagon class alone (θK hex ≥ 75° is engine θe ≤ 15°, where the hexagon's ray family cannot pair off). The kit pins (90°, 90°) as the live refusal.

Both removed registers' geometries are reachable: the old `ah-hsq-60-90` is this card at θK hex = 60°, θK sq = 90° and its render reproduces the removed register byte-for-byte (kit `determinism_byte_and_fnv_pins`).

## Specification

- **Substrate.** Orthogonal rectangular grid of stretched flat-top hexagons, edge-to-edge, with the complementary rotated-45° squares filling the corners: hexagon vertices (±1.5, 0), (±c, ±h) with h = √3/2 and c = (3−√3)/2 ≈ 0.634 (interior angles 90° at (±1.5, 0), 135° at the (±c, ±h) vertices); hexagon centres at (3p, √3q); squares at cell centers (1.5+3p, h+√3q), vertices (1.5+3p, √3q), (3−c+3p, h+√3q), (1.5+3p, √3+√3q), (c+3p, h+√3q). |det| per supercell = 3√3 = 1 hexagon (3√3 − 3/2) + 1 square (3/2) — exact.
- **Angles (the convention trap).** Kaplan's contact angle θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. The defaults: both classes θK = 60° → θe = 30°; the former `ah-hsq-60-90` register is θK 60°/90° → θe 30°/0°. The engine is polygon-agnostic (two rays per edge, any vertex count), so the hexagon (6-gon) and the square (4-gon) are built through the same call.
- **Symmetry (pmm).** The construction is translation-invariant under (3, 0) and (0, √3); mirrors x = 1.5 + 3k (each column is mirrored about its own axis); mirrors y = √3/2·m (each row is mirrored about its own horizontal centerline); rot180 about vertex/edge crossings. The substrate classes (6-gon vs 4-gon) are not exchanged by any symmetry; the declared lattice is rectangular, consistent with the AH-5/AH-6 cards. The symmetry declaration belongs to the substrate and lattice, not the angles.
- **Render law.** Substrate suppression (AH-7 pattern): the two per-class tile vectors are assembled by `build_cells_ray_faces` on the two in-cell tiles and the global ray arrangement; the hexagon/square substrates are construction scaffolding and never appear in the render.

## Verification

- Per-class Hankin scaffold completeness (pairing) and face-partition exactness |Σ faces − tile area| < 1e-9 at the defaults: both classes pass — class 0 (hexagon): 12 rays, 6 pairs, 7 faces (Σ = 3√3 − 3/2 = 3.6961524227); class 1 (square): 8 rays, 4 pairs, 5 faces (Σ = 3/2 = 1.5) (kit: two `HankinReport`s at every grid angle the wrapper builds).
- Merged ray-face census at the defaults (5 orbits, Σ = 3√3 = 5.1961524227): 2 hexagons (area 1.0209119491, min interior 105°), 2 octagons (0.9509618943 min 120°; 0.5490381057 min 60°), 1 dodecagon (1.6543285245, min interior 60°, runs 60×6/210×2/255×4); torus edge parity: every edge class, modulo the supercell lattice, is shared by exactly 2 cells (kit: `per_class_completeness_and_merged_partition`).
- Determinism: two renders through the exact CLI plain-export route (480×480 @ scale 1.0) byte-identical; byte length 128195, FNV-1a-64 0x6da27bb73b27c905, MD5 6f94896d9192718a9813fd40cb301ab9 at the defaults — the landed `ah-hsq-60-60` register's digits, unchanged — and 107315 B / FNV-1a-64 0x0341833bef7eadc6 at (60, 90), the landed `ah-hsq-60-90` register's digits (kit: byte/FNV pins; md5 pinned in REPORT.md).
- Parameter sensitivity: renders at (60, 60), (60, 90) and the off-register (45, 60) are three different arrangements (the pair is live); a coarse sweep of (θK hex, θK sq) never panics, refusals carry the named message and keep the lattice, and the refused (90°, 90°) caches its sentinel so a repeat query does not rebuild (kit `param_sensitivity_and_refusal`, `never_panics_over_a_coarse_angle_grid`, `refusal_is_cached_like_any_other_pair`).
- Distinctness: 480×480 raster |diff|>10 pixel fraction vs the other grid angle (60, 90) (0.3995) and the uniform 30°/45° baselines (0.3678 / 0.9758), the `ah-col-*` / `ah-3col-*` / `ah-check-*` family cards (all ≥ 0.4154) (kit: `distinctness_against_baselines_and_family`). The 60° uniform baseline is skipped by design: the default card IS `uniform_baseline(60.0)` (same construction), and the 80°/90° baselines panic the unreachable orbit-closure witness (θe = 10°/0° on both classes — `hankin.rs:717`) — the parametric wrapper catches that panic and refuses honestly.
- Coverage contract: the standard 3-test trio (`check_covers` / `check_rotated` / `check_det`) over the parametric card's own generate, in the module's tests — `ah_hsq_60_60_covers_region`, `ah_hsq_60_60_rotated_scaled`, `ah_hsq_60_60_deterministic`. The card is not a `lattice_tilings()` roster member (a roster entry is a baked `LatticeTiling`); the emit delegates to that same culling path, which the trio therefore exercises.

## Origin

Pillar-2/pillar-1 consolidation (user directive 2026-12-06) of the pillar-3 creative composition: a NEW substrate (orthogonal hexagon grid + complementary rotated-45° squares — the user directive 2026-12-02) driven by the existing Hankin θ-field engine via the stitch pattern (per-class public `build_cells_ray_faces` on the two in-cell tiles, merged orbits, seeds = congruence cluster; δ = 0). The substrate derivation (vertex table, area census) is the card's own; the consolidation makes the per-class θK pair editable with caching and an honest-refusal path (class-(a) re-parameterization — registry material, not pane material). Unproven status: no published validation exists for this card; the engine's per-class guarantees (pairing completeness, exact face partition) and the merged-orbit contract (Σ areas = |det|) are inherited.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same substrate, different composition: [`hankin-hex-motifs`](hankin-hex-motifs.md)
- Same stitch architecture: [`ah-col-35-60`](ah-col-35-60.md) · [`ah-col-20-80`](ah-col-20-80.md) · [`ah-col-45-60`](ah-col-45-60.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-hsq-60-60 --mode pattern --out ah-hsq-60-60.svg` (`--param theta_k_sq=90` selects the former `ah-hsq-60-90` register)

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
