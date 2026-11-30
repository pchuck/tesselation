# Najm template (4,4) AC

`najm-44-2e-0-3e-ac` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

Najm-template substrate (Kaplan diss. §3.6.1 Fig. 3.22, {8,12} strange-star row): octagons r_A = x/√(2−√2) at the 2Z² corners + dodecagons r_C = x(√6+√2)/2 at the half-lattice points (√2/2, √2/2) sharing the case-3 AC chord x = 2/(3+√2+√3) = (5√2+4√3−6−3√6)/2, plus a hand-pinned concave equilateral hexagon filler (all six edges x, 75°×4 + 210°×2) at the two 2-fold edge midpoints; |det| = 2, area census 2√2·r_A² + 3·r_C² + 2·A_hex = 2, vertex figures 135.75.150 ×8 + 210.150 ×4 (60-digit pins, SPIKE-812)

## Algorithm

**Najm** (`families/islamic/najm.rs`, part of the `islamic` family
feature) — the Najm template-tiling generator (Kaplan diss. §3.6.1,
roadmap 22b): notation `([p,q]; m_A o_A, m_B o_B, m_C o_C; inflation)` →
circumradii (`NajmSpec::radii`, inflation cases 1–4 via the absolute-trig
extent equations) → substrate cell tables. This entry is
`najm_44_2e_0_3e_ac()` — the third Najm substrate: the [4,4] orbifold
with m_A = 2e (octagons on the 4-fold vertex A), m_B = 0, m_C = 3e
(dodecagons on the 4-fold vertex C), inflation `Pair(Diad::Ac)` (case 3).
The case-3 AC solution on |AC| = 1: x = 2/(cot 22.5° + cot 15°) =
2/(3+√2+√3) = (5√2+4√3−6−3√6)/2 = 0.32540090689572506176…;
r_A = x/√(2−√2) = 0.42515677368714029257… (not in Q(√2,√3) — rides
f64, pinned by 1e-14 identities); r_C = x(√6+√2)/2 =
0.62862627973693081763… (Q(√2,√3,√6)-exact). The m_B = 0 hole is a
concave equilateral hexagon — all six edges x, interior angles 75°×4 +
210°×2 (CW in emission order, |area| = 0.15161268642060287793…) —
hand-pinned per the spike; the 4-pointed-star first candidate was
refuted (SPIKE-812 §7). Dodecagon phase 240° (a single phase —
translation preserves orientation), octagon phase 22.5°. 1 octagon + 1
dodecagon + 2 hexagon fillers per cell; 2√2·r_A² + 3·r_C² + 2·A_hex =
2 = |det|. Vertex figures 135.75.150 ×8 (degree 3) + 210.150 ×4 (degree
2); 12 vertices per cell, corner identity 8·3 + 4·2 = 32.

## Verification

Rust battery (`najm_44ac_*`, six tests in `families/islamic.rs::najm_tests`):
radii against the 60-digit spike pins (1e-14, including the exact
identities 2r_A·sin(π/8) = 2r_C·sin(π/12) = x, r_A·cos(π/8) +
r_C·cos(π/12) = 1, x = 2/(cot 22.5° + cot 15°), and the radical forms);
tile shapes and census (4 cells, seeds [0,1,2,2], six hexagon edges = x,
angle multisets {75×4, 210×2}, filler area at 1e-13, cell areas vs
2√2·r_A² / 3·r_C² / |det|, the six hexagon closure identities against
the emitted table geometry in both directions); p4m rot90 witnesses
(multiset invariance of the 4-cell table under rot90 about the origin up
to a lattice translation, and vertex-for-vertex images under rot90 about
the dodecagon centre C); covers / rotated-scaled / deterministic on the
standard window. Python spike (SPIKE-812, checkpointed under
`.scratch/strange-stars/`): 196 tiles ±3 patch, 0 triple-shared edges,
0 interior gaps, 40000-point exact coverage, area census closed at
7.8e-62.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling najm-44-2e-0-3e-ac --mode proto --out najm-44-2e-0-3e-ac.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
