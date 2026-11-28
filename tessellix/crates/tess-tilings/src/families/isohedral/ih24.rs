//! IH24 (pmg pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group pmg, rectangular lattice, four
//! aspects, 5-vertex prototile, 4 edge orbits (S, S, J, I — S mirror-symmetric, J freeform, I
//! straight (baseline)). 4 freeform parameter(s) pinned as exact decimals of the fitted Tactile
//! defaults.

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih24::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

const SHAPE_IDS: [ParamId; NP] = [
    ParamId::new("ih24-p1"),
    ParamId::new("ih24-p2"),
    ParamId::new("ih24-p3"),
    ParamId::new("ih24-p4"),
];

const DEFAULTS: [f64; NP] = [0.230769230769, 0.5, 0.225335752741, 0.5];

static SPECS: &[ParamSpec] = &[
    ParamSpec::float(
        SHAPE_IDS[0],
        "p1",
        0.0,
        1.0,
        0.01,
        DEFAULTS[0],
    ),
    ParamSpec::float(
        SHAPE_IDS[1],
        "p2",
        0.0,
        1.0,
        0.01,
        DEFAULTS[1],
    ),
    ParamSpec::float(
        SHAPE_IDS[2],
        "p3",
        0.0,
        1.0,
        0.01,
        DEFAULTS[2],
    ),
    ParamSpec::float(
        SHAPE_IDS[3],
        "p4",
        0.0,
        1.0,
        0.01,
        DEFAULTS[3],
    ),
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
    id: "ih24-pmg-pentagon",
    name: "IH24 pentagon (pmg)",
    description: "IH24 incidence symbol\nKaplan isohedral template IH24 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group pmg, rectangular lattice, four aspects, 5-vertex prototile, 4 \
                  edge orbits (S, S, J, I — S mirror-symmetric, J freeform, I straight \
                  (baseline)). 4 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH24; pmg, 4 edge orbits (S, S, J, I)",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih24::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::tiling::Tiling as _;

    #[test]
    fn ih24_covers_region() {
        check_covers(
            &TILING,
            "ih24-pmg-pentagon",
            super::super::instance::region(-8.0, -8.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih24_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih24-pmg-pentagon(rot30,scale0.7)",
            super::super::instance::region(-8.0, -8.0, 8.0, 8.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih24_deterministic() {
        check_det(
            &TILING,
            "ih24-pmg-pentagon",
            super::super::instance::region(-8.0, -8.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih24_covers_exactly_once() {
        let p = tess_core::params::ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih24-pmg-pentagon",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih24_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih24-pmg-pentagon", 2);
        println!("ih24 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // 430 interior pairings over the ±2 window, pinned from the
        // banked record before wiring (replica-validated against the
        // engine's exact field arithmetic).
        assert_eq!(census, BTreeMap::from([((0, "rev"), 100), ((1, "rev"), 80), ((2, "rev"), 160), ((3, "fwd"), 90)]));
    }

    #[test]
    fn ih24_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih24-pmg-pentagon");
    }

    #[test]
    fn ih24_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih24-pmg-pentagon");
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ID", 8)])), (3, BTreeMap::from([("ROFL", 4)]))]));
    }

    #[test]
    fn ih24_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih24 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih24 translation vectors drifted from the pinned values"
        );
    }
}
