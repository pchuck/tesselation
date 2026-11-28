//! IH23 (p2 pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group p2, centered lattice, two aspects,
//! 5-vertex prototile, 4 edge orbits (S, S, J, S — S mirror-symmetric, J freeform). 4 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih23::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

const SHAPE_IDS: [ParamId; NP] = [
    ParamId::new("ih23-p1"),
    ParamId::new("ih23-p2"),
    ParamId::new("ih23-p3"),
    ParamId::new("ih23-p4"),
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
    id: "ih23-p2-pentagon",
    name: "IH23 pentagon (p2)",
    description: "IH23 incidence symbol\nKaplan isohedral template IH23 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group p2, centered lattice, two aspects, 5-vertex prototile, 4 edge \
                  orbits (S, S, J, S — S mirror-symmetric, J freeform). 4 freeform parameter(s) \
                  pinned as exact decimals of the fitted Tactile defaults.",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::P2,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH23; p2, 4 edge orbits (S, S, J, S)",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih23::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::tiling::Tiling as _;

    #[test]
    fn ih23_covers_region() {
        check_covers(
            &TILING,
            "ih23-p2-pentagon",
            super::super::instance::region(-4.0, -3.0, 6.0, 5.0),
        );
    }

    #[test]
    fn ih23_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih23-p2-pentagon(rot30,scale0.7)",
            super::super::instance::region(-6.0, -6.0, 6.0, 6.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih23_deterministic() {
        check_det(
            &TILING,
            "ih23-p2-pentagon",
            super::super::instance::region(-3.0, -3.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih23_covers_exactly_once() {
        let p = tess_core::params::ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih23-p2-pentagon",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih23_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih23-p2-pentagon", 2);
        println!("ih23 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // 210 interior pairings over the ±2 window, pinned from the
        // banked record before wiring (replica-validated against the
        // engine's exact field arithmetic).
        assert_eq!(census, BTreeMap::from([((0, "rev"), 50), ((1, "rev"), 40), ((2, "rev"), 80), ((3, "rev"), 40)]));
    }

    #[test]
    fn ih23_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih23-p2-pentagon");
    }

    #[test]
    fn ih23_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih23-p2-pentagon");
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ID", 4)])), (3, BTreeMap::from([("ROT", 2)]))]));
    }

    #[test]
    fn ih23_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih23 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih23 translation vectors drifted from the pinned values"
        );
    }
}
