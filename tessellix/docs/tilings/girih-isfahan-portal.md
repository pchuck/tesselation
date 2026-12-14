# Girih Isfahan Portal (LS07 Fig. S7B)

`girih-isfahan-portal` · family [Islamic](../families/islamic.md) (`islamic`)

finite two-level girih strip — the Friday Mosque of Isfahan
north-west iwan portal band as reconstructed in the supplementary
figure S7B of Lu & Steinhardt, Science 315, 1106 (2007): **14 large
tiles** in a staggered two-column band (right column x = +a²/4:
decagons at y = −3d, −d, +d, +3d and bow-ties at y = −2d, 0, +2d;
left column x = −a²/4 mirrored: bow-ties at ±3d, ±d and decagons at
±2d, 0, where d = (a³−a)/2 is the large row pitch), each large tile
replaced by its **closed cluster** of small girih tiles — the real
Darb-i Imam children plus the straddling edge trio on every unique
large-tile edge. The union is **1682 tiles: 706 bobbins (hexagons),
658 bow-ties, 318 decagons**, exact over K = Q(2cos 18°) (global
denominator 64, floats only at emission), a duplicate-free
topological disk (χ = 2, V = 4265, E = 5946, boundary 528 edges),
edge-to-edge and T-junction-free, exactly mirror-symmetric about the
strip midline, and it covers every large-tile outline exactly once.

## Region and assembly

The documentary region is the portal band itself: 7 large decagons +
7 large bow-ties in the staggered two-column arrangement of SOM Fig.
S7B (red-dash overlay extent; no seventh-row tiles — the band is
exactly 14 large tiles). Adjacent large tiles share unit edges
exactly: 112 directed large edges = 32 interior adjacencies (64
shared-edge halves) + 48 boundary directed (80 unique edges), and no
large tile is isolated.

Each large tile expands by **one substitution step** of the certified
`girih_qc` tables: real children at `IF·pos + rot_kp(rot, off)`
(`REAL_DEC` 181 + `REAL_BOW` 25 rows, copied verbatim), plus the
edge-marker trio `EDGE_RULE` (HEX–DEC–HEX) on every **unique** large-
tile edge — the children-only union would leave the notch gaps where
child clusters protrude across parent boundaries, while the closed
cluster (children + boundary trios) covers each large tile exactly
(1442 children + 80 unique edges × 3 trio tiles = 1682, zero
duplicates, verified exactly by the `(type, rotation, exact position)`
key). 1442 tiles are generation-2 tiles of the single-lineage tiling;
the other 240 are the boundary trios on the strip's outer edges,
genuine full-plane tiles beyond the band's large-tile windows.

## Algorithm

Data-table `Tiling` (not a `LatticeTiling`): the 1682 tile poses are
assembled once (lazily) from the copied exact tables and cached;
`generate` transforms them by the similarity map (scale + rotation
params, `SIMILARITY_PARAMS`) and emits exactly those whose aabb meets
the query box. The domain IS the patch — views beyond the rim return
no tiles (the `jeandel-rao` precedent); a view around the rim renders
all 1682 tiles. Colouring: DEC → 0, HEX → 1, BOW → 2 (`proto` mode
default).

## Symmetry

The assembled strip holds its documentary symmetry: an exact mirror
in the strip midline (the x axis after re-centring), verified as a
pose set with rotations reduced by each prototile's symmetry order
(decagon 2, bobbin/bow-tie 10). The half-turn and the vertical mirror
are genuinely broken by the stagger (the two columns alternate
decagons and bow-ties), and the pin in the module battery asserts
that brokenness so a later re-centring cannot silently symmetrize the
band. The band is NOT 10-fold symmetric — do not expect the seed-ring
symmetry of [`girih-decagon-patch`](girih-decagon-patch.md).

## Verification

The Python pre-Rust battery (stdlib, exact K-tuples; spikes 9–11) and
its in-module Rust mirror certify, at the numbers quoted above:
duplicate-free closed clusters with census (706, 658, 318); every
tile edge exactly unit (pdot == 1 in K); directed-edge census 11 364
with 5418 matched interior pairs and 528 boundary edges; **0
T-junctions** (exact collinearity + position); all 4265 vertex fans
legal (single-cycle / single-chain corner maps, 3737 interior
vertices closing 360°); χ = 2; midline-mirror symmetry exact as a
pose set with the half-turn pinned broken; per-tile exact-K shoelace
areas equal the table areas to < 1e-12 (total 4812.984768231650) and
the 528-edge boundary cycle's area equal to the tile sum to 1.8e-12;
all 7 large DEC outline areas equal IF²·A_DEC and all 7 large BOW
outlines IF²·A_BOW (< 1e-9 each); coverage-sampling over every
large-tile outline (7 × 18 416 DEC + 7 × 3145 BOW = 150 927 samples,
irrational-offset grid) **exactly once** per point, and a 166 557-
sample sweep of the whole bbox with **0 overlaps** and **0 region
gaps**. Standard trio: `check_covers` / `check_rotated` /
`check_deterministic` on windows inside the central left-column
decagon's inflated inradius (centre (−7.663, 0), radius 13.04 — the
strip is a chain of inflated tiles with genuine notches between them,
so an arbitrary box would legitimately contain uncovered points).

**Strapwork bands not shipped:** as with
[`girih-decagon-patch`](girih-decagon-patch.md), the girih strap
chords of the small tiles cross inside the decagon's {10/3} star
polygon; turning that weave into non-overlapping strap quads requires
planarisation of the crossings, which breaks the exact-partition
contract at the pinned offset — reported rather than shipped as an
overlapping overlay. The tiles-only patch is contract-legal by the
closed-cluster cover law.

## Sources

- LS07 SOM Fig. S7B: J. Lu, P. J. Steinhardt, "Decagonal and
  Quasi-crystalline Tilings in Islamic Art", Science 315, 1106–1109
  (2007), supplementary figure S7B — the Friday Mosque of Isfahan
  NW-iwan portal band reconstruction (panel layout authority; the
  geometry authority is `girih_qc.rs`'s certified tables).
- Darb-i Imam substitution: as implemented in `girih_qc.rs` (M18).

## Relationship

Same certified substitution machinery as
[`girih-decagon-patch`](girih-decagon-patch.md) (its module docstring
names `girih_qc.rs`'s certified tables as the geometry authority, and
this module copies the same tables verbatim) — but a DIFFERENT
documentary panel: the decagon patch is the seed-decagon ring
(1 + 10 large tiles, 10-fold symmetric), this card is the Isfahan
portal band (14 large tiles in the staggered two-column Fig. S7B
arrangement, midline-mirror symmetric). The large-tile layouts are
verified distinct (different pose sets, different adjacencies: the
ring has one shared edge per bow-tie with one central decagon; the
band has 32 interior adjacencies among 14 tiles of both types). Both
cards remain registered per the 2026-11-30 registry dedup ruling
(KEEP + DOCUMENT): distinct finite documentary figures of the same
published two-level system.

## See also

- The sibling finite patch: [`girih-decagon-patch`](girih-decagon-patch.md) — same closed-cluster machinery, seed-ring panel
- The infinite relative: [`girih-quasiperiodic`](girih-quasiperiodic.md) — both patches' tables are its lineage
- Family doc (catalog table + build arcs): [docs/families/islamic.md](../families/islamic.md)
- Mathematical background: [docs/2D_Tilings_Reference.md](../2D_Tilings_Reference.md)
- Render it: `cargo run -p tess-tui -- export --tiling girih-isfahan-portal --mode proto --out girih-isfahan-portal.svg`

---

*Per-tiling document of the [tessellix](../../README.md) registry · [documentation index](../INDEX.md)*