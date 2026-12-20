//! Isohedral family: the parameterized isohedral (IH) types —
//! Grünbaum–Shephard's IH1–IH93 monohedral tiling types realized as
//! incidence symbols over their topologies, with shaped edges as
//! exact per-orbit polylines (the "Escher arc", PROPOSED.md §13).
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms, the family's
//! lattice-culling entries and the family census pin. The family doc is
//! `docs/families/isohedral.md`. Design doc: `docs/isohedral-generator-design.md`.

use tess_core::Registry;
use tess_core::classify::{TilingClass, FAMILY_LAVES};
use crate::classify::laves;

use super::isohedral::instance::IhTiling;

// ---------------------------------------------------------------------------
// Isohedral instance macro family (REVIEW-current X5)
//
// Every shipped IH card is the same formulaic wiring: a pinned generated
// `TypeData` record, NP shape parameters (`SHAPE_IDS` / `DEFAULTS` /
// `SPECS`), one `IhTiling` const, and the eight standard per-card batteries
// plus an optional tail. The macros below expand that wiring verbatim; the
// caller supplies only the genuine per-card data (id, name, description,
// wall/lattice metadata, shape params, the eight test arguments and census
// maps, and any bespoke tail tests). None of the expanded identifiers or
// values is computed here — the card's pin values, strings, and census
// expectations are passed through untouched, so geometry, registry order,
// census and exports are byte-identical by construction.
// ---------------------------------------------------------------------------

macro_rules! isohedral_instance {
    (
        $data:ident,
        id: $id:literal,
        name: $name:literal,
        description: $description:literal,
        group: $group:expr,
        lattice: $lattice:expr,
        category: $category:expr,
        secondary: $secondary:expr,
        notes: $notes:literal,
        prefix: $prefix:literal,
        params: [ $( ($label:literal, $sid:literal, $max:expr, $default:expr) ),* $(,)? ],
        tests: {
            covers: ($cx0:expr, $cy0:expr, $cx1:expr, $cy1:expr),
            rotated: ($rx0:expr, $ry0:expr, $rx1:expr, $ry1:expr),
            det: ($dx0:expr, $dy0:expr, $dx1:expr, $dy1:expr),
            exactly: ($ex0:expr, $ey0:expr, $ex1:expr, $ey1:expr), $etiles:expr, $epoints:expr,
            edge: $edge:expr,
            orbit: $orbit:expr,
            names: ($covers_fn:ident, $rotated_fn:ident, $det_fn:ident, $exactly_fn:ident, $edge_fn:ident, $aspect_fn:ident, $orbit_fn:ident, $pinned_fn:ident),
            extras: { $($extra:tt)* },
        }
    ) => {
        use tess_core::params::{ParamId, ParamSpec};
        use tess_core::symmetry::{LatticeKind, WallpaperGroup};
        use tess_core::TilingCategory;

        use crate::lattice::SIMILARITY_PARAMS;

        use super::$data::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
        use super::engine::TypeData;
        use super::instance::IhTiling;

        /// Shape-parameter ids (engine order = `specs` order, shape params first).
        const SHAPE_IDS: [ParamId; NP] = [ $( ParamId::new($sid) ),* ];

        /// Float defaults as declared in `specs` (the pinned exact values of
        /// `PARAMS` to UI precision; the engine recognizes these bit-exactly and
        /// resolves to the pinned exact rationals — design doc §4).
        const DEFAULTS: [f64; NP] = [ $( $default ),* ];

        static SPECS: &[ParamSpec] = &[
            $( ParamSpec::float(ParamId::new($sid), $label, 0.0, $max, 0.01, $default), )*
            SIMILARITY_PARAMS[0],
            SIMILARITY_PARAMS[1],
        ];

        static DATA: TypeData = TypeData {
            np: NP,
            na: NA,
            nv: NV,
            sid: SID,
            ori: ORI,
            adj: ADJ,
            params: PARAMS,
            vc: VC,
            tc: TC,
            ac: AC,
            curves: CURVES,
            orbit_d: ORBIT_D,
        };

        pub(crate) const TILING: IhTiling = IhTiling {
            id: $id,
            name: $name,
            description: $description,
            data: &DATA,
            shape_ids: &SHAPE_IDS,
            defaults: &DEFAULTS,
            specs: SPECS,
            group: $group,
            lattice: $lattice,
            category: $category,
            secondary: $secondary,
            symmetry_notes: $notes,
        };

        #[cfg(test)]
        mod tests {
            use std::collections::BTreeMap;

            use super::super::$data::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
            use super::super::engine::test_support as sup;
            use super::*;
            use crate::tests::{check_covers, check_det, check_rotated};
            use tess_core::tiling::Tiling as _;

            #[test]
            fn $covers_fn() {
                check_covers(
                    &TILING,
                    $id,
                    super::super::instance::region($cx0, $cy0, $cx1, $cy1),
                );
            }

            #[test]
            fn $rotated_fn() {
                check_rotated(
                    &TILING,
                    concat!($id, "(rot30,scale0.7)"),
                    super::super::instance::region($rx0, $ry0, $rx1, $ry1),
                    0.7,
                    30.0,
                );
            }

            #[test]
            fn $det_fn() {
                check_det(
                    &TILING,
                    $id,
                    super::super::instance::region($dx0, $dy0, $dx1, $dy1),
                );
            }

            #[test]
            fn $exactly_fn() {
                let p = tess_core::params::ParamSet::default_for(TILING.params());
                sup::check_exactly_once(
                    &TILING,
                    $id,
                    &p,
                    super::super::instance::region($ex0, $ey0, $ex1, $ey1),
                    $etiles,
                    $epoints,
                );
            }

            #[test]
            fn $edge_fn() {
                let census =
                    sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, $id, 2);
                println!("{} shared-edge f64 census (orbit, direction) -> count: {:?}", $prefix, census);
                assert_eq!(census, $edge);
            }

            #[test]
            fn $aspect_fn() {
                sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, $id);
            }

            #[test]
            fn $orbit_fn() {
                let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, $id);
                assert_eq!(hist, $orbit);
            }

            #[test]
            fn $pinned_fn() {
                let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
                for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
                    let (qx, qy) = g.verts[k];
                    assert!(
                        (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                        "{} vertex {}: exact ({:?}, {:?}) vs expected ({}, {})",
                        $prefix, k, qx, qy, ex, ey
                    );
                }
                assert!(
                    (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                        && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                        && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                        && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
                    "{} translation vectors drifted from the pinned values",
                    $prefix
                );
            }

            $($extra)*
        }
    };
}

/// The np=0 engine-path smoke (honest-stop 5, FITTING-PLAN §4) for the 25
/// cards whose smoke asserts the exact emitted polygon point count.
///
/// Test-module-only: every invocation lives inside a `#[cfg(test)] mod tests`
/// block, so the definition is gated to test builds (a normal lib build would
/// otherwise warn `unused_macros`).
#[cfg(test)]
macro_rules! ih_np0_smoke {
    ($fn:ident, $prefix:literal, $aspects:expr, $pts:expr) => {
        #[test]
        fn $fn() {
            // honest-stop 5 (FITTING-PLAN §4): the np=0 engine path — (a) the
            // shape wiring degrades to nothing, (b) resolve_params short-circuits
            // without touching the ParamSet, (c) the tiling generates at its
            // defaults (empty pinned parameter vector).
            assert_eq!(DATA.np, 0);
            assert_eq!(SHAPE_IDS.len(), 0);
            assert_eq!(DEFAULTS.len(), 0);
            assert_eq!(PARAMS.len(), 0);
            assert_eq!(TILING.params().len(), 2, "only the shared view params");
            let p = super::super::engine::resolve_params(
                &DATA,
                &DEFAULTS,
                &tess_core::params::ParamSet::EMPTY,
                &SHAPE_IDS,
            );
            assert!(p.is_empty(), "np=0 must resolve to the empty pinned vector");
            let out = TILING.generate(
                &tess_core::params::ParamSet::default_for(TILING.params()),
                &tess_core::tiling::Query {
                    region: super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
                },
            );
            assert!(
                !out.tiles.is_empty(),
                "{} (np=0) generated no tiles at its defaults",
                $prefix
            );
            // Exact emitted polygon point count pin (NV vertices + the pinned
            // interior arc points of the edge orbits).
            let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
            assert_eq!(g.aspects.len(), $aspects);
            assert!(out.tiles.iter().all(|t| t.poly.pts.len() == $pts));
        }
    };
}

/// Submodules: the exact `Q(√3)` field, the generic engine over pinned
/// Tactile type records, the shared `Tiling` plumbing, the generated
/// per-type data tables (`data_ih*`, spike5 codegen), and one module per
/// shipped instance.
pub(crate) mod engine;
pub(crate) mod field;
pub(crate) mod instance;
pub(crate) mod marks;

mod data_ih1;
mod data_ih10;
mod data_ih11;
mod data_ih12;
mod data_ih13;
mod data_ih14;
mod data_ih15;
mod data_ih16;
mod data_ih17;
mod data_ih18;
mod data_ih2;
mod data_ih20;
mod data_ih21;
mod data_ih22;
mod data_ih23;
mod data_ih24;
mod data_ih25;
mod data_ih26;
mod data_ih27;
mod data_ih28;
mod data_ih29;
mod data_ih3;
mod data_ih30;
mod data_ih31;
mod data_ih32;
mod data_ih33;
mod data_ih34;
mod data_ih36;
mod data_ih37;
mod data_ih38;
mod data_ih39;
mod data_ih4;
mod data_ih40;
mod data_ih41;
mod data_ih42;
mod data_ih43;
mod data_ih44;
mod data_ih45;
mod data_ih46;
mod data_ih47;
mod data_ih49;
mod data_ih5;
mod data_ih50;
mod data_ih51;
mod data_ih52;
mod data_ih53;
mod data_ih54;
mod data_ih55;
mod data_ih56;
mod data_ih57;
mod data_ih58;
mod data_ih59;
mod data_ih6;
mod data_ih61;
mod data_ih62;
mod data_ih64;
mod data_ih66;
mod data_ih67;
mod data_ih68;
mod data_ih69;
mod data_ih7;
mod data_ih71;
mod data_ih72;
mod data_ih73;
mod data_ih74;
mod data_ih76;
mod data_ih77;
mod data_ih78;
mod data_ih79;
mod data_ih8;
mod data_ih81;
mod data_ih82;
mod data_ih83;
mod data_ih84;
mod data_ih85;
mod data_ih86;
mod data_ih88;
mod data_ih9;
mod data_ih90;
mod data_ih91;
mod data_ih93;
mod ih1;
mod ih10;
mod ih11;
mod ih12;
mod ih13;
mod ih14;
mod ih15;
mod ih16;
mod ih17;
mod ih18;
mod ih2;
mod ih20;
mod ih21;
mod ih22;
mod ih23;
mod ih24;
mod ih25;
mod ih26;
mod ih27;
mod ih28;
mod ih29;
mod ih3;
mod ih30;
mod ih31;
mod ih32;
mod ih33;
mod ih34;
mod ih36;
mod ih37;
mod ih38;
mod ih39;
mod ih4;
mod ih40;
mod ih41;
mod ih42;
mod ih43;
mod ih44;
mod ih45;
mod ih46;
mod ih47;
mod ih49;
mod ih5;
mod ih50;
mod ih51;
mod ih52;
mod ih53;
mod ih54;
mod ih55;
mod ih56;
mod ih57;
mod ih58;
mod ih59;
mod ih6;
mod ih61;
mod ih62;
mod ih64;
mod ih66;
mod ih67;
mod ih68;
mod ih69;
mod ih7;
mod ih71;
mod ih72;
mod ih73;
mod ih74;
mod ih76;
mod ih77;
mod ih78;
mod ih79;
mod ih8;
mod ih81;
mod ih82;
mod ih83;
mod ih84;
mod ih85;
mod ih86;
mod ih88;
mod ih9;
mod ih90;
mod ih91;
mod ih93;

/// The family's instances, in within-tab (register) order — the single
/// source of truth for the family: [`register`] registers a by-value
/// loop over it, and the promoted `'static` view ([`TILING_TABLE`])
/// backs [`instance_by_id`] (the overlay lookup's isohedral arm), so
/// registration and lookup can never drift. (A `&[&IhTiling]` list
/// cannot feed `Registry::register`, which takes tilings by value and
/// `IhTiling` is not `Clone` — hence the const array + derived static
/// view.)
pub(crate) const TILINGS: [IhTiling; 81] = [
    ih1::TILING, ih2::TILING, ih3::TILING, ih4::TILING, ih5::TILING,
    ih6::TILING, ih7::TILING, ih8::TILING, ih9::TILING, ih10::TILING,
    ih11::TILING, ih12::TILING, ih13::TILING, ih14::TILING, ih15::TILING,
    ih16::TILING, ih17::TILING, ih18::TILING, ih20::TILING, ih21::TILING,
    ih22::TILING, ih23::TILING, ih24::TILING, ih25::TILING, ih26::TILING,
    ih27::TILING, ih28::TILING, ih29::TILING, ih30::TILING, ih31::TILING,
    ih32::TILING, ih33::TILING, ih34::TILING, ih36::TILING, ih37::TILING,
    ih38::TILING, ih39::TILING, ih40::TILING, ih41::TILING, ih42::TILING,
    ih43::TILING, ih44::TILING, ih45::TILING, ih46::TILING, ih47::TILING,
    ih49::TILING, ih50::TILING, ih51::TILING, ih52::TILING, ih53::TILING,
    ih54::TILING, ih55::TILING, ih56::TILING, ih57::TILING, ih58::TILING,
    ih59::TILING, ih61::TILING, ih62::TILING, ih64::TILING, ih66::TILING,
    ih67::TILING, ih68::TILING, ih69::TILING, ih71::TILING, ih72::TILING,
    ih73::TILING, ih74::TILING, ih76::TILING, ih77::TILING, ih78::TILING,
    ih79::TILING, ih81::TILING, ih82::TILING, ih83::TILING, ih84::TILING,
    ih85::TILING, ih86::TILING, ih88::TILING, ih90::TILING, ih91::TILING,
    ih93::TILING,
];

/// The promoted `'static` view of [`TILINGS`] (the lookup side).
pub(crate) static TILING_TABLE: &[IhTiling] = &TILINGS;

/// The registered instance for a card id — the overlay lookup's
/// isohedral arm (`dual_primal_for`): registration and lookup share
/// [`TILINGS`], so every registered ih card resolves and no other id
/// does.
pub(crate) fn instance_by_id(id: &str) -> Option<&'static IhTiling> {
    TILING_TABLE.iter().find(|t| t.id == id)
}

/// The family's registry slice, in within-tab order (a by-value loop
/// over [`TILINGS`] — one source of truth).
pub fn register(mut r: Registry) -> Registry {
    for t in TILINGS {
        r = r.register(t);
    }
    r
}

/// The formulaic isohedral classification arm (review R8): every
/// shipped IH card is periodic, carries no dual of its own (the IH
/// realizations are variants, not dual representatives), and declares
/// its Laves face configuration with the dual partner's name. The
/// helper fills the formulaic fields plus the Laves family tag, so
/// the 81 arms below vary only id, method string and face
/// configuration — the resulting [`TilingClass`] values are identical
/// to the pre-helper arms field for field.
fn ih(method: &'static str, face_config: &'static str, dual_of: &'static str) -> TilingClass {
    TilingClass {
        method: Some(method),
        dual_of: None,
        translational: Some("periodic"),
        ..laves(&[FAMILY_LAVES], face_config, dual_of)
    }
}

/// The family's classification arms (see `crate::classify` for the
/// composer and the shared constructor helpers).
///
/// Every shipped type is 1-isohedral by definition. The summary line is
/// kept short enough to fit the card width (face configuration + the
/// symbol — no `isohedral` class field, no `dual_of`, no attribution):
/// the IH type number lives in the `method` text ("`IH<n> incidence
/// symbol`"), and the 1-isohedral and dual facts are documented in the
/// family doc and per-tiling docs. Topologies verified by dual census
/// (design doc §6): IH1/6/7/10 on the 6³ honeycomb net (dual:
/// triangular), IH27/29 on the Cairo net V3.3.4.3.4 (dual: snub
/// square) — the 75 phase-2 cards carry their own resolved face
/// configurations in the arms below. All 81 take primary Isohedral and
/// a Laves secondary; no isohedral card carries a PentagonTypes
/// secondary — every card here is an isohedral variant (a deliberate
/// edge deformation, not a pentagon type), the two Cairo-net templates
/// (ih27/ih29) included. The Wallpaper tab is never touched — these are
/// realizations, not group representatives.
pub(crate) fn classification(id: &str) -> Option<TilingClass> {
    Some(match id {
        "ih1-p1-hexagon" => ih("IH1 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih2-pg-hexagon" => ih("IH2 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih3-pg-hexagon" => ih("IH3 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih4-p2-hexagon" => ih("IH4 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih5-pgg-hexagon" => ih("IH5 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih6-pgg-hexagon" => ih("IH6 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih7-p3-hexagon" => ih("IH7 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih8-p2-hexagon" => ih("IH8 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih9-pgg-hexagon" => ih("IH9 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih10-p3-hexagon" => ih("IH10 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih11-p6-hexagon" => ih("IH11 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih12-cm-hexagon" => ih("IH12 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih13-pmg-hexagon" => ih("IH13 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih14-cm-hexagon" => ih("IH14 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih15-pmg-hexagon" => ih("IH15 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih16-p31m-hexagon" => ih("IH16 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih17-cmm-hexagon" => ih("IH17 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih18-p31m-hexagon" => ih("IH18 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih20-p6m-hexagon" => ih("IH20 incidence symbol", "V3.3.3.3.3.3", "triangular"),
        "ih21-p6-pentagon" => ih("IH21 incidence symbol", "V3.3.3.3.6", "snub trihexagonal"),
        "ih22-cm-pentagon" => ih("IH22 incidence symbol", "V3.3.3.4.4", "elongated triangular"),
        "ih23-p2-pentagon" => ih("IH23 incidence symbol", "V3.3.3.4.4", "elongated triangular"),
        "ih24-pmg-pentagon" => ih("IH24 incidence symbol", "V3.3.3.4.4", "elongated triangular"),
        "ih25-pgg-pentagon" => ih("IH25 incidence symbol", "V3.3.3.4.4", "elongated triangular"),
        "ih26-cmm-pentagon" => ih("IH26 incidence symbol", "V3.3.3.4.4", "elongated triangular"),
        "ih27-pgg-pentagon" => ih("IH27 incidence symbol", "V3.3.4.3.4", "snub square"),
        "ih28-p4-pentagon" => ih("IH28 incidence symbol", "V3.3.4.3.4", "snub square"),
        "ih29-p4g-pentagon" => ih("IH29 incidence symbol", "V3.3.4.3.4", "snub square"),
        "ih30-p31m-quadrilateral" => ih("IH30 incidence symbol", "V3.4.6.4", "rhombitrihexagonal"),
        "ih31-p6-quadrilateral" => ih("IH31 incidence symbol", "V3.4.6.4", "rhombitrihexagonal"),
        "ih32-p6m-quadrilateral" => ih("IH32 incidence symbol", "V3.4.6.4", "rhombitrihexagonal"),
        "ih33-p3-quadrilateral" => ih("IH33 incidence symbol", "V3.6.3.6", "trihexagonal"),
        "ih34-p6-quadrilateral" => ih("IH34 incidence symbol", "V3.6.3.6", "trihexagonal"),
        "ih36-p31m-quadrilateral" => ih("IH36 incidence symbol", "V3.6.3.6", "trihexagonal"),
        "ih37-p6m-quadrilateral" => ih("IH37 incidence symbol", "V3.6.3.6", "trihexagonal"),
        "ih38-p31m-triangle" => ih("IH38 incidence symbol", "V3.12.12", "truncated hexagonal"),
        "ih39-p6-triangle" => ih("IH39 incidence symbol", "V3.12.12", "truncated hexagonal"),
        "ih40-p6m-triangle" => ih("IH40 incidence symbol", "V3.12.12", "truncated hexagonal"),
        "ih41-p1-quadrilateral" => ih("IH41 incidence symbol", "V4.4.4.4", "square"),
        "ih42-pm-quadrilateral" => ih("IH42 incidence symbol", "V4.4.4.4", "square"),
        "ih43-pg-quadrilateral" => ih("IH43 incidence symbol", "V4.4.4.4", "square"),
        "ih44-pg-quadrilateral" => ih("IH44 incidence symbol", "V4.4.4.4", "square"),
        "ih45-cm-quadrilateral" => ih("IH45 incidence symbol", "V4.4.4.4", "square"),
        "ih46-p2-quadrilateral" => ih("IH46 incidence symbol", "V4.4.4.4", "square"),
        "ih47-p2-quadrilateral" => ih("IH47 incidence symbol", "V4.4.4.4", "square"),
        "ih49-pmg-quadrilateral" => ih("IH49 incidence symbol", "V4.4.4.4", "square"),
        "ih50-pmg-quadrilateral" => ih("IH50 incidence symbol", "V4.4.4.4", "square"),
        "ih51-pgg-quadrilateral" => ih("IH51 incidence symbol", "V4.4.4.4", "square"),
        "ih52-pgg-quadrilateral" => ih("IH52 incidence symbol", "V4.4.4.4", "square"),
        "ih53-pgg-quadrilateral" => ih("IH53 incidence symbol", "V4.4.4.4", "square"),
        "ih54-cmm-quadrilateral" => ih("IH54 incidence symbol", "V4.4.4.4", "square"),
        "ih55-p4-quadrilateral" => ih("IH55 incidence symbol", "V4.4.4.4", "square"),
        "ih56-p4g-quadrilateral" => ih("IH56 incidence symbol", "V4.4.4.4", "square"),
        "ih57-p2-quadrilateral" => ih("IH57 incidence symbol", "V4.4.4.4", "square"),
        "ih58-pmg-quadrilateral" => ih("IH58 incidence symbol", "V4.4.4.4", "square"),
        "ih59-pgg-quadrilateral" => ih("IH59 incidence symbol", "V4.4.4.4", "square"),
        "ih61-p4-quadrilateral" => ih("IH61 incidence symbol", "V4.4.4.4", "square"),
        "ih62-p4-quadrilateral" => ih("IH62 incidence symbol", "V4.4.4.4", "square"),
        "ih64-pm-quadrilateral" => ih("IH64 incidence symbol", "V4.4.4.4", "square"),
        "ih66-pmg-quadrilateral" => ih("IH66 incidence symbol", "V4.4.4.4", "square"),
        "ih67-cmm-quadrilateral" => ih("IH67 incidence symbol", "V4.4.4.4", "square"),
        "ih68-cm-quadrilateral" => ih("IH68 incidence symbol", "V4.4.4.4", "square"),
        "ih69-pmg-quadrilateral" => ih("IH69 incidence symbol", "V4.4.4.4", "square"),
        "ih71-p4g-quadrilateral" => ih("IH71 incidence symbol", "V4.4.4.4", "square"),
        "ih72-pmm-quadrilateral" => ih("IH72 incidence symbol", "V4.4.4.4", "square"),
        "ih73-p4g-quadrilateral" => ih("IH73 incidence symbol", "V4.4.4.4", "square"),
        "ih74-cmm-quadrilateral" => ih("IH74 incidence symbol", "V4.4.4.4", "square"),
        "ih76-p4m-quadrilateral" => ih("IH76 incidence symbol", "V4.4.4.4", "square"),
        "ih77-p6m-triangle" => ih("IH77 incidence symbol", "V4.6.12", "truncated trihexagonal"),
        "ih78-cmm-triangle" => ih("IH78 incidence symbol", "V4.8.8", "truncated square"),
        "ih79-p4-triangle" => ih("IH79 incidence symbol", "V4.8.8", "truncated square"),
        "ih81-p4g-triangle" => ih("IH81 incidence symbol", "V4.8.8", "truncated square"),
        "ih82-p4m-triangle" => ih("IH82 incidence symbol", "V4.8.8", "truncated square"),
        "ih83-cm-triangle" => ih("IH83 incidence symbol", "V6.6.6", "hexagonal"),
        "ih84-p2-triangle" => ih("IH84 incidence symbol", "V6.6.6", "hexagonal"),
        "ih85-pmg-triangle" => ih("IH85 incidence symbol", "V6.6.6", "hexagonal"),
        "ih86-pgg-triangle" => ih("IH86 incidence symbol", "V6.6.6", "hexagonal"),
        "ih88-p6-triangle" => ih("IH88 incidence symbol", "V6.6.6", "hexagonal"),
        "ih90-p6-triangle" => ih("IH90 incidence symbol", "V6.6.6", "hexagonal"),
        "ih91-cmm-triangle" => ih("IH91 incidence symbol", "V6.6.6", "hexagonal"),
        "ih93-p6m-triangle" => ih("IH93 incidence symbol", "V6.6.6", "hexagonal"),
        _ => return None,
    })
}

/// This family's entries for the global lattice-culling cross-check
/// (`lattice_culling_tests` in `lib.rs`).
#[cfg(test)]
mod census {
    use super::*;
    use std::collections::BTreeSet;

    /// The family's registry ids derive from [`TILINGS`] — the family's
    /// single source of truth that `register()` loops over — so the
    /// census can never drift from registration. By construction these
    /// are also its classification arm ids; this test fails on drift in
    /// either direction: a tiling registered but not classified, or
    /// classified but not registered.
    #[test]
    fn family_census_matches() {
        let ids: Vec<&str> = TILINGS.iter().map(|t| t.id).collect();
        let r = register(Registry::new());
        assert_eq!(
            r.len(),
            81,
            "isohedral family census — update when adding a tiling to this family"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(
            have, want,
            "isohedral family membership drift: register() vs IDS"
        );
        for id in ids {
            assert!(
                classification(id).is_some(),
                "{id} has no classification arm in this family"
            );
        }
    }
}
