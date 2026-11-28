# IH10 hexagon (p3)

`ih10-p3-hexagon` · family [Isohedral types](../families/isohedral.md) (`isohedral`) · wallpaper group `p3` · hexagonal lattice

Kaplan isohedral template IH10 — the regular hexagon tiling: the 1-isohedral type on the 6³ honeycomb net (dual of the triangular tiling) with zero shape freedom (np=0 — the family's first np=0 card), wallpaper group p3, one aspect. The prototile is the exact regular hexagon of circumradius 1 — vertices (±1, 0), (±1/2, ±√3/2) in `Q(√3)` — with lattice t1/t2 = (3/2, ±√3/2); Tactile's realization is pinned at its defaults, so there are no shape parameters and the declared parameters reduce to the two shared view params (scale, rotation). The single freeform (J) edge orbit carries the whole decoration: a per-class asymmetric variant arc within the letter family (the shipped IH7 J arc, verbatim rationals, four interior control points). Honest limit: the regular vertex set carries unavoidable extra geometric symmetry — with the canonical letter arc the drawn marking over-realizes (decisive stabilizer 6 against the Kaplan tilesym c3 of order 3), so the card ships the variant arc, which realizes dec 3 at the pinned defaults (FITTING-PLAN honest-stop 4; the canonical-arc measurement dec 6 / und 12 is banked for the audit). Verified by the standard coverage trio, the irrational-offset exactly-once grid, shared-edge bit-identity over a ±2 window (112 pairings, single orbit, all emitted as reversals — bit-exact up to direction), the exact pairing-D census (the single orbit is ID-paired 6 times: the 120° symmetry lives in the vertex set, not in the aspect list), aspect-symmetry, transcription spot-checks to 1e-9, and the family's first np=0 engine smoke test (`resolve_params` short-circuits at the empty pinned vector and the tiling generates at its defaults).

## See also

- Family doc (catalog table + build arcs): [docs/families/isohedral.md](../families/isohedral.md)
- Design doc (incidence symbols as engine data, exactness policy): [docs/isohedral-generator-design.md](../isohedral-generator-design.md)
- Render it: `cargo run -p tess-tui -- export --tiling ih10-p3-hexagon --mode pattern --out ih10-p3-hexagon.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*