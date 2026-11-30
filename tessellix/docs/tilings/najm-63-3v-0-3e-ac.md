# Najm template (6,3) 3v AC

`najm-63-3v-0-3e-ac` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p6m` · hexagonal lattice

Najm-template substrate (Kaplan diss. §3.6.1 Fig. 3.21, {9,18} strange-star row): regular 18-gons r_A = 2 sin20° (f64) at the 6-fold corners + enneagons r_C = 2 sin10° = b₉²−2 (K9-exact) at the 3-fold corners sharing the case-3 AC side x = 4 sin10° sin20° = 2/(cot10°+cot20°), + a hand-pinned concave equilateral octagon filler (all eight edges x, 60°×4 + 200°×2 + 220°×2) at the three 2-fold edge midpoints; 1 18-gon + 2 enneagons + 3 octagons per cell, |det| = 3√3/2 (60-digit pins, SPIKE-918)

## {9,18} designation (pair-scoped)

Substrate (this card) + the deferred {9,18} motif plate = the **{9,18} strange-star** instance (Kaplan diss. §3.6.1 / §3.11.4). The 18-gon (m_A = 3 → n_A = 6·3 = 18) and the enneagons (m_C = 3 → n_C = 3·3 = 9) are the 18- and 9-gon members of the pair. The bare substrate alone is Fig. 3.21's regular-polygon template — the {9,18} motif plate (rosette on the 18-gon, star ring on each enneagon) is a **separate, deferred landing** (ODM-4). The {9,18} SET is Kaplan's; the identification is this project's own (no novel construction).

## Algorithm

**Najm** (`families/islamic/najm.rs`, part of the `islamic` family
feature) — the Najm template-tiling generator (Kaplan diss. §3.6.1,
roadmap 22b): notation `([p,q]; m_A o_A, m_B o_B, m_C o_C; inflation)` →
circumradii (`NajmSpec::radii`, inflation cases 1–4 via the absolute-trig
extent equations) → substrate cell tables. This entry is
`najm_63_3v_0_3e_ac()` — the fourth Najm substrate: the [6,3] orbifold
with m_A = 3v (18-gons on the 6-fold vertex A), m_B = 0, m_C = 3e
(enneagons on the 3-fold vertex C), inflation `Pair(Diad::Ac)` (case 3).
The case-3 AC solution on |AC| = 1: x = 2/(cot 10° + cot 20°) =
4 sin10° sin20° = 0.23756469845553882520…; r_A = 2 sin20° =
0.68404028665133746608… (degree-6 — not in K9, rides f64, pinned by
1e-14 identities), r_C = 2 sin10° = b₉²−2 (b₉ = 2 cos(2π/9), K9-exact) =
0.34729635533386069770…. The m_B = 0 hole is a hand-pinned concave
equilateral octagon (all eight edges x; interior angles 60°×4 + 200°×2 +
220°×2; |area| = 0.15333130841782217114…); the naive 680° hexagon first
candidate was refuted (SPIKE-918 §4). 1 18-gon + 2 enneagons + 3 octagon
fillers per cell; 36 sin³20° + 2·18 sin²10° sin40° + 3·A_oct = 3√3/2 =
|det|. Vertex figures 160.140.60 ×4 + 160.200 ×3 + 140.220 ×3 per cell.

## Verification

Rust battery (`najm_63_3v_*`, seven tests in `families/islamic.rs::najm_tests`):
radii against the 60-digit spike pins (1e-14, including the exact
identities 2r_A·sin(π/18) = 2r_C·sin(π/9) = x, r_C = b₉²−2 with
b₉ = 2 cos(2π/9), x = 2/(cot 10° + cot 20°) = 4 sin10° sin20°, and the
extent sum r_A·cos(π/18) + r_C·cos(π/9) = |AC| = 1); tile shapes and
census (6 cells, seeds [0,1,1,2,2,2], lens [18,9,9,8,8,8], all eight
octagon edges = x at 1e-12, octagon angle multisets {60×4, 200×2, 220×2},
18-gon 160° / enneagon 140° regularity, cell areas vs 36 sin³20° /
2·18 sin²10° sin40° / |det|, the eight octagon closure identities against
the emitted table geometry at < 1e-14); p6m witnesses (rot60 about the
origin, rot120 about the C0 enneagon centre, rot180 about the m_B
octagon centre bm = a1/2 — multiset invariance of the 6-cell table up to
a lattice translation over a ±2 window, all-candidate iteration, plus
vertex-for-vertex spot checks); covers / rotated-scaled / deterministic
on the standard window. Python spike (SPIKE-918, checkpointed under
`.scratch/strange-stars/`): 9×9 patch, 412 interior edges all exactly
2-way, 20000-point exactly-once coverage, area census closed to 0.0, all
8 octagon edges = x at 1e-14, D2 symmetry about all three centres
(bm, a2/2, (a2−a1)/2) at 1e-14, 0 canonical-key collisions among the 6
table cells.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling najm-63-3v-0-3e-ac --mode proto --out najm-63-3v-0-3e-ac.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
