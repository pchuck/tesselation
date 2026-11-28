//! IH18 (p31m hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p31m, hexagonal lattice, one aspect, 6-vertex
//! prototile, 1 edge orbit (U — U rotationally-paired). No shape freedom (np=0): the vertex set
//! is pinned exact and the declared parameters reduce to the two shared view params.

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih18::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

/// Shape-parameter ids: IH18 has none (np=0) — the declared
/// parameters are exactly the two shared view params.
const SHAPE_IDS: [ParamId; NP] = [];

const DEFAULTS: [f64; NP] = [];

static SPECS: &[ParamSpec] = &[SIMILARITY_PARAMS[0], SIMILARITY_PARAMS[1]];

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
    id: "ih18-p31m-hexagon",
    name: "IH18 hexagon (p31m)",
    description: "IH18 incidence symbol\nKaplan isohedral template IH18 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p31m, hexagonal lattice, one aspect, 6-vertex prototile, 1 edge orbit (U — U \
                  rotationally-paired). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params.",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH18; p31m, 1 U edge orbit; np=0",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih18::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tiling as _};

    #[test]
    fn ih18_covers_region() {
        check_covers(
            &TILING,
            "ih18-p31m-hexagon",
            super::super::instance::region(-4.0, -3.0, 6.0, 5.0),
        );
    }

    #[test]
    fn ih18_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih18-p31m-hexagon(rot30,scale0.7)",
            super::super::instance::region(-6.0, -6.0, 6.0, 6.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih18_deterministic() {
        check_det(
            &TILING,
            "ih18-p31m-hexagon",
            super::super::instance::region(-3.0, -3.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih18_covers_exactly_once() {
        let p = tess_core::params::ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih18-p31m-hexagon",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih18_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih18-p31m-hexagon", 2);
        println!("ih18 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // 112 interior pairings over the ±2 window, pinned from the
        // banked record before wiring (replica-validated against the
        // engine's exact field arithmetic).
        assert_eq!(census, BTreeMap::from([((0, "rev"), 112)]));
    }

    #[test]
    fn ih18_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih18-p31m-hexagon");
    }

    #[test]
    fn ih18_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih18-p31m-hexagon");
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ID", 6)]))]));
    }

    #[test]
    fn ih18_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih18 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih18 translation vectors drifted from the pinned values"
        );
    }

    #[test]
    fn ih18_np0_engine_path_smoke() {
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
            &ParamSet::EMPTY,
            &SHAPE_IDS,
        );
        assert!(p.is_empty(), "np=0 must resolve to the empty pinned vector");
        let out = TILING.generate(
            &ParamSet::default_for(TILING.params()),
            &Query {
                region: super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            },
        );
        assert!(
            !out.tiles.is_empty(),
            "ih18 (np=0) generated no tiles at its defaults"
        );
        // 1 aspect(s); every emitted polygon carries 24
        // points — NV vertices + the pinned interior arc points of the edge
        // orbits (18 interior).
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        assert_eq!(g.aspects.len(), 1);
        assert!(out.tiles.iter().all(|t| t.poly.pts.len() == 24));
    }
}
