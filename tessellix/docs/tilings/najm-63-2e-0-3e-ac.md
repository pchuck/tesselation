# Najm template (6,3)

`najm-63-2e-0-3e-ac` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

Najm-template substrate (Kaplan diss. §3.6.1 Fig. 3.21) from the najm generator: regular dodecagons + enneagons sharing equal chords, case-3 inflation x = 2/(cot 15° + cot 20°), + concave equilateral bowties (70°/220°) at the 2-fold points; 1 doz + 2 enne + 3 bowties per cell, |det| = 3√3/2

## {9,12} designation (pair-scoped)

Substrate + plate (`najm-63-motifs`) = the **{9,12} strange-star pair** (Kaplan diss. §3.11.4). Dodecagon (m_A = 2 → n_A = 12) carries `Motif::Rosette{n:12}` (12 petals + 48-gon core); each enneagon (m_C = 3 → n_C = 9) carries `Motif::Star{n:9}` (9 quads + 18-gon core). Figures: 150+140+70 = 360° (12 S), 140+220 = 360° (6 Q). The bare substrate alone is Fig. 3.21's regular-polygon template — NOT a {9,12} instance. {9,12} SET is Kaplan's; identification is this project's own (no novel construction).

## Algorithm

**Najm** (`families/islamic/najm.rs`, part of the `islamic` family
  feature) — the Najm template-tiling
  generator (Kaplan diss. §3.6.1, roadmap 22b): notation
  `([p,q]; m_A o_A, m_B o_B, m_C o_C; inflation)` → circumradii
  (`NajmSpec::radii`, inflation cases 1–4 via the absolute-trig extent
  equations) → substrate cell tables. First two entries:
  `najm-63-2e-0-3e-ac` (dodecagons + enneagons + bowties) and
  `najm-44-3e-0-0-a` (dodecagons + 4-pointed stars). Hole tiles use
  construction-specific formulas; a generic hole decomposition and the
  motif layers (22a/22c) are future work.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling najm-63-2e-0-3e-ac --mode proto --out najm-63-2e-0-3e-ac.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
