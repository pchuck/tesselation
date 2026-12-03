# Hankin theta-field duotone columns (6³, 45/60)

`ah-col-45-60` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `pmm` · rectangular lattice

Hankin θ-FIELD construction on the regular hexagonal (6³) substrate: one greedy-inference contact angle per hexagon class (engine θe = 90 − θK over θK = 45°/60°). Classes ride the m mod 2 COLUMN coloring of the hexagon centers m·(3/2,√3/2) + n·(0,√3): vertical stacks share a class through the flat top/bottom edges — straps run straight up the shared vertical edges — while every slanted inter-column edge midpoint kinks 15°. The 1D-field control: same engine, one axis of alternation. Each class closes at its own angle (12 rays, 6 pairs) with an exact partition; 7 faces per hexagon — 14 faces per supercell ⟨(3,0),(0,√3)⟩ (det 3√3). One-point contacts (δ = 0), two hexagons per cell. Wallpaper group measured on a class-tagged ±5-lattice-window D6 face-multiset probe: {e, rot180, mirrors at 0° and 90°} survive (rot60/rot120 slide columns into unlike-class positions) — the 4-element subgroup on the rectangular period lattice is pmm. Original composition (θ-as-field, avenue B) on the existing greedy engine; unproven — evaluation pending (see `.scratch/pane-rebuild/ah-field/REPORT.md`).

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling ah-col-45-60 --strapwork 45 --decoration outline --out ah-col-45-60.svg`
- Siblings: [`ah-col-30-60`](ah-col-30-60.md) (contrast columns), [`ah-3col-30-45-60`](ah-3col-30-45-60.md) / [`ah-3col-45-60-67p5`](ah-3col-45-60-67p5.md) (tricoloring)
