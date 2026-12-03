//! AH-O-CB — "Octagon checkerboard with extended rays": `ah-oct-50-70`
//! (Hankin θ-field, extended rays, two-angle checkerboard register). A
//! pillar-3(b) creative composition on the M295 extended-ray machinery
//! [`hankin::build_cells_ray_lines`]: the octagon grid's own bipartite
//! axis-edge adjacency supplies a genuine two-coloring, a parity period
//! cell carries the two field angles, and the two fields' rays interlace
//! across the checkerboard. Built entirely from existing substrate +
//! engine machinery; the checkerboard angle-pair construction is its own
//! contribution. Unproven: no published validation exists for this card.
//!
//! THE SUBSTRATE AND COLORING. The octagons of the orthogonal grid (the
//! 4.8.8 truncated-square tiling) colored by `(m + n) mod 2`. This is a
//! TRUE two-coloring of the edge-adjacency graph: axis-edge adjacency IS
//! the square lattice's own adjacency (octagon `(m,n)` shares its ±x/±y
//! edges exactly with `(m±1,n)`/`(m,n±1)`), and that graph is the square
//! lattice — bipartite, with `(m+n) mod 2` as the parity bipartition.
//! Every edge-sharing pair is opposite-class; the four diagonal
//! gap-square neighbors are same-class; the class density is exactly 1/2
//! (kit census over the octagon centers). The gap squares carry NO rays
//! of their own (crossed only — the same rule as the sibling uniform
//! module [`super::hankin_oct_field`]); each square is bordered by TWO
//! class-0 and TWO class-1 octagons — the diagonal pairs share parity —
//! so every crossed square carries both fields' rays; the interstitial
//! pattern is entirely the two fields' interference.
//!
//! PERIODICITY. A period cell of the colored construction must hold one
//! class-0 and one class-1 octagon. Under a lattice translation `(u,v)`
//! (in units of `L`) the `(m+n) mod 2` coloring shifts by `(u+v) mod 2`,
//! so a coloring-PRESERVING translation needs `u+v` EVEN; the parity
//! sublattice `{(u,v) : u+v even}` has index 2 in `L·Z²`. Its basis
//! `⟨(2L,0),(L,L)⟩` (both vectors have even coordinate-sum) is the one
//! used here: `det = 2L² = 2(3+2√2)`, two octagons + two gap squares,
//! Σ face areas `= |det|` EXACT (kit). The class-1 octagon is the class-0
//! table translated by `(L,0)` — an odd-sum shift, hence the OPPOSITE
//! class — pinned bit-exact so the shared-edge midpoint slots agree to
//! the engine's 1e-9 tolerance.
//!
//! THE MEETING LAW AT A MIXED MIDPOINT (the probe, the key deliverable).
//! At a midpoint shared by octagons of OPPOSITE class (θa ≠ θb) the two
//! owners fire DIFFERENT field angles, so their rays are NOT the colinear
//! negation that lets a UNIFORM shared midpoint merge into one slot ray
//! (see [`hankin::build_cells_ray_lines`]): instead EIGHT directed arms
//! meet at the point (each owner contributes its line's two directions
//! and both colinear continuations). Because θa ≠ θb there is NO
//! continuous strap through a mixed midpoint — the arms cross at the
//! point. The eight consecutive angular gaps have the closed form
//!
//! ```text
//!   { 2·θa (×2),  θb − θa (×4),  180° − 2·θb (×2) }   (0 < θa < θb < 90)
//! ```
//!
//! which for the delivered `(θa, θb) = (50°, 70°)` is `{100°, 100°, 40°,
//! 40°, 20°, 20°, 20°, 20°}`. The engine merges every face with its full
//! lattice orbit before emission, so the fundamental midpoint is not a
//! vertex of any EMITTED representative; the arm structure is instead
//! pinned two ways in the kit — analytically (the gap multiset above,
//! from the eight arm directions) and by the interior-angle census of the
//! emitted faces, in which `20°`, `40°` and `100°` each occur.
//!
//! ANGLE REGISTER (honest note). Labels carry the ENGINE field angle θe
//! exactly as in `ah-oct-45/60/30/70/80` (the M295 register), NOT the
//! Kaplan θK = 90° − θe. This card fires `(θe_a, θe_b) = (50°, 70°)`; it
//! closes with a complete pairing — 28 orbit representatives per parity
//! cell, Σ areas `= |det|`. The directive also asked for checkerboards at
//! `(70°, 80°)` and `(30°, 70°)`; BOTH genuinely refuse: at the closing
//! patch (k = 3, where the orbit-area sum reaches |det| to 1e-12) the
//! global greedy pairing leaves arms stranded and the engine's
//! `assert!(complete)` gate panics ("extended-ray pairing incomplete at
//! closing patch k = 3", `hankin.rs` — reported, never bypassed; the
//! 10° slivers of (70,80) and the distance-0 colinear degeneracies of
//! (30,70) strand inside the global arrangement; the degenerate uniform
//! controls `(50,50)`/`(70,70)` on this two-tile cell instead fail the
//! sum itself — "orbits never closed to |det| within k = 6"). The shallow
//! θe = 20°/10° a Kaplan (θK = 70/80) reading would imply strand on the
//! UNIFORM substrate too and were not used.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_4_8_8::TILE_0 as TILE_A;
use super::hankin_oct_field::L;

/// Checkerboard class 1: the class-0 octagon translated by `(L, 0)` —
/// the same table's vertices each shifted by the exact double `x + L`
/// (the kit pins the bit-equality, which is what keeps the shared-edge
/// midpoint slots consistent to the engine's 1e-9 tolerance). The odd
/// coordinate-sum shift makes it the OPPOSITE parity class.
pub static TILE_B: [Vec2; 8] = [
    Vec2::new(3.1213203435596424, 0.0),
    Vec2::new(4.121320343559642, 0.0),
    Vec2::new(4.82842712474619, 0.7071067811865476),
    Vec2::new(4.82842712474619, 1.7071067811865475),
    Vec2::new(4.121320343559642, 2.414213562373095),
    Vec2::new(3.1213203435596424, 2.414213562373095),
    Vec2::new(2.414213562373095, 1.7071067811865475),
    Vec2::new(2.414213562373095, 0.7071067811865476),
];

/// Field angles (degrees) for `ah-oct-50-70`: `[class 0, class 1]`.
pub const THETA_50_70: [f64; 2] = [50.0, 70.0];

/// The checkerboard parity basis `⟨(2L,0),(L,L)⟩`: one class-0 and one
/// class-1 octagon per cell; `det = 2L² = 2(3+2√2)` (two octagons + two
/// gap squares). Both bases have EVEN lattice coordinate-sum — the
/// coloring-preservation condition for the `(m + n) mod 2` parity.
pub const LATTICE_CB: [Vec2; 2] = [Vec2::new(2.0 * L, 0.0), Vec2::new(L, L)];

/// Template tiles in canonical class order: class 0 then class 1.
pub fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_A[..], &TILE_B[..]]
}

/// Run the extended-ray law with the per-class field angles
/// `theta_a_deg` (class 0) and `theta_b_deg` (class 1), `delta = 0`.
pub fn cells(theta_a_deg: f64, theta_b_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines(&tiles, &[theta_a_deg, theta_b_deg], 0.0, LATTICE_CB)
}

/// Shared shape of the checkerboard cards: built cells, square lattice
/// kind (the checkerboard ornament retains the octagon grid's p4m point
/// symmetry; the parity cell is a valid coloring period, not a
/// rectangular relabeling — matching how the landed AH-7 checkerboard
/// declares its doubled cell). P4m, no seed, similarity params.
fn card(
    theta_a_deg: f64,
    theta_b_deg: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, _report) = cells(theta_a_deg, theta_b_deg);
    LatticeTiling {
        id,
        name,
        description,
        lattice: LATTICE_CB,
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

/// The AH-O-CB card `ah-oct-50-70`: checkerboard field (θe_a, θe_b) =
/// (50°, 70°).
pub fn ah_oct_50_70() -> LatticeTiling {
    card(
        THETA_50_70[0],
        THETA_50_70[1],
        "ah-oct-50-70",
        "Extended-ray Hankin θ-field on the octagon checkerboard (50/70)",
        "Octagon checkerboard (the 4.8.8 octagon grid two-colored by (m+n) mod 2 on its bipartite axis-edge adjacency; parity period cell ⟨(2L,0),(L,L)⟩, L = 1+√2, det = 2(3+2√2)): octagons of class 0 fire at engine field angle θ = 50° and class 1 at θ = 70°; the gap squares carry NO rays of their own (crossed only). At a midpoint shared by opposite-class octagons the two inward rays are NOT colinear — no continuous strap — eight directed arms cross at the point with consecutive-gap multiset {2θa (×2), θb−θa (×4), 180°−2θb (×2)} = {100°, 100°, 40°, 40°, 20°, 20°, 20°, 20°} (the emitted faces' interior-angle census carries 20°, 40° and 100°). Twenty-eight orbit faces per parity cell; Σ orbit areas = |det| = 2(3+2√2) exactly; global greedy pairing complete at the closing patch, no tile clipping, δ = 0.",
    )
}
