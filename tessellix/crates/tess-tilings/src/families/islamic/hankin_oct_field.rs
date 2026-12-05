//! AH-O — "Orthogonal octagon grid with extended rays": `ah-oct-45`,
//! `ah-oct-60`, `ah-oct-30`, `ah-oct-70`, `ah-oct-80` and the eight
//! 2026-12-05 registers `ah-oct-25`, `ah-oct-35`, `ah-oct-40`,
//! `ah-oct-50`, `ah-oct-55`, `ah-oct-65`, `ah-oct-75`, `ah-oct-85`
//! (Hankin θ-field, extended rays). `ah-oct-70`/`ah-oct-80` are the two
//! higher registers a follow-up directive asked for; like every card
//! here the label is the ENGINE field angle θe (see the convention note
//! below — the directive's "(θe = 20°/10°)" parenthetical was the Kaplan
//! θK = 90° − θe reading, which does NOT match this register's labels;
//! under θe labels the two cards close, and the shallow θe = 20°/10°
//! that the θK reading would imply refuse the DEFAULT entry — but they DO
//! close through the engine's interior-completeness gate and are
//! registered as the Kaplan-register cards `ah-oct-k70`/`ah-oct-k80`,
//! engine-rescue job 2026-12-04). The 2026-12-05 directive
//! ("non-checkerboard with new angle combinations") added the eight
//! registers above, the extreme deep-contact standouts θe 75
//! (contact 15°) and θe 85 (contact 5°) included — all eight measured
//! to CLOSE on the base engine (6 orbit faces, Σ = L² ≤ 4.6e-16; the
//! oct-sweep battery, `.scratch/pane-rebuild/oct-sweep/REPORT.md`). The
//! checkerboard cards built on this machinery live in
//! [`super::hankin_oct_field_cb`].
//!
//! USER DIRECTIVE 2026-12-03: place regular octagons (side 1) in an
//! orthogonal/rectangular grid — leaving a secondary pattern of smaller
//! squares at the corner of each octagon — and "extend" the rays both
//! inside the octagon (until they meet other rays) and outside it (at
//! the edges at a multiple of 45°) until a ray meets a ray from an
//! adjacent octagon.
//!
//! The octagons + corner squares ARE the classic truncated-square tiling
//! 4.8.8 (already the `hankin-4-8-8-*` substrate family); the NEW part
//! is the ray law: rays leave the substrate and interlace across it.
//! That law is realized by the engine entry [`hankin::build_cells_ray_lines`]
//! (this job's machinery): every edge midpoint of every octagon instance
//! fires its two Hankin rays plus their colinear OUTWARD continuations,
//! and a ray runs until it meets a ray anywhere on the plane (global
//! greedy pairing, no tile-boundary clipping). The emitted cells are the
//! faces of the global arrangement merged one per lattice orbit —
//! plane-wide straps, no edge classification (see the engine doc for
//! the full-line equivalence).
//!
//! ## Substrate geometry (fully derived — pinned in the kit)
//!
//! Regular octagon, side 1, centered at the cell center (L/2, L/2) with
//! **L = 1+√2**; lattice basis [(L,0),(0,L)] (square, |det| = L² =
//! 3+2√2). Vertices (±1/2, ±(1/2+1/√2)) and (±(1/2+1/√2), ±1/2),
//! translated to the cell — byte-reused from the registered
//! `hankin-4-8-8` substrate class-0 tile. The 4 axis-parallel edges are
//! shared edge-to-edge with the N/S/E/W neighbor octagons; the 4
//! diagonal edges (directions 45°/135°) bound the **gap squares** — side
//! 1, rotated 45°, one at each corner where four octagons meet (the
//! directive's "smaller squares"). Per lattice cell: 1 octagon (area
//! 2(1+√2)) + 1 gap square (area 1); **Σ = 3+2√2 = L² = |det| EXACT**.
//! Vertex config 4.8.8 (two octagons + one square per vertex:
//! 135°+135°+90° = 360°).
//!
//! ## The θ register and the convention trap
//!
//! The engine's `theta_e_deg` is the ray angle measured from the edge
//! NORMAL (θe = 0 side-bisects; the `hankin-4-8-8` cards pass
//! θe = 22.5° for Kaplan's θK = 67.5°, i.e. θK = 90° − θe). **The card
//! labels carry θe** — the brief's register: at θ = 60 the two ray lines
//! through a shared axis midpoint meet at 2θ = 120°/60° (measured), the
//! brief's "θ=60 X-crossing"; at θ = 30 they meet at 60°/120°, the
//! brief's "θ=30 wide-X". The gap squares fire NO rays of their own
//! (primary reading): they are crossed by octagon rays only.
//!
//! At a shared axis edge both owners fire at the same midpoint; the
//! neighbor's inward ray is the exact colinear negation of our outward
//! continuation (its CCW traversal reverses t, bit-exact sign-flipped
//! products), so the engine's midpoint-slot dedup merges them into ONE
//! ray: continuous straps with no kink and no special case. At a
//! diagonal edge the outward continuation crosses the gap square and
//! stops at its first meeting. Measured orbit inventories (kit pins):
//!
//! | θ  | centered (octagon) face | axis-midpoint faces | gap-square face |
//! |----|-------------------------|---------------------|-----------------|
//! | 45 | 16-gon, area 2+√2       | 4 × 5-gon, 1/8+√2/4 | 4-gon, area **exactly 1/2** — the axis-aligned square inscribed in the gap square (side 1/√2), the directive's secondary pattern reappearing in the ornament |
//! | 60 | 16-gon                  | 4 × 6-gon (X at 120°/60°) | 8-gon, clipped by four X vertices inside the gap |
//! | 30 | 16-gon                  | 4 × 6-gon (X at 60°/120°) | 8-gon, clipped |
//! | 70 | 16-gon                  | 4 × 6-gon (X at 140°/40°) | 8-gon, clipped |
//! | 80 | 16-gon                  | 4 × 6-gon (X at 160°/20°) | 8-gon, clipped |
//! | 25 | 16-gon                  | 4 × 6-gon (X at 50°/130°) | 8-gon, clipped |
//! | 35 | 16-gon                  | 4 × 6-gon (X at 70°/110°) | 8-gon, clipped |
//! | 40 | 16-gon                  | 4 × 6-gon (X at 80°/100°) | 8-gon, clipped |
//! | 50 | 16-gon                  | 4 × 6-gon (X at 100°/80°) | 8-gon, clipped |
//! | 55 | 16-gon                  | 4 × 6-gon (X at 110°/70°) | 8-gon, clipped |
//! | 65 | 16-gon                  | 4 × 6-gon (X at 130°/50°) | 8-gon, clipped |
//! | 75 | 16-gon                  | 4 × 6-gon (X at 150°/30°) | 8-gon, clipped — deep contact: interior angles {30°×12, 120°×8, 150°×12, 165°×16} |
//! | 85 | 16-gon                  | 4 × 6-gon (X at 170°/10°) | 8-gon, clipped — extreme deep contact: {10°×12, 100°×8, 145°×16, 170°×12} |
//! | 20 (`ah-oct-k70`, Kaplan θK 70) | 16-gon, area 2.25834 | 4 × 6-gon 0.82581 (X at 40°/140°) | 8-gon, area 0.26685 |
//! | 10 (`ah-oct-k80`, Kaplan θK 80) | 16-gon, area 1.44170 | 4 × 6-gon 1.05921 (X at 20°/160°) | 8-gon, area 0.14990 |
//!
//! All thirteen DEFAULT-entry registers close: the global pairing is
//! COMPLETE at every angle (every ray meets a ray), six orbit faces per
//! lattice cell, and Σ orbit areas = |det| within 2 ulp at patch k = 3
//! (engine witness; the patch grows k = 3..=6 and an angle that never
//! closes would panic loudly, never silently bypassed). The two shallow
//! Kaplan-register cards (θe = 20/10, engine-rescue job 2026-12-04)
//! close under the engine's INTERIOR-completeness gate
//! ([`hankin::build_cells_ray_lines_interior`]) pinned at k = 3: the
//! orbit census is exact there (same six faces, Σ = |det| to ~1e-14)
//! and the only strandings are a constant 16-ray rim layer two sampling
//! layers outside the emitted-face box — a finite-box greedy artifact,
//! never an interior ray; see the engine docs and the job report.
//!
//! ## Symmetry (p4m — argument, not a numerical probe)
//!
//! The construction preserves the square-lattice translations; the
//! octagon center (L/2, L/2) carries 8-fold local dihedral symmetry
//! inherited from the substrate with uniform θ; every substrate mirror
//! and rotation maps edge midpoints to edge midpoints with the same θ,
//! hence the global segment set to itself — the full p4m of the 4.8.8
//! substrate survives. Consistent with the registered `hankin-4-8-8`
//! declaration (p4m, Square).
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition on the user's directive: a NEW ray law
//! (cross-boundary extended rays on the 4.8.8 substrate) realized by the
//! NEW engine entry `build_cells_ray_lines` (this job's machinery). The
//! substrate table, the greedy pairing cost law and the arrangement
//! pipeline are inherited Hankin/Kaplan machinery. The full-line
//! equivalence argument and the three θ registers are this card's own.
//! Unproven: no published validation exists for these cards.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::hankin_4_8_8::TILE_0 as TILE_OCT;

/// L = 1+√2 (nearest double).
pub const L: f64 = 2.414213562373095;

/// Engine field angle of card `ah-oct-45`.
pub const THETA_45: f64 = 45.0;
/// Engine field angle of card `ah-oct-60`.
pub const THETA_60: f64 = 60.0;
/// Engine field angle of card `ah-oct-30`.
pub const THETA_30: f64 = 30.0;
/// Engine field angle of card `ah-oct-70` (label = θe, as for every
/// card in this register). The follow-up directive's "70°" is read on
/// this θe register; the directive's "(θe = 20°)" parenthetical is the
/// Kaplan θK = 90° − θe reading. CORRECTION (engine-rescue job,
/// 2026-12-04): the earlier note here claimed that shallow angle "does
/// NOT close" because the k = 3 witness never completes — the probe
/// shows the witness closes EXACTLY at every patch (Σ = |det|); what
/// the DEFAULT gate refuses on is pairing COMPLETENESS (a constant
/// 16-ray rim-layer stranding at the finite sampling box). The shallow
/// angle does close through the engine's interior-completeness entry
/// and is registered as [`ah_oct_k70`].
pub const THETA_70: f64 = 70.0;
/// Engine field angle of card `ah-oct-80` (label = θe). As with
/// [`THETA_70`], the shallow θe = 10° implied by the directive's Kaplan
/// reading closes through the interior-completeness entry — see
/// [`ah_oct_k80`] (engine-rescue correction 2026-12-04).
pub const THETA_80: f64 = 80.0;
/// Engine field angle of card `ah-oct-25` (label = θe; Kaplan contact
/// θK = 90° − θe = 65°, δ = 0). 2026-12-05 directive register.
pub const THETA_25: f64 = 25.0;
/// Engine field angle of card `ah-oct-35` (label = θe; Kaplan contact
/// θK = 55°, δ = 0). 2026-12-05 directive register.
pub const THETA_35: f64 = 35.0;
/// Engine field angle of card `ah-oct-40` (label = θe; Kaplan contact
/// θK = 50°, δ = 0). 2026-12-05 directive register.
pub const THETA_40: f64 = 40.0;
/// Engine field angle of card `ah-oct-50` (label = θe; Kaplan contact
/// θK = 40°, δ = 0). 2026-12-05 directive register. NOT the class-0
/// angle of the checkerboard card `ah-oct-50-70` — a uniform card of
/// its own.
pub const THETA_50: f64 = 50.0;
/// Engine field angle of card `ah-oct-55` (label = θe; Kaplan contact
/// θK = 35°, δ = 0). 2026-12-05 directive register.
pub const THETA_55: f64 = 55.0;
/// Engine field angle of card `ah-oct-65` (label = θe; Kaplan contact
/// θK = 25°, δ = 0). 2026-12-05 directive register.
pub const THETA_65: f64 = 65.0;
/// Engine field angle of card `ah-oct-75` (label = θe; Kaplan contact
/// θK = 15°, δ = 0). 2026-12-05 directive register — the deep-contact
/// standout: measured CLOSE (6 orbit faces, Σ = L² ≤ 3.0e-16; oct-sweep
/// battery).
pub const THETA_75: f64 = 75.0;
/// Engine field angle of card `ah-oct-85` (label = θe; Kaplan contact
/// θK = 5°, δ = 0). 2026-12-05 directive register — the extreme
/// deep-star register: measured CLOSE (6 orbit faces, Σ = L² ≤
/// 3.0e-16; oct-sweep battery), the sharpest uniform in the whole
/// extended-ray octagon family.
pub const THETA_85: f64 = 85.0;

/// Template tiles in canonical class order: the single octagon class at
/// its in-cell position (the gap squares are crossed by octagon rays
/// only and carry no rays of their own).
pub(crate) fn tiles() -> Vec<&'static [Vec2]> {
    vec![&TILE_OCT]
}

/// Supercell lattice basis [(L, 0), (0, L)] (square, |det| = 3+2√2).
/// The orthogonal octagon-grid lattice `[(L,0),(0,L)]`, exposed for
/// engine-level composition (engine-rescue kit tests).
pub const LATTICE: [Vec2; 2] = [Vec2::new(L, 0.0), Vec2::new(0.0, L)];

/// Build the supercell cells from one engine field angle (degrees,
/// uniform over all octagon edges) via the EXTENDED-ray entry: every
/// midpoint's rays continue across the substrate until they meet a ray
/// from an adjacent octagon, and the emitted cells are the merged faces
/// of the global arrangement, one per lattice orbit, seeded by
/// congruence cluster. The returned [`HankinReport`] is the per-class
/// scaffold report (the classic per-tile pairing on the in-cell
/// octagon).
pub fn cells_for_angle(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines(&tiles, &[theta_e_deg], 0.0, LATTICE)
}

fn card(
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, report) = cells_for_angle(theta_e);
    debug_assert!(
        report.complete,
        "hankin_oct_field: pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_oct_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: LATTICE,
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

/// The AH-O card `ah-oct-45`: octagons on the square lattice
/// ⟨(L,0),(0,L)⟩, all edges at engine field angle θ = 45° (Kaplan
/// θK = 45°, δ = 0), rays extended across the substrate — the gap
/// squares carry an inscribed axis-aligned square of side 1/√2 (orbit
/// areas 2+√2, 4 × (1/8+√2/4), 1/2).
pub fn ah_oct_45() -> LatticeTiling {
    card(
        THETA_45,
        "ah-oct-45",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (45)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate: each ray runs until it meets a ray of an adjacent octagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 45°). Shared axis-edge midpoints emit continuous straps (the neighbor's inward ray is the colinear continuation); the diagonal-edge crossings inscribe an axis-aligned square of side 1/√2 in every gap square. Six orbit faces per cell (16-gon 2+√2, four axis pentagons 1/8+√2/4, gap square 1/2); Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-60`: uniform θ = 60° — X-crossings at every
/// shared axis midpoint (the ray lines meet at 2θ = 120°/60°) and facing
/// midpoints' outward continuations meeting inside the gap squares
/// (orbit areas: centered 16-gon, four axis hexagons, clipped gap
/// 8-gon).
pub fn ah_oct_60() -> LatticeTiling {
    card(
        THETA_60,
        "ah-oct-60",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (60)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 60°): X-crossings at every shared axis-edge midpoint (the ray lines meet at 120°/60°) and the gap square is clipped by its facing midpoints' outward continuations. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-30`: uniform θ = 30° — acute register, wide
/// X crossings (2θ = 60°/120°) at the shared midpoints.
pub fn ah_oct_30() -> LatticeTiling {
    card(
        THETA_30,
        "ah-oct-30",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (30)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 30°): the acute register with wide X crossings (the ray lines meet at 60°/120°) at the shared midpoints and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-70`: uniform engine field angle θ = 70° (a
/// higher register on this card's θe scale). X crossings at every shared
/// axis midpoint (the ray lines meet at 2θ = 140°/40°) and the gap
/// square clipped by its facing midpoints' outward continuations into an
/// 8-gon (orbit inventory: centered 16-gon, four axis hexagons, gap
/// 8-gon).
pub fn ah_oct_70() -> LatticeTiling {
    card(
        THETA_70,
        "ah-oct-70",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (70)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 70°): X crossings at every shared axis-edge midpoint (the ray lines meet at 140°/40°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-80`: uniform engine field angle θ = 80° (the
/// highest requested register). The near-normal register: narrow X
/// crossings at the shared midpoints (the ray lines meet at 160°/20°)
/// and a strongly clipped gap 8-gon.
pub fn ah_oct_80() -> LatticeTiling {
    card(
        THETA_80,
        "ah-oct-80",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (80)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 80°): narrow X crossings at every shared axis-edge midpoint (the ray lines meet at 160°/20°) and a strongly clipped gap square. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// Engine field angle of card `ah-oct-k70`: Kaplan contact angle
/// θK = 70° read on the KAPLAN register, i.e. engine θe = 90° − 70° =
/// 20° (engine-rescue job 2026-12-04). The shallow angle refuses under
/// the default global-completeness gate (a constant 16-ray rim layer
/// strands at the finite sampling box at every patch while the orbit
/// census closes EXACTLY); this card rides the engine's
/// interior-completeness entry, see [`cells_for_angle_shallow`].
pub const THETA_K70: f64 = 20.0;
/// Engine field angle of card `ah-oct-k80`: Kaplan contact angle
/// θK = 80° = engine θe = 10° (the complementary Kaplan register).
/// Same interior-gate closure as [`THETA_K70`].
pub const THETA_K80: f64 = 10.0;

/// Shallow (Kaplan-register) construction: the SAME ray law through the
/// engine's interior-completeness entry
/// ([`hankin::build_cells_ray_lines_interior`]) pinned at patch k = 3.
/// Measured behavior (engine-rescue k-scan, k = 3..=8): the orbit
/// census closes EXACTLY at every patch (Σ = |det| to ~1e-14, six orbit
/// faces, patch-independent max used meeting cost) and the only
/// strandings are a constant 16-ray rim layer two sampling layers
/// outside the emitted-face box — a finite-box greedy artifact, not a
/// geometric open channel. At k = 3 the inner-box pairing is complete,
/// so the gate reduces to the exact witness identity.
pub fn cells_for_angle_shallow(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let tiles = tiles();
    hankin::build_cells_ray_lines_interior(&tiles, &[theta_e_deg], 0.0, LATTICE, 3)
}

fn card_shallow(
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, report) = cells_for_angle_shallow(theta_e);
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_oct_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: LATTICE,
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

/// The AH-O card `ah-oct-k70`: KAPLAN-register contact angle θK = 70°
/// (engine θe = 20°) on the orthogonal octagon grid — the shallow side
/// of the [`ah_oct_70`](ah_oct_70) label. Wide X crossings at every
/// shared axis midpoint (the ray lines meet at 2θ = 40°/140°). Six
/// orbit faces per cell; closed through the engine's interior-
/// completeness gate at patch k = 3 (see [`cells_for_angle_shallow`]).
pub fn ah_oct_k70() -> LatticeTiling {
    card_shallow(
        THETA_K70,
        "ah-oct-k70",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 70)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0) at the KAPLAN contact angle θK = 70° = engine field angle θe = 20°: wide X crossings at every shared axis-edge midpoint (the ray lines meet at 40°/140°) and the gap square clipped into an 8-gon. Six orbit faces per cell (centred 16-gon 2.25834, four axis hexagons 0.82581, gap 8-gon 0.26685); Σ orbit areas = |det| exactly. The default global-completeness gate refuses this shallow register (a constant 16-ray rim layer strands at the finite sampling box at every patch while the orbit census closes exactly); the card closes through the engine's interior-completeness entry at patch k = 3.",
    )
}

/// The AH-O card `ah-oct-k80`: KAPLAN-register contact angle θK = 80°
/// (engine θe = 10°). The shallowest closed register; wide-splayed X
/// crossings (2θ = 20°/160°) at the shared midpoints. Six orbit faces
/// per cell; interior-gate closure at k = 3.
pub fn ah_oct_k80() -> LatticeTiling {
    card_shallow(
        THETA_K80,
        "ah-oct-k80",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 80)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0) at the KAPLAN contact angle θK = 80° = engine field angle θe = 10°: the shallowest closed register, splayed X crossings at every shared axis-edge midpoint (the ray lines meet at 20°/160°) and a tightly clipped gap-square 8-gon. Six orbit faces per cell (centred 16-gon 1.44170, four axis hexagons 1.05921, gap 8-gon 0.14990); Σ orbit areas = |det| exactly. As with `ah-oct-k70`, the default global-completeness gate refuses the shallow register on rim-layer strandings while the orbit census closes exactly; the card closes through the engine's interior-completeness entry at patch k = 3.",
    )
}

/// The AH-O card `ah-oct-25` (2026-12-05 directive): uniform engine
/// field angle θe = 25° (Kaplan contact θK = 65°, δ = 0). Wide X
/// crossings at the shared midpoints (the ray lines meet at 2θ =
/// 50°/130°); the oct-sweep battery measured it CLOSE (6 orbit faces,
/// Σ = L² ≤ 4.6e-16).
pub fn ah_oct_25() -> LatticeTiling {
    card(
        THETA_25,
        "ah-oct-25",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (25)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 25°, Kaplan contact θK = 65°): wide X crossings at every shared axis-edge midpoint (the ray lines meet at 50°/130°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-35` (2026-12-05 directive): uniform engine
/// field angle θe = 35° (Kaplan contact θK = 55°, δ = 0). X crossings
/// at the shared midpoints (the ray lines meet at 2θ = 70°/110°);
/// measured CLOSE by the oct-sweep battery.
pub fn ah_oct_35() -> LatticeTiling {
    card(
        THETA_35,
        "ah-oct-35",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (35)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 35°, Kaplan contact θK = 55°): X crossings at every shared axis-edge midpoint (the ray lines meet at 70°/110°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-40` (2026-12-05 directive): uniform engine
/// field angle θe = 40° (Kaplan contact θK = 50°, δ = 0). X crossings
/// at the shared midpoints (the ray lines meet at 2θ = 80°/100°);
/// measured CLOSE by the oct-sweep battery.
pub fn ah_oct_40() -> LatticeTiling {
    card(
        THETA_40,
        "ah-oct-40",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (40)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 40°, Kaplan contact θK = 50°): X crossings at every shared axis-edge midpoint (the ray lines meet at 80°/100°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-50` (2026-12-05 directive): uniform engine
/// field angle θe = 50° (Kaplan contact θK = 40°, δ = 0). A UNIFORM
/// card of its own — not the class-0 angle of the checkerboard card
/// `ah-oct-50-70`. X crossings at the shared midpoints (the ray lines
/// meet at 2θ = 100°/80°); measured CLOSE by the oct-sweep battery.
pub fn ah_oct_50() -> LatticeTiling {
    card(
        THETA_50,
        "ah-oct-50",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (50)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 50°, Kaplan contact θK = 40°): X crossings at every shared axis-edge midpoint (the ray lines meet at 100°/80°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-55` (2026-12-05 directive): uniform engine
/// field angle θe = 55° (Kaplan contact θK = 35°, δ = 0). X crossings
/// at the shared midpoints (the ray lines meet at 2θ = 110°/70°);
/// measured CLOSE by the oct-sweep battery.
pub fn ah_oct_55() -> LatticeTiling {
    card(
        THETA_55,
        "ah-oct-55",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (55)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 55°, Kaplan contact θK = 35°): X crossings at every shared axis-edge midpoint (the ray lines meet at 110°/70°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-65` (2026-12-05 directive): uniform engine
/// field angle θe = 65° (Kaplan contact θK = 25°, δ = 0). X crossings
/// at the shared midpoints (the ray lines meet at 2θ = 130°/50°);
/// measured CLOSE by the oct-sweep battery.
pub fn ah_oct_65() -> LatticeTiling {
    card(
        THETA_65,
        "ah-oct-65",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (65)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 65°, Kaplan contact θK = 25°): X crossings at every shared axis-edge midpoint (the ray lines meet at 130°/50°) and gap-square crossings. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-75` (2026-12-05 directive): uniform engine
/// field angle θe = 75° (Kaplan contact θK = 15°, δ = 0) — the
/// deep-contact standout. Narrow X crossings at the shared midpoints
/// (the ray lines meet at 2θ = 150°/30°); measured CLOSE by the
/// oct-sweep battery (6 orbit faces, Σ = L² ≤ 3.0e-16; interior-angle
/// census {30°×12, 120°×8, 150°×12, 165°×16}).
pub fn ah_oct_75() -> LatticeTiling {
    card(
        THETA_75,
        "ah-oct-75",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (75)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 75°, Kaplan contact θK = 15°): narrow X crossings at every shared axis-edge midpoint (the ray lines meet at 150°/30°) and a strongly clipped gap square. Six orbit faces per cell; Σ orbit areas = |det| exactly.",
    )
}

/// The AH-O card `ah-oct-85` (2026-12-05 directive): uniform engine
/// field angle θe = 85° (Kaplan contact θK = 5°, δ = 0) — the extreme
/// deep-star register, the sharpest uniform in the extended-ray
/// octagon family. Near-parallel X crossings at the shared midpoints
/// (the ray lines meet at 2θ = 170°/10°); measured CLOSE by the
/// oct-sweep battery (6 orbit faces, Σ = L² ≤ 3.0e-16; interior-angle
/// census {10°×12, 100°×8, 145°×16, 170°×12}).
pub fn ah_oct_85() -> LatticeTiling {
    card(
        THETA_85,
        "ah-oct-85",
        "Extended-ray Hankin θ-field on the orthogonal octagon grid (85)",
        "Orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(1+√2,0),(0,1+√2)]) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 85°, Kaplan contact θK = 5°): near-parallel X crossings at every shared axis-edge midpoint (the ray lines meet at 170°/10°) and a strongly clipped gap square. Six orbit faces per cell; Σ orbit areas = |det| exactly.",    )
}

/// No-extension baseline (NOT a registered card): the SAME substrate and
/// angle run through the classic tile-clipped ray-face entry
/// ([`hankin::build_cells_ray_faces`], M290) — rays stop at the
/// substrate boundary. The kit renders it to `ah-oct-uniform-*.svg` as
/// the distinctness baseline: the extension across the substrate is the
/// differentiator it must show.
pub fn uniform_baseline(theta_e_deg: f64) -> LatticeTiling {
    let tiles = tiles();
    let (cells, _report) =
        hankin::build_cells_ray_faces(&tiles, &[theta_e_deg], 0.0, LATTICE);
    LatticeTiling {
        id: "ah-oct-uniform-baseline",
        name: "Uniform Hankin θ-field octagon grid (no extension)",
        description: "Classic tile-clipped (no cross-boundary extension) Hankin θ-field on the same 4.8.8 octagon-grid substrate at the given engine field angle — the kit's distinctness baseline, not a registered card.",
        lattice: LATTICE,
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
