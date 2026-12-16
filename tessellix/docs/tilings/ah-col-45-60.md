# Hankin theta-field duotone columns (6³, parametric θK pair, defaults 45°/60°)

`ah-col-45-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

> **Wave-2 consolidation (2026-12-15).** This card is the parametric
> carrier of the consolidated duotone-columns field (engine entry
> `hankin_hex_field::field_cells`/`column_lattice`): parameters
> `theta_k_a`/`theta_k_b` (declared 0°–90° at 5° steps, defaults 45°/60°).
> It ABSORBS the former `ah-col-30-60` register (the AH-4 "contrast
> columns" card) at θK = (30°, 60°): the carrier reproduces that register
> bit-identically (pinned by the `ah_param` identity test), and the default
> register renders byte-identically to the pre-consolidation card.

Hankin θ-FIELD construction on the regular hexagonal (6³) substrate: one greedy-inference contact angle per hexagon class (engine θe = 90 − θK over θK = 45°/60°). Classes ride the m mod 2 COLUMN coloring of the hexagon centers m·(3/2,√3/2) + n·(0,√3): vertical stacks share a class through the flat top/bottom edges — straps run straight up the shared vertical edges — while every slanted inter-column edge midpoint kinks 15°. The 1D-field control: same engine, one axis of alternation. Each class closes at its own angle (12 rays, 6 pairs) with an exact partition; the per-class stitch faces (7 per hexagon) are construction scaffolding. The render is **ray-only** (substrate-suppression directive 2026-12-02): the paired rays of every instance are arranged jointly and the hexagon boundary curves are dropped, so faces that shared a substrate edge merge — what is emitted per supercell ⟨(3,0),(0,√3)⟩ (det 3√3) is exactly 6 ray-face orbits: 12-gon cores 1.647114 (45° class) and 1.299038 (60° class), 2 hexagons 0.591506, 2 hexagons 0.533494, filling the cell exactly once (Σ areas = |det|, engine-asserted). Seeds are congruence clusters (4 shape colors, the classic Hankin presentation). One-point contacts (δ = 0), two hexagons per cell. Wallpaper group measured on a class-tagged ±5-lattice-window D6 face-multiset probe: {e, rot180, mirrors at 0° and 90°} survive (rot60/rot120 slide columns into unlike-class positions) — the 4-element subgroup on the rectangular period lattice is pmm. Original composition (θ-as-field, avenue B) on the existing greedy engine; unproven — evaluation pending (see `.scratch/pane-rebuild/ah-field/REPORT.md`).

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-col-45-60 --strapwork 45 --decoration outline --out ah-col-45-60.svg`
- Siblings: the carrier's own θK = (30°, 60°) register is the former contrast-columns `ah-col-30-60` card (absorbed wave-2); tricoloring sister: [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md)
