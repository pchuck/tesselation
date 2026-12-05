//! AH-O-COL — "Octagon columns with extended rays": `ah-oct-col-50-70`
//! and `ah-oct-col-45-65` (Hankin θ-field, extended rays, two-angle
//! COLUMN register). Pillar-3(b) creative compositions on the M295
//! extended-ray machinery [`hankin::build_cells_ray_lines`]: the octagon
//! grid's VERTICAL-COLUMN coloring c(m,n) = m mod 2 supplies the
//! two-coloring, a rectangular period cell carries the two field angles,
//! and the sibling checkerboard module [`super::hankin_oct_field_cb`]
//! supplies the identical tile table (class 1 = class 0 + (L,0)). Built
//! entirely from existing substrate + engine machinery; the column
//! angle-pair construction is its own contribution. Unproven: no
//! published validation exists for these cards.
//!
//! THE SUBSTRATE AND COLORING. The 4.8.8 truncated-square octagon grid
//! (octagon centers at ((m+½)L, (n+½)L), L = 1+√2) colored by the COLUMN
//! parity `m mod 2`: vertical columns of octagons alternate class 0 /
//! class 1. This is the same edge-adjacency bipartition as the
//! checkerboard, read along the OTHER axis: x-neighbors (m, m±1) are
//! OPPOSITE class, y-neighbors (n, n±1) SAME class. The gap squares
//! carry NO rays of their own (crossed only — the same rule as the
//! sibling modules [`super::hankin_oct_field`] /
//! [`super::hankin_oct_field_cb`]); each gap square is bordered by TWO
//! class-0 and TWO class-1 octagons (the diagonal pairs are same-class
//! under either coloring), so every crossed square carries both fields'
//! rays; the interstitial pattern is entirely the two fields'
//! interference.
//!
//! PERIODICITY. A period cell of the colored construction must hold one
//! class-0 and one class-1 octagon. Under a lattice translation `(u,v)`
//! (in units of `L`) the `m mod 2` coloring shifts by `u mod 2`, so a
//! coloring-PRESERVING translation needs `u` EVEN. The sublattice
//! `{(u,v) : u even}` has index 2 in `L·Z²`; its basis
//! `⟨(2L,0),(0,L)⟩` is used here: `det = 2L² = 2(3+2√2)`, two octagons
//! + two gap squares, Σ face areas `= |det|` EXACT (kit). The class-1
//! octagon is the class-0 table translated by `(L,0)` — an odd-x shift,
//! hence the OPPOSITE class — the bit-exact shared table of
//! [`super::hankin_oct_field_cb`] (`TILE_B`), pinned so the shared-edge
//! midpoint slots agree to the engine's 1e-9 tolerance.
//!
//! THE MEETING LAW (the probe, the key deliverable — it differs from the
//! checkerboard's at BOTH midpoint families). At a midpoint shared by
//! octagons of OPPOSITE class the two owners fire DIFFERENT field
//! angles, so their rays are NOT colinear: the vertical-axis (x-neighbor,
//! vertical shared edge, horizontal normal) midpoints of the COLUMN
//! coloring are exactly the mixed midpoints, and EIGHT directed arms
//! cross at each such point — the four line directions are
//! {±θa, ±θb} (each owner's two rays at field angle θ from the normal,
//! plus their colinear continuations). For the (50,70) field that is
//! {50°, 70°, 110°, 130°}, consecutive-gap multiset {20°×4, 40°×2,
//! 100°×2} (sum 360°); for (45,65): {45°, 65°, 115°, 135°}, gaps
//! {20°×4, 50°×2, 90°×2} (the closed form {2θa×2, (θb−θa)×4,
//! (180°−2θb)×2}, the checkerboard's own law, read at the vertical-axis
//! midpoints). At a midpoint shared by SAME-class octagons (the
//! horizontal-axis y-neighbor midpoints, unique to the column coloring —
//! the checkerboard has none) the two fields AGREE: the two owners fire
//! identical ray sets {90±θ} (vertical normal), so only TWO lines pass
//! through the midpoint — a CONTINUOUS STRAP with no kink, exactly as a
//! uniform midpoint merges in the `ah-oct-*` series. The checkerboard
//! has NO same-class axis midpoints at all: its (m+n) mod 2 parity makes
//! BOTH the x- and the y-neighbors mixed, so every edge midpoint of that
//! coloring is an eight-arm meeting and the strap family is empty.
//!
//! CLOSURE (probed, landed engine, default gate). Only two of the sixteen
//! swept angle pairs close on this lattice: (50,70) → 28 orbit faces per
//! column cell, Σ = |det| (rel 4.6e-16); (45,65) → 24 orbit faces,
//! Σ = |det| (rel 1.5e-16). Both refuse with the engine's named errors
//! at every other swept pair. The emitted cells are the faces of the
//! global ray-line arrangement merged one per orbit of the column
//! lattice; global greedy pairing completes at the closing patch, no
//! tile clipping, δ = 0.
//!
//! SYMMETRY (probed: brute-force R180-center and mirror-axis candidates
//! over (face, face, lattice-shift) triples, per-face shift matching,
//! tolerance 1e-7; matcher validated against the landed p4m checkerboard
//! card, which recovers its 17 mirror hits — diagonal families included —
//! and 16 R180 hits). The column field keeps the axis mirrors and kills
//! the diagonals and the 4-fold: horizontal mirrors at y = kL/2 for ALL
//! integers k (a horizontal mirror preserves the column index m, hence
//! the class, and maps every axis- and diagonal-edge midpoint to a
//! midpoint firing the same line set — the ray sets are direction-
//! negation-symmetric line families); vertical mirrors at x = (2j+1)L/2
//! — ODD multiples of L/2 only (a vertical mirror flips the column index
//! m ↦ 2c/L − 1 − m, which preserves m mod 2 exactly when 2c/L is odd);
//! 180° rotations at the mirror intersections (probe: 16 centers, the
//! full 4×4 grid of (odd L/2, kL/2) positions in the probe window). NO
//! diagonal mirrors and NO 90° rotation: a diagonal reflection sends
//! (0, L) ↦ (−L, 0), which is not a vector of the translation lattice
//! ⟨(2L,0),(0,L)⟩ — no isometry whose linear part moves the lattice off
//! itself can be a symmetry of the ornament, and the 4-fold would do the
//! same. Point group {e, R180, σh, σv} = wallpaper group **pmm**. The
//! basis ⟨(2L,0),(0,L)⟩ is orthogonal with |2L| ≠ |L| → **Rectangular**
//! lattice kind (the hexagonal column siblings ah-col-45-60 /
//! ah-col-30-60 declare the same pair).
//!
//! ANGLE CONVENTIONS (both stated, per house rule). The engine's θe is
//! measured from the inward NORMAL (rays emitted symmetric about it);
//! the Kaplan contact angle is θK = 90° − θe (from the edge line).
//! Card (50,70): θe 50°/70° ⇔ θK 40°/20°. Card (45,65): θe 45°/65° ⇔
//! θK 45°/25°. δ = 0 (single-point contacts).
//!
//! Plain θe naming (no k-prefix on the ids): the ids carry the engine
//! convention `ah-oct-col-<θe_a>-<θe_b>`.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_oct_field::L;
use super::hankin_oct_field_cb;

/// Column field angles (degrees) for `ah-oct-col-50-70`:
/// `[class 0, class 1]`. Kaplan contacts θK = 40°/20° (90° − θe).
pub const THETA_COL_50_70: [f64; 2] = [50.0, 70.0];

/// Column field angles (degrees) for `ah-oct-col-45-65`:
/// `[class 0, class 1]`. Kaplan contacts θK = 45°/25° (90° − θe).
pub const THETA_COL_45_65: [f64; 2] = [45.0, 65.0];

/// The column parity basis `⟨(2L,0),(0,L)⟩`: one class-0 and one
/// class-1 octagon per cell; `det = 2L² = 2(3+2√2)` (two octagons + two
/// gap squares). Both basis vectors have EVEN x-coordinate in units of
/// `L` — the coloring-preservation condition for the `m mod 2` column
/// parity.
pub const LATTICE_COL: [Vec2; 2] = [Vec2::new(2.0 * L, 0.0), Vec2::new(0.0, L)];

/// Template tiles in canonical class order: class 0 then class 1 —
/// the SAME bit-exact table as the checkerboard module (class 1 =
/// class 0 + (L,0)); only the lattice and the coloring axis differ.
pub fn tiles() -> Vec<&'static [Vec2]> {
    hankin_oct_field_cb::tiles()
}

/// Run the extended-ray law with the per-class field angles
/// `theta_a_deg` (class 0) and `theta_b_deg` (class 1), `delta = 0`,
/// on the column lattice.
pub fn cells(theta_a_deg: f64, theta_b_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines(&tiles, &[theta_a_deg, theta_b_deg], 0.0, LATTICE_COL)
}

/// Shared shape of the column cards: built cells with construction-time
/// closure + per-class partition gates, rectangular lattice kind (the
/// column basis is orthogonal with unequal lengths — measured fact),
/// pmm point group (probed: axis mirrors + R180, no diagonals, no
/// 4-fold), no seed, similarity params.
fn card(
    theta_a_deg: f64,
    theta_b_deg: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, report) = cells(theta_a_deg, theta_b_deg);
    assert!(report.complete, "{id}: extended-ray pairing incomplete");
    for t in &report.per_tile {
        assert!(
            (t.area_sum - t.tile_area).abs() < 1e-9,
            "{id}: class face partition inexact"
        );
    }
    LatticeTiling {
        id,
        name,
        description,
        lattice: LATTICE_COL,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-O-COL card `ah-oct-col-50-70`: column field (θe_a, θe_b) =
/// (50°, 70°) — Kaplan contacts θK 40°/20°.
pub fn ah_oct_col_50_70() -> LatticeTiling {
    card(
        THETA_COL_50_70[0],
        THETA_COL_50_70[1],
        "ah-oct-col-50-70",
        "Extended-ray Hankin θ-field on the octagon columns (50/70)",
        "Octagon COLUMN field (the 4.8.8 octagon grid two-colored by the vertical-column parity m mod 2 — x-neighbors opposite class, y-neighbors same class; rectangular period cell ⟨(2L,0),(0,L)⟩, L = 1+√2, det = 2(3+2√2)): octagons of class 0 (even columns) fire at engine field angle θe = 50° (Kaplan contact θK = 40°) and class 1 (odd columns) at θe = 70° (θK = 20°); the gap squares carry NO rays of their own (crossed only). The vertical-axis (x-neighbor) midpoints are MIXED-class: eight directed arms cross at each, consecutive-gap multiset {20°×4, 40°×2, 100°×2} (line directions {±50°, ±70°} = {50°, 70°, 110°, 130°}); the horizontal-axis (y-neighbor) midpoints are SAME-class: the two owners fire identical ray sets {90±θ} — only two lines pass through the midpoint, continuous straps with no kink, unique to the column coloring. Twenty-eight orbit faces per column cell; Σ orbit areas = |det| = 2(3+2√2) exactly (rel 4.6e-16); global greedy pairing complete at the closing patch, no tile clipping, δ = 0. Wallpaper group pmm (probed: horizontal mirrors y = kL/2, vertical mirrors x = (2j+1)L/2, 180° rotations at their intersections; no diagonal mirrors, no 4-fold — the column coloring breaks p4m); rectangular lattice (orthogonal basis 2L × L, |2L| ≠ |L|).",
    )
}

/// The AH-O-COL card `ah-oct-col-45-65`: column field (θe_a, θe_b) =
/// (45°, 65°) — Kaplan contacts θK 45°/25°.
pub fn ah_oct_col_45_65() -> LatticeTiling {
    card(
        THETA_COL_45_65[0],
        THETA_COL_45_65[1],
        "ah-oct-col-45-65",
        "Extended-ray Hankin θ-field on the octagon columns (45/65)",
        "Octagon COLUMN field (the 4.8.8 octagon grid two-colored by the vertical-column parity m mod 2 — x-neighbors opposite class, y-neighbors same class; rectangular period cell ⟨(2L,0),(0,L)⟩, L = 1+√2, det = 2(3+2√2)): octagons of class 0 (even columns) fire at engine field angle θe = 45° (Kaplan contact θK = 45°) and class 1 (odd columns) at θe = 65° (θK = 25°); the gap squares carry NO rays of their own (crossed only). The vertical-axis (x-neighbor) midpoints are MIXED-class: eight directed arms cross at each, consecutive-gap multiset {20°×4, 50°×2, 90°×2} (line directions {±45°, ±65°} = {45°, 65°, 115°, 135°}); the horizontal-axis (y-neighbor) midpoints are SAME-class: the two owners fire identical ray sets {90±θ} — only two lines pass through the midpoint, continuous straps with no kink, unique to the column coloring. Twenty-four orbit faces per column cell; Σ orbit areas = |det| = 2(3+2√2) exactly (rel 1.5e-16); global greedy pairing complete at the closing patch, no tile clipping, δ = 0. Wallpaper group pmm (probed: horizontal mirrors y = kL/2, vertical mirrors x = (2j+1)L/2, 180° rotations at their intersections; no diagonal mirrors, no 4-fold — the column coloring breaks p4m); rectangular lattice (orthogonal basis 2L × L, |2L| ≠ |L|).",
    )
}