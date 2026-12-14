//! Hankin PIC δ = 45° midpoint-diagonal partition on the square
//! (4.4.4.4) substrate — the M170 PIC-explorer square δ = 45° envelope
//! member, exact-pinned as an Islamic-family registry card.
//!
//! ## Construction (the δ = 45° wall map)
//!
//! Roger Hankin's polygons-in-contact (PIC) construction launches two wall
//! rays from every substrate edge midpoint at the contact angle δ to the
//! edge, symmetric about the inward normal. At δ = 45° each ray leaves its
//! midpoint at 45° to the edge and — measured exactly — exits at a
//! midpoint of an adjacent edge of the SAME tile: from `M_k` the two rays
//! run to `M_{k-1}` and `M_{k+1}` (chord length² = 1/2, 45° to the edge;
//! neighbouring tiles' chords at a shared midpoint are point reflections
//! of the tile's own, so every wall runs straight through). The wall map
//! is therefore the **midpoint-diagonal grid**: the lines
//! `x + y = k + 1/2` and `x − y = k + 1/2`, `k ∈ Z` (all 64 wall lines in
//! `[-8,8]²` fully covered by chord segments; every midpoint degree 4;
//! 0 T-junctions).
//!
//! Under the PIC tile-boundary semantics — the polygons in contact keep
//! their boundaries as walls, the same arrangement the `hankin.rs` engine
//! and the δ = 90° sibling cards use — the partition faces per unit cell
//! are (two seed classes: seed = the pattern-colour class, as in
//! `pic_4_8_8_90`'s "12 faces in two seed classes"):
//!
//! | seed | piece                                   | n  | area |
//! |------|-----------------------------------------|----|------|
//! | 0    | inscribed midpoint diamond [M0..M3]     | 1  | 1/2  |
//! | 1    | corner 45-45-90 triangle at `V_k`       | 4  | 1/8  |
//!
//! (`n` = faces per cell of that class; the four corner triangles are
//! congruent — one class, one seed.)
//!
//! `Σ = 1/2 + 4·(1/8) = 1 = |det|` exactly over the dyadic rationals.
//! The diamond is a square of side √2/2 (all angles 90°); each corner
//! triangle is 45-45-90 with legs 1/2 along the substrate edges and
//! hypotenuse² 1/2 on a wall chord. Corner census per cell exactly
//! {45°, 90°} × {8, 8}; vertex census (exact window count): lattice
//! points 4.4.4.4 (four 90° corners), edge midpoints degree 6
//! (45°·4 + 90°·2).
//!
//! Every vertex coordinate is a dyadic rational (multiple of 1/2, exact
//! in f64) — derived from the registered `square()` substrate by exact
//! rational arithmetic and re-verified there (coverage exactly 1× on two
//! grids at steps 1/16 and 1/8 with generic offsets, emission census 5
//! faces/cell each exactly once on `[-8,8)²`, every interior edge in
//! exactly 2 faces, Σdeg = 2E, 0 T-junctions, full angle census, all
//! symmetry probes; `.scratch/pic-square-sweep/`).
//!
//! ## Provenance — M170 envelope members; the δ = 90° sibling refuses
//!
//! M170 PIC-explorer envelope-member candidate exact-pinned; Kaplan PIC
//! catalogue. The M170 square-substrate sweep's only two closure-envelope
//! members are δ = 90° (rank 1, score 0.9999999990) and δ = 45° (rank 2,
//! score 1.9999999960).
//!
//! **δ = 90° refuses** under the brief's plain-scale gate: its wall map
//! is the median grid (`x = k + 1/2`, `y = k + 1/2`), and with tile
//! boundaries the partition is the side-1/2 square grid — a bijective
//! exact 1/2-similarity of the registered `square` tiling (measured:
//! 6400 tiles, identical 4.4.4.4 vertex figure, identical face shape
//! class with area_norm ratio exactly 4). Per the M175 precedent, a δ
//! reading that resolves onto an existing tiling owes no new card; the
//! refusal evidence is banked in `.scratch/pic-square-sweep/`.
//!
//! **δ = 45° lands**: this card. Exploration proposes, exactness disposes.
//!
//! ## Distinctness (M372 metric, exact)
//!
//! 0 shared exact face shapes against all nine formal comparison cards
//! (the five shipped PIC cards, `square`, `tetrakis-square`,
//! `truncated-square`, `hankin-square-two-point`). Class-restricted
//! area_norm floors: this card's 45-45-90 triangle class (edge ratio
//! 1:1:2) vs its closest neighbour `hankin-square-two-point` (same shape
//! class, area_norm 1/16) — gap exactly 1/16 = 0.0625; diamond class vs
//! the `square` card 1/2; vs `tetrakis-square` 1/8. The raw all-pair
//! floor carries one cross-shape coincidence (area_norm 1/8 occurs both
//! here as a triangle and in `pic-3-6-3-6-90` as a quad — different
//! vertex counts, cannot collide; the overlap key separates them).
//! Registry-wide backstop: `shape_separation`'s injectivity test.
//!
//! ## Symmetry — verified exactly p4m
//!
//! Positive probes (each mapping every orbit face onto an orbit face
//! plus an exact lattice translation): rot90 about a lattice point and
//! about the diamond centre (1/2, 1/2), rot180 about a lattice point and
//! about both edge-midpoint classes (1/2, 0) and (0, 1/2), mirrors
//! x = 0, x = 1/2, y = 0, y = 1/2, y = x and y = 1 − x. Negative probes
//! (must fail, pinning the group to *exactly* p4m): rot90 about the
//! midpoint (1/2, 0) — a midpoint is 2-fold, not 4-fold — rot90 about
//! (1/4, 1/4), and the mirror y = 1/4.
//!
//! ## Determinism bank
//!
//! Two CLI exports of the default view (`tess-tui export --tiling
//! pic-square-45 --out …`, no `--mode`) are byte-identical: 491,381 B,
//! FNV-1a-64 `0x603a3dda5e1acd78`, md5
//! `24f69a7b0c2b66360d9bef38d25a6d3e` (3308 tiles); in-process render
//! determinism is pinned tile-for-tile by the standard trio's
//! `check_det`. Evidence: `.scratch/pic-square-sweep/determinism_bank.txt`.
//!
//! No image, PDF or other visual material is ingested; the construction is
//! derived from published mathematics (Hankin's PIC rays; Kaplan's
//! contact-angle catalogue) with prose fair-use reference only.
use tess_core::TilingCategory;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Cell constructor: every vertex coordinate is a dyadic rational
/// (multiple of 1/2 — exact in f64); the whole table is verified exact
/// by the rational spike in `.scratch/pic-square-sweep/`.
fn cell(seed: u32, pts: &[(f64, f64)]) -> Cell {
    Cell {
        seed,
        poly: Polygon::from_slice(
            &pts.iter()
                .map(|p| Vec2::new(p.0, p.1))
                .collect::<Vec<_>>(),
        ),
    }
}

/// Hankin PIC δ = 45° midpoint-diagonal partition (square substrate).
pub fn pic_square_45() -> LatticeTiling {
    let cells = vec![
        // seed 0 — inscribed midpoint diamond [M0, M1, M2, M3], area 1/2
        cell(0, &[
            (0.5, 0.0),
            (1.0, 0.5),
            (0.5, 1.0),
            (0.0, 0.5),
        ]),
        // seed 1 — the four corner 45-45-90 triangles, one class
        // (congruent: legs 1/2, area 1/8), one seed — the pattern-colour
        // law shared with pic_4_8_8_90's two seed classes.
        // corner triangle at V0 = [V0, M0, M3], area 1/8 (1)
        cell(1, &[
            (0.0, 0.0),
            (0.5, 0.0),
            (0.0, 0.5),
        ]),
        // corner triangle at V1 = [V1, M1, M0], area 1/8 (2)
        cell(1, &[
            (1.0, 0.0),
            (1.0, 0.5),
            (0.5, 0.0),
        ]),
        // corner triangle at V2 = [V2, M2, M1], area 1/8 (3)
        cell(1, &[
            (1.0, 1.0),
            (0.5, 1.0),
            (1.0, 0.5),
        ]),
        // corner triangle at V3 = [V3, M3, M2], area 1/8 (4)
        cell(1, &[
            (0.0, 1.0),
            (0.0, 0.5),
            (0.5, 1.0),
        ]),
    ];
    LatticeTiling {
        id: "pic-square-45",
        name: "Hankin PIC δ=45° midpoint-diagonal partition (4.4.4.4)",
        description: "Hankin polygons-in-contact on the square (4.4.4.4) substrate at contact angle 45°: wall rays from every edge midpoint exit at adjacent-edge midpoints — the midpoint-diagonal wall grid x±y ∈ ½+Z — and with tile boundaries the partition faces are the inscribed diamond (area 1/2) + four corner 45-45-90 triangles (area 1/8) per unit cell: 5 faces, exact over the dyadic rationals, wallpaper group p4m. The M170 δ=90° square row is a plain 1/2-scale of the registered square tiling and owes no card (M175 precedent).",
        lattice: [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)],
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}