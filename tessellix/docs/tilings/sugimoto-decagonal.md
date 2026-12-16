# Sugimoto decagonal pentagon

`sugimoto-decagonal` · family [Pentagon Types](../families/pentagons.md) (`pentagons`)

nonperiodic monohedral (Sugimoto 2020, C11-T1A n=10)

## Algorithm

**Sugimoto decagonal** (`sugimoto_decagonal.rs`) — the 156°/36°/168°/84°/96°
  convex pentagon with sides [1, 1, 1, e, 1], e = 2 sin 18° = (√5−1)/2: the
  n=10 member of the C11-T1A family the shipped hirschhorn card (n=6)
  belongs to (Sugimoto, arXiv:2005.08470 Eq. 2; published realization
  Fig. 12). The member has two edge lengths, which puts it outside the
  Hirschhorn–Hunt 1985 equilateral census, so it carries Sugimoto's name,
  not Hirschhorn's. Since the tiling is not locally forced, the generator
  constructs one valid realization by constrained 10-fold-symmetric growth:
  it seeds a ten-petal flower (all 36° vertices at the origin), then at
  each step enumerates every legal placement across the boundary (both
  chiralities, all template edges/directions — a template edge may only
  land on a boundary edge of the same length), filters by local rules (no
  overlap, edge-to-edge with full-side matches, angle sums ≤ 360° with no
  unclosable residual gap — the unfillable gaps are computed at runtime by
  a knapsack over the tile angles, never hardcoded — no duplicates), groups
  candidates into complete 36° rotation orbits, and commits the first orbit
  that closes vertices, keeps the patch a topological disk, and strands no
  dead boundary edge. Every patch is C10-symmetric about the seed; tile
  frames land on multiples of 12° (g = gcd of the interior angles).
  Nonperiodicity is derived, not declared: the crystallographic restriction
  theorem admits no translation lattice compatible with the realized C10
  rotation (10 ∉ {1, 2, 3, 4, 6}).

## See also

- Family doc (catalog table + build arcs): [docs/families/pentagons.md](../families/pentagons.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling sugimoto-decagonal --mode proto --out sugimoto-decagonal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*