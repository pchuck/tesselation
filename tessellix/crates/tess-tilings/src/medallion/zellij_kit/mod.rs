//! # Zellij kit — the exact 8-point/45° Moroccan zellij piece library
//!
//! **Honest origin (verbatim, BRIEF §0):** *"Source-anchored 8-point/45°
//! skeleton family (Kaplan 2022, Castéra 2010); fill pieces derived, not
//! transcribed; saft proportions undocumented — pinned here as a derived
//! choice. This is a piece-library **foundation**, not Castéra's inventory
//! and not a 22h(a) card."*
//!
//! This is the piece-library FOUNDATION of the 22h(a) Moroccan zellij
//! program (pillar-3 machinery): the exact polygon pieces of the 8-point/
//! 45° skeleton family, their declared edge semantics, and the exact
//! batteries that pin them. It is data + tests only — no `Tiling`, no
//! registry entry of its own (the rendered example regions are the
//! [`zellij-star8-saft-patch`](crate::families::islamic::zellij_star8_saft_patch)
//! and
//! [`zellij-vcvc-filler-patch`](crate::families::islamic::zellij_vcvc_filler_patch)
//! finite-patch cards in `families/islamic/`, per the ruled ODM).
//!
//! ## Sources (read-only, open access)
//!
//! - Kaplan, C.S. et al. (2022), the 8-point/45° star-and-saft skeleton
//!   family: <https://archive.bridgesmathart.org/2022/bridges2022-285.pdf>
//! - Castéra (2010), "From the Angle of Quasicrystals", Bridges 2010,
//!   pp. 215-222: <https://castera.net/entrelacs/public/articles/Palais_nb.pdf>
//!   — the octagonal-star + saft ("square combined with two isosceles
//!   triangles") motif class and the 45°-edge norm. Both papers are
//!   qualitative: neither publishes saft proportions, a piece inventory,
//!   or vertex coordinates. The named fill-pieces ("Zellij basic
//!   repertory") are NOT enumerated by name in any open source.
//!
//! ## Provenance classes (every number carries one)
//!
//! - **Source-anchored** (Kaplan 2022 / Castéra 2010): the 8-point star =
//!   two overlapping squares, the skeleton polygons (square, 45°-rhombus,
//!   regular octagon, saft shape class), the 45° edge-orientation rule,
//!   the 8-pt family's finite non-periodic character.
//! - **Derived** (this module): the star cusp radius √(2−√2)·R (two-square
//!   construction, line-intersection arithmetic); the tip→cusp side
//!   (√2−1)·R; the diamond and cross fill pieces; the saft proportions
//!   (s = 2−√2 long edge, h = s/2 wing height — **UNDOCUMENTED** in the
//!   open sources, pinned here as a derived choice, flagged everywhere).
//! - **Never claimed**: Castéra's inventory, its exact vertex coordinates,
//!   or its scale system (out-of-print book, ACR 1999 — do not fabricate).
//!
//! ## The field
//!
//! K16 = Q(b), b = 2cos(π/8), minpoly x⁴ − 4x² + 2 (the hexadecagon
//! field; [`crate::fields::K16`]). It carries BOTH quadratic generators
//! √2 = b² − 2 and DD = √(2−√2) = b³ − 3b, so every piece of the 8-pt
//! family lives here exactly — Qsqrt2 cannot carry the star's degree-4
//! cusp radius at general R. At R = 1 (the kit's pinned unit star) every
//! region coordinate happens to collapse into Q(√2) ⊂ K16 (the cusp
//! radius never appears as a coordinate), but the cusp radius itself is
//! carried as the K16 element DD. Vertices with half-integral √2
//! coefficients are carried in the gcd-reduced [`Kq16`] denominator
//! wrapper (the n16.rs pattern); floats appear ONLY at the emission
//! boundary ([`Kq16::fl`]) and in the 1e-9 cross-check batteries.
//!
//! ## Modules
//!
//! - [`pieces`] — the exact-polygon piece records (star8, square,
//!   rhombus, saft, octagon, diamond, cross) + the example-region tables
//!   (star + 8 saft placements + the 40-vertex boundary pin).
//! - [`edges`] — the edge-semantics contract: each piece's edge key is
//!   `(length_class, orientation_class)`, exact in-field; two pieces mate
//!   on an edge iff their edge keys are equal.
//! - [`batteries`] — the exact-arithmetic batteries: G1 closure/
//!   orientation/radius per piece, G2 region edge-mate consistency
//!   (52 segments / 12 shared / 40 boundary / area identity 80 − 52√2),
//!   G3 float cross-checks (< 1e-9).
//! - [`fillers`] — Kaplan's GenerativeZellij filler library (the
//!   companion to *Generative Zellij*, Bridges 2022), key `VCVC`,
//!   cluster 0: the four derived filler piece classes + the VCVC:0
//!   assembly table (20 pieces) + the F-batteries (exact segment /
//!   vertex / angle censuses, area identity 38 − 6√2, float
//!   cross-checks < 1e-9).
//!
//! The example region closes exactly (the REGION-SPIKE pin, re-verified
//! independently in [`batteries`]): one unit 8-pt star (R = 1) + 8 safts
//! (2 per each of the 4 cardinal-axis tips) — 9 pieces, 52 unique
//! segments, 12 shared (8 star-saft legs + 4 saft-saft long edges), 40
//! boundary segments, exact area 80 − 52√2 ≈ 6.46089475659905746.
//!
//! The second rendered region closes exactly too (the F-batteries in
//! [`fillers`], re-verified independently): Kaplan's published
//! GenerativeZellij filler `VCVC:0`, lattice-snapped to exact Q(√2) —
//! 20 pieces (4 star8 + 2 hexagon(long, unit) + 4 hexagon(√2, unit) +
//! 8 kite(unit, leg) + 2 dart(long, √2)), 100 unique segments (40
//! shared + 60 boundary), 81 vertices with 21 exact-360° interior
//! vertices, exact area 38 − 6√2 ≈ 29.51471862576142971.

pub mod batteries;
pub mod edges;
pub mod fillers;
pub mod pieces;

pub use edges::{mates, edge_key, EdgeKey, Orientation};
pub use pieces::{all as all_pieces, cross, diamond, octagon, rhombus, saft, square, star8, Piece, Origin, Pt};