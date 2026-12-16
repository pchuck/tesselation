# Hankin theta-field mid columns (6³, parametric θK pair, defaults 35°/60°)

`ah-col-35-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated θK column pair (engine entry
> `hankin_hex_field_ah6::cells_for_angles`): parameters `theta_k_a`/
> `theta_k_b` (Kaplan contact angles per class, declared 0°–90° at 5° steps,
> defaults 35°/60°). It ABSORBS the former `ah-col-20-80` register (the
> AH-5 "extreme columns" card) at θK = (20°, 80°): the carrier reproduces
> that register bit-identically (pinned by the `ah_param` identity test),
> and the default register renders byte-identically to the pre-consolidation
> card. The AH-5 and AH-6 constructions are unified on the shared ah6
> engine (group-1 congruence — bit-identical tiles, engine call, lattice
> and cells at the shared (20°, 80°) pair — and the former P2-vs-pmm
> declaration conflict resolved by symmetry measurement: the 2026-12-15
> probe finds two perpendicular mirror families and 2-fold rotations, no
> diagonal mirrors and no glides, identically at BOTH registers,
> confirming the pmm declaration below).

Column-alternating Hankin theta field on the regular hexagonal (6³) substrate — the mid-column combo: class 0 (even columns) at Kaplan contact angle θK = 35° (engine θe = 55°), class 1 (odd columns) at θK = 60° (engine θe = 30°), zero split (δ = 0, one-point construction). STITCH scaffold with a **ray-only** presentation (substrate-suppression directive 2026-12-02): each class runs the existing public Hankin greedy inference on its shifted hexagon copy (per-class Σ stitch-face areas = 3√3/2 exactly, 7 faces: 6 quads + one 12-gon core); the render drops the substrate — the paired rays of every instance are arranged jointly and the hexagon boundary curves discarded, so faces sharing a substrate edge merge. What is emitted per ⟨(3, √3), (0, √3)⟩ cell (|det| = 3√3) is exactly 6 ray-face orbits: the 12-gon cores 1.850132 (35° class) and 1.299038 (60° class), 2 hexagons 0.557670, 2 hexagons 0.465821, filling the cell exactly once (Σ areas = |det|, engine-asserted). Seeds are congruence clusters (4 shape colors, the classic Hankin presentation).

## Specification

- **Substrate.** Flat-top unit hexagons (vertices at k·60°, edge 1): class 0 at the origin, class 1 at (3/2, √3/2). The 2-hexagon supercell ⟨(3, √3), (0, √3)⟩ (|det| = 3√3 = 2 × hexagon area 3√3/2) is the even/odd-column supercell of the flat-top 6³ packing — class 0 occupies centers (3p, √3q), class 1 occupies (3p+3/2, √3q+√3/2), exactly covering every center once.
- **Angles (the convention trap).** Kaplan's θK is measured from the edge; the engine's `theta_e_deg` is measured from the edge normal — θe = 90° − θK. Class 0: θK = 35° → θe = 55°. Class 1: θK = 60° → θe = 30°.
- **Symmetry (pmm).** Column parity is a geometric class distinction — the two classes carry different θK's (a distinction in the segment multiset, not a colouring) — so rot60/rot120 about either class centre swap classes and are not symmetries; rot90 fails because it maps the translation lattice onto (0, 3) ∉ the lattice. Preserved exactly: translations (3, 0)/(0, √3); vertical mirrors x = 3/2·k (even↔even, odd↔odd parity); horizontal mirrors y = k·√3/2; rot180 about class-0 centres and axis crossings (e.g. (0,0), (3/2,0), (0, √3/2)).

## Verification

- Per-class Hankin completeness (pairing) and scaffold face-partition exactness |Σ faces − tile area| < 1e-9: both classes pass (kit: two `HankinReport`s).
- Scaffold sliver census (kit): class 0 — 6 quads at area 0.1246572999, min interior-ish angle 35.000°, 12-gon core (12 vertices, area 1.8501324120, min interior-ish angle 110.000°); class 1 — 6 quads at area 0.2165063509, min angle 60.000°, 12-gon core (12 vertices, area 1.2990381057, min angle 60.000°). The 35° class lands in the **12-gon (truncated 12-gon) regime** — not the plain-hexagon (6-vertex core) regime.
- Merged ray-face census (kit): 6 orbit faces, Σ area = 5.196152422707 = |det| exactly (1e-12 rel); torus edge parity — all 24 lattice-edge classes shared by exactly two cells; min face area 0.465821, min interior angle 60.000°; the two 12-gon cores are present and are the two largest faces.
- Partition exactness: Σ scaffold faces per class = 2.5980762113533156 = 3√3/2, diff −4.4e-16.
- Determinism: two in-process renders byte-identical; CLI export repeat run byte-identical (FNV-1a-64 0xcbd83d01cbef0809, 158,349 B, banked in the kit; pair verified in `.scratch/pane-rebuild/ah-rays-only/`).
- Distinctness: 480×480 raster, any-channel |diff|>10 pixel fraction vs uniform 45° and 60° baselines 0.8158 / 0.7757 (kit).

## Origin

Pillar-3 creative composition: a two-angle column coloring of a single existing Hankin θ-field substrate (the two-class supercell stitch is the card's own; the global ray-arrangement pass it renders through, `hankin::build_cells_ray_faces`, is shared engine machinery). Unproven status: no published validation exists for this two-angle column field; per-class guarantees (pairing completeness, exact face partition) are inherited from the existing engine, the composition is this card's own.
- Registry census + per-tiling doc + family doc sync (docs guards).

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Same substrate, single-angle two-point: [`hankin-hex-two-point`](hankin-hex-two-point.md)
- Same substrate, 2-class motif stitch: [`hankin-hex-motifs`](hankin-hex-motifs.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-col-35-60 --mode pattern --out ah-col-35-60.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
