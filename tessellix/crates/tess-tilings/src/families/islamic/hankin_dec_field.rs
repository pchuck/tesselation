//! AH-DEC — "Girih decagon grid with extended rays": `ah-dec-20`,
//! `ah-dec-45`, `ah-dec-72` (FLAGSHIP) and `ah-dec-85` (Hankin θ-field,
//! extended rays, on the 10.6.10 girih-decagon substrate). The first
//! DECAGON θ-field cards: the registered `girih-decagon` prototile grid
//! (regular decagon + forced bowtie infill, `10.6.10`, wallpaper group
//! cmm, centered rectangular lattice) with every DECAGON edge midpoint
//! firing its two Hankin rays PLUS their colinear outward continuations
//! through the M295 extended-ray engine [`hankin::build_cells_ray_lines`]
//! — the bowtie cells stay silent (they fire no rays; the probe evidence
//! is that two-class emission pairs never close, the ah-oct convention).
//!
//! The construction is a pillar-3(b) creative composition on existing
//! machinery: the substrate table (registered `girih_decagon()`), the
//! extended-ray engine (M295) and the greedy pairing cost law are all
//! inherited; the NEW contributions are the θ-register choice on this
//! substrate, the decagon-only emission law, and the flagship θe = 72°
//! register, whose central face closes into a REGULAR DECAGON of side
//! sin 72° (the kit's exact-arithmetic gate). The checkerboard
//! (two-angle) register was probed on this substrate and genuinely
//! refuses — see "The two-angle ladder" below. Unproven: no published
//! validation exists for these cards.
//!
//! ## Substrate geometry (registered machinery — bit-reused, never copied)
//!
//! The regular girih decagon (ten unit edges, ten 144° angles) with its
//! forced concave bowtie infill, lattice span{ a₁, a₂ } = span{ (0,
//! −2(S72+S36)), (1/2+3·C36, S72+2·S36) } over K = Q(2cos 18°), where
//! C36 = cos 36°, S36 = sin 36°, S72 = sin 72°. `|det| = 2a³ − 5a/2`
//! with a = 2cos 18° = (φ/2)·√(10−2√5), which equals decagon-area +
//! bowtie-area exactly: 7.694208842938133 + 1.314327780297834 =
//! 9.008536623235967 (measured; the decagon alone is (5/2)·cot 18°,
//! side 1). Vertex figure 10.6.10: 144° + 72° + 144° = 360° at every
//! vertex. This module NEVER copies the tile table or the basis — it
//! borrows both from a local [`super::girih_decagon::girih_decagon`]
//! value inside [`cells_for_angle`] / [`card`], so bit-identity with the
//! registered substrate is structural (and the kit pins it).
//!
//! Measured edge adjacency of the decagon class (job probe): the decagon
//! shares exactly ONE edge with each of the translates +a₁, −a₁ and
//! +(a₁+a₂), and none with ±a₂ or +(a₁−a₂) — the 72° residue between
//! decagons is the bowtie's acute corner, and the bowtie occupies the
//! remaining edge contacts.
//!
//! ## The θ register and the label convention
//!
//! The engine's `theta_e_deg` is the ray angle measured from the edge
//! NORMAL (θe = 0 side-bisects; Kaplan's contact angle is θK = 90° − θe,
//! the convention every θ-field card in this register follows). The card
//! labels carry θe:
//!
//! | card | θe | θK = 90° − θe | orbit census |
//! |------|----|---------------|--------------|
//! | `ah-dec-20` | 20° | 70° | 8 orbits (family A) |
//! | `ah-dec-45` | 45° | 45° | 8 orbits (family A) |
//! | `ah-dec-72` | 72° | 18° | 9 orbits (FLAGSHIP — regular-decagon closure) |
//! | `ah-dec-85` | 85° | 5°  | 8 orbits (family C) |
//!
//! Measured orbit inventories (kit pins; angle runs in degrees, counts
//! = orbits per lattice cell):
//!
//! - **θe = 20 (family A, 8 orbits).** 4× hexagon {76°×2, 140°×3,
//!   148°×1} area 0.869454442283927; 2× hexagon {40°×3, 176°×1, 212°×2}
//!   area 0.118925221359717; 1× octagon {76°×2, 140°×4, 184°×2} area
//!   1.227686339364897; 1× 20-gon cog {2θe×10, (324°−2θe)×10} =
//!   {40°×10, 284°×10} area 4.065182072015932.
//! - **θe = 45 (family A, 8 orbits).** 4× hexagon {90°×3, 126°×2,
//!   198°×1} area 0.482583307333039; 2× hexagon {90°×3, 126°×1, 162°×2}
//!   area 0.252470400308965; 1× octagon {90°×4, 126°×2, 234°×2} area
//!   0.765960562215779; 1× 20-gon cog {90°×10, 234°×10} area
//!   5.807302031070095.
//! - **θe = 72 (FLAGSHIP, 9 orbits).** The central face is a REGULAR
//!   DECAGON: ten 144° angles, every side sin 72° = 0.9510565162951535
//!   (spread 3.3e-16 measured), area (5/2)·cot 18°·sin² 72° =
//!   6.959477277572542 (measured diff 2.7e-15). Its {10/3} girih
//!   rosette companions: 2× gnomon triangle {36°×2, 108°×1} area
//!   0.164290972537229, 4× kite {36°×3, 252°×1} area 0.203074810145566,
//!   2× hexagon {72°×1, 108°×2, 144°×3} area 0.454089080003352.
//! - **θe = 85 (family C, 8 orbits).** 2× quadrilateral {10°×2, 134°×1,
//!   206°×1} area 0.043779709375077; 4× hexagon {10°×3, 206°×2, 278°×1}
//!   area 0.062056629858616; 1× 12-gon {82°×4, 170°×6, 226°×2} area
//!   1.191217805970376; 1× 20-gon cog {154°×10, 170°×10} area
//!   7.481532879080974.
//!
//! All four registers close: the global pairing is COMPLETE at every
//! angle (every ray meets a ray), Σ orbit areas = |det| within 2 ulp
//! (measured: 1 / 2 / 1 / 0 ulp at θe = 20 / 45 / 72 / 85), and the
//! per-class scaffold report is COMPLETE with the decagon class at 20
//! rays / 10 pairs / 11 faces and an exact per-tile partition
//! (10 edges × 2 rays = 20 rays; the patch grows k = 3..=6 and an angle
//! that never closes would panic loudly, never silently bypassed).
//!
//! ## The refusal regime (survey evidence — these angles are NOT built)
//!
//! The 19-point θe sweep on this substrate (job probe batteries)
//! records: θe ∈ {5°, 10°, 15°} refuse at the CLASS-A pairing gate
//! (extended-ray pairing incomplete at the closing patch), and θe = 36°
//! refuses at the CLASS-B orbit-exhaustion gate. The four registers
//! above are the measured closers of the decagon run; the refusals are
//! survey facts, not cards.
//!
//! ## The two-angle (checkerboard) ladder — probed, all five refuse
//!
//! The octagon checkerboard register (ah-oct-50-70) motivated a
//! two-angle probe on this substrate: on the 2× supercell ⟨2a₁, a₂⟩
//! with class 0 = decagon at 0 and class 1 = decagon at +a₁ (a proper
//! 2-coloring of the decagon's measured edge adjacency along the
//! shared-edge directions +a₁/−a₁/+(a₁+a₂)), the pairs
//! cb(72,45), cb(45,72), cb(20,72), cb(72,20), cb(85,20) ALL refuse at
//! the k = 3 closing patch ("extended-ray pairing incomplete", measured
//! via catch_unwind). The extended field does not close across the two
//! interlaced angles on this substrate; no checkerboard card is built
//! (one job, one scope — the ladder result is reported, not pursued).
//!
//! ## Symmetry (cmm — argument, not a numerical probe)
//!
//! The construction preserves the centered-rectangular lattice
//! translations; the ray law — two rays at ±θe about each decagon edge
//! normal, extended to the first meeting — is natural under every
//! substrate isometry that maps the decagon class to itself (an
//! orthogonal map sends edge midpoints to edge midpoints, edge normals
//! to normals, and the ±θe pair about a normal to the ±θe pair about
//! the image normal). Every cmm element of the registered girih-decagon
//! (the two perpendicular mirror families, the interleaved glides, the
//! 2-fold centers) does exactly that — the bowtie class is
//! distinguishable from the decagon class (concave hexagon vs convex
//! decagon), so no element can mix the classes. The global segment set
//! maps to itself: the full cmm of the substrate survives, and the
//! cards declare the substrate's own group/lattice (Cmm /
//! CenteredRectangular). Consistent with the registered `girih-decagon`
//! declaration (cmm, centered lattice; the substrate's own probe
//! `wp3.py` confirms no further point-group elements).
//!
//! ## Never-clean at δ = 60 (measured)
//!
//! Like every generic-angle θ-field card, all four refuse the δ = 60
//! Fill plan with the honest odd-degree gate (measured 2026-12-05 in
//! this worktree: 1425 / 1265 / 1040 / 1478 odd vertices in the ±5
//! census region at θe = 20 / 45 / 72 / 85) — recorded in the lib.rs
//! NEVER_CLEAN_60 census and gated live in the kit.
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition using existing machinery in
//! combination (user taxonomy (b)): the girih-decagon 10.6.10 substrate
//! table and the M295 extended-ray engine are inherited; the θ-register
//! selection on this substrate, the decagon-only emission law, the
//! refusal-regime survey and the flagship θe = 72° regular-decagon
//! closure are this card's own contribution. Unproven: no published
//! validation exists for these cards.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::girih_decagon::girih_decagon;

/// Engine field angle of card `ah-dec-20` (θK = 70°).
pub const THETA_20: f64 = 20.0;
/// Engine field angle of card `ah-dec-45` (θK = 45°).
pub const THETA_45: f64 = 45.0;
/// Engine field angle of card `ah-dec-72` — the flagship register
/// (θK = 18°): the central face closes into a regular decagon of side
/// sin 72°.
pub const THETA_72: f64 = 72.0;
/// Engine field angle of card `ah-dec-85` (θK = 5°): the near-normal
/// register.
pub const THETA_85: f64 = 85.0;

/// The substrate lattice, bit-identical to the registered girih-decagon
/// basis (borrowed from the registered machinery, never copied).
pub fn substrate_lattice() -> [Vec2; 2] {
    girih_decagon().lattice
}

/// Build the supercell cells from one engine field angle (degrees,
/// uniform over all decagon edges) via the EXTENDED-ray entry on the
/// REGISTERED girih-decagon substrate: the decagon class of
/// `girih_decagon()` (cells[0], seed 0) fires; the bowtie class
/// (cells[1], seed 1) stays silent. Every decagon edge midpoint's rays
/// continue across the substrate (and across the bowtie infill, which
/// fires no rays of its own) until they meet a ray from an adjacent
/// decagon, and the emitted cells are the faces of the global
/// arrangement merged one per lattice orbit, seeded by congruence
/// cluster. The returned [`HankinReport`] is the per-class scaffold
/// report (the classic per-tile pairing on the in-cell decagon).
pub fn cells_for_angle(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let base = girih_decagon();
    let tiles: &[&[Vec2]] = &[&base.cells[0].poly.pts];
    hankin::build_cells_ray_lines(tiles, &[theta_e_deg], 0.0, base.lattice)
}

fn card(
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let base = girih_decagon();
    let (cells, report) = cells_for_angle(theta_e);
    debug_assert!(
        report.complete,
        "hankin_dec_field: pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_dec_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: base.lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-DEC card `ah-dec-20`: the girih-decagon 10.6.10 grid with
/// every decagon edge midpoint's Hankin rays extended across the
/// substrate at engine field angle θ = 20° (θK = 70°, δ = 0). Family-A
/// orbit inventory: 8 orbits per cell (four {76,140,148} hexagons, two
/// {40,176,212} hexagons, one {76,140,184} octagon, one 20-gon cog
/// {40°×10, 284°×10}); Σ orbit areas = |det| = 2a³ − 5a/2 within 1 ulp.
pub fn ah_dec_20() -> LatticeTiling {
    card(
        THETA_20,
        "ah-dec-20",
        "Extended-ray Hankin θ-field on the girih decagon grid (20)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 20°, θK = 70°). Eight orbit faces per cell (four 76/140/148-hexagons 0.869454442283927, two 40/176/212-hexagons 0.118925221359717, one 76/140/184-octagon 1.227686339364897, one 20-gon cog 4.065182072015932); Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-45`: uniform θ = 45° (θK = 45°) — the
/// self-conjugate register. Family-A orbit inventory: 8 orbits per cell
/// (four {90,126,198} hexagons, two {90,126,162} hexagons, one
/// {90,126,234} octagon, one 20-gon cog {90°×10, 234°×10}).
pub fn ah_dec_45() -> LatticeTiling {
    card(
        THETA_45,
        "ah-dec-45",
        "Extended-ray Hankin θ-field on the girih decagon grid (45)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 45°, θK = 45° — the self-conjugate register). Eight orbit faces per cell (four 90/126/198-hexagons 0.482583307333039, two 90/126/162-hexagons 0.252470400308965, one 90/126/234-octagon 0.765960562215779, one 20-gon cog 5.807302031070095); Σ orbit areas = |det| within 2 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-72` — FLAGSHIP: uniform engine field angle
/// θ = 72° (θK = 18°). The central face closes into a REGULAR DECAGON
/// (ten 144° angles, every side sin 72°, area (5/2)·cot 18°·sin² 72°),
/// ringed by its {10/3} girih rosette companions: 2× gnomon triangle
/// {36,36,108}, 4× kite {36,36,36,252}, 2× hexagon {72,108,108,144,144,144}
/// — nine orbits per lattice cell.
pub fn ah_dec_72() -> LatticeTiling {
    card(
        THETA_72,
        "ah-dec-72",
        "Extended-ray Hankin θ-field on the girih decagon grid (72)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 72°, θK = 18°). FLAGSHIP register: the central face is a regular decagon (ten 144° angles, side sin 72° = 0.9510565162951535, area (5/2)cot18°·sin²72° = 6.959477277572542) ringed by its {10/3} girih rosette companions — 2× gnomon triangle {36,36,108} 0.164290972537229, 4× kite {36,36,36,252} 0.203074810145566, 2× hexagon {72,108,108,144,144,144} 0.454089080003352; nine orbit faces per cell, Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-85`: uniform θ = 85° (θK = 5°) — the
/// near-normal register. Family-C orbit inventory: 8 orbits per cell
/// (two {10,134,206} quadrilaterals, four {10,206,278} hexagons, one
/// {82,170,226} 12-gon, one 20-gon cog {154°×10, 170°×10}).
pub fn ah_dec_85() -> LatticeTiling {
    card(
        THETA_85,
        "ah-dec-85",
        "Extended-ray Hankin θ-field on the girih decagon grid (85)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 85°, θK = 5° — the near-normal register). Eight orbit faces per cell (two 10/134/206-quadrilaterals 0.043779709375077, four 10/206/278-hexagons 0.062056629858616, one 82/170/226-12-gon 1.191217805970376, one 20-gon cog 7.481532879080974); Σ orbit areas = |det| exactly; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// No-extension baseline (NOT a registered card): the SAME substrate and
/// angle run through the classic tile-clipped ray-face entry
/// ([`hankin::build_cells_ray_faces`], M290) — rays stop at the
/// substrate boundary. The kit renders it to `ah-dec-uniform-*.svg` as
/// the distinctness baseline: the extension across the substrate is the
/// differentiator it must show.
pub fn uniform_baseline(theta_e_deg: f64) -> LatticeTiling {
    let base = girih_decagon();
    let tiles: &[&[Vec2]] = &[&base.cells[0].poly.pts];
    let (cells, _report) =
        hankin::build_cells_ray_faces(tiles, &[theta_e_deg], 0.0, base.lattice);
    LatticeTiling {
        id: "ah-dec-uniform-baseline",
        name: "Uniform Hankin θ-field girih decagon grid (no extension)",
        description: "Classic tile-clipped (no cross-boundary extension) Hankin θ-field on the same 10.6.10 girih-decagon substrate at the given engine field angle — the kit's distinctness baseline, not a registered card.",
        lattice: base.lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}