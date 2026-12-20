# Uniform (Archimedean) family

The uniform family: the eleven Archimedean tilings — the three regular patterns plus the eight semiregular ones — as exact `LatticeTiling` data tables, plus the mirror enantiomorph of the chiral snub trihexagonal tiling (a twelfth card, not a twelfth Archimedean tiling), plus the ten periodic uniform star tilings of the G&S Table 12.3.1 / McNeill 22-form catalogue (a thirteenth–twenty-second card; Experimental-primary pending evaluation). The Archimedean set is **closed**: no further Archimedean tilings exist.

Code: `crates/tess-tilings/src/families/uniform/` — cargo feature `uniform` (default-on).
Adding a tiling here touches only this family: `families/uniform.rs`
(module decl, one `TILINGS` table row — id, culling label, constructor —
plus the classification arm and the family census count) and the new
module with its doc row below: `register`, the census ids and the
lattice-culling entries all derive from the table (review X1). The
registry-wide census pins (`census.rs` + `lib.rs`, the UI/integration
test totals, README/INDEX/TAXONOMY prose) are orchestrator-owned — not
part of this edit.
Work briefs: `docs/briefs/TEMPLATE.md`; fleet protocol: `tessellix/AGENTS.md`.

## Implemented (22 tilings)

| id | vertex figure | group | notes |
|---|---|---|---|
| `square` | 4⁴ | p4m | regular; self-dual |
| `hexagon` | 6³ | p6m | regular |
| `triangle` | 3⁶ | p6m | regular |
| `truncated-square` | 4.8² | p4m | octagons + squares |
| `trihexagonal` | 3.6.3.6 | p6m | kagome |
| `snub-trihexagonal` | 3⁴.6 | p6 | chiral |
| `snub-trihexagonal-mirror` | 3⁴.6 | p6 | mirror enantiomorph of `snub-trihexagonal` |
| `elongated-triangular` | 3³.4² | cmm | non-Wythoffian |
| `rhombitrihexagonal` | 3.4.6.4 | p6m | |
| `truncated-trihexagonal` | 4.6.12 | p6m | great rhombitrihexagonal |
| `truncated-hexagonal` | 3.12² | p6m | |
| `snub-square` | 3.3.4.3.4 | p4g | chiral-looking, mirror-symmetric |
| `star-dodecagonal` | 12.12.4*π/3 | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `star-octagonal` | (8.4*π/4)² | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `hexagram-hexagon-triangle` | 3.6.6*π/3.6 | p6m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `star-square-hexagon` | 4.6.4*π/6.6 | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `tristar-dodecagonal` | (12.3*π/6)² | p6m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `dodecagram-triangle` | 3.3.3.12*π/6.3.3.12*π/6 | p6m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `dodecagram-triangle-square-hexagon` | 3.4.6.3.12*π/6 | p6m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `heavy-star-square-triangle` | 3.3.8*π/12.3.4.3.8*π/12 | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `heavy-star-tetrastar-triangle` | 3.3.8*π/12.4*π/3.8*π/12 | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |
| `heavy-star-octagon-square-triangle` | 3.4.8.3.8*π/12 | p4m | uniform star tiling (G&S Table 12.3.1); Experimental-primary |

The Archimedean set is **closed**: all 11 exist, so no further
Archimedean work is possible (or needed). The twelfth card,
`snub-trihexagonal-mirror`, is the reflected enantiomorph of the chiral
`snub-trihexagonal` tiling — a distinct uniform tiling (p6 contains no
reflections), not a new Archimedean species. Cards thirteen–twenty-two
are the ten periodic uniform star tilings of the G&S Table 12.3.1 /
McNeill 22-form catalogue (Grünbaum, Miller & Shephard 1981) —
`star-dodecagonal` (4*π/3), `star-octagonal` (4*π/4),
`hexagram-hexagon-triangle` (3.6.6*π/3.6), `star-square-hexagon`
(4.6.4*π/6.6, wave 2), `tristar-dodecagonal` ((12.3*π/6)², wave 2),
`dodecagram-triangle` (3.3.3.12*π/6.3.3.12*π/6, wave 3),
`dodecagram-triangle-square-hexagon` (3.4.6.3.12*π/6, wave 3),
`heavy-star-square-triangle` (3.3.8*π/12.3.4.3.8*π/12, wave 4),
`heavy-star-tetrastar-triangle` (3.3.8*π/12.4*π/3.8*π/12, wave 4) and
`heavy-star-octagon-square-triangle` (3.4.8.3.8*π/12, wave 4);
they extend the family's data-table machinery, not the (closed)
Archimedean set, and are registered under the Experimental browse tab
pending user evaluation. The dense true-star {8/3,8} and {12/5,12}
forms have no periodic realization, and the (6.6*π/3)² form duplicates
the islamic hexagram card — all three are excluded (see the wave-1
recon, `.scratch/uniform-stars/RECON.md`).

## Build arcs

Numbered arcs keep their PATTERNS.MD §numbers — code comments and
briefs cite them as `§N`.

Historical note: the eleven Archimedean tilings shipped in the
foundation era (M1–M18) as part of the initial "complete the classics"
arc — they predate the milestone changelog (the first CHANGELOG entry is
the M19–M27 arc) and carry no per-tiling `§N` arcs, so no numbered
build arcs are written here.

## Per-tiling documents

Each member's full specification — algorithm, exact geometry, verification, sources — lives in its own document under [docs/tilings/](../tilings/):

- [`square`](../tilings/square.md) — Square grid (4⁴)
- [`hexagon`](../tilings/hexagon.md) — Hexagonal (6³)
- [`triangle`](../tilings/triangle.md) — Triangular (3⁶)
- [`truncated-square`](../tilings/truncated-square.md) — Truncated Square (4.8²)
- [`trihexagonal`](../tilings/trihexagonal.md) — Trihexagonal (3.6.3.6)
- [`snub-trihexagonal`](../tilings/snub-trihexagonal.md) — Snub Trihexagonal (3⁴.6)
- [`snub-trihexagonal-mirror`](../tilings/snub-trihexagonal-mirror.md) — Snub Trihexagonal (3⁴.6, mirror enantiomorph)
- [`elongated-triangular`](../tilings/elongated-triangular.md) — Elongated Triangular (3³.4²)
- [`rhombitrihexagonal`](../tilings/rhombitrihexagonal.md) — Rhombitrihexagonal (3.4.6.4)
- [`truncated-trihexagonal`](../tilings/truncated-trihexagonal.md) — Truncated Trihexagonal (4.6.12)
- [`truncated-hexagonal`](../tilings/truncated-hexagonal.md) — Truncated Hexagonal (3.12²)
- [`snub-square`](../tilings/snub-square.md) — Snub Square (3.3.4.3.4)
- [`star-dodecagonal`](../tilings/star-dodecagonal.md) — 4*π/3 star & dodecagon (12.12.4*π/3)
- [`star-octagonal`](../tilings/star-octagonal.md) — 4*π/4 star & octagon ((8.4*π/4)²)
- [`hexagram-hexagon-triangle`](../tilings/hexagram-hexagon-triangle.md) — {6/2} hexagram, hexagons & triangles (3.6.6*π/3.6)
- [`star-square-hexagon`](../tilings/star-square-hexagon.md) — 4*π/6 star, squares & hexagons (4.6.4*π/6.6)
- [`tristar-dodecagonal`](../tilings/tristar-dodecagonal.md) — 3*π/6 tri-star & dodecagon ((12.3*π/6)²)
- [`dodecagram-triangle`](../tilings/dodecagram-triangle.md) — {12/5} dodecagram & triangles (3.3.3.12*π/6.3.3.12*π/6)
- [`dodecagram-triangle-square-hexagon`](../tilings/dodecagram-triangle-square-hexagon.md) — {12/5} dodecagram, triangles, squares & hexagons (3.4.6.3.12*π/6)
- [`heavy-star-square-triangle`](../tilings/heavy-star-square-triangle.md) — 8*π/12 heavy star, squares & triangles (3.3.8*π/12.3.4.3.8*π/12)
- [`heavy-star-tetrastar-triangle`](../tilings/heavy-star-tetrastar-triangle.md) — 8*π/12 heavy star, 4*π/3 star & triangles (3.3.8*π/12.4*π/3.8*π/12)
- [`heavy-star-octagon-square-triangle`](../tilings/heavy-star-octagon-square-triangle.md) — 8*π/12 heavy star, octagon, squares & triangles (3.4.8.3.8*π/12)

---

*Map: [docs/INDEX.md](../INDEX.md) · Changelog: [docs/history/CHANGELOG.md](../history/CHANGELOG.md) · Queue: [docs/ROADMAP.md](../ROADMAP.md)*
