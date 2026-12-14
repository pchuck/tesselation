//! Parametric θ-field cards: the five θ-field register families consoli-
//! dated (user directive 2026-12-06) into single cards whose contact an-
//! gles are editable parameters instead of baked-in register constants.
//!
//! Consolidation map (22 registered cards → 5 parametric cards; every
//! removed register's exact geometry stays reachable at the merged card's
//! grid angles — the builders call the SAME measured engine entries with
//! the same angles, so renders at a register's angles are byte-identical
//! to the removed register's):
//!
//! | merged card (retained id)  | angles (params)                          | former registers |
//! |----------------------------|------------------------------------------|------------------|
//! | `ah-oct-25`                | θe `theta` 25..85 step 5 (default 25)    | `ah-oct-25..85` (13) |
//! | `ah-oct-k70`               | θK `theta_k` 70..80 step 10 (default 70) | `ah-oct-k70/k80` |
//! | `ah-oct-col-50-70`         | θe `theta_a`/`theta_b` 0..90 (50°/70°)   | `ah-oct-col-50-70/45-65` |
//! | `ah-hsq-60-60`             | θK `theta_k_hex`/`theta_k_sq` (60°/60°)  | `ah-hsq-60-60/60-90` |
//! | `ah-check-45-60`           | θK `theta_k_island`/`theta_k_ring` (45°/60°) | `ah-check-30-60/45-60/20-80` |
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
/// per-class engine field angles. This is the card whose closure gate
/// rejects most of the declared square: measured 2026-12-07 the coarse
/// sweep closes at (50, 70), (45, 65), (55, 70) and (30, 80) and refuses
/// at (0, 0), (15, 45), (20, 80), (50, 65), (60, 60), (70, 70), (90, 0)
/// and (90, 90).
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
/// 55–57/59), so no sub-rectangle of the window closes wholesale. The
/// declared bounds stay 0..90 (the [`HEX_PARAMS`] precedent): the
/// corridor is a measurement, not a range constraint — out-of-corridor
/// pairs refuse with the named honest message. Grid parity: the sweep
/// walked θa ODD × θb EVEN on the 2° grid; the complementary parity is
/// unmeasured here — the known even-θa closer (30, 80), the default
/// (50, 70) and the odd-θb closer (45, 65) sit outside this window.
pub const COL_PARAMS: [ParamSpec; 4] = [
    SIMILARITY_PARAMS[0],
    SIMILARITY_PARAMS[1],
    ParamSpec::float(THETA_A_ID, "θa (engine field angle, deg)", 0.0, 90.0, 5.0, 50.0),
    ParamSpec::float(THETA_B_ID, "θb (engine field angle, deg)", 0.0, 90.0, 5.0, 70.0),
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
/// engine field angles editable over [0°, 90°]; measured closing pairs
/// (50, 70) — the default, byte-identical to the landed `ah-oct-col-50-70`
/// — and (45, 65) (the removed `ah-oct-col-45-65`, reachable at params).
/// Wallpaper group pmm, rectangular lattice ⟨(2L,0),(0,L)⟩.
pub fn ah_oct_col_50_70() -> AhParamCard {
    AhParamCard {
        id: "ah-oct-col-50-70",
        name: "Extended-ray Hankin θ-field on the octagon columns (parametric θa/θb, defaults 50°/70°)",
        description: "Parametric consolidation (2026-12-06 directive) of the two column cards ah-oct-col-50-70/45-65: the 4.8.8 octagon grid two-colored by the vertical-column parity m mod 2 (rectangular period cell ⟨(2L,0),(0,L)⟩, L = 1+√2, det = 2(3+2√2)) with the per-class extended-ray engine field angles EDITABLE over [0°, 90°]: class 0 (even columns) fires at θa and class 1 (odd columns) at θb (Kaplan contacts 90° − θa/90° − θb; gap squares carry no rays of their own). Defaults θa = 50°, θb = 70° reproduce the landed ah-oct-col-50-70 register byte-identically; the removed ah-oct-col-45-65 geometry is reachable at θa = 45°, θb = 65°. Σ orbit areas = |det| exactly at every closing pair; other pairs are judged by the engine's closure gate and refused with an honest message, never a panic. Wallpaper group pmm (the column coloring breaks p4m); rectangular lattice.",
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

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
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
}
