# Hankin theta-field tricolor two-tone checkerboard (6³, 30/60)

`ah-check-30-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

Checkerboard arrangement of the two contrasting register tiers on the regular hexagonal (6³) substrate — the corrected Avenue-B tricoloring, mapped to TWO contact angles: **class 0 (islands) at θK = 30° (engine θe = 60°), classes 1 and 2 (the θb hexagons) at θK = 60° (engine θe = 30°)**, zero split (δ = 0). STITCH architecture with the ray-only presentation (substrate suppression, user directive 2026-12-02): the paired rays of all three classes at every lattice instance are arranged jointly through `hankin::build_cells_ray_faces` — the emitted cells are the merged ray-bounded faces over the global supercell arrangement (hex boundaries dropped), seeded by congruence cluster; the per-class greedy pairing on the three shifted hexagon copies stays the construction scaffold (complete pairing, partition-exact, Σ = 3√3/2 per class). 9 merged orbit faces per ⟨(3,0),(1.5,3√3/2)⟩ cell (|det| = 9√3/2): 1 hexagon core, 2 dodecagon cores, 6 pentagons — Σ areas = |det| exactly.

## Specification

- **Substrate.** Flat-top unit hexagons (vertices at k·60°, edge 1): class 0 (θa islands) at the origin, class 1 (θb) at (1.5, √3/2), class 2 (θb) at (3.0, √3) — the three coset representatives of the (m+2n) mod 3 tricoloring. The 3-hexagon supercell ⟨(3,0),(1.5,3√3/2)⟩ (|det| = 9√3/2) is the class-0 sublattice ⟨2a1 − a2, a1 + a2⟩ of the hexagonal center lattice (a1 = (3/2, √3/2), a2 = (0, √3)) — proper coloring, no same-class adjacency, every hexagon's ring alternating the two other classes.
- **The checkerboard quality.** The two-tone mapping collapses classes 1 and 2 into one θb character, making the visible pattern a two-tone **checkerboard**: every class-1/2 hexagon's 6-neighbor ring strictly alternates θa/θb (three θa island neighbors at 120° spacing, three θb neighbors between); every class-0 hexagon is a θa island (zero class-0 neighbors, uniformly θb ring); θa density exactly 1/3 (one of three cells); same-θ adjacencies exist only between classes 1 and 2 (zero same-class, zero island-involving same-θ adjacency).
- **Angles (the convention trap).** Kaplan's θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. Class 0: θK = 30° → θe = 60°. Classes 1, 2: θK = 60° → θe = 30°.
- **Symmetry (p6m).** Because the two-tone mapping collapses classes 1 and 2, the D6 symmetry that the three-class tricoloring breaks (rot60/180/300, odd-axis mirrors) no longer distinguishes tiles: all six rotations about a class-0 centre and all six mirrors about the same centre preserve the two-tone tag, together with the class-0 sublattice translations (3,0) and (1.5,3√3/2). Measured by the exact class-tagged D6 probe (all 12 point elements preserve the two-tone tag) — not assumed.

## Verification

- Per-class Hankin completeness (pairing) and face-partition exactness |Σ faces − tile area| < 1e-9: all three classes pass (kit: three `HankinReport`s, Σ = 3√3/2 exactly).
- Merged ray-face census (kit, measured, ray-only emission): 9 orbit faces — hexagon core 1.948557 (class 0), 2 dodecagon cores 1.299038 each (classes 1, 2), 6 pentagons 0.541266 each (min face area 0.541266); min interior angle 60.000°; vertex counts [6×1, 12×2, 5×6]; orbit areas sum 9√3/2 exactly; torus edge parity exact (30 edge classes, each shared by exactly 2 cells). The scaffold (unchanged engine): class 0 — 6 quads at min area 0.1082531755, min interior-ish angle 30.000°, 6-gon core (area 1.9485571585); classes 1, 2 — 6 quads at min area 0.2165063509, min angle 60.000°, 12-gon core (area 1.2990381057). The 30° class lands in the small-sliver regime; the 60° class in the classical {6/2} hexagram regime.
- Checkerboard census (kit, ±3 (m,n) patch, integer arithmetic): 17 class-0 islands, 32 class-1/2 centers, all ring-alternating, zero same-class adjacencies, zero island-involving same-θ adjacency, patch class counts [17,16,16], θa density 0.3469.
- Partition exactness: Σ faces per class = 2.5980762113533156 = 3√3/2.
- Determinism: two in-process renders byte-identical through the CLI plain-export route (kit, pinned); byte length 0x211ac (135596), FNV-1a-64 0x5171c68470bdb8ce (recorded in REPORT.md and pinned in the kit).
- Distinctness: 480×480 raster vs ah-col-* (0.6269–0.7796), ah-3col-* (0.2248–0.4484) and uniform baselines (0.4126–0.5674); mutual vs the other two checkerboard cards (0.5462 vs 45-60, 0.6349 vs 20-80) — measured in kit.

## Origin

Pillar-3 creative composition: a two-tone coloring of the corrected Avenue-B tricolor substrate — the checkerboard arrangement of the contrasting tiles the user preferred over alternating-column layouts. Inherits the Hankin contact machinery, the stitch, and the published 6³ substrate; the checkerboard mapping and composition are this card's own. Unproven status: no published validation exists for this two-tone checkerboard field.
- Registry census + per-tiling doc + family doc sync (docs guards).

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same substrate, tricolor (three-angle) sweep: [`ah-3col-30-45-60`](ah-3col-30-45-60.md)
- Same substrate, alternating-column sweep: [`ah-col-30-60`](ah-col-30-60.md)
- sibling cards sharing the identical supercell: [`ah-check-45-60`](ah-check-45-60.md), [`ah-check-20-80`](ah-check-20-80.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-check-30-60 --mode pattern --out ah-check-30-60.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
