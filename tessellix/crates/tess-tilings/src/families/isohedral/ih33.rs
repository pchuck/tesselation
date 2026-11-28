//! IH33 (p3 quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.6.3.6 vertex config
//! (net [3.6.3.6], dual: the trihexagonal), wallpaper group p3, hexagonal lattice, three
//! aspects, 4-vertex prototile, 2 edge orbits (J, J — J freeform). No shape freedom (np=0): the
//! vertex set is pinned exact and the declared parameters reduce to the two shared view params.
//! The freeform edge orbits carry per-class variant arcs (honest-stop 4: the canonical arc
//! over-realizes, decisive stabilizer 2 against tilesym c1; the variant arc realizes dec 1).

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih33::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

/// Shape-parameter ids: IH33 has none (np=0) — the declared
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
    id: "ih33-p3-quadrilateral",
    name: "IH33 quadrilateral (p3)",
    description: "IH33 incidence symbol\nKaplan isohedral template IH33 — the 1-isohedral quadrilateral tiling on the \
                  V3.6.3.6 vertex config (net [3.6.3.6], dual: the trihexagonal), wallpaper \
                  group p3, hexagonal lattice, three aspects, 4-vertex prototile, 2 edge orbits \
                  (J, J — J freeform). No shape freedom (np=0): the vertex set is pinned exact \
                  and the declared parameters reduce to the two shared view params. The freeform \
                  edge orbits carry per-class variant arcs (honest-stop 4: the canonical arc \
                  over-realizes, decisive stabilizer 2 against tilesym c1; the variant arc \
                  realizes dec 1).",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::P3,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH33; p3, 2 J edge orbits; np=0, variant arc",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih33::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tiling as _};

    #[test]
    fn ih33_covers_region() {
        check_covers(
            &TILING,
            "ih33-p3-quadrilateral",
            super::super::instance::region(-4.0, -3.0, 6.0, 5.0),
        );
    }

    #[test]
    fn ih33_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih33-p3-quadrilateral(rot30,scale0.7)",
            super::super::instance::region(-6.0, -6.0, 6.0, 6.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih33_deterministic() {
        check_det(
            &TILING,
            "ih33-p3-quadrilateral",
            super::super::instance::region(-3.0, -3.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih33_covers_exactly_once() {
        let p = tess_core::params::ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih33-p3-quadrilateral",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih33_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih33-p3-quadrilateral", 2);
        println!("ih33 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // 262 interior pairings over the ±2 window, pinned from the
        // banked record before wiring (replica-validated against the
        // engine's exact field arithmetic).
        assert_eq!(census, BTreeMap::from([((0, "rev"), 150), ((1, "rev"), 112)]));
    }

    #[test]
    fn ih33_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih33-p3-quadrilateral");
    }

    #[test]
    fn ih33_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih33-p3-quadrilateral");
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ID", 6)])), (1, BTreeMap::from([("ID", 6)]))]));
    }

    #[test]
    fn ih33_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih33 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih33 translation vectors drifted from the pinned values"
        );
    }

    #[test]
    fn ih33_np0_engine_path_smoke() {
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
            "ih33 (np=0) generated no tiles at its defaults"
        );
        // 3 aspect(s); every emitted polygon carries 18
        // points — NV vertices + the pinned interior arc points of the edge
        // orbits (14 interior).
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        assert_eq!(g.aspects.len(), 3);
        assert!(out.tiles.iter().all(|t| t.poly.pts.len() == 18));
    }
}
