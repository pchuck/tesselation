//! AH-O-SP — "Spaced octagons with extended rays": `ah-oct-sp-cb-50-70`
//! and `ah-oct-sp-tri-50-70-50p0001` (Hankin θ-field, extended rays, on
//! the SPACED octagon grid). Pillar-3(b) creative compositions on the
//! M295 extended-ray machinery [`hankin::build_cells_ray_lines`]: the
//! 4.8.8 octagon grid is laid out at pitch `p = L + g` (L = 1+√2, the
//! side-1 octagon's diameter; g = 0.25 the interstitial gap), so the
//! edge-to-edge gaps OPEN into silent interstitial bands into which the
//! octagons' rays extend and cross, building strap polygons in the
//! band. Built entirely from existing substrate + engine machinery;
//! the spaced-substrate register family and its closure study are this
//! program's own contribution (probe INTER-11, 2026-12-05). Unproven:
//! no published validation exists for these cards.
//!
//! THE SUBSTRATE. Side-1 octagons (the landed `TILE_0` table, bit-exact
//! with [`super::hankin_oct_field_cb`]'s class-0 tile) centered on the
//! square lattice of pitch `p = L + g` with `g = 0.25`: adjacent
//! octagons keep a `g`-wide edge-to-edge gap, and around each former
//! gap square the four octagons are separated by a silent cross-shaped
//! band of area `p² − 2(1+√2) = 2Lg + g²` per unit cell of the octagon
//! lattice. No rays originate in the band (the landed single-class
//! rule); band structure is entirely the octagon fields' interference.
//!
//! CARD 1 — `ah-oct-sp-cb-50-70`, the SPACED CHECKERBOARD. The octagon
//! lattice two-colored by the parity `(m+n) mod 2`; the coloring period
//! cell ⟨(2p,0),(p,p)⟩ (|det| = 2p²) holds one class-0 and one class-1
//! octagon (+ two gap squares + two band crosses). Class 0 fires
//! θe = 50°, class 1 θe = 70° (δ = 0). The cell's lattice is SQUARE:
//! ⟨(2p,0),(p,p)⟩ contains the orthogonal equal-length basis
//! ⟨(p,p),(p,−p)⟩ (both satisfy the parity condition), and the parity
//! coloring + the angle assignment preserve the full D4 point group
//! (R90 maps (m,n) ↦ (−n,m), preserving (m+n) mod 2; both axis and
//! diagonal mirrors likewise) → wallpaper group **p4m**, lattice kind
//! **Square** (probe-verified; render pin in the kit). Measured at the
//! default gate (k = 3): 16 orbit faces per cell, Σ orbit areas =
//! |det| (rel 1.001e-15 ≈ 8 ulp — recorded honestly), corner histogram
//! {4-gon ×4, 8-gon ×10, 16-gon ×2}, and the mixed-pair X-law of the
//! extended fields: every four-gon in the band realizes area
//! A(50,70) = (gap-parameter law) 0.051950432635066, every same-pair
//! prediction → 0 (4/4 matched, 0 stray).
//!
//! CARD 2 — `ah-oct-sp-tri-50-70-50p0001`, the ε-SPLIT TRICOLOR. The
//! octagon lattice 3-colored by the proper coloring `c(m,n) =
//! (m+2n) mod 3` (the spaced grid's tricolor kernel ⟨(3,0),(1,1)⟩ in
//! pitch units — derived and uniqueness-proven in INTER-11 §1: the
//! kernel of {c ≡ 0} equals the UNSPACED grid's, so every kernel
//! translate lands on class 0 and the minimal period cell is index 3).
//! The cell ⟨(3p,0),(p,p)⟩ (|det| = 3p²) carries the three coset reps
//! (0,0) class 0, (1,0) class 1, (0,1) class 2 — note (1,1) is class 0,
//! a kernel translate, NOT a rep. Classes fire θe = 50° / 70° /
//! 50.0001°. THE ε-SPLIT, stated honestly: the exact register
//! (50,70,50) refuses at every gate (its class-0/class-2 midpoints are
//! exact-angle-equality degeneracies — the engine's pairing stalls on
//! them), while splitting class 2 by 10⁻⁴ degrees closes at the
//! DEFAULT gate (k = 3): 24 orbit faces, Σ = |det| (rel 3.337e-16,
//! within 2 ulp), a 3×16-gon core (Σ 11.362, 53.4% of the cell), and
//! the X-law inventory in exactly THREE mixed families × 2 kites:
//! A(50,70) = 0.051950432635066, A(50,50.0001) = 0.037242365771396,
//! A(70,50.0001) = 0.051950561065572, every SAME-pair prediction → 0
//! (6/6 matched). The card is therefore a tricolor-ARRANGED register
//! whose third field is a measurement-scale perturbation of the first
//! — the honest boundary marker of where exact tricolor closure fails
//! on this substrate (see INTER-11 §2c: the fully distinct tricolor
//! (40,60,80) closes at g = 0.5, a candidate future sibling card).
//!
//! SYMMETRY (card 2, declared from measurement). The engine cell
//! ⟨(3p,0),(p,p)⟩ generates the octagon-center lattice
//! {(x,y)p : x ≡ y (mod 3)}, which is a CENTERED RECTANGULAR lattice:
//! re-based on the diagonal axes it is the rect lattice
//! ⟨(p,p),(3p,−3p)⟩ (|a| = p√2, |b| = 3p√2, det 6p² = 2·|det| cell)
//! plus the center point (2p,−p) — lattice kind **CenteredRectangular**
//! (the centering translation (2p,−p) = (3p,0)−(p,p) is already an
//! engine-lattice vector, so the engine cell is primitive for the
//! ornament). The mirror in the line y = −x (in pitch units, through
//! class-0 centers) maps c(m,n) = (m+2n) mod 3 to −(n+2m) ≡ m+2n
//! (mod 3) EXACTLY — every class preserved pointwise — and maps the
//! engine lattice to itself, so it is a candidate ornament symmetry;
//! the perpendicular diagonal y = x swaps classes 1 ↔ 2 (70° vs
//! 50.0001° — broken), and R180 swaps them likewise (broken). The kit
//! verifies the declared group element-by-element against the measured
//! faces (brute-force matcher, tolerance 1e-7, validated against the
//! landed p4m checkerboard card).

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_oct_field::L;

/// The interstitial gap `g`: edge-to-edge clearance between neighbouring
/// octagons; the pitch is `p = L + g`.
pub const GAP: f64 = 0.25;

/// The spaced pitch `p = L + g` = 2.664213562373095 (L = 1+√2, g = 0.25).
pub const PITCH: f64 = L + GAP;

/// Spaced checkerboard basis ⟨(2p,0),(p,p)⟩: |det| = 2p², one class-0 +
/// one class-1 octagon per cell. Both basis vectors have EVEN
/// coordinate-sum in pitch units — the preservation condition for the
/// `(m+n) mod 2` parity.
pub const LATTICE_SP_CB: [Vec2; 2] = [Vec2::new(2.0 * PITCH, 0.0), Vec2::new(PITCH, PITCH)];

/// Tricolor basis ⟨(3p,0),(p,p)⟩: |det| = 3p², the three coset reps of
/// `c(m,n) = (m+2n) mod 3`. Both basis vectors satisfy `x ≡ y (mod 3)`
/// in pitch units — the kernel condition for the tricoloring.
pub const LATTICE_SP_TRI: [Vec2; 2] = [Vec2::new(3.0 * PITCH, 0.0), Vec2::new(PITCH, PITCH)];

/// Spaced checkerboard field angles (degrees): `[class 0, class 1]`.
/// Kaplan contacts θK = 40°/20° (90° − θe).
pub const THETA_SP_CB: [f64; 2] = [50.0, 70.0];

/// ε-split tricolor field angles (degrees): `[class 0, class 1,
/// class 2]` = (50, 70, 50.0001). Kaplan contacts θK = 40°/20°/39.9999°.
pub const THETA_SP_TRI: [f64; 3] = [50.0, 70.0, 50.0001];

/// √2/2 — the octagon's edge-offset literal (byte-exact with the probe).
const RT2H: f64 = 0.7071067811865476;

/// The side-1 octagon `TILE_0` (spans [0,L]²) — the landed class-0
/// table's literals, byte-exact with [`super::hankin_oct_field_cb`].
const OCT: [Vec2; 8] = [
    Vec2::new(RT2H, 0.0),
    Vec2::new(1.7071067811865475, 0.0),
    Vec2::new(2.414213562373095, RT2H),
    Vec2::new(2.414213562373095, 1.7071067811865475),
    Vec2::new(1.7071067811865475, 2.414213562373095),
    Vec2::new(RT2H, 2.414213562373095),
    Vec2::new(0.0, 1.7071067811865475),
    Vec2::new(0.0, RT2H),
];

/// The card-1 class-1 template: OCT translated by `(p, 0)` — the
/// opposite class under the `(m+n) mod 2` parity (computed at runtime so
/// the vertex bits match the probe's `v.x + p` exactly).
fn tiles_cb() -> Vec<&'static [Vec2]> {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<Vec<Vec2>>> = OnceLock::new();
    T.get_or_init(|| {
        vec![
            OCT.to_vec(),
            OCT.iter().map(|v| Vec2::new(v.x + PITCH, v.y)).collect(),
        ]
    })
    .iter()
    .map(|v| v.as_slice())
    .collect()
}

/// The card-2 templates: the three coset reps (0,0), (1,0), (0,1) of
/// `c(m,n) = (m+2n) mod 3` — OCT translated by (0,0), (p,0), (0,p).
/// NOTE (p,p) would be cell (1,1) = class 0, a kernel translate — NOT a
/// rep (INTER-11 §1).
fn tiles_tri() -> Vec<&'static [Vec2]> {
    use std::sync::OnceLock;
    static T: OnceLock<Vec<Vec<Vec2>>> = OnceLock::new();
    T.get_or_init(|| {
        vec![
            OCT.to_vec(),
            OCT.iter().map(|v| Vec2::new(v.x + PITCH, v.y)).collect(),
            OCT.iter().map(|v| Vec2::new(v.x, v.y + PITCH)).collect(),
        ]
    })
    .iter()
    .map(|v| v.as_slice())
    .collect()
}

/// Card 1 cells: the extended-ray law with per-class angles
/// `[50, 70]`, `delta = 0`, on the spaced checkerboard lattice.
pub fn cells_cb() -> (Vec<Cell>, HankinReport) {
    let tiles = tiles_cb();
    hankin::build_cells_ray_lines(&tiles, &THETA_SP_CB, 0.0, LATTICE_SP_CB)
}

/// Card 2 cells: the extended-ray law with per-class angles
/// `[50, 70, 50.0001]`, `delta = 0`, on the tricolor lattice.
pub fn cells_tri() -> (Vec<Cell>, HankinReport) {
    let tiles = tiles_tri();
    hankin::build_cells_ray_lines(&tiles, &THETA_SP_TRI, 0.0, LATTICE_SP_TRI)
}

/// Shared shape of the spaced cards: built cells with construction-time
/// closure + per-class partition gates, no seed, similarity params.
/// Category `Experimental` (the M254 staging category — pillar-3(b)
/// compositions pending user visual evaluation).
fn card(
    lattice: [Vec2; 2],
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
    cells: Vec<Cell>,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    LatticeTiling {
        id,
        name,
        description,
        lattice,
        cells,
        offset: Vec2::ZERO,
        group,
        lattice_kind,
        category: TilingCategory::Experimental,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-O-SP card `ah-oct-sp-cb-50-70`: the spaced checkerboard
/// (θe 50°/70° — Kaplan contacts θK 40°/20°).
pub fn ah_oct_sp_cb_50_70() -> LatticeTiling {
    let (cells, report) = cells_cb();
    assert!(
        report.complete,
        "ah-oct-sp-cb-50-70: extended-ray pairing incomplete"
    );
    for t in &report.per_tile {
        assert!(
            (t.area_sum - t.tile_area).abs() < 1e-9,
            "ah-oct-sp-cb-50-70: class face partition inexact"
        );
    }
    card(
        LATTICE_SP_CB,
        WallpaperGroup::P4m,
        LatticeKind::Square,
        cells,
        "ah-oct-sp-cb-50-70",
        "Extended-ray Hankin θ-field on the spaced octagon checkerboard (50/70)",
        "SPACED checkerboard field (the 4.8.8 octagon grid laid out at pitch p = L + g with L = 1+√2 and interstitial gap g = 0.25 — the edge gaps open into silent bands into which the octagons' extended rays cross — two-colored by the parity (m+n) mod 2; period cell ⟨(2p,0),(p,p)⟩, |det| = 2p² = 14.196067811865474): octagons of class 0 fire at engine field angle θe = 50° (Kaplan contact θK = 40°) and class 1 at θe = 70° (θK = 20°); the band carries NO rays of its own (crossed only). Every band X-crossing of a mixed edge pairing realizes the extended-field X-law area A(50,70) = 0.051950432635066 (4/4 four-gons matched, same-pair predictions 0). Sixteen orbit faces per cell; Σ orbit areas = |det| (rel 1.001e-15 ≈ 8 ulp, recorded honestly); corner histogram {4-gon ×4, 8-gon ×10, 16-gon ×2}; global greedy pairing complete at the default closing patch k = 3, no tile clipping, δ = 0. The cell lattice is SQUARE (⟨(2p,0),(p,p)⟩ contains the orthogonal equal-length basis ⟨(p,p),(p,−p)⟩). SYMMETRY — MEASURED, not analytic (grid-free data-driven scan over centroid-pair and half-lattice-shift isometry candidates, matcher calibrated 16/16 on synthetic p4m + the landed checkerboard): the ornament carries the full p4m, with the gap band shifting the axis cosets off the landed card's positions — mirrors in four families, vertical x ≡ (k+½)p − g/2 and horizontal y ≡ (m+½)p − g/2 (mod p), diagonals y − x ≡ 0 and x + y ≡ −g (mod p); quarter-turn centers measured at ((k+½)p − g/2, (m+½)p − g/2), each lying ON all four mirror families (mirror ∘ mirror = 4-fold — the p4m signature, not p4g), half-turns additionally at the edge-midpoint coset (ip − g/2, jp − g/2); the translation lattice is exactly the construction lattice ⟨(2p,0),(p,p)⟩ — the finer candidates τ(p,0), τ(0,p), τ(p/2,±p/2) all measure FALSE (composing an axis mirror with τ(p,p) yields a glide, not a new mirror, so the band closes no finer translations). Wallpaper group P4m on the square lattice.",
    )
}

/// The AH-O-SP card `ah-oct-sp-tri-50-70-50p0001`: the ε-split
/// tricolor-arranged register (θe 50°/70°/50.0001° — θK
/// 40°/20°/39.9999°).
pub fn ah_oct_sp_tri_50_70_50p0001() -> LatticeTiling {
    let (cells, report) = cells_tri();
    assert!(
        report.complete,
        "ah-oct-sp-tri-50-70-50p0001: extended-ray pairing incomplete"
    );
    for t in &report.per_tile {
        assert!(
            (t.area_sum - t.tile_area).abs() < 1e-9,
            "ah-oct-sp-tri-50-70-50p0001: class face partition inexact"
        );
    }
    card(
        LATTICE_SP_TRI,
        WallpaperGroup::Cm,
        LatticeKind::CenteredRectangular,
        cells,
        "ah-oct-sp-tri-50-70-50p0001",
        "Extended-ray Hankin θ-field on the spaced octagon tricolor kernel (50/70/50.0001)",
        "SPACED tricolor field (the 4.8.8 octagon grid at pitch p = L + g, g = 0.25, 3-colored by the proper coloring c(m,n) = (m+2n) mod 3 — the spaced grid's tricolor kernel ⟨(3,0),(1,1)⟩ equals the unspaced grid's, derived + uniqueness-proven in INTER-11 §1; period cell ⟨(3p,0),(p,p)⟩, |det| = 3p² = 21.294101717798212, carrying the coset reps (0,0), (1,0), (0,1)): classes fire θe = 50° / 70° / 50.0001° (θK 40° / 20° / 39.9999°). THE ε-SPLIT, stated honestly: the exact register (50,70,50) refuses at every gate (exact-angle-equality degeneracy at the class-0/class-2 midpoints), while splitting class 2 by 10⁻⁴ degrees closes at the DEFAULT gate k = 3 — the card is a tricolor-ARRANGED register whose third field is a measurement-scale perturbation of the first. Twenty-four orbit faces; Σ orbit areas = |det| (rel 3.337e-16, within 2 ulp); a 3×16-gon core (Σ 11.362, 53.4% of the cell); the X-law inventory in exactly three mixed families × 2 kites (A(50,70) = 0.051950432635066, A(50,50.0001) = 0.037242365771396, A(70,50.0001) = 0.051950561065572; same-pair predictions 0, 6/6 matched); δ = 0. Lattice kind CenteredRectangular (the octagon-center lattice {(x,y)p : x ≡ y (mod 3)} re-based on the diagonal axes is ⟨(p,p),(3p,−3p)⟩ + center (2p,−p)). SYMMETRY — MEASURED, not analytic (grid-free data-driven scan over centroid-pair and half-lattice-shift isometry candidates, matcher calibrated 16/16): the tricolor θ-assignment breaks the substrate's D4 down to a SINGLE mirror family, lines x + y ≡ −g (mod p) (directed (1,−1), normal (1,1)/√2, spacing p — 3 lines inside the scan window, the 6 candidate encodings being the ±45°/±135° double-cover of one family); rotations measure ZERO (0/45 pair-solved half-turn candidates, 0/43 quarter-turn, 0/192 half-lattice-shift candidates — the two perpendicular candidate families that give the checkerboard card its p4m are absent here because the third color class destroys the y − x ≡ 0 diagonal); the translation lattice is exactly the construction lattice ⟨(3p,0),(p,p)⟩ — τ(p,0), τ(0,p), τ(p,−p), τ(p/2,±p/2) all measure FALSE. Point group m on a centered-rectangular lattice is wallpaper group Cm: the mirror generates the cm glide by composition with the centering translation (2p,−p) — glide length 3p/√2 along the mirror line. The pre-measurement P1 placeholder is retracted by this scan.",
    )
}