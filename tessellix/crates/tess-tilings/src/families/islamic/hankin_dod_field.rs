//! AH-DOD — "Dodecagon θ-field": the first θ-field cards on the two
//! uniform regular-dodecagon substrates — `ah-dod-16`, `ah-dod-45`,
//! `ah-dod-72` on the truncated-hexagonal (3.12.12) substrate and
//! `ah-dod-b-16`, `ah-dod-b-45` on the great-rhombitrihexagonal (4.6.12)
//! substrate (Hankin θ-field, extended rays). Like every card in this
//! register the label is the ENGINE field angle θe measured from the edge
//! NORMAL; the Kaplan reading is θK = 90° − θe, stated beside every card:
//! θK = {74°, 45°, 18°} for the (A) registers {16, 45, 72} and
//! θK = {74°, 45°} for the (B) registers {16, 45}.
//!
//! USER DIRECTIVE (pane rebuild, sub-12): place regular side-1 dodecagons
//! on each of the two uniform dodecagon substrates and run the extended-ray
//! Hankin θ-field over them — the same ray law as the orthogonal octagon
//! grid ([`super::hankin_oct_field`]): every edge midpoint of every
//! dodecagon instance fires its two Hankin rays plus their colinear
//! OUTWARD continuations, and a ray runs until it meets a ray anywhere on
//! the plane (global greedy pairing, no tile-boundary clipping). The
//! emitted cells are the faces of the global arrangement merged one per
//! lattice orbit.
//!
//! ## DOD-ONLY midpoint policy (the single template class)
//!
//! Only the DODECAGONS fire rays — the gap tiles of each substrate (the
//! two triangles of 3.12.12; the squares and hexagons of 4.6.12) carry no
//! rays of their own; they are crossed by dodecagon rays only. The
//! engine call therefore passes exactly ONE template class (the
//! dodecagon) — the same "single class per call" shape the octagon cards
//! use (the 4.8.8 gap squares likewise carry no rays). The spec's FULL
//! policy (gap tiles also firing) is NOT built: it buys nothing for (A)
//! and is structurally dead for (B) (sub-12 REPORT §4b); the multi-class
//! tricolor/parity supercells refuse on the base engine (M299
//! follow-ups, §5c of the spec) and are out of scope.
//!
//! ## Substrate geometry (fully derived — pinned in the kit)
//!
//! Substrate (A) — truncated hexagonal 3.12.12, side 1: dodecagon-centre
//! triangular lattice ⟨(3/2+√3, 1+√3/2), (0, 2+√3)⟩ (the landed
//! `hankin-3-12-12` basis, bit-identical), |det| = 6 + 7√3/2 ≈
//! 12.062177826491071. Per lattice cell: 1 dodecagon (area
//! 3(2+√3) ≈ 11.196) + 2 gap triangles — but under DOD-ONLY only the
//! dodecagon's 12 edge midpoints emit. Vertex config 3.12.12
//! (150°+150°+60° = 360°).
//!
//! Substrate (B) — great rhombitrihexagonal 4.6.12, side 1:
//! dodecagon-centre triangular lattice ⟨(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)⟩
//! (the landed `hankin-4-6-12` basis), |det| = 9 + 6√3 ≈
//! 19.392304845413264. Per lattice cell: 1 dodecagon + 3 squares + 2
//! hexagons; again only the dodecagon fires. Vertex config 4.6.12
//! (120°+150°+90° = 360°).
//!
//! The dodecagon tile literal is SHARED: one regular side-1 dodecagon
//! (vertices at 15° + 30°k), bit-identical to the landed `hankin-3-12-12`
//! TILE_0 and (as a vertex set) to the landed `hankin-4-6-12` TILE_0.
//! Both cards build through the PUBLIC engine entry
//! [`hankin::build_cells_ray_lines`] with that one class.
//!
//! ## The θ register, the closing windows, and the convention trap
//!
//! The engine's `theta_e_deg` is the ray angle measured from the edge
//! inward NORMAL (`rays_for_tile`: ±sinθe·t + cosθe·n); Kaplan's angle is
//! θK = 90° − θe (θe = 0 side-bisects). The card labels carry θe.
//!
//! Closing windows measured on the base engine (sub-12 probe battery,
//! 55 probes; the kit re-pins every card angle):
//!
//! * (A) 3.12.12: θe ∈ [16, 85] closes over the probed angles EXCEPT the
//!   genuine parallel-family hole at θe = 60 (the 120°-direction
//!   collision) — the closing set is [16, 55] ∪ [65, 85]. θe = 15 refuses
//!   (pairing-incomplete; the 15°/45° parallel-family hazard), so θe = 16
//!   is the MOST ACUTE workable register — in the entire program.
//!   θe = 30 closes but degenerately (the medial-triangle closure:
//!   triangle/pentagon rim faces instead of the generic hexagonal rim) —
//!   deliberately NOT a card.
//! * (B) 4.6.12: θe ∈ [16, 50] ONLY — a FINITE window; θe > 50 refuses
//!   (orbits never close; 52 and 55–85 all refused). Same most-acute
//!   edge θe = 16 despite the different gap geometry.
//!
//! Closure fingerprints (kit-pinned): the scaffold (per-tile clipped
//! pairing on the in-cell dodecagon) is rays=24 / pairs=12 / faces=13 /
//! complete at every card angle, with the partition exact to ≤3.6e-15;
//! the global arrangement closes at Σ orbit areas = |det| within 2 ulp
//! (measured ≤1.1e-15 relative). (A) emits 9 orbit faces per cell
//! (corner histogram {6:8, 24:1} at ALL THREE card angles — eight
//! hexagonal rim faces around one central 24-gon); (B) emits 12 orbit
//! faces per cell ({4:3, 6:2, 8:6, 24:1} at both card angles).
//!
//! Measured orbit inventory (kit pins every area and angle run). The
//! angle runs are TRUE interior angles (the kit's signed convention —
//! reflex angles >180° occur: the shallow-θ faces are star-shaped);
//! each run set sums to (n−2)·180°. (The derivation probe reported the
//! ≤180° side of each vertex via `cross.abs()` and under-reported the
//! reflex vertices; the table below carries the kit-measured truth.)
//!
//! | card | θe | θK | central 24-gon area (runs) | rim classes |
//! |---|---|---|---|---|
//! | ah-dod-16 | 16 | 74 | 5.787770733111705 (32°×12, 298°×12) | 6 × hex 1.025233123916576 {62,148,152}, 2 × hex 0.061504174939960 {32,208} |
//! | ah-dod-45 | 45 | 45 | 8.830127018922193 (90°×12, 240°×12) | 6 × hex 0.485843918243516 {90,120,210}, 2 × hex 0.158493649053891 {90,150} |
//! | ah-dod-72 | 72 | 18 | 10.299461051459501 (144°×12, 186°×12) | 6 × hex 0.201426484578960 {36,174,264}, 2 × hex 0.277078933778899 {96,144} |
//! | ah-dod-b-16 | 16 | 74 | 5.787770733111710 (32°×12, 298°×12) | 3 × quad 0.143372692879407 {32,148}, 2 × hex 0.553537574459623 {32,208}, 6 × oct 2.011223480790685 {62,148,152,212} |
//! | ah-dod-b-45 | 45 | 45 | 8.830127018922196 (90°×12, 240°×12) | 3 × square **exactly 1/2** {90}, 2 × hex 1.426442841485020 {90,150}, 6 × oct 1.034882023920171 {90,120,210,270} |
//!
//! The central face is TILE_0-local: its shape is identical between the
//! substrates at equal angles (measured at the card angles: same 24
//! vertices, same angle runs, areas equal to ≤3.6e-15 — 2 ulp; the
//! spec's bit-identity check held at 40°/50° where the digits happened
//! to coincide). The kit pins the congruence form (area + angle runs +
//! isometry-invariant vertex-distance census).
//!
//! Landmark registers:
//!
//! * θe = 45 on (B) emits THREE orbit faces of area exactly 1/2 — half a
//!   unit gap square (the gap-square diagonal bisection), a clean
//!   closed-form landmark of the register (kit gate (e)).
//! * The central (largest) face is bounded SOLELY by the dodecagon's own
//!   12 midpoint line-pairs — it is TILE_0-local, independent of what
//!   fills the gaps — so it is bit-identical between (A) and (B) at equal
//!   angles (spec verified at 40°/50°; the kit pins the θe = 45 pair).
//!
//! ## Symmetry (p6m — argument, not a numerical probe)
//!
//! The construction preserves the triangular-lattice translations; the
//! dodecagon centre carries 12-fold local dihedral symmetry inherited
//! from the substrate with uniform θ; every substrate mirror and rotation
//! maps edge midpoints to edge midpoints with the same θ (the ray
//! directions mirror/rotate with their normals), hence the global segment
//! set to itself — the full p6m of both substrates survives. Consistent
//! with the registered `hankin-3-12-12` / `hankin-4-6-12` declarations
//! (p6m, Hexagonal).
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition on the user's directive: the FIRST
//! θ-field cards on the two uniform regular-dodecagon substrates, a NEW
//! ray law (cross-boundary extended rays, DOD-ONLY midpoint policy) on
//! both substrates realized by the engine entry `build_cells_ray_lines`
//! (the octagon-grid machinery). The substrate tables, the greedy pairing
//! cost law and the arrangement pipeline are inherited Hankin/Kaplan
//! machinery. The two-substrate register map, the closing-window
//! taxonomy and the TILE_0-local central-face identity are this job's
//! own. Unproven: no published validation exists for these cards.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

/// Regular dodecagon, side 1, vertices at 15° + 30°k, centred at the
/// origin — bit-identical to the landed `hankin-3-12-12` TILE_0 and (as a
/// vertex set, a cyclic rotation by 11) to the landed `hankin-4-6-12`
/// TILE_0. The single template class of the DOD-ONLY policy. `pub` so
/// the kit can pin the literal bit-exactly.
pub static TILE_DOD: [Vec2; 12] = [Vec2::new(1.8660254037844386, 0.5), Vec2::new(1.3660254037844386, 1.3660254037844386), Vec2::new(0.5, 1.8660254037844386), Vec2::new(-0.5, 1.8660254037844386), Vec2::new(-1.3660254037844386, 1.3660254037844386), Vec2::new(-1.8660254037844386, 0.5), Vec2::new(-1.8660254037844386, -0.5), Vec2::new(-1.3660254037844386, -1.3660254037844386), Vec2::new(-0.5, -1.8660254037844386), Vec2::new(0.5, -1.8660254037844386), Vec2::new(1.3660254037844386, -1.3660254037844386), Vec2::new(1.8660254037844386, -0.5)];

/// Engine field angle of cards `ah-dod-16` / `ah-dod-b-16` (θK = 74°):
/// the MOST ACUTE workable register — the boundary is (15°, 16°];
/// θe = 15 refuses pairing-incomplete (the 15°/45° parallel-family
/// hazard).
pub const THETA_16: f64 = 16.0;
/// Engine field angle of cards `ah-dod-45` / `ah-dod-b-45` (θK = 45°):
/// the landed-substrate-card anchor angle; closes on both substrates.
pub const THETA_45: f64 = 45.0;
/// Engine field angle of card `ah-dod-72` (θK = 18°): the high register
/// on (A), inside the closing band [65, 85] past the genuine θe = 60 hole.
pub const THETA_72: f64 = 72.0;

/// Substrate (A) — truncated hexagonal 3.12.12 dodecagon-centre lattice,
/// the landed `hankin-3-12-12` basis (bit-identical): ⟨(3/2+√3, 1+√3/2),
/// (0, 2+√3)⟩, |det| = 6 + 7√3/2.
pub const LAT_A: [Vec2; 2] = [Vec2::new(3.232050807568877, 1.8660254037844386), Vec2::new(0.0, 3.732050807568877)];

/// Substrate (B) — great rhombitrihexagonal 4.6.12 dodecagon-centre
/// lattice, the landed `hankin-4-6-12` basis: ⟨(3+√3, 0), ((3+√3)/2,
/// (3+√3)√3/2)⟩, |det| = 9 + 6√3.
pub const LAT_B: [Vec2; 2] = [Vec2::new(4.732050807568878, 0.0), Vec2::new(2.366025403784439, 4.098076211353316)];

/// Template tiles in canonical class order: the single dodecagon class
/// (the DOD-ONLY midpoint policy — the substrate's gap tiles carry no
/// rays of their own).
pub(crate) fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_DOD]
}

/// Build the supercell cells on substrate (A) (3.12.12) from one engine
/// field angle (degrees, uniform over all dodecagon edges) via the
/// EXTENDED-ray entry: every midpoint's rays continue across the
/// substrate until they meet a ray from an adjacent dodecagon, and the
/// emitted cells are the merged faces of the global arrangement, one per
/// lattice orbit, seeded by congruence cluster. The returned
/// [`HankinReport`] is the per-class scaffold report (the classic
/// per-tile pairing on the in-cell dodecagon).
pub fn cells_for_angle_a(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines(&tiles, &[theta_e_deg], 0.0, LAT_A)
}

/// As [`cells_for_angle_a`], on substrate (B) (4.6.12).
pub fn cells_for_angle_b(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines(&tiles, &[theta_e_deg], 0.0, LAT_B)
}

fn card(
    substrate: &'static str,
    lattice: [Vec2; 2],
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, report) = if substrate == "A" {
        cells_for_angle_a(theta_e)
    } else {
        cells_for_angle_b(theta_e)
    };
    debug_assert!(
        report.complete,
        "hankin_dod_field: pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_dod_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-DOD card `ah-dod-16`: side-1 dodecagons on the truncated
/// hexagonal (3.12.12) lattice with every edge midpoint's Hankin rays
/// EXTENDED across the substrate at engine field angle θe = 16°
/// (Kaplan θK = 74°, δ = 0) — the most acute workable register in the
/// program (the boundary is (15°, 16°]).
pub fn ah_dod_16() -> LatticeTiling {
    card(
        "A",
        LAT_A,
        THETA_16,
        "ah-dod-16",
        "Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (16)",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy — the gap triangles fire nothing; global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 16°, Kaplan θK = 74°): the most acute workable register (the boundary is (15°, 16°]; θ = 15° refuses pairing-incomplete). Orbit census per cell pinned in the kit.",
    )
}

/// The AH-DOD card `ah-dod-45`: the landed-substrate anchor angle —
/// uniform θe = 45° (θK = 45°) on (A).
pub fn ah_dod_45() -> LatticeTiling {
    card(
        "A",
        LAT_A,
        THETA_45,
        "ah-dod-45",
        "Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (45)",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy; global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 45°, Kaplan θK = 45°): the angle of the landed `hankin-3-12-12` substrate card, now carrying the extended ray law. Orbit census per cell pinned in the kit.",
    )
}

/// The AH-DOD card `ah-dod-72`: the high register on (A), inside the
/// closing band [65, 85] past the genuine θe = 60 parallel-family hole.
pub fn ah_dod_72() -> LatticeTiling {
    card(
        "A",
        LAT_A,
        THETA_72,
        "ah-dod-72",
        "Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (72)",
        "Truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy; global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 72°, Kaplan θK = 18°): the high register, inside the closing band [65°, 85°] past the genuine θ = 60° parallel-family hole (the (A) closing set is [16°, 55°] ∪ [65°, 85°] over the probed angles). Orbit census per cell pinned in the kit.",
    )
}

/// The AH-DOD card `ah-dod-b-16`: the most acute register on substrate
/// (B) — uniform θe = 16° (θK = 74°) on the great rhombitrihexagonal
/// (4.6.12) lattice. The same acute edge as (A) despite the different gap
/// geometry; (B)'s closing window is the FINITE [16°, 50°].
pub fn ah_dod_b_16() -> LatticeTiling {
    card(
        "B",
        LAT_B,
        THETA_16,
        "ah-dod-b-16",
        "Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (16)",
        "Great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons, triangular lattice basis [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy — the gap squares and hexagons fire nothing; global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 16°, Kaplan θK = 74°): the most acute workable register, the same acute edge as (A); (B)'s closing window is the finite [16°, 50°] — θ > 50° refuses (orbits never close). Orbit census per cell pinned in the kit.",
    )
}

/// The AH-DOD card `ah-dod-b-45`: the landmark register on (B) — uniform
/// θe = 45° (θK = 45°) emits THREE orbit faces of area exactly 1/2 (the
/// gap-square diagonal bisection).
pub fn ah_dod_b_45() -> LatticeTiling {
    card(
        "B",
        LAT_B,
        THETA_45,
        "ah-dod-b-45",
        "Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (45)",
        "Great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons, triangular lattice basis [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy; global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 45°, Kaplan θK = 45°): the landmark register — three orbit faces of area exactly 1/2 (half a unit gap square, the diagonal bisection). Orbit census per cell pinned in the kit.",
    )
}