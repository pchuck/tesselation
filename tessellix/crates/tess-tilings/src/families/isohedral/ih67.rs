//! IH67 (cmm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group cmm, centered lattice, two aspects,
//! 4-vertex prototile, 3 edge orbits (S, I, I — S mirror-symmetric, I straight (baseline)). 2
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih67::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

const SHAPE_IDS: [ParamId; NP] = [ParamId::new("ih67-p1"), ParamId::new("ih67-p2")];

const DEFAULTS: [f64; NP] = [0.230769230769, 0.869565217391];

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
    id: "ih67-cmm-quadrilateral",
    name: "IH67 quadrilateral (cmm)",
    description: "IH67 incidence symbol\nKaplan isohedral template IH67 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cmm, \
                  centered lattice, two aspects, 4-vertex prototile, 3 edge orbits (S, I, I — S \
                  mirror-symmetric, I straight (baseline)). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH67; cmm, 3 edge orbits (S, I, I)",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih67::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::tiling::Tiling as _;

    #[test]
    fn ih67_covers_region() {
        check_covers(
            &TILING,
            "ih67-cmm-quadrilateral",
            super::super::instance::region(-4.0, -3.0, 6.0, 5.0),
        );
    }

    #[test]
    fn ih67_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih67-cmm-quadrilateral(rot30,scale0.7)",
            super::super::instance::region(-6.0, -6.0, 6.0, 6.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih67_deterministic() {
        check_det(
            &TILING,
            "ih67-cmm-quadrilateral",
            super::super::instance::region(-3.0, -3.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih67_covers_exactly_once() {
        let p = tess_core::params::ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih67-cmm-quadrilateral",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih67_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih67-cmm-quadrilateral", 2);
        println!("ih67 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // 162 interior pairings over the ±2 window, pinned from the
        // banked record before wiring (replica-validated against the
        // engine's exact field arithmetic).
        assert_eq!(census, BTreeMap::from([((0, "rev"), 82), ((1, "rev"), 40), ((2, "rev"), 40)]));
    }

    #[test]
    fn ih67_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih67-cmm-quadrilateral");
    }

    #[test]
    fn ih67_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih67-cmm-quadrilateral");
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)]))]));
    }

    #[test]
    fn ih67_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih67 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih67 translation vectors drifted from the pinned values"
        );
    }
}
