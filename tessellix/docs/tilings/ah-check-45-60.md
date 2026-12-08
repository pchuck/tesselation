# Hankin θ-field tricolor two-tone checkerboard (6³, parametric θK pair, defaults 45°/60°)

`ah-check-45-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

**Parametric card** (consolidated 2026-12-06 from the three registers `ah-check-30-60`/`ah-check-45-60`/`ah-check-20-80`): checkerboard arrangement of the two contrasting register tiers on the regular hexagonal (6³) substrate — the corrected Avenue-B tricoloring, mapped to TWO contact angles: **class 0 (islands) at an editable θK (default 45°, engine θe = 45°), classes 1 and 2 (the θb hexagons) at an editable θK (default 60°, engine θe = 30°)**, zero split (δ = 0). STITCH architecture with the ray-only presentation (substrate suppression, user directive 2026-12-02): the paired rays of all three classes at every lattice instance are arranged jointly through `hankin::build_cells_ray_faces` — the emitted cells are the merged ray-bounded faces over the global supercell arrangement (hex boundaries dropped), seeded by congruence cluster; the per-class greedy pairing on the three shifted hexagon copies stays the construction scaffold (complete pairing, partition-exact, Σ = 3√3/2 per class at closing angles). At the defaults: 9 merged orbit faces per ⟨(3,0),(1.5,3√3/2)⟩ cell (|det| = 9√3/2) — 3 dodecagon cores, 6 hexagons — Σ areas = |det| exactly.

## Parameters

- `theta_k_island` — Kaplan contact angle of the class-0 islands, range **0..90**, step 5, **default 45** (engine θe = 90° − θK).
- `theta_k_ring` — Kaplan contact angle of the class-1/2 ring hexagons, range **0..90**, step 5, **default 60**.
- `scale` / `rotation` — the standard similarity pair.

Values are read clamped (non-finite values fall back to the defaults 45°/60°). The refusal machinery is the same honest contract as the rest of the family — zero tiles, the named message, the lattice, never a panic — but measured 2026-12-07 over the full 5° grid (361 pairs of (θK island, θK ring), edges and diagonals included) **this card never reaches it**: every pair closes, including the degenerate-looking (0°, 0°) and (90°, 90°) corners. The live refusal shape is pinned on the cards of this family that do reach it (kits `hankin_oct_field_col`, `hankin_hex_field_ah8`).

All three removed registers' geometries are reachable: the old `ah-check-30-60` is this card at (45 → 30, 60) and `ah-check-20-80` at (20, 80); their renders reproduce the removed registers byte-for-byte (kit `determinism_byte_and_fnv_pins`).

## Specification

- **Substrate.** Flat-top unit hexagons (vertices at k·60°, edge 1): class 0 (θa islands) at the origin, class 1 (θb) at (1.5, √3/2), class 2 (θb) at (3.0, √3) — the three coset representatives of the (m+2n) mod 3 tricoloring. The 3-hexagon supercell ⟨(3,0),(1.5,3√3/2)⟩ (|det| = 9√3/2) is the class-0 sublattice ⟨2a1 − a2, a1 + a2⟩ of the hexagonal center lattice (a1 = (3/2, √3/2), a2 = (0, √3)) — proper coloring, no same-class adjacency, every hexagon's ring alternating the two other classes.
- **The checkerboard quality.** The two-tone mapping collapses classes 1 and 2 into one θb character, making the visible pattern a two-tone **checkerboard**: every class-1/2 hexagon's 6-neighbor ring strictly alternates θa/θb (three θa island neighbors at 120° spacing, three θb neighbors between); every class-0 hexagon is a θa island (zero class-0 neighbors, uniformly θb ring); θa density exactly 1/3 (one of three cells); same-θ adjacencies exist only between classes 1 and 2 (zero same-class, zero island-involving same-θ adjacency). The coloring is angle-independent — it holds at every grid value of the pair.
- **Angles (the convention trap).** Kaplan's θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. Defaults: class 0 θK = 45° → θe = 45°; classes 1, 2 θK = 60° → θe = 30°. The removed ladder read θK island 30°/45°/20° (θe 60/45/70) against ring 60°/60°/80° (θe 30/30/10).
- **Symmetry (p6m).** Because the two-tone mapping collapses classes 1 and 2, the D6 symmetry that the three-class tricoloring breaks (rot60/180/300, odd-axis mirrors) no longer distinguishes tiles: all six rotations about a class-0 centre and all six mirrors about the same centre preserve the two-tone tag, together with the class-0 sublattice translations (3,0) and (1.5,3√3/2). Measured by the exact class-tagged D6 probe (all 12 point elements preserve the two-tone tag) — not assumed. The symmetry declaration belongs to the coloring and lattice, not the angles.

## Verification

- Per-class Hankin completeness (pairing) and face-partition exactness |Σ faces − tile area| < 1e-9 at the defaults: all three classes pass (kit: three `HankinReport`s, Σ = 3√3/2 exactly).
- Merged ray-face census at the defaults (kit, measured, ray-only emission): 9 orbit faces — 12-gon core 1.647114 (class 0), 2 dodecagon cores 1.299038 each (classes 1, 2), 6 hexagons 0.591506 each (min face area 0.591506); min interior angle 60.000°; vertex counts [12×3, 6×6]; orbit areas sum 9√3/2 exactly; torus edge parity exact (36 edge classes, each shared by exactly 2 cells). The scaffold (unchanged engine): class 0 — 6 quads at min area 0.1584936491, min interior-ish angle 45.000°, 12-gon core (area 1.6471143170); classes 1, 2 — 6 quads at min area 0.2165063509, min angle 60.000°, 12-gon core (area 1.2990381057). The 45° class lands in the truncated-12-gon regime; the 60° class in the classical {6/2} hexagram regime.
- Checkerboard census (kit, ±3 (m,n) patch, integer arithmetic): 17 class-0 islands, 32 class-1/2 centers, all ring-alternating, zero same-class adjacencies, zero island-involving same-θ adjacency, patch class counts [17,16,16], θa density 0.3469.
- Partition exactness: Σ faces per class = 2.5980762113533156 = 3√3/2.
- Determinism: two in-process renders byte-identical through the CLI plain-export route (kit, pinned); byte length 0x26a93 (158355), FNV-1a-64 0x3e45d90944ce2b7e at the defaults — the landed `ah-check-45-60` register's digits, unchanged — and 0x211ac / 0x5171c68470bdb8ce at (30, 60), 0x26a93 / 0xc5edfd7ffddb63ee at (20, 80), the two other landed registers' digits (recorded in REPORT.md and pinned in the kit).
- Parameter sensitivity: the three grid points of the old ladder plus the off-register (60°, 60°) render four ways (the pair is live); a coarse sweep of (θK island, θK ring) never panics and never silently empties — measured closure at every pair, bound clamping to the 0°/90° edges and a non-finite fallback to the defaults 45°/60° (kit `param_sensitivity_and_refusal`, `never_panics_over_a_coarse_angle_grid`, `angle_cache_builds_once_per_pair`).
- Distinctness: 480×480 raster vs ah-col-* (0.6795–0.8137), ah-3col-* (0.3552–0.6212) and uniform baselines (0.2091–0.4789); mutual vs the two other grid points of this card (0.5462 vs (30, 60), 0.3458 vs (20, 80)) — measured in kit.
- Coverage contract: the standard 3-test trio over the parametric card's own generate, in the module's tests — `ah_check_45_60_covers_region`, `ah_check_45_60_rotated_scaled`, `ah_check_45_60_deterministic`. The card is not a `lattice_tilings()` roster member (a roster entry is a baked `LatticeTiling`); the emit delegates to that same culling path, which the trio therefore exercises.

## Origin

Pillar-2/pillar-1 consolidation (user directive 2026-12-06) of the pillar-3 creative composition: a two-tone coloring of the corrected Avenue-B tricolor substrate — the checkerboard arrangement of the contrasting tiles the user preferred over alternating-column layouts. Inherits the Hankin contact machinery, the stitch, and the published 6³ substrate; the checkerboard mapping and composition are the card's own. The consolidation exposes the island/ring θK pair as editable parameters with caching and an honest-refusal path (class-(a) re-parameterization — registry material, not pane material). Unproven status: no published validation exists for this two-tone checkerboard field.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same substrate, tricolor (three-angle) sweep: [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md)
- Same substrate, alternating-column sweep: [`ah-col-45-60`](ah-col-45-60.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-check-45-60 --mode pattern --out ah-check-45-60.svg` (`--param theta_k_island=30` selects the former `ah-check-30-60` register)

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
