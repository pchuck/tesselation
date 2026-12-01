# Girih Star-and-Cross (quasiperiodic)

`girih-quasiperiodic` · family [Islamic](../families/islamic.md) (`islamic`)

quasiperiodic girih via the Darb-i Imam 3-prototile substitution (Lu & Steinhardt 2007), IF = 2φ³; exact 10-fold seed rosette

## Algorithm

**Girih** (`girih.rs`, `girih_qc.rs`) — the girih prototiles with
  exact unit-edge radical geometry. `girih-shesh-band` is a periodic
  single-tile centered-rectangular band. `girih-quasiperiodic` generates the
  genuinely quasiperiodic star-and-cross pattern with the Darb-i Imam
  3-prototile substitution (Lu & Steinhardt 2007): decagon, bobbin and
  bow-tie, inflation 2(2+√5) = 2φ³, an edge-marker seam rule, exact
  arithmetic in Q(2cos 18°), an exact 10-fold rosette around the seed
  decagon, and edge-to-edge, T-junction-free patches at every
  generation (frozen core: tiles are depth-independent inside radius
  ~79).

## Relationship

Distinct registered card that renders the same picture at default params as
[`girih-decagon-patch`](girih-decagon-patch.md): 171 cells, identical per-cell fills
(72 red / 64 blue / 35 gray, 0/171 fill-diff), identical 44,313-byte render
(distinct sha256); 163/171 cells carry exact-identical vertex sequences, the other
8/171 differ only by cyclic start-vertex rotation. The lineage is one-directional:
the patch's module docstring (`girih_decagon_patch.rs`, lines 3-6) names this card's
`girih_qc.rs` certified substitution tables as the patch's geometry authority. Per
the 2026-11-30 registry dedup ruling (KEEP + DOCUMENT), both cards remain registered:
this card is the infinite single-lineage quasiperiodic tiling; the patch is the
finite, 611-tile documentary figure (270 bobbins + 220 bow-ties + 121 decagons;
467 generation-2 tiles + 144 boundary trios). Identity is verified at default params
only, and the authority claim is a docstring citation, not a geometry proof.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling girih-quasiperiodic --mode proto --out girih-quasiperiodic.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*
