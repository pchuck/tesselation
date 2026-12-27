# Khatam Ring Composition (4.8.8)

`khatam-ring-4-8-8` · family [Islamic](../families/islamic.md) (`islamic`) · wallpaper group `p4m` · square lattice

composition-family medallion cell (24d instance 2): the M53 {8/2} khatam
octagon medallion on the 4.8.8 net, interstices filled edge-to-edge by
one 45°-rotated unit-square class — 2 tiles/cell, exact Q(√2)

## Composition

On the square lattice with constant `A = 1 + √2` (basis
`a1 = (A, 0)`, `a2 = (0, A)`) — the same lattice as the M53 `pic-4-8-8`
substrate, which this composition quotes as its medallion record:

- **khatam octagon** (seed 0) — the M53 record hull: the unit-edge
  axis-aligned regular octagon (area `2 + 2√2`), centred at the odd
  coset sites `((2i+1)A/2, (2j+1)A/2)`. The {8/2} chord figure
  (`m_j → m_{j+2}` edge-midpoint chords, 8 per octagon, chord side² =
  `3/2 + √2`) rides the medallion weave layer, not the tile set.
- **interstice square** (seed 1) — the unit square rotated 45°, at the
  even (square) sites `(iA, jA)`, area `1`. This class IS the fill: the
  row declares no interstitial secondary.

The ring configuration has three derived readings: (i) the four axial
neighbours of each medallion share a full unit edge — an orthogonal
ring of four medallions around each; (ii) the {8/2} figure is two
interlaced square rings of chords (the axial-contact square and the
diagonal-contact square), each side of length `√(3/2 + √2)`; (iii) the
16 exit rays land at network contact midpoints — the 8 non-adjacent
landings form a ring of 8 points around the medallion, a single D4 orbit
of radius² `7/4 + √2`.

Per cell `(2 + 2√2) + 1 = 3 + 2√2 = A² = |det(a1, a2)|` exactly over
Q(√2). Vertex figures: a single orbit `{90, 135, 135}` (V = 4, E = 6 per
cell, Euler `4 − 6 + 2 = 0`).

## Fill reading (24d, reduced scope)

| reading | faces/cell | interstice faces | edge-to-edge | seams | status |
|---|---|---|---|---|---|
| **derived interstice fill** | 2 | 1 rotated unit square | yes | 0 | **shipped** |
| hole-inference (24b) | — | — | — | — | **not applicable** (premise check): the 24b engine's field and record table do not reach this composition |

The 24b boundary-matched-inference premise was checked BEFORE any engine
run and does NOT apply, on three legs:

1. **Field incommensurability (decisive).** The engine's record field is
   ℤ[√3] (the M158 12-fold tables and their `Zq` discriminant `d = 3`);
   this composition lives in Q(√2). `√2 ∉ ℤ[√3]`: if `√2 = p + q√3` with
   integers `p, q`, squaring gives `2 = p² + 3q² + 2pq√3`, forcing
   `pq = 0` (√3 irrational) and then `p² = 2` or `3q² = 2` — both
   insoluble; equivalently {1, √2} and {1, √3} are independent bases of
   quadratic extensions of ℚ. No engine record element can carry a
   √2-coordinate geometry.
2. **Record-table mismatch.** The engine's input contract is tied to the
   M158 12-fold record table (hexagons + {12/n} stars at δ = 60°); this
   medallion is the M53 8-fold record (octagon hull + {8/2} chords at
   45° contact). There is no shared record class to feed.
3. **Honest note (unlike M172).** The interstice corners are 90°, which
   IS in the engine's corner alphabet {30, 60, 90, 150} — the corner test
   alone does NOT exclude this hole. The decisive local leg is the edge
   pencil: the interstice square's edges lie in the {45°, 135°} pencil,
   while every engine candidate tile (unit triangle, unit square,
   30°/150° rhombi) has edges at multiples of 30° — 45 ∉
   {0, 30, 60, 90, 120, 150}, so no candidate tile can seat an interstice
   edge. (M172's exclusion ran through a 75° corner outside the alphabet;
   here the exclusion runs through the edge directions.)

The fill reading is therefore the derived one: the square class tiles the
plane edge-to-edge by construction (area identity + edge parity + exact
partition, all pinned below), 0 seams; no inference is needed or
possible.

## Weave layer

`MedallionLayerSpec` row (24d instance 2): suppressed seeds = `[0]` (the
octagon hull footprints), `extra` = the RAW {8/2} chords — the
`m_j → m_{j+2}` edge-midpoint chords emitted from every seed-0 octagon,
8 per octagon, chord side² = `3/2 + √2` (the ±L/3 chord extensions are
REJECTED — the M206 ship shape); `interstitial` = `None` (the square
class is the fill; there is no declared secondary figure, so
`--interstitial-weave` refuses by name). Off-state byte-identity holds
(tilings without a layer resolve to `None` and the plain two-layer
pipeline).

Gate truth (pinned in `tests/medallion_khatam_ring.rs`, the M172
precedent inverted): the record's contact angle is 45°, and at δ = 45 the
fused map IS Eulerian (exit 0, corner 0, bad 0; joint 616) — every
decoration style passes. The interstice host is squares, whose classic
angle is 45°, and the {8/2} chords meet the rim at 45°, so the record
absorbs at its own angle — this composition is the success case M172 is
not. At the generic angles δ ∈ {30, 60} the map opens: Fill fails with
the §4.4 unnamed odd-degree error (392 odd-degree vertices at both),
the interlace styles fail NAMED (392 open wall ends, witness on the
medallion layer, law (L) requires theta_record = delta), and Outline
passes ungated at every δ.

## Verification

Python battery (stdlib only, ±3×±3 patch, 98 tiles): Σ cell areas ==
`2·A² = 6 + 4√2` exactly over Q(√2); 253 interior edges shared by
exactly 2 tiles, 82 boundary edges by 1, 0 bad, 335 distinct; 0
T-junctions (exact collinearity + betweenness on the deduplicated vertex
set); 238 vertices, the 156 interior valence-3 vertices all in the single
orbit {90, 135, 135}; irrational-offset fine grid (offset √2/101,
spacing 1/32, disk r = 2): 12878 points covered exactly once; the khatam
landing certificate re-derived from the M53 record — substrate
midpoints(3) = 335, chord length² = `3/2 + √2`, orbit census
({√2−1}: 8, {1}: 8, fails 0), the 8 landings a single D4 orbit of
radius² `7/4 + √2`; the {8/2} anatomy: 8 crossings each ×2, V = 24, 17
interior faces, central face area² `2 + 2√2` < hull area² `4 + 4√2`;
the three premise-check legs pinned (√2 ∉ ℤ[√3], edge pencils {45, 135}°
disjoint from the engine's {0, 30, 60, 90, 120, 150}°, 90° corner IS in
the alphabet).

Rust in-cell battery (exact `Q(√2)` via the medallion `Zq` engine):
the standard trio (`khatam_ring_covers_region`,
`khatam_ring_rotated_scaled`, `khatam_ring_deterministic`); the exact
area identity; the patch partition (edge parity 253×2 / 82×1 / 335 with
0 T-junctions on the exact `Qp` vertex set); the vertex-figure single
orbit (238 vertices, 156 valence-3, {90, 135, 135}); the wallpaper probe
p4m — rot90 about a square site accepted on per-seed closed windows
(49 square + 64 octagon tiles; the octagon coset offset (A/2, A/2)
shifts the index by one under the rotation, so no single symmetric
window closes both classes), mirror-x accepted (25 square + 20 octagon),
rot45/rot60/mirror-15 rejected; the M53 record identity (hull table +
landing certificate); the extra-walls shape on emitted tiles.

Weave battery (`tests/medallion_khatam_ring.rs`): wiring shape (64
suppressed octagons, 512 = 8×64 chords, seed 1 kept as wall carrier);
chord analyticity (every chord an edge-midpoint pair of one octagon,
length² = `3/2 + √2` to 1e-9; contact census {2: 288, 4: 112} — every
chord end pairwise at a contact); fused coverage at δ ∈ {30, 45, 60};
determinism ×2 (repeat call, tile reversal, tile rotation — identical
`Vec<Wall>`); off-state byte-identity (square, hexagon, truncated-square,
truncated-hexagonal carry no layer; the interstitial flag refuses by
name); the gate-truth table above with exact counts.

## See also

- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- The medallion record: [`pic-4-8-8`](pic-4-8-8.md) (Hankin PIC fourfold khatam, M53 — the {8/2} chord figure and landing certificate quoted here)
- The 24d sibling: [`dodecagon-hexagram-honeycomb`](dodecagon-hexagram-honeycomb.md) (instance 1, hexagonal field ℚ(√3))
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling khatam-ring-4-8-8 --mode proto --out khatam-ring-4-8-8.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*