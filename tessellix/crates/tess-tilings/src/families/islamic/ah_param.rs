//! Parametric θ-field cards: the θ-field register families consolidated
//! (user directives 2026-12-06 + 2026-12-15) into single cards whose
//! contact angles are editable parameters instead of baked-in register
//! constants.
//!
//! # Wave 1 (2026-12-06 directive): 22 registered cards → 5 parametric
//!
//! Consolidation map (every removed register's exact geometry stays
//! reachable at the merged card's grid angles — the builders call the
//! SAME measured engine entries with the same angles, so renders at a
//! register's angles are byte-identical to the removed register's):
//!
//! | merged card (retained id)  | angles (params)                          | former registers |
//! |----------------------------|------------------------------------------|------------------|
//! | `ah-oct-25`                | θe `theta` 25..85 step 5 (default 25)    | `ah-oct-25..85` (13) |
//! | `ah-oct-k70`               | θK `theta_k` 70..80 step 10 (default 70) | `ah-oct-k70/k80` |
//! | `ah-oct-col-50-70`         | θe `theta_a`/`theta_b` 0..90 (50°/70°)   | `ah-oct-col-50-70/45-65` |
//! | `ah-hsq-60-60`             | θK `theta_k_hex`/`theta_k_sq` (60°/60°)  | `ah-hsq-60-60/60-90` |
//! | `ah-check-45-60`           | θK `theta_k_island`/`theta_k_ring` (45°/60°) | `ah-check-30-60/45-60/20-80` |
//!
//! # Wave 2 (2026-12-15 directive): 13 registered cards merged into 8
//! parametric cards + 2 fixed cards parameterized (ids unchanged)
//!
//! | card (id kept)              | angles (params)                          | former registers / action |
//! |----------------------------|------------------------------------------|---------------------------|
//! | `ah-col-35-60`              | θK pair `theta_k_a`/`theta_k_b` 0..90 step 5 (35°/60°) | merges `ah-col-20-80` |
//! | `ah-3col-45-60-67p5`        | θK triple `theta_k_a/b/c` 0..90 step 7.5 (45°/60°/67.5°) | merges `ah-3col-30-45-60` |
//! | `ah-col-45-60`              | θK pair 0..90 step 5 (45°/60°)           | merges `ah-col-30-60` |
//! | `ah-dod-45`                 | θe `theta` 16..85 step 1 (45°)           | merges `ah-dod-16`, `ah-dod-72` |
//! | `ah-dod-b-45`               | θe 16..50 step 1 (45°)                   | merges `ah-dod-b-16` |
//! | `ah-dec-72`                 | θe 20..85 step 1 (72°)                   | merges `ah-dec-20`, `ah-dec-45`, `ah-dec-85` |
//! | `ah-dec-20-72`              | θe pair `theta_a`/`theta_b` 20..85 step 1 (20°/72°) | merges `ah-dec-45-72`, `ah-dec-85-20` |
//! | `ah-dec-k75`                | θK `theta_k` 75..85 step 2.5 (75°)       | merges `ah-dec-k80`, `ah-dec-k85` |
//! | `ah-oct-50-70`              | θe pair `theta_a`/`theta_b` 0..90 step 5 (50°/70°) | converted (id unchanged) |
//! | `ah-dod-5`                  | θe `theta` 0.5..90 step 0.5 (5°)         | converted (id unchanged) |
//!
//! 2026-12-16 user directive (the visual evaluator explored both
//! octagon-grid cards, then re-checked): the two cards' DECLARED angle
//! ranges are narrowed to the same measured 1° closing-corridor envelope —
//! `COL_PARAMS` and `OCT_CB_PARAMS` both 48..57 × 68..72 at 1° (the
//! tables above record the consolidation-time declarations; the
//! narrowing lives in the const docs below). The measured rectangle is
//! 44/50 closers on BOTH cards; its 6 interior refusers ((54..57, 72) and
//! (56..57, 71)) take the named honest refusal, and corridor pairs beyond
//! the bounds are unreachable by design. The wave-1 promise that the
//! removed `ah-oct-col-45-65` stays reachable at θa = 45, θb = 65 through
//! the merged card is RETIRED with the narrowing (its geometry remains in
//! git history and at the engine level).
//!
//! The wave-2 builders call the same measured engine entries as the
//! removed registers — `hankin_hex_field_ah6::cells_for_angles` (group
//! `ah-col-35-60`, whose shared ray-only path reproduces the removed
//! `ah-col-20-80` bit-identically at θK 20°/80°),
//! `hankin_hex_field::field_cells` (the 6³ tricolor/column fields),
//! `hankin_dod_field::cells_for_angle_a/b`, `hankin_dec_field::
//! cells_for_angle/cells_for_angle_shallow/cells_cb`,
//! `hankin_oct_field_cb::cells`, and `hankin_dod_rescue::
//! cells_uniform_interior` (the interior-gated uniform entry exposed
//! additively for the `ah-dod-5` conversion). Each absorbed register's
//! identity against the original constructor is pinned by an in-crate
//! test (`*_identity_absorbed_registers`).
//!
//! [`LatticeTiling`] bakes its cells at construction and only `make_map`
//! reads params, so an angle-editable card needs a custom [`Tiling`] impl.
//! [`AhParamCard`] is that shared wrapper: it reads + clamps its angle
//! specs, builds cells through a per-family `fn(&[f64]) -> Option<Vec<Cell>>`
//! builder (the measured register constructions), caches by angle bit pat-
//! tern — valid cells AND refusal sentinels, so the GUI does not re-panic
//! per frame on an refused angle — and delegates the emit to a temporary
//! [`LatticeTiling`], reusing its battle-tested index-range culling with
//! no duplicated math.
//!
//! # Refusal is honest, never silent, never a panic
//!
//! The hankin engines refuse an angle that does not close by panicking
//! (orbit-census / pairing-completeness gates, see [`super::hankin`]).
//! The wrapper serializes every build under one static mutex with the
//! panic hook silenced around `catch_unwind` (the precedent in the hankin
//! and Kaplan kit helpers) and restores the hook; a caught panic or a
//! failed validation check becomes `None` — an honest empty
//! [`TilingResult`] carrying [`REFUSAL_MESSAGE`] and the transformed lat-
//! tice. Angles are clamped to their spec range and non-finite inputs fall
//! back to the spec default, so user-supplied values never reach the en-
//! gine degenerate.
//!
//! # Defaults
//!
//! At each card's default angles the wrapper emits exactly the retained
//! register's cells through exactly the retained register's culling path,
//! so default renders are byte-identical to the landed register cards.

use std::panic::{self, AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use tess_core::geometry::Vec2;
use tess_core::params::{ParamId, ParamKind, ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::tiling::{Query, TilingResult};
use tess_core::view::ColorMode;
use tess_core::{Tiling, TilingCategory};

use crate::hankin::HankinReport;
use crate::lattice::{Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS, similarity_map};

use super::{hankin_hex_field_ah7 as ah7, hankin_hex_field_ah8 as ah8, hankin_oct_field as oct};
use super::hankin_dec_field as dec_field;
use super::hankin_dod_field as dod_field;
use super::hankin_dod_rescue as dod_rescue;
use super::hankin_hex_field as hex_field;
use super::hankin_hex_field_ah6 as ah6;
use super::hankin_oct_field_cb as oct_cb;
use super::hankin_oct_field_col as col;

// ---------------------------------------------------------------- angles

/// Uniform engine field angle θe (degrees) of the octagon-grid card.
pub const THETA_ID: ParamId = ParamId::new("theta");
/// Kaplan contact angle θK (degrees) of the Kaplan-register card
/// (engine θe = 90° − θK).
pub const THETA_K_ID: ParamId = ParamId::new("theta_k");
/// Column class-0 engine field angle θe_a (degrees).
pub const THETA_A_ID: ParamId = ParamId::new("theta_a");
/// Column class-1 engine field angle θe_b (degrees).
pub const THETA_B_ID: ParamId = ParamId::new("theta_b");
/// Hexagon-class Kaplan contact angle (degrees) of the orthogonal-
/// hexagon card.
pub const THETA_K_HEX_ID: ParamId = ParamId::new("theta_k_hex");
/// Square-class Kaplan contact angle (degrees) of the orthogonal-
/// hexagon card.
pub const THETA_K_SQ_ID: ParamId = ParamId::new("theta_k_sq");
/// Island-class Kaplan contact angle (degrees) of the checkerboard card.
pub const THETA_K_ISLAND_ID: ParamId = ParamId::new("theta_k_island");
/// Ring-class Kaplan contact angle (degrees) of the checkerboard card.
pub const THETA_K_RING_ID: ParamId = ParamId::new("theta_k_ring");
/// Class-0 Kaplan contact angle (degrees) of the consolidated column
/// pair / tricolor triple cards (wave 2).
pub const THETA_K_A_ID: ParamId = ParamId::new("theta_k_a");
/// Class-1 Kaplan contact angle (degrees) of the consolidated column
/// pair / tricolor triple cards (wave 2).
pub const THETA_K_B_ID: ParamId = ParamId::new("theta_k_b");
/// Class-2 Kaplan contact angle (degrees) of the consolidated tricolor
/// triple card (wave 2).
pub const THETA_K_C_ID: ParamId = ParamId::new("theta_k_c");

/// Parameters of the octagon-grid uniform card: similarity pair, then the
/// uniform engine field angle. The tested grid 25..85 (5° steps) is the
/// oct-sweep battery's measured ladder — every grid angle closes on the
/// base engine, and the consolidation's probe (2026-12-07) measured the
/// off-grid values inside the range closing too.
pub const OCT_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_ID, "θ (engine field angle, deg)", 25.0, 85.0, 5.0, 25.0),
];

/// Parameters of the Kaplan-register card: similarity pair, then the
/// Kaplan contact angle. The measured interior-gate registers are θK =
/// 70/80 (engine θe = 20/10), and the consolidation's probe (2026-12-07)
/// measured the in-between values (72.5/75/77.5) closing through that
/// gate as well.
pub const OCT_K_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_ID, "θK (Kaplan contact angle, deg)", 70.0, 80.0, 10.0, 70.0),
];

/// Parameters of the octagon-columns card: similarity pair, then the two
/// per-class engine field angles. NARROWED 2026-12-16 (user directive —
/// the visual evaluator explored the card): the declared bounds ARE the
/// measured 1° closing corridor [48°, 57°] × [68°, 72°]; out-of-corridor
/// requests clamp to the bounds in `angles()`, and interior pairs the
/// engine's closure gate rejects still answer with the named honest
/// message. Historical measurement record below. Measured 2026-12-07 the
/// coarse sweep over the then-declared square closes at (50, 70),
/// (45, 65), (55, 70) and (30, 80) and refuses at (0, 0), (15, 45),
/// (20, 80), (50, 65), (60, 60), (70, 70), (90, 0) and (90, 90).
///
/// The closure CORRIDOR is measured (2026-12-14, 2°-phase sweep θa odd
/// 25..59 × θb even 60..84 — 234 pairs; the raw engine sweep and the
/// card-level re-walk, fresh cache per pair, agree pair-for-pair):
/// **39 closers / 195 refusals** in two lobes — a HIGH band θb 80–84
/// closing at θa 25–31 (all odd) plus θa 33 and θa 45 at θb 82/84 only
/// (16 pairs) — and a MAIN corridor θa 45–59 (odd) × θb 62–76 (even),
/// densest 47–59 × 68–72, with a 74–76 arm out to θa 49 and θa 45
/// reaching only 62–66 (23 pairs). Isolated refusals sit INSIDE both
/// lobes — the whole θa 35–43 band refuses for every θb, (33, 80)
/// refuses, θa 45 refuses 60 and 68–80 — and the main corridor's upper
/// edge tightens as θa grows (θb max 76/74/72/70/68 at θa 47/49/51–53/
/// 55–57/59), so no sub-rectangle of the window closes wholesale. At
/// measurement time the declared bounds stayed 0..90 (the [`HEX_PARAMS`]
/// precedent); the 2026-12-16 narrowing makes the declared range the
/// corridor core, and the 1°-resolution card-layer walk (2026-12-16,
/// fresh cache per pair) is enumerated in docs/tilings/ah-oct-col-50-70.md.
/// Grid parity: the sweep walked θa ODD × θb EVEN on the 2° grid; the
/// complementary parity is unmeasured here — the known even-θa closer
/// (30, 80), the default (50, 70) and the odd-θb closer (45, 65) sit
/// outside this window. The wave-1 reachability of (45, 65) through the
/// card is RETIRED with the narrowing (geometry stays in git history and
/// at the engine level).
pub const COL_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_A_ID, "θa (engine field angle, deg)", 48.0, 57.0, 1.0, 50.0),
    ParamSpec::float(THETA_B_ID, "θb (engine field angle, deg)", 68.0, 72.0, 1.0, 70.0),
];

/// Parameters of the orthogonal-hexagons card: similarity pair, then the
/// hexagon/square Kaplan contact angles. Measured closing pairs: (60, 60)
/// and (60, 90). The refusal boundary is measured (2026-12-07, the full
/// 5° grid): every pair with `theta_k_hex` ≤ 70° closes and every pair
/// with `theta_k_hex` ≥ 75° refuses — the square angle does not bind.
pub const HEX_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_HEX_ID, "hexagon θK (deg)", 0.0, 90.0, 5.0, 60.0),
    ParamSpec::float(THETA_K_SQ_ID, "square θK (deg)", 0.0, 90.0, 5.0, 60.0),
];

/// Parameters of the tricolor two-tone checkerboard card: similarity
/// pair, then the island/ring Kaplan contact angles. Measured closing
/// pairs: (30, 60), (45, 60), (20, 80). The consolidation's probe
/// (2026-12-07) walked the full 5° grid (361 pairs, corners included):
/// every pair closes, so this card never reaches the refusal path.
pub const CHECK_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_ISLAND_ID, "island θK (deg)", 0.0, 90.0, 5.0, 45.0),
    ParamSpec::float(THETA_K_RING_ID, "ring θK (deg)", 0.0, 90.0, 5.0, 60.0),
];

/// Parameters of the consolidated mid-column pair (`ah-col-35-60`,
/// absorbing `ah-col-20-80`): similarity pair, then the two per-class
/// Kaplan contact angles over the ah6 supercell path (engine θe = 90° −
/// θK per class). Declared bounds 0..90 at the 5° grid (the
/// [`CHECK_PARAMS`] precedent); the registered pair (35, 60) and the
/// absorbed pair (20, 80) are both grid values. Measured 2026-12-15
/// (sweep battery, 5° grid, the carrier's own complete && partition
/// gate): the full declared square closes — 361/361 θK pairs.
pub const COLK_PAIR_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_A_ID, "class-0 θK (deg)", 0.0, 90.0, 5.0, 35.0),
    ParamSpec::float(THETA_K_B_ID, "class-1 θK (deg)", 0.0, 90.0, 5.0, 60.0),
];

/// Parameters of the consolidated tricolor triple (`ah-3col-45-60-67p5`,
/// absorbing `ah-3col-30-45-60`): similarity pair, then the three
/// per-class Kaplan contact angles over the tricoloring supercell
/// (engine θe = 90° − θK per class). Declared bounds 0..90 at the 7.5°
/// grid (the registered triple 45/60/67.5 and the absorbed triple
/// 30/45/60 are both grid values). Measured 2026-12-15 (sweep battery,
/// 7.5° grid): the full declared cube closes — 2197/2197 θK triples.
pub const COLK_TRIPLE_PARAMS: [ParamSpec; 5] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_A_ID, "class-0 θK (deg)", 0.0, 90.0, 7.5, 45.0),
    ParamSpec::float(THETA_K_B_ID, "class-1 θK (deg)", 0.0, 90.0, 7.5, 60.0),
    ParamSpec::float(THETA_K_C_ID, "class-2 θK (deg)", 0.0, 90.0, 7.5, 67.5),
];

/// Parameters of the consolidated duotone-columns field (`ah-col-45-60`,
/// absorbing `ah-col-30-60`): similarity pair, then the two per-class
/// Kaplan contact angles over the column-coloring supercell (engine
/// θe = 90° − θK per class). Declared bounds 0..90 at the 5° grid; the
/// registered pair (45, 60) and the absorbed pair (30, 60) are both grid
/// values. Measured 2026-12-15 (sweep battery, 5° grid): the full
/// declared square closes — 361/361 θK pairs.
pub const COL_FIELD_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_A_ID, "class-0 θK (deg)", 0.0, 90.0, 5.0, 45.0),
    ParamSpec::float(THETA_K_B_ID, "class-1 θK (deg)", 0.0, 90.0, 5.0, 60.0),
];

/// Parameters of the consolidated dodecagon-grid card (`ah-dod-45`,
/// absorbing `ah-dod-16`/`ah-dod-72`): similarity pair, then the uniform
/// engine field angle on the 3.12.12 substrate. Declared 16..85 at 1° —
/// the registered 45 and the absorbed 16/72 are all grid values.
/// Measured 2026-12-15 (sweep battery, 1° ladder, the carrier's own
/// complete && partition gate): 69 of 70 points close — the closing set
/// is [16, 59] ∪ [61, 85]; the genuine parallel-family hole is the
/// single refusal θ = 60.0° (59°/61° close on both flanks).
pub const DOD_A_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_ID, "θ (engine field angle, deg)", 16.0, 85.0, 1.0, 45.0),
];

/// Parameters of the consolidated great-rhombitrihexagonal dodecagon
/// card (`ah-dod-b-45`, absorbing `ah-dod-b-16`): similarity pair, then
/// the uniform engine field angle on the 4.6.12 substrate. Declared
/// 16..50 at 1° — (B)'s FINITE closing window (the registered
/// 45 and the absorbed 16 are grid values); θ > 50 refuses (orbits never
/// close). Measured 2026-12-15 (sweep battery, 1° ladder): the full
/// declared window closes — 35/35 points.
pub const DOD_B_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_ID, "θ (engine field angle, deg)", 16.0, 50.0, 1.0, 45.0),
];

/// Parameters of the consolidated girih-decagon card (`ah-dec-72`,
/// absorbing `ah-dec-20`/`ah-dec-45`/`ah-dec-85`): similarity pair, then
/// the uniform engine field angle on the 10.6.10 substrate. Declared
/// 20..85 at 1° — the registered 72 (off the 5° grid, hence the 1° step)
/// and the absorbed 20/45/85 are all grid values. Measured 2026-12-15
/// (sweep battery, 1° ladder): 65 of 66 points close; the single refusal
/// is θ = 36.0° (flanked by closers at 35°/37°), answered with the
/// honest message, never a panic.
pub const DEC_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_ID, "θ (engine field angle, deg)", 20.0, 85.0, 1.0, 72.0),
];

/// Parameters of the consolidated girih-decagon checkerboard
/// (`ah-dec-20-72`, absorbing `ah-dec-45-72`/`ah-dec-85-20`): similarity
/// pair, then the two class engine field angles on the 2× rectangular
/// supercell (interior gate k = 3). Declared 20..85 at 1° — the three
/// registered pairs (20, 72), (45, 72), (85, 20) are all grid values
/// (the 1° step keeps the off-grid 72 reachable). Measured 2026-12-15
/// (sweep battery, 5° grid + the register pairs, 199 pairs): 111 close —
/// a strongly ASYMMETRIC corridor (θa ≤ 35 closes for θb ≥ 60; θa = 85
/// closes for every θb ≤ 80; near-diagonal pairs like (20, 20), (45, 45),
/// (70, 70) refuse); all three registered pairs close. Refusals answer
/// with the honest message (the COL_PARAMS precedent: declared bounds
/// wide, corridor a measurement).
pub const DEC_CB_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_A_ID, "θa (engine field angle, deg)", 20.0, 85.0, 1.0, 20.0),
    ParamSpec::float(THETA_B_ID, "θb (engine field angle, deg)", 20.0, 85.0, 1.0, 72.0),
];

/// Parameters of the consolidated girih-decagon Kaplan card
/// (`ah-dec-k75`, absorbing `ah-dec-k80`/`ah-dec-k85`): similarity pair,
/// then the Kaplan contact angle (engine θe = 90° − θK, interior gate
/// k = 3). Declared θK 75..85 at the 2.5° ladder — the registered 75 and
/// the absorbed 80/85 are all ladder values. Measured 2026-12-15 (sweep
/// battery, 2.5° ladder): the full ladder closes (5/5).
pub const DEC_K_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_K_ID, "θK (Kaplan contact angle, deg)", 75.0, 85.0, 2.5, 75.0),
];

/// Parameters of the parameterized octagon-checkerboard card
/// (`ah-oct-50-70`): similarity pair, then the two per-class engine
/// field angles on the checkerboard parity cell. NARROWED 2026-12-16
/// (user directive — the visual evaluator explored the card; the user
/// re-checked and the checkerboard range matches the columns card): the
/// declared bounds ARE the measured 1° closing corridor [48°, 57°] ×
/// [68°, 72°]; the registered default (50, 70) sits INSIDE the range.
/// Out-of-corridor requests clamp to the bounds in `angles()`; interior
/// pairs the engine's closure gate rejects still answer with the named
/// honest message. Historical measurement record below. Measured
/// 2026-12-15 (sweep battery, the full
/// 19×19 5° grid, engine-certified complete + partitioned): 18 of 361 pairs
/// close — the far-corner region {(25,80), (25,85), (25,90), (30,80),
/// (30,85), (30,90), (35,90)} and its class-swap mirror, plus the registered
/// pair's 5°-neighbourhood {(50,70), (55,70), (70,50), (70,55)}; the set is
/// symmetric under θa ↔ θb as the construction's class-swap translation
/// symmetry requires. Every other pair is refused honestly: the engine's
/// closure gates answer with caught panics / incomplete reports, which
/// `guarded_build` converts to the honest message, zero tiles, lattice kept.
pub const OCT_CB_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_A_ID, "θa (engine field angle, deg)", 48.0, 57.0, 1.0, 50.0),
    ParamSpec::float(THETA_B_ID, "θb (engine field angle, deg)", 68.0, 72.0, 1.0, 70.0),
];

/// Parameters of the parameterized interior-gated uniform dodecagon card
/// (`ah-dod-5`): similarity pair, then the uniform engine field angle on
/// the 3.12.12 substrate through the interior-completeness entry at
/// patch k = 3. The declared range IS the measured interior-gate closing
/// corridor (the brief's declaration rule for this card): the 2026-12-15
/// sweep battery's 0.5° ladder measured 179 of 180 points closing over
/// [0.5°, 90°]; the single measured refusal is θe = 60.0° (an
/// exact-lattice-direction degeneracy — 59.5° and 60.5° both close), and
/// the card answers it with the honest message (recorded in the job
/// report).
pub const DOD5_PARAMS: [ParamSpec; 3] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_ID, "θ (engine field angle, deg)", 0.5, 90.0, 0.5, 5.0),
];

// ---------------------------------------------------------------- builders

/// Per-class exact partition witness: every scaffold tile's face areas
/// sum to the tile area (the register cards' gate).
fn partition_ok(report: &HankinReport) -> bool {
    report.per_tile.iter().all(|t| (t.area_sum - t.tile_area).abs() < 1e-9)
}

/// Uniform octagon-grid ladder (`ah-oct-25..85`): extended-ray entry,
/// uniform engine field angle θe.
fn build_oct(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = oct::cells_for_angle(angles[0]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Kaplan-register shallow pair (`ah-oct-k70/k80`): the same ray law
/// through the engine's interior-completeness gate at patch k = 3. The
/// global-completeness report is intentionally NOT gated here — the rim
/// layer strands by construction at every patch (the engine entry doc
/// records the measured rim anatomy); the interior gate and the exact
/// orbit census are the real closure witness.
fn build_oct_k(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = oct::cells_for_angle_shallow(90.0 - angles[0]);
    if !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Octagon columns (`ah-oct-col-50-70/45-65`): extended-ray entry on the
/// column lattice, per-class engine field angles θe_a/θe_b.
fn build_col(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = col::cells(angles[0], angles[1]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Orthogonal hexagons + complementary squares (`ah-hsq-60-60/60-90`):
/// ray-faces entry, per-class Kaplan contact angles (hexagon, square).
fn build_hex(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, reports) = ah8::cells_for_angles([angles[0], angles[1]]);
    if !reports.iter().all(|r| partition_ok(r)) {
        return None;
    }
    Some(cells)
}

/// Tricolor two-tone checkerboard (`ah-check-30-60/45-60/20-80`):
/// ray-faces entry, Kaplan contact angles (island class 0, ring classes
/// 1 and 2).
fn build_check(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, reports) = ah7::cells_for_angles([angles[0], angles[1]]);
    if !reports.iter().all(|r| partition_ok(r)) {
        return None;
    }
    Some(cells)
}

/// Mid-column pair (`ah-col-35-60`, absorbing `ah-col-20-80`): the ah6
/// supercell ray-only path (the SAME entry both registered cards used —
/// the group-1 congruence, measured bit-identical at (20, 80) by the
/// 2026-12-15 probe), per-class Kaplan contact angles (engine θe =
/// 90° − θK). Gate: both classes' pairing complete + exact partition
/// (the ah6 constructor's witnesses, release-safe).
fn build_colk_pair(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, reports) = ah6::cells_for_angles([angles[0], angles[1]]);
    if !reports.iter().all(|r| r.complete && partition_ok(r)) {
        return None;
    }
    Some(cells)
}

/// Tricolor triple (`ah-3col-45-60-67p5`, absorbing
/// `ah-3col-30-45-60`): the 6³ tricoloring field path, per-class Kaplan
/// contact angles (engine θe = 90° − θK). The field entry asserts each
/// class's pairing-complete + exact partition witness internally (a real
/// assert, not a debug-only one) — an open class panics there, and
/// [`guarded_build`] turns the panic into an honest refusal.
fn build_colk_triple(angles: &[f64]) -> Option<Vec<Cell>> {
    Some(hex_field::field_cells(
        &[90.0 - angles[0], 90.0 - angles[1], 90.0 - angles[2]],
        hex_field::tricolor_lattice(),
    ))
}

/// Duotone column pair (`ah-col-45-60`, absorbing `ah-col-30-60`): the
/// 6³ column-coloring field path, per-class Kaplan contact angles
/// (engine θe = 90° − θK); same internal per-class assert gate as
/// [`build_colk_triple`].
fn build_col_field(angles: &[f64]) -> Option<Vec<Cell>> {
    Some(hex_field::field_cells(
        &[90.0 - angles[0], 90.0 - angles[1]],
        hex_field::column_lattice(),
    ))
}

/// Dodecagon grid on the 3.12.12 substrate (`ah-dod-45`, absorbing
/// `ah-dod-16`/`ah-dod-72`): extended-ray entry, uniform engine field
/// angle. Gate: pairing complete + exact partition (the constructor's
/// witnesses, release-safe).
fn build_dod_a(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dod_field::cells_for_angle_a(angles[0]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Dodecagon grid on the 4.6.12 substrate (`ah-dod-b-45`, absorbing
/// `ah-dod-b-16`): as [`build_dod_a`] on substrate (B).
fn build_dod_b(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dod_field::cells_for_angle_b(angles[0]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Girih-decagon grid (`ah-dec-72`, absorbing `ah-dec-20`/`ah-dec-45`/
/// `ah-dec-85`): extended-ray entry on the girih-decagon substrate,
/// uniform engine field angle. Gate: pairing complete + exact partition.
fn build_dec(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dec_field::cells_for_angle(angles[0]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Girih-decagon checkerboard (`ah-dec-20-72`, absorbing
/// `ah-dec-45-72`/`ah-dec-85-20`): interior-gated entry at patch k = 3
/// on the 2× rectangular supercell, two class engine field angles. Gate:
/// pairing complete + exact partition (the card_cb constructor's
/// witnesses, release-safe).
fn build_dec_cb(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dec_field::cells_cb(angles[0], angles[1]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Girih-decagon Kaplan register (`ah-dec-k75`, absorbing
/// `ah-dec-k80`/`ah-dec-k85`): the shallow ray law through the
/// interior-completeness entry at patch k = 3, editable θK (engine
/// θe = 90° − θK). Gate: pairing complete + exact partition (the
/// card_shallow constructor's witnesses — the dec interior entry's
/// report IS complete at the interior patch, unlike the octagon
/// shallow entry's rim-stranding global report).
fn build_dec_k(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dec_field::cells_for_angle_shallow(90.0 - angles[0]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Octagon checkerboard (`ah-oct-50-70` parameterized): the bipartite
/// axis-edge two-coloring entry on the parity cell, per-class engine
/// field angles. Gate: pairing complete + exact partition (the family
/// convention for the extended-ray entry; the 2026-12-15 sweep battery
/// measured the complete-vs-partition agreement over the 5° grid).
fn build_oct_cb(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = oct_cb::cells(angles[0], angles[1]);
    if !report.complete || !partition_ok(&report) {
        return None;
    }
    Some(cells)
}

/// Interior-gated uniform dodecagon grid (`ah-dod-5` parameterized): the
/// rescue entry — a single dodecagon class on the 3.12.12 primitive
/// substrate through [`hankin::build_cells_ray_lines_interior`] at patch
/// k = 3 (the SAME build as the fixed card's private `uniform()` shape,
/// angle-parameterized). Gate: interior pairing complete + non-empty
/// cell set (the rescue constructor's witnesses); an interior-incomplete
/// field panics inside the engine and refuses honestly.
fn build_dod5(angles: &[f64]) -> Option<Vec<Cell>> {
    let (cells, report) = dod_rescue::cells_uniform_interior(dod_rescue::LAT_A, angles[0]);
    if !report.complete || cells.is_empty() {
        return None;
    }
    Some(cells)
}

// ---------------------------------------------------------------- wrapper

/// Honest message returned when the engine's closure gate refuses the
/// angle pair — geometry is never silently faked and never a panic.
pub const REFUSAL_MESSAGE: &str =
    "θ-field register refused closure at this angle — measured registers only; see doc";

/// Cache cap per card: the engine cost of one refused build is small and
/// the GUI edits one angle at a time, so 32 recently used angle keys is
/// generous; refusals cache as sentinels so an unchanged refused angle
/// never re-panics.
const CACHE_CAP: usize = 32;

type AngleKey = Vec<u64>;
type AngleCache = Vec<(AngleKey, Option<Vec<Cell>>)>;

/// Serializes guarded builds across cards: the panic-hook swap must be
/// global and atomic with respect to every other guarded build (the
/// precedent helper pattern in the hankin/Kaplan kits).
static BUILD_SERIAL: Mutex<()> = Mutex::new(());

/// Run a builder with engine panics caught and the panic hook silenced
/// around the catch, restored after. `Ok(None)`/`Err(_)` are refusals.
fn guarded_build(build: fn(&[f64]) -> Option<Vec<Cell>>, angles: &[f64]) -> Option<Vec<Cell>> {
    let serial = BUILD_SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    let prev_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let outcome = catch_unwind(AssertUnwindSafe(|| build(angles)));
    panic::set_hook(prev_hook);
    drop(serial);
    outcome.unwrap_or(None)
}

/// A θ-field card whose contact angles are live parameters. The five
/// constructors below are the registered instances; `build` selects the
/// family's measured engine entry, `angle_ids` the editable specs (values
/// are read clamped, in `angle_ids` order, into `build`).
pub struct AhParamCard {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    lattice: [Vec2; 2],
    group: WallpaperGroup,
    lattice_kind: LatticeKind,
    params: &'static [ParamSpec],
    angle_ids: &'static [ParamId],
    build: fn(&[f64]) -> Option<Vec<Cell>>,
    cache: Mutex<AngleCache>,
}

impl AhParamCard {
    /// Number of cached angle keys (built cells or refusal sentinel).
    /// Exposed for the kits' sentinel-caching test (a refused angle is
    /// built once, its sentinel reused on every later query).
    pub fn cache_len(&self) -> usize {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    /// Read every angle spec value, non-finite-safe and clamped to the
    /// spec bounds (`ParamSet::float` itself does not clamp).
    fn angles(&self, params: &ParamSet) -> Vec<f64> {
        self.angle_ids
            .iter()
            .map(|id| {
                let spec = self
                    .params
                    .iter()
                    .find(|s| s.id == *id)
                    .unwrap_or_else(|| panic!("{}: angle id {} not in its specs", self.id, id));
                let (min, max, dflt) = match spec.kind {
                    ParamKind::Float { min, max, default, .. } => (min, max, default),
                    other => panic!(
                        "{}: angle param {} must be Float, got {other:?}",
                        self.id, id
                    ),
                };
                let v = params.float(*id, dflt);
                if v.is_finite() { v.clamp(min, max) } else { dflt }
            })
            .collect()
    }

    /// Cached cells for `angles`, or `None` = refusal (cached sentinel).
    /// Builds through [`guarded_build`] on a miss and stores the outcome.
    fn cells_for(&self, angles: &[f64]) -> Option<Vec<Cell>> {
        let key: AngleKey = angles.iter().map(|a| a.to_bits()).collect();
        {
            let cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((_, cells)) = cache.iter().find(|(k, _)| *k == key) {
                return cells.clone();
            }
        }
        let built = guarded_build(self.build, angles);
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        if !cache.iter().any(|(k, _)| *k == key) {
            cache.insert(0, (key, built.clone()));
            cache.truncate(CACHE_CAP);
        }
        built
    }
}

impl Tiling for AhParamCard {
    fn id(&self) -> &'static str {
        self.id
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn category(&self) -> TilingCategory {
        TilingCategory::Islamic
    }

    fn declared_symmetry(&self) -> Option<SymmetryMeta> {
        Some(SymmetryMeta::new(self.group, self.lattice_kind))
    }

    fn lattice_basis(&self) -> Option<[Vec2; 2]> {
        Some(self.lattice)
    }

    fn params(&self) -> &'static [ParamSpec] {
        self.params
    }

    fn default_color_mode(&self) -> ColorMode {
        ColorMode::Pattern
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let angles = self.angles(params);
        let cells = self.cells_for(&angles);
        let t = similarity_map(params);
        let symmetry = SymmetryMeta::new(self.group, self.lattice_kind);
        let Some(cells) = cells else {
            return TilingResult {
                tiles: Vec::new(),
                symmetry,
                periodic: Some([t.transform(self.lattice[0]), t.transform(self.lattice[1])]),
                message: Some(REFUSAL_MESSAGE),
            };
        };
        // Valid: delegate to a LatticeTiling carrying exactly the cells the
        // retained register card would have baked — same lattice, group,
        // seed, map — so defaults render byte-identically through the same
        // culling path.
        let lt = LatticeTiling {
            id: self.id,
            name: self.name,
            description: self.description,
            lattice: self.lattice,
            cells,
            offset: Vec2::ZERO,
            group: self.group,
            lattice_kind: self.lattice_kind,
            category: TilingCategory::Islamic,
            secondary: &[],
            seed_pattern: SeedPattern::Uniform,
            params: self.params,
            make_map: similarity_map,
            color_mode: ColorMode::Pattern,
        };
        lt.generate(params, query)
    }
}

// ------------------------------------------------------------ constructors

/// The parametric octagon-grid card (`ah-oct-25`, default θe 25°): the
/// 2026-12-05 uniform ladder consolidated. Orthogonal octagon grid (4.8.8
/// substrate, side-1 octagons, square lattice basis [(L,0),(0,L)],
/// L = 1+√2), every edge midpoint's Hankin rays extended across the sub-
/// strate (global greedy pairing, no tile clipping, δ = 0) at the editable
/// uniform engine field angle θ ∈ [25°, 85°] (Kaplan contact θK = 90° − θ).
/// The oct-sweep battery measured every 5° grid angle 25..85 to close (six
/// orbit faces, Σ orbits = |det|); the default reproduces the landed
/// `ah-oct-25` register byte-identically. Wallpaper group p4m, square
/// lattice. Measured 2026-12-07 (the consolidation's sweep): the ladder and
/// the off-grid probes all close, so no in-range angle reaches the refusal
/// path on this substrate; a value the engine's closure gate does reject
/// answers with the named honest message, never silently, never as a panic.
pub fn ah_oct_25() -> AhParamCard {
    AhParamCard {
        id: "ah-oct-25",
        name: "Extended-ray Hankin θ-field on the orthogonal octagon grid (parametric θ, default 25°)",
        description: "Parametric consolidation (2026-12-06 directive) of the 13 uniform θ registers ah-oct-25..85: orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(L,0),(0,L)], L = 1+√2) with every edge midpoint's Hankin rays EXTENDED across the substrate (global greedy pairing, no tile clipping, δ = 0) at the editable uniform engine field angle θ ∈ [25°, 85°] in 5° steps (Kaplan contact θK = 90° − θ; default θ = 25° reproduces the landed ah-oct-25 register byte-identically). Six orbit faces per cell at every measured grid angle and Σ orbit areas = |det| exactly; measured 2026-12-07 the whole range closes (ladder plus off-grid probes), and any angle the engine's closure gate does reject answers with an honest message, never a panic. Wallpaper group p4m (the substrate's full symmetry survives uniform θ); square lattice.",
        lattice: oct::LATTICE,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
        params: &OCT_PARAMS,
        angle_ids: &[THETA_ID],
        build: build_oct,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parametric Kaplan-register card (`ah-oct-k70`, default θK 70°):
/// the shallow side of the octagon-grid ray law through the engine's
/// interior-completeness gate at patch k = 3. Editable θK ∈ [70°, 80°]
/// (engine θe = 90° − θK ∈ {20°, 10°}); the two landed registers
/// (`ah-oct-k70`/`ah-oct-k80`) are both grid values and the default is
/// byte-identical to the landed `ah-oct-k70`. Measured 2026-12-07: θK
/// 70/72.5/75/77.5/80 all close through the interior gate, so no in-range
/// angle reaches the refusal path. Wallpaper group p4m, square lattice.
pub fn ah_oct_k70() -> AhParamCard {
    AhParamCard {
        id: "ah-oct-k70",
        name: "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (parametric θK, default 70°)",
        description: "Parametric consolidation (2026-12-06 directive) of the two Kaplan-register cards ah-oct-k70/k80: the shallow side of the extended-ray law on the orthogonal octagon grid (4.8.8 substrate, side-1 octagons, square lattice basis [(L,0),(0,L)], L = 1+√2) at the editable Kaplan contact angle θK ∈ [70°, 80°] (engine field angle θe = 90° − θK; default θK = 70° reproduces the landed ah-oct-k70 register byte-identically). The default global-completeness gate refuses this shallow family on a constant 16-ray rim layer while the orbit census closes exactly; the card closes through the engine's interior-completeness entry at patch k = 3 (six orbit faces per cell, Σ orbit areas = |det|). Measured 2026-12-07 the whole declared range closes through that gate; any value it does reject answers with an honest message, never a panic. Wallpaper group p4m; square lattice.",
        lattice: oct::LATTICE,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
        params: &OCT_K_PARAMS,
        angle_ids: &[THETA_K_ID],
        build: build_oct_k,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parametric octagon-columns card (`ah-oct-col-50-70`, defaults
/// θe_a 50° / θe_b 70°): the two-angle column alternation consolidated.
/// The 4.8.8 octagon grid two-colored by vertical-column parity, per-class
/// engine field angles NARROWED 2026-12-16 (user directive) to [48°, 57°]
/// × [68°, 72°] — the user-confirmed envelope of the measured 1° closing
/// corridor: 44 of the rectangle's 50 pairs close; the 6 measured interior
/// refusers ((54..57, 72) and (56..57, 71)) answer with the named honest
/// refusal, and corridor pairs beyond the bounds are unreachable by design.
/// Measured closing pair (50, 70) — the default,
/// byte-identical to the landed `ah-oct-col-50-70`. The wave-1 promise
/// that the removed `ah-oct-col-45-65` stays reachable at θa = 45,
/// θb = 65 through the merged card is RETIRED with the narrowing (its
/// geometry remains in git history and at the engine level, but the
/// card's sliders no longer reach it). Wallpaper group pmm, rectangular
/// lattice ⟨(2L,0),(0,L)⟩.
pub fn ah_oct_col_50_70() -> AhParamCard {
    AhParamCard {
        id: "ah-oct-col-50-70",
        name: "Extended-ray Hankin θ-field on the octagon columns (parametric θa/θb, defaults 50°/70°)",
        description: "Parametric consolidation (2026-12-06 directive) of the two column cards ah-oct-col-50-70/45-65: the 4.8.8 octagon grid two-colored by the vertical-column parity m mod 2 (rectangular period cell ⟨(2L,0),(0,L)⟩, L = 1+√2, det = 2(3+2√2)) with the per-class extended-ray engine field angles EDITABLE over [48°, 57°] × [68°, 72°] in 1° steps (NARROWED 2026-12-16, user directive — the visual evaluator explored the card; the declared range is the user-confirmed envelope of the measured 1° closing corridor: 44/50 pairs close, the 6 measured interior refusers ((54..57, 72), (56..57, 71)) take the named honest refusal, corridor pairs beyond the bounds are unreachable by design; out-of-bounds requests clamp): class 0 (even columns) fires at θa and class 1 (odd columns) at θb (Kaplan contacts 90° − θa/90° − θb; gap squares carry no rays of their own). Defaults θa = 50°, θb = 70° reproduce the landed ah-oct-col-50-70 register byte-identically; the removed ah-oct-col-45-65 register's former reachability at θa = 45°, θb = 65° is RETIRED with the narrowing — its geometry remains in git history and at the engine level (the kit's engine gates still build it), the card's sliders no longer reach it. Σ orbit areas = |det| exactly at every closing pair; interior pairs the engine's closure gate rejects answer with an honest message, never a panic. Wallpaper group pmm (the column coloring breaks p4m); rectangular lattice.",
        lattice: col::LATTICE_COL,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        params: &COL_PARAMS,
        angle_ids: &[THETA_A_ID, THETA_B_ID],
        build: build_col,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parametric orthogonal-hexagons card (`ah-hsq-60-60`, defaults θK
/// 60°/60°): hexagons + complementary rotated-45° squares with per-class
/// Kaplan contacts editable over [0°, 90°]; measured closing pairs
/// (60, 60) — the default, byte-identical to the landed `ah-hsq-60-60` —
/// and (60, 90) (the removed `ah-hsq-60-90`). Wallpaper group pmm,
/// rectangular lattice ⟨(3,0),(0,√3)⟩.
pub fn ah_hsq_60_60() -> AhParamCard {
    AhParamCard {
        id: "ah-hsq-60-60",
        name: "Hankin θ-field orthogonal hexagons + complementary squares (parametric θK pair, defaults 60°/60°)",
        description: "Parametric consolidation (2026-12-06 directive) of the two orthogonal-hexagon cards ah-hsq-60-60/60-90: stretched hexagons in a rectangular grid with complementary rotated-45° squares in the corners, supercell basis [(3,0),(0,√3)] (1 hexagon + 1 square per cell, 3√3 area), δ = 0, with the per-class Kaplan contact angles EDITABLE over [0°, 90°]: hexagons at θK_hex and squares at θK_sq. Defaults 60°/60° reproduce the landed ah-hsq-60-60 register byte-identically (one continuous strap system); the removed ah-hsq-60-90 geometry (each square quartered into mini-diamonds) is reachable at 60°/90°. The refusal boundary is measured (2026-12-07, the full 5° grid): every pair with θK_hex ≤ 70° closes and every pair with θK_hex ≥ 75° refuses, with the named honest message and the lattice, never a panic. Seeds = congruence cluster; wallpaper group pmm; rectangular lattice.",
        lattice: ah8::LATTICE,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        params: &HEX_PARAMS,
        angle_ids: &[THETA_K_HEX_ID, THETA_K_SQ_ID],
        build: build_hex,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parametric tricolor two-tone checkerboard card (`ah-check-45-60`,
/// defaults θK 45°/60°): the 6³ checkerboard θ-field with island/ring
/// Kaplan contacts editable over [0°, 90°]; measured closing pairs
/// (45, 60) — the default, byte-identical to the landed `ah-check-45-60`
/// — plus (30, 60) and (20, 80) (the removed `ah-check-30-60`/
/// `ah-check-20-80`, reachable at params). Wallpaper group p6m, hexagonal
/// lattice.
pub fn ah_check_45_60() -> AhParamCard {
    AhParamCard {
        id: "ah-check-45-60",
        name: "Hankin θ-field tricolor two-tone checkerboard (6³, parametric θK pair, defaults 45°/60°)",
        description: "Parametric consolidation (2026-12-06 directive) of the three checkerboard cards ah-check-30-60/45-60/20-80: Hankin θ-field on the regular hexagonal (6³) substrate — the checkerboard arrangement of the two contrasting tiles on the corrected (m+2n) mod 3 tricoloring, every class-1/2 ring strictly alternating and every class-0 hexagon an island, one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩ (9√3/2 area) — with the island/ring Kaplan contact angles EDITABLE over [0°, 90°]: class 0 (islands) at θK_island, classes 1 and 2 (rings) at θK_ring. Defaults 45°/60° reproduce the landed ah-check-45-60 register byte-identically; the removed 30°/60° and 20°/80° registers are reachable at params. Measured 2026-12-07 over the full 5° grid (361 pairs): every pair closes, so this card never reaches the refusal path — whose contract (named honest message, zero tiles, lattice kept, never a panic) the family pins live on the column and orthogonal-hexagon cards. Wallpaper group p6m (measured class-tagged D6 probe); hexagonal lattice.",
        lattice: ah7::LATTICE,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        params: &CHECK_PARAMS,
        angle_ids: &[THETA_K_ISLAND_ID, THETA_K_RING_ID],
        build: build_check,
        cache: Mutex::new(Vec::new()),
    }
}

// ------------------------------------------------- wave-2 constructors
//
// The 2026-12-15 consolidation: eight merged cards + two parameterized
// conversions. Every absorbed register's identity against the ORIGINAL
// fixed constructor is pinned bit-for-bit by the `*_identity_absorbed_*`
// tests below (same engine entry, same angles, same lattice ⇒ identical
// cell list); every default register's byte-identity against the
// pre-change card is verified by the before/after proto-export battery
// recorded in the job report.

/// The consolidated mid-column pair (`ah-col-35-60`, absorbing
/// `ah-col-20-80`): the ah6 supercell ray-only path with per-class
/// Kaplan contact angles editable over [0°, 90°] at 5°. Group-1 wrinkle
/// resolved by measurement 2026-12-15: the ah5 (`ah-col-20-80`, declared
/// P2) and ah6 (`ah-col-35-60`, declared pmm) constructions are the SAME
/// builder (bit-identical tiles, engine call, lattice and cells at the
/// shared (20, 80) pair — the congruence test pins it), so the merge is
/// sound; the symmetry probe (2026-12-15, identical at BOTH registers)
/// measures pmm — two perpendicular mirror families (x = k·3/2 and
/// y = k·√3/2) with 2-fold rotations at their intersections, no
/// diagonal mirrors and no glides — confirming the declared pmm
/// (recorded in the job report).
pub fn ah_col_35_60() -> AhParamCard {
    AhParamCard {
        id: "ah-col-35-60",
        name: "Hankin theta-field mid columns (6³, parametric θK pair, defaults 35°/60°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-col-20-80 into ah-col-35-60: column-alternating Hankin theta field on the regular hexagonal (6³) substrate — the mid-column combo with class 0 (even columns) at editable Kaplan contact angle θK_a and class 1 (odd columns) at θK_b (engine field angles 90° − θK per class), δ = 0 (one-point construction), supercell basis [(3,√3),(0,√3)] (2 hexagons per cell, 3√3 area), ray-only presentation (the merged faces of the global ray arrangement are the tile set; the hexagon substrate is scaffolding, not rendered), seeds = congruence cluster. Defaults 35°/60° reproduce the landed ah-col-35-60 register byte-identically; the absorbed ah-col-20-80 register (the former ah5 card) is reachable at θK 20°/80° and was verified bit-identical through this same entry — the two former cards shared one construction, differing only in baked angles (the P2-vs-pmm declaration conflict is resolved by measurement: the symmetry probe finds two perpendicular mirror families and 2-fold rotations, no diagonal mirrors and no glides, at BOTH registers — see the module doc and the job report). Wallpaper group pmm (measured); rectangular lattice.",
        lattice: ah6::lattice(),
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        params: &COLK_PAIR_PARAMS,
        angle_ids: &[THETA_K_A_ID, THETA_K_B_ID],
        build: build_colk_pair,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated tricolor triple (`ah-3col-45-60-67p5`, absorbing
/// `ah-3col-30-45-60`): the 6³ tricoloring field path with per-class
/// Kaplan contact angles editable over [0°, 90°] at 7.5°.
pub fn ah_3col_45_60_67p5() -> AhParamCard {
    AhParamCard {
        id: "ah-3col-45-60-67p5",
        name: "Hankin theta-field tricolor stars (6³, parametric θK triple, defaults 45°/60°/67.5°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-3col-30-45-60 into ah-3col-45-60-67p5: Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the (m+2n) mod 3 tricoloring with all three class angles EDITABLE (θK_a/θK_b/θK_c, engine field angles 90° − θK per class); one-point contacts (δ = 0), three hexagons per supercell ⟨(3,0),(1.5,3√3/2)⟩. Defaults 45°/60°/67.5° reproduce the landed ah-3col-45-60-67p5 register byte-identically (the gentlest kink spectrum of the round, 7.5°/15°/22.5°); the absorbed ah-3col-30-45-60 register (plain hexagon cores, truncated-12-gon registers, full {6/2} hexagrams) is reachable at 30°/45°/60° — bit-identical through the same field entry (identity test). An open class panics inside the field entry's per-class witness and refuses with the honest message, never a panic. Wallpaper group p3m1 (measured class-tagged D6 probe); hexagonal lattice.",
        lattice: hex_field::tricolor_lattice(),
        group: WallpaperGroup::P3m1,
        lattice_kind: LatticeKind::Hexagonal,
        params: &COLK_TRIPLE_PARAMS,
        angle_ids: &[THETA_K_A_ID, THETA_K_B_ID, THETA_K_C_ID],
        build: build_colk_triple,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated duotone-columns field (`ah-col-45-60`, absorbing
/// `ah-col-30-60`): the 6³ column-coloring path with per-class Kaplan
/// contact angles editable over [0°, 90°] at 5°.
pub fn ah_col_45_60() -> AhParamCard {
    AhParamCard {
        id: "ah-col-45-60",
        name: "Hankin theta-field duotone columns (6³, parametric θK pair, defaults 45°/60°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-col-30-60 into ah-col-45-60: Hankin theta-field on the regular hexagonal (6³) substrate — a per-class greedy-inference contact angle over the m mod 2 column coloring with both class angles EDITABLE (θK_a/θK_b, engine field angles 90° − θK per class); one-point contacts (δ = 0), two hexagons per rectangular supercell ⟨(3,0),(0,√3)⟩. Defaults 45°/60° reproduce the landed ah-col-45-60 register byte-identically (straps run straight up the shared flat vertical edges, 15° kinks at every slanted inter-column midpoint); the absorbed ah-col-30-60 register (plain hexagon-core columns against full {6/2} hexagram columns, 30° boundary kinks — the extreme case of the round) is reachable at 30°/60°, bit-identical through the same field entry (identity test). An open class panics inside the field entry's per-class witness and refuses with the honest message, never a panic. Wallpaper group pmm (measured class-tagged D6 probe); rectangular lattice.",
        lattice: hex_field::column_lattice(),
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        params: &COL_FIELD_PARAMS,
        angle_ids: &[THETA_K_A_ID, THETA_K_B_ID],
        build: build_col_field,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated dodecagon-grid card (`ah-dod-45`, absorbing
/// `ah-dod-16`/`ah-dod-72`): uniform engine field angle editable over
/// [16°, 85°] at 1° on the 3.12.12 substrate.
pub fn ah_dod_45() -> AhParamCard {
    AhParamCard {
        id: "ah-dod-45",
        name: "Extended-ray Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 45°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-dod-16 and ah-dod-72 into ah-dod-45: truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy — the gap triangles fire nothing; global greedy pairing, no tile clipping, δ = 0) at the EDITABLE uniform engine field angle θ ∈ [16°, 85°] in 1° steps (Kaplan contact θK = 90° − θ). Defaults θ = 45° (the landed-substrate anchor, θK = 45°) reproduce the landed ah-dod-45 register byte-identically; the absorbed acute register θ = 16° (the most acute workable register, boundary (15°, 16°]) and the high register θ = 72° (inside the closing band [61°, 85°] past the genuine θ = 60° parallel-family hole) are both reachable — bit-identical through the same entry (identity tests). Measured closing structure over the declared ladder (sweep battery, 2026-12-15, the carrier's own complete && partition gate): 69 of 70 points close — the closing set is [16°, 59°] ∪ [61°, 85°]; the genuine parallel-family hole is the single refusal θ = 60.0° (59°/61° close on both flanks); any angle the closure gate rejects answers with the honest message and the lattice kept, never a panic. Wallpaper group p6m; hexagonal lattice.",
        lattice: dod_field::LAT_A,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        params: &DOD_A_PARAMS,
        angle_ids: &[THETA_ID],
        build: build_dod_a,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated great-rhombitrihexagonal dodecagon card
/// (`ah-dod-b-45`, absorbing `ah-dod-b-16`): uniform engine field angle
/// editable over [16°, 50°] at 1° on the 4.6.12 substrate.
pub fn ah_dod_b_45() -> AhParamCard {
    AhParamCard {
        id: "ah-dod-b-45",
        name: "Extended-ray Hankin θ-field on the great-rhombitrihexagonal dodecagon grid (parametric θ, default 45°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-dod-b-16 into ah-dod-b-45: great-rhombitrihexagonal dodecagon grid (4.6.12 substrate, side-1 dodecagons, triangular lattice basis [(3+√3, 0), ((3+√3)/2, (3+√3)√3/2)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate (DOD-ONLY midpoint policy — the gap squares and hexagons fire nothing; global greedy pairing, no tile clipping, δ = 0) at the EDITABLE uniform engine field angle θ ∈ [16°, 50°] in 1° steps — (B)'s FINITE closing window (measured 2026-12-15, sweep battery 1° ladder: the full declared window closes, 35/35 points; θ > 50° refuses: orbits never close). Defaults θ = 45° (the landmark register: three orbit faces of area exactly 1/2, the gap-square diagonal bisection) reproduce the landed ah-dod-b-45 byte-identically; the absorbed acute register θ = 16° (the same acute edge as substrate (A) despite the different gap geometry) is reachable — bit-identical through the same entry (identity test). Any refused angle answers with the honest message and the lattice kept, never a panic. Wallpaper group p6m; hexagonal lattice.",
        lattice: dod_field::LAT_B,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        params: &DOD_B_PARAMS,
        angle_ids: &[THETA_ID],
        build: build_dod_b,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated girih-decagon card (`ah-dec-72`, absorbing
/// `ah-dec-20`/`ah-dec-45`/`ah-dec-85`): uniform engine field angle
/// editable over [20°, 85°] at 1° (the 72 register is off the 5° grid).
pub fn ah_dec_72() -> AhParamCard {
    AhParamCard {
        id: "ah-dec-72",
        name: "Extended-ray Hankin θ-field on the girih decagon grid (parametric θ, default 72°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-dec-20, ah-dec-45 and ah-dec-85 into ah-dec-72: girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays; global greedy pairing, no tile clipping, δ = 0) at the EDITABLE uniform engine field angle θ ∈ [20°, 85°] in 1° steps (θK = 90° − θ). Defaults θ = 72° (θK = 18°, the FLAGSHIP: the central face closes into a regular decagon ringed by its {10/3} girih rosette companions — nine orbits per cell) reproduce the landed ah-dec-72 register byte-identically; the absorbed θ = 20° (family-A cog anatomy, eight orbits), θ = 45° (the self-conjugate register) and θ = 85° (the near-normal register, family-C anatomy) are all reachable — bit-identical through the same entry (identity tests). Measured closing structure over the declared ladder (sweep battery, 2026-12-15): 65 of 66 points close; the single refusal is θ = 36.0° (flanked by closers at 35°/37°). Scaffold 20/10/11 COMPLETE at every register; Σ orbit areas = |det| within the pinned ulp budget; any angle the closure gate rejects answers with the honest message, never a panic. Wallpaper group cmm; centered rectangular lattice.",
        lattice: dec_field::substrate_lattice(),
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        params: &DEC_PARAMS,
        angle_ids: &[THETA_ID],
        build: build_dec,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated girih-decagon checkerboard (`ah-dec-20-72`,
/// absorbing `ah-dec-45-72`/`ah-dec-85-20`): two class engine field
/// angles editable over [20°, 85°] at 1° (the 72 register is off the 5°
/// grid), interior gate k = 3.
pub fn ah_dec_20_72() -> AhParamCard {
    AhParamCard {
        id: "ah-dec-20-72",
        name: "Extended-ray Hankin θ-field on the girih decagon checkerboard (parametric θa/θb, defaults 20°/72°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-dec-45-72 and ah-dec-85-20 into ah-dec-20-72: girih decagon checkerboard on the 2× rectangular supercell ⟨2a₁, a₂⟩ of the 10.6.10 substrate (|det| = 2(2a³ − 5a/2) = 18.017073246471934; one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell — the documented 2-coloring of the decagon's measured edge adjacency; the bowtie infill stays silent) with the two class engine field angles EDITABLE over [20°, 85°] in 1° steps (θK = 90° − θ per class), δ = 0, rays extended across the substrate (no tile clipping), closed through the engine's interior-completeness entry at patch k = 3 (the OLD global gate refuses all ladder orderings). Defaults θa = 20°, θb = 72° (the \"both registers whole\" board: 31 faces, 7 corner species, with the θe = 20 family-A cog AND the θe = 72 gnomon triangles both surviving at full supercell multiplicity) reproduce the landed ah-dec-20-72 register byte-identically; the absorbed (45, 72) (32 faces, the 45-cog whole with partial 72-class retention) and (85, 20) (the sparsest 24-face anatomy, the θe = 85 quad cluster without the 154-cog) are reachable — bit-identical through the same entry (identity tests). The order-swapped board cb(b, a) is the SAME geometry (class-role relabeling, measured congruence). Measured closing structure over the 5° grid + the register pairs (sweep battery, 2026-12-15): 111 of 199 pairs close — the corridor is strongly asymmetric (θa ≤ 35 closes for θb ≥ 60; θa = 85 closes for every θb ≤ 80; near-diagonal pairs such as (20, 20), (45, 45), (70, 70) refuse) and all three registered pairs close. Scaffold COMPLETE on both classes at every register; any pair the interior gate rejects answers with the honest message, never a panic. Wallpaper group pmm; rectangular lattice.",
        lattice: dec_field::cb_lattice(),
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        params: &DEC_CB_PARAMS,
        angle_ids: &[THETA_A_ID, THETA_B_ID],
        build: build_dec_cb,
        cache: Mutex::new(Vec::new()),
    }
}

/// The consolidated girih-decagon Kaplan card (`ah-dec-k75`, absorbing
/// `ah-dec-k80`/`ah-dec-k85`): Kaplan contact angle editable over
/// [75°, 85°] at the 2.5° ladder (engine θe = 90° − θK, interior gate
/// k = 3).
pub fn ah_dec_k75() -> AhParamCard {
    AhParamCard {
        id: "ah-dec-k75",
        name: "Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (parametric θK, default 75°)",
        description: "Parametric consolidation (2026-12-15 directive) of ah-dec-k80 and ah-dec-k85 into ah-dec-k75: girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays; global greedy pairing, no tile clipping, δ = 0) at the EDITABLE KAPLAN contact angle θK ∈ [75°, 85°] in 2.5° steps (engine field angle θe = 90° − θK ∈ [5°, 15°]), closed through the engine's interior-completeness entry at patch k = 3 (dec-probe2: the orbit census closes exactly at the first patch; the only strandings under the OLD global-completeness entry were a constant rim layer outside the emitted-face box — a finite-box greedy artifact, not a geometric open channel). Defaults θK = 75° (θe = 15°; family-A anatomy: two sliver hexagons, four large hexagons, one octagon, one 20-gon cog {30°×10, folded 66°×10}) reproduce the landed ah-dec-k75 register byte-identically; the absorbed θK = 80° (cog 2.7066) and θK = 85° (θe = 5°, the shallowest closed register on this substrate — the cog 1.6323 is briefly smaller than the octagon 1.7777, crossing between θe 5 and 10) are reachable — bit-identical through the same entry (identity tests). Scaffold 20/10/11 COMPLETE; Σ orbit areas = |det| within 0–1 ulp; any angle the interior gate rejects answers with the honest message, never a panic. Wallpaper group cmm; centered rectangular lattice.",
        lattice: dec_field::substrate_lattice(),
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        params: &DEC_K_PARAMS,
        angle_ids: &[THETA_K_ID],
        build: build_dec_k,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parameterized octagon-checkerboard card (`ah-oct-50-70`, id
/// unchanged): two per-class engine field angles NARROWED 2026-12-16
/// (user directive — the user re-checked and the checkerboard range
/// matches the columns card) to [48°, 57°] × [68°, 72°] on the bipartite
/// parity cell — the user-confirmed envelope of the measured 1° closing
/// corridor: 44 of the rectangle's 50 pairs close; the 6 measured interior
/// refusers ((54..57, 72) and (56..57, 71)) answer with the named honest
/// refusal, and corridor pairs beyond the bounds are unreachable by design.
/// The registered default (50, 70) sits INSIDE the range.
pub fn ah_oct_50_70() -> AhParamCard {
    AhParamCard {
        id: "ah-oct-50-70",
        name: "Extended-ray Hankin θ-field on the octagon checkerboard (parametric θa/θb, defaults 50°/70°)",
        description: "Parametric conversion (2026-12-15 directive; id unchanged): the 4.8.8 octagon grid two-colored by (m+n) mod 2 on its bipartite axis-edge adjacency, parity period cell ⟨(2L,0),(L,L)⟩ (L = 1+√2, det = 2(3+2√2)), with the per-class engine field angles EDITABLE over [48°, 57°] × [68°, 72°] in 1° steps (NARROWED 2026-12-16, user directive — the visual evaluator explored the card and re-checked the range, which matches the columns card; the declared range is the user-confirmed envelope of the measured 1° closing corridor: 44/50 pairs close, the 6 measured interior refusers ((54..57, 72), (56..57, 71)) take the named honest refusal, corridor pairs beyond the bounds are unreachable by design; and the registered default (50, 70) sits inside it): class 0 fires at θa and class 1 at θb (Kaplan contacts 90° − θa/90° − θb; the gap squares carry NO rays of their own — crossed only). At a midpoint shared by opposite-class octagons the two inward rays are NOT colinear — no continuous strap — eight directed arms cross with consecutive-gap multiset {2θa (×2), θb−θa (×4), 180°−2θb (×2)}. Defaults θa = 50°, θb = 70° reproduce the landed ah-oct-50-70 register byte-identically (twenty-eight orbit faces per parity cell, Σ orbit areas = |det| = 2(3+2√2) exactly). The closing corridor is MEASURED (2026-12-15 sweep battery, the full 19×19 5° grid: 18 of 361 pairs close — the far-corner region {(25,80), (25,85), (25,90), (30,80), (30,85), (30,90), (35,90)} and its class-swap mirror, plus the registered pair's 5°-neighbourhood; those far corners lie OUTSIDE the narrowed sliders, and the 2026-12-16 1°-resolution card-layer measurement inside the declared corridor is enumerated in docs/tilings/ah-oct-50-70.md); interior pairs the engine's closure gate rejects answer with the honest message and the lattice kept, never a panic (the engine's own closure panics are caught at the card layer). Wallpaper group p4m (the checkerboard ornament retains the octagon grid's p4m point symmetry; the parity cell is a valid coloring period, not a rectangular relabeling); square lattice.",
        lattice: oct_cb::LATTICE_CB,
        group: WallpaperGroup::P4m,
        lattice_kind: LatticeKind::Square,
        params: &OCT_CB_PARAMS,
        angle_ids: &[THETA_A_ID, THETA_B_ID],
        build: build_oct_cb,
        cache: Mutex::new(Vec::new()),
    }
}

/// The parameterized interior-gated uniform dodecagon card
/// (`ah-dod-5`, id unchanged): uniform engine field angle over the
/// MEASURED interior-gate closing range (default 5°, the registered
/// shallow register).
pub fn ah_dod_5() -> AhParamCard {
    AhParamCard {
        id: "ah-dod-5",
        name: "Interior-gated Hankin θ-field on the truncated-hexagonal dodecagon grid (parametric θ, default 5°)",
        description: "Parametric conversion (2026-12-15 directive; id unchanged): truncated-hexagonal dodecagon grid (3.12.12 substrate, side-1 dodecagons, triangular lattice basis [(3/2+√3, 1+√3/2), (0, 2+√3)]) with every dodecagon edge midpoint's Hankin rays EXTENDED across the substrate at the EDITABLE SHALLOW uniform engine field angle θ (Kaplan θK = 90° − θ; δ = 0; DOD-ONLY midpoint policy — the gap triangles fire nothing), closed through the engine's INTERIOR-completeness gate at patch k = 3: the DEFAULT whole-box entry refuses these shallow fields on a constant rim of greedy steal-chains (the mechanism that refused ah-oct-k70/ah-oct-k80 before their rescue), while the interior pairs every ray. The declared range IS the measured interior-gate closing corridor (2026-12-15 sweep battery, 0.5° ladder over [0.5°, 90°]: 179 of 180 points close; the single measured refusal is θ = 60.0°, an exact-lattice-direction degeneracy flanked by closers at 59.5°/60.5° — the brief's declaration rule for this card). Default θ = 5° (θK = 85°) reproduces the landed ah-dod-5 register byte-identically: nine orbit faces — eight hexagons plus the 24-gon dodecagon interior — with Σ = |det| = 6+7√3/2 to 2 ulp, corner histogram {6: 8, 24: 1}. Measured never-clean at δ = 60. Any angle the interior gate refuses — θ = 60.0° on the ladder, or any off-ladder refusal — answers with the honest message and the lattice kept, never a panic. Wallpaper group p6m; hexagonal lattice. Unproven.",
        lattice: dod_rescue::LAT_A,
        group: WallpaperGroup::P6m,
        lattice_kind: LatticeKind::Hexagonal,
        params: &DOD5_PARAMS,
        angle_ids: &[THETA_ID],
        build: build_dod5,
        cache: Mutex::new(Vec::new()),
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use crate::families::islamic::hankin_hex_field_ah5;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::geometry::BBox;

    /// The coverage window: wide enough to hold several lattice cells of
    /// every card (the widest basis here is the column lattice's 2L).
    fn region() -> BBox {
        BBox::new(Vec2::new(-5.0, -4.0), Vec2::new(9.0, 8.0))
    }

    // The standard 3-test coverage contract (covers_region / rotated_scaled
    // / deterministic) over each parametric card's OWN generate — the cards
    // are not `lattice_tilings()` roster members (a roster entry is a baked
    // `LatticeTiling`), so the trio runs here instead. At the defaults every
    // card closes; the checks also catch any culling regression in the
    // delegation.

    #[test]
    fn ah_oct_25_covers_region() {
        check_covers(&ah_oct_25(), "ah-oct-25", region());
    }

    #[test]
    fn ah_oct_25_rotated_scaled() {
        check_rotated(&ah_oct_25(), "ah-oct-25", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_oct_25_deterministic() {
        check_det(&ah_oct_25(), "ah-oct-25", region());
    }

    #[test]
    fn ah_oct_k70_covers_region() {
        check_covers(&ah_oct_k70(), "ah-oct-k70", region());
    }

    #[test]
    fn ah_oct_k70_rotated_scaled() {
        check_rotated(&ah_oct_k70(), "ah-oct-k70", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_oct_k70_deterministic() {
        check_det(&ah_oct_k70(), "ah-oct-k70", region());
    }

    #[test]
    fn ah_oct_col_50_70_covers_region() {
        check_covers(&ah_oct_col_50_70(), "ah-oct-col-50-70", region());
    }

    #[test]
    fn ah_oct_col_50_70_rotated_scaled() {
        check_rotated(&ah_oct_col_50_70(), "ah-oct-col-50-70", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_oct_col_50_70_deterministic() {
        check_det(&ah_oct_col_50_70(), "ah-oct-col-50-70", region());
    }

    #[test]
    fn ah_hsq_60_60_covers_region() {
        check_covers(&ah_hsq_60_60(), "ah-hsq-60-60", region());
    }

    #[test]
    fn ah_hsq_60_60_rotated_scaled() {
        check_rotated(&ah_hsq_60_60(), "ah-hsq-60-60", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_hsq_60_60_deterministic() {
        check_det(&ah_hsq_60_60(), "ah-hsq-60-60", region());
    }

    #[test]
    fn ah_check_45_60_covers_region() {
        check_covers(&ah_check_45_60(), "ah-check-45-60", region());
    }

    #[test]
    fn ah_check_45_60_rotated_scaled() {
        check_rotated(&ah_check_45_60(), "ah-check-45-60", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_check_45_60_deterministic() {
        check_det(&ah_check_45_60(), "ah-check-45-60", region());
    }

    // ------------------------------------------------- wave-2 contract
    //
    // The standard 3-test trio per wave-2 card (same rationale as wave
    // 1: the cards are not `lattice_tilings()` roster members), then the
    // absorbed-register identity battery: every absorbed register's cell
    // list compared BIT-FOR-BIT against the original fixed constructor
    // (the pre-merge card), and every default register against the
    // retained card's pre-merge constructor. Cell has no PartialEq —
    // exact vertex-bit comparison is the kit convention.

    /// Bit-identity of two cell lists (seed + every vertex bit).
    fn cells_bit_identical(a: &[Cell], b: &[Cell]) -> bool {
        a.len() == b.len()
            && a.iter().zip(b).all(|(ca, cb)| {
                ca.seed == cb.seed
                    && ca.poly.pts.len() == cb.poly.pts.len()
                    && ca.poly.pts.iter().zip(&cb.poly.pts).all(|(va, vb)| {
                        va.x.to_bits() == vb.x.to_bits() && va.y.to_bits() == vb.y.to_bits()
                    })
            })
    }

    /// Build at `angles` or fail the test with the refusal named.
    fn built_at(build: fn(&[f64]) -> Option<Vec<Cell>>, angles: &[f64]) -> Vec<Cell> {
        build(angles).unwrap_or_else(|| panic!("refused at {angles:?}"))
    }

    #[test]
    fn ah_col_35_60_covers_region() {
        check_covers(&ah_col_35_60(), "ah-col-35-60", region());
    }

    #[test]
    fn ah_col_35_60_rotated_scaled() {
        check_rotated(&ah_col_35_60(), "ah-col-35-60", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_col_35_60_deterministic() {
        check_det(&ah_col_35_60(), "ah-col-35-60", region());
    }

    #[test]
    fn ah_col_35_60_identity_default_and_absorbed() {
        // Default register (35, 60) vs the retained pre-merge card.
        let retained = ah6::ah_col_35_60();
        assert!(cells_bit_identical(
            &built_at(build_colk_pair, &[35.0, 60.0]),
            &retained.cells
        ));
        // Absorbed ah-col-20-80 (the former ah5 card) at (20, 80) —
        // bit-identical through the shared ah6 entry (the group-1
        // congruence, pinned by the measurement probe too).
        let absorbed = hankin_hex_field_ah5::hankin_hex_field_ah5();
        assert!(cells_bit_identical(
            &built_at(build_colk_pair, &[20.0, 80.0]),
            &absorbed.cells
        ));
    }

    #[test]
    fn ah_3col_45_60_67p5_covers_region() {
        check_covers(&ah_3col_45_60_67p5(), "ah-3col-45-60-67p5", region());
    }

    #[test]
    fn ah_3col_45_60_67p5_rotated_scaled() {
        check_rotated(&ah_3col_45_60_67p5(), "ah-3col-45-60-67p5", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_3col_45_60_67p5_deterministic() {
        check_det(&ah_3col_45_60_67p5(), "ah-3col-45-60-67p5", region());
    }

    #[test]
    fn ah_3col_45_60_67p5_identity_default_and_absorbed() {
        let retained = hex_field::ah_3col_45_60_67p5();
        assert!(cells_bit_identical(
            &built_at(build_colk_triple, &[45.0, 60.0, 67.5]),
            &retained.cells
        ));
        let absorbed = hex_field::ah_3col_30_45_60();
        assert!(cells_bit_identical(
            &built_at(build_colk_triple, &[30.0, 45.0, 60.0]),
            &absorbed.cells
        ));
    }

    #[test]
    fn ah_col_45_60_covers_region() {
        check_covers(&ah_col_45_60(), "ah-col-45-60", region());
    }

    #[test]
    fn ah_col_45_60_rotated_scaled() {
        check_rotated(&ah_col_45_60(), "ah-col-45-60", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_col_45_60_deterministic() {
        check_det(&ah_col_45_60(), "ah-col-45-60", region());
    }

    #[test]
    fn ah_col_45_60_identity_default_and_absorbed() {
        let retained = hex_field::ah_col_45_60();
        assert!(cells_bit_identical(
            &built_at(build_col_field, &[45.0, 60.0]),
            &retained.cells
        ));
        let absorbed = hex_field::ah_col_30_60();
        assert!(cells_bit_identical(
            &built_at(build_col_field, &[30.0, 60.0]),
            &absorbed.cells
        ));
    }

    #[test]
    fn ah_dod_45_covers_region() {
        check_covers(&ah_dod_45(), "ah-dod-45", region());
    }

    #[test]
    fn ah_dod_45_rotated_scaled() {
        check_rotated(&ah_dod_45(), "ah-dod-45", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dod_45_deterministic() {
        check_det(&ah_dod_45(), "ah-dod-45", region());
    }

    #[test]
    fn ah_dod_45_identity_default_and_absorbed() {
        let retained = dod_field::ah_dod_45();
        assert!(cells_bit_identical(&built_at(build_dod_a, &[45.0]), &retained.cells));
        let absorbed_16 = dod_field::ah_dod_16();
        assert!(cells_bit_identical(&built_at(build_dod_a, &[16.0]), &absorbed_16.cells));
        let absorbed_72 = dod_field::ah_dod_72();
        assert!(cells_bit_identical(&built_at(build_dod_a, &[72.0]), &absorbed_72.cells));
    }

    #[test]
    fn ah_dod_b_45_covers_region() {
        check_covers(&ah_dod_b_45(), "ah-dod-b-45", region());
    }

    #[test]
    fn ah_dod_b_45_rotated_scaled() {
        check_rotated(&ah_dod_b_45(), "ah-dod-b-45", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dod_b_45_deterministic() {
        check_det(&ah_dod_b_45(), "ah-dod-b-45", region());
    }

    #[test]
    fn ah_dod_b_45_identity_default_and_absorbed() {
        let retained = dod_field::ah_dod_b_45();
        assert!(cells_bit_identical(&built_at(build_dod_b, &[45.0]), &retained.cells));
        let absorbed = dod_field::ah_dod_b_16();
        assert!(cells_bit_identical(&built_at(build_dod_b, &[16.0]), &absorbed.cells));
    }

    #[test]
    fn ah_dec_72_covers_region() {
        check_covers(&ah_dec_72(), "ah-dec-72", region());
    }

    #[test]
    fn ah_dec_72_rotated_scaled() {
        check_rotated(&ah_dec_72(), "ah-dec-72", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dec_72_deterministic() {
        check_det(&ah_dec_72(), "ah-dec-72", region());
    }

    #[test]
    fn ah_dec_72_identity_default_and_absorbed() {
        let retained = dec_field::ah_dec_72();
        assert!(cells_bit_identical(&built_at(build_dec, &[72.0]), &retained.cells));
        let absorbed_20 = dec_field::ah_dec_20();
        assert!(cells_bit_identical(&built_at(build_dec, &[20.0]), &absorbed_20.cells));
        let absorbed_45 = dec_field::ah_dec_45();
        assert!(cells_bit_identical(&built_at(build_dec, &[45.0]), &absorbed_45.cells));
        let absorbed_85 = dec_field::ah_dec_85();
        assert!(cells_bit_identical(&built_at(build_dec, &[85.0]), &absorbed_85.cells));
    }

    #[test]
    fn ah_dec_20_72_covers_region() {
        check_covers(&ah_dec_20_72(), "ah-dec-20-72", region());
    }

    #[test]
    fn ah_dec_20_72_rotated_scaled() {
        check_rotated(&ah_dec_20_72(), "ah-dec-20-72", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dec_20_72_deterministic() {
        check_det(&ah_dec_20_72(), "ah-dec-20-72", region());
    }

    #[test]
    fn ah_dec_20_72_identity_default_and_absorbed() {
        let retained = dec_field::ah_dec_20_72();
        assert!(cells_bit_identical(
            &built_at(build_dec_cb, &[20.0, 72.0]),
            &retained.cells
        ));
        let absorbed_45_72 = dec_field::ah_dec_45_72();
        assert!(cells_bit_identical(
            &built_at(build_dec_cb, &[45.0, 72.0]),
            &absorbed_45_72.cells
        ));
        let absorbed_85_20 = dec_field::ah_dec_85_20();
        assert!(cells_bit_identical(
            &built_at(build_dec_cb, &[85.0, 20.0]),
            &absorbed_85_20.cells
        ));
    }

    #[test]
    fn ah_dec_k75_covers_region() {
        check_covers(&ah_dec_k75(), "ah-dec-k75", region());
    }

    #[test]
    fn ah_dec_k75_rotated_scaled() {
        check_rotated(&ah_dec_k75(), "ah-dec-k75", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dec_k75_deterministic() {
        check_det(&ah_dec_k75(), "ah-dec-k75", region());
    }

    #[test]
    fn ah_dec_k75_identity_default_and_absorbed() {
        let retained = dec_field::ah_dec_k75();
        assert!(cells_bit_identical(&built_at(build_dec_k, &[75.0]), &retained.cells));
        let absorbed_80 = dec_field::ah_dec_k80();
        assert!(cells_bit_identical(&built_at(build_dec_k, &[80.0]), &absorbed_80.cells));
        let absorbed_85 = dec_field::ah_dec_k85();
        assert!(cells_bit_identical(&built_at(build_dec_k, &[85.0]), &absorbed_85.cells));
    }

    #[test]
    fn ah_oct_50_70_covers_region() {
        check_covers(&ah_oct_50_70(), "ah-oct-50-70", region());
    }

    #[test]
    fn ah_oct_50_70_rotated_scaled() {
        check_rotated(&ah_oct_50_70(), "ah-oct-50-70", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_oct_50_70_deterministic() {
        check_det(&ah_oct_50_70(), "ah-oct-50-70", region());
    }

    #[test]
    fn ah_oct_50_70_identity_default() {
        let retained = oct_cb::ah_oct_50_70();
        assert!(cells_bit_identical(
            &built_at(build_oct_cb, &[50.0, 70.0]),
            &retained.cells
        ));
    }

    #[test]
    fn ah_dod_5_covers_region() {
        check_covers(&ah_dod_5(), "ah-dod-5", region());
    }

    #[test]
    fn ah_dod_5_rotated_scaled() {
        check_rotated(&ah_dod_5(), "ah-dod-5", region(), 0.7, 30.0);
    }

    #[test]
    fn ah_dod_5_deterministic() {
        check_det(&ah_dod_5(), "ah-dod-5", region());
    }

    #[test]
    fn ah_dod_5_identity_default() {
        let retained = dod_rescue::ah_dod_5();
        assert!(cells_bit_identical(&built_at(build_dod5, &[5.0]), &retained.cells));
    }
}
