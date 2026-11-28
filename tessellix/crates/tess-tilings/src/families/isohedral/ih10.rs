//! IH10 (p3 hexagon) — the 1-isohedral tiling by the REGULAR hexagon:
//! zero shape freedom (np=0, the first shipped np=0 card), one freeform
//! (J) edge orbit drawn with the per-class variant arc (the shipped IH7
//! J arc, verbatim rationals), wallpaper group p3, one aspect. The
//! vertex set is the exact regular hexagon in Q(√3); the tiling is the
//! honeycomb, and the single J orbit carries the whole "Escher"
//! decoration. Honest limit (FITTING-PLAN §4 honest-stop 4): IH10 has no
//! parameter freedom, so with canonical letter arcs the drawn marking
//! over-realizes the symmetry (dec 6 vs Kaplan 3); the variant arc
//! within the letter family (the IH7 precedent) realizes exactly the
//! Kaplan tilesym c3 at the Tactile defaults.

use tess_core::params::{ParamId, ParamSpec};
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::TilingCategory;

use crate::lattice::SIMILARITY_PARAMS;

use super::data_ih10::{AC, ADJ, CURVES, NA, NP, NV, ORBIT_D, ORI, PARAMS, SID, TC, VC};
use super::engine::TypeData;
use super::instance::IhTiling;

/// Shape-parameter ids: IH10 has none (np=0) — the declared parameters
/// are exactly the two shared view params.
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
    id: "ih10-p3-hexagon",
    name: "IH10 hexagon (p3)",
    description: "IH10 incidence symbol\nKaplan isohedral template IH10 — the regular hexagon \
                  on the 6³ honeycomb net: no shape freedom (np=0, the exact regular vertex \
                  set in Q(√3)), one freeform (J) edge orbit drawn with the per-class variant \
                  arc, wallpaper group p3, one aspect. With canonical letter arcs the drawn \
                  marking over-realizes the symmetry; the variant arc (the shipped IH7 J arc) \
                  realizes exactly the Kaplan tilesym c3.",
    data: &DATA,
    shape_ids: &SHAPE_IDS,
    defaults: &DEFAULTS,
    specs: SPECS,
    group: WallpaperGroup::P3,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    symmetry_notes: "Kaplan IH10; p3, 1 J edge orbit; np=0 (regular hexagon, variant arc)",
};

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::data_ih10::{EXPECTED_T1, EXPECTED_T2, EXPECTED_VERTS};
    use super::super::engine::test_support as sup;
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tiling as _};

    #[test]
    fn ih10_covers_region() {
        check_covers(
            &TILING,
            "ih10-p3-hexagon",
            super::super::instance::region(-4.0, -3.0, 6.0, 5.0),
        );
    }

    #[test]
    fn ih10_rotated_scaled() {
        check_rotated(
            &TILING,
            "ih10-p3-hexagon(rot30,scale0.7)",
            super::super::instance::region(-6.0, -6.0, 6.0, 6.0),
            0.7,
            30.0,
        );
    }

    #[test]
    fn ih10_deterministic() {
        check_det(
            &TILING,
            "ih10-p3-hexagon",
            super::super::instance::region(-3.0, -3.0, 10.0, 10.0),
        );
    }

    #[test]
    fn ih10_covers_exactly_once() {
        let p = ParamSet::default_for(TILING.params());
        sup::check_exactly_once(
            &TILING,
            "ih10-p3-hexagon",
            &p,
            super::super::instance::region(-2.0, -2.0, 4.0, 4.0),
            15,
            13,
        );
    }

    #[test]
    fn ih10_shared_edge_identity() {
        let census =
            sup::check_shared_edge_identity(&DATA, &DEFAULTS, &SHAPE_IDS, "ih10-p3-hexagon", 2);
        println!("ih10 shared-edge f64 census (orbit, direction) -> count: {census:?}");
        // Single J orbit; every adjacency pairs a non-reversed edge with
        // a reversed one ((f,f) ↔ (f,t)), so both tiles emit the shared
        // edge in opposite directions (bit-identical up to reversal) —
        // 112 interior window pairings, matching the pin derived from the
        // banked record before wiring.
        assert_eq!(census, BTreeMap::from([((0, "rev"), 112)]));
    }

    #[test]
    fn ih10_aspect_symmetry() {
        sup::check_aspect_symmetry(&DATA, &DEFAULTS, &SHAPE_IDS, "ih10-p3-hexagon");
    }

    #[test]
    fn ih10_orbit_d_census() {
        let hist = sup::orbit_d_census(&DATA, &DEFAULTS, &SHAPE_IDS, "ih10-p3-hexagon");
        // ORBIT_D = [[0]]: all six edge pairings are pure translations
        // (D = ID), which is exactly what the p3 regular-hexagon record
        // encodes (the 120° symmetry lives in the vertex set, not in the
        // aspect list — IH10 ships one aspect).
        assert_eq!(hist, BTreeMap::from([(0, BTreeMap::from([("ID", 6)]))]));
    }

    #[test]
    fn ih10_pinned_transcription_spot_check() {
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        for (k, (ex, ey)) in EXPECTED_VERTS.iter().enumerate() {
            let (qx, qy) = g.verts[k];
            assert!(
                (qx.to_f64() - ex).abs() < 1e-9 && (qy.to_f64() - ey).abs() < 1e-9,
                "ih10 vertex {k}: exact ({qx:?}, {qy:?}) vs expected ({ex}, {ey})"
            );
        }
        assert!(
            (g.t1.0.to_f64() - EXPECTED_T1.0).abs() < 1e-9
                && (g.t1.1.to_f64() - EXPECTED_T1.1).abs() < 1e-9
                && (g.t2.0.to_f64() - EXPECTED_T2.0).abs() < 1e-9
                && (g.t2.1.to_f64() - EXPECTED_T2.1).abs() < 1e-9,
            "ih10 translation vectors drifted from the pinned values"
        );
    }

    #[test]
    fn ih10_np0_engine_path_smoke() {
        // honest-stop 5 (FITTING-PLAN §4): the engine np=0 path was
        // unexercised by any shipped card before this one. (a) Shape
        // wiring degrades to nothing: no ids, no defaults, only the two
        // shared view params are declared. (b) resolve_params at np=0
        // short-circuits without touching the ParamSet or the ids slice.
        // (c) The tiling GENERATES at its defaults (empty pinned
        // parameter vector), and the census helpers hold at that point.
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
            "ih10 (np=0) generated no tiles at its defaults"
        );
        // One aspect ⇒ every emitted tile carries aspect-class 0 in its
        // seed packing; the polygon carries the J arc (more points than
        // the bare hexagon).
        let g = sup::geom_at_defaults(&DATA, &DEFAULTS, &SHAPE_IDS);
        assert_eq!(g.aspects.len(), 1);
        assert!(out
            .tiles
            .iter()
            .all(|t| t.poly.pts.len() > NV + 2)); // J arc interior points
    }
}
