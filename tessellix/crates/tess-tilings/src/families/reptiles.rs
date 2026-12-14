//! Reptiles family: rep-tile nonperiodic layouts: chair, armchair, sphinx, P-pentomino
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms, the family's
//! lattice-culling entries and the family census pin. The family doc is
//! `docs/families/reptiles.md`.

use tess_core::classify::TilingClass;
use tess_core::Registry;

use crate::classify::rep_tile;

pub mod armchair;
pub mod chair;
pub mod octiamond_reptile;
pub mod pentiamond_ac2;
pub mod pentiamond_ac3;
pub mod pentiamond_ad2;
pub mod p_pentomino;
pub mod pregnant_chair;
pub mod rep_4_trapezoid;
pub mod rhombus_hexiamond_rep_4;
pub mod right_isosceles_rep_4;
pub mod sphinx;
pub mod tangram;

/// The family's constructor-result type — the [`TILINGS`] table stores
/// constructor fn pointers, and every member of this family is a unit
/// struct implementing `Tiling` directly (rep-tile layouts, aperiodic —
/// no lattice table). The thirteen unit-struct types are distinct, so the
/// enum lets one table carry all of them without changing any
/// constructor's semantics.
pub(crate) enum Built {
    /// A direct `Tiling` implementor: the L-tetromino armchair.
    Armchair(armchair::ArmchairTiling),
    /// A direct `Tiling` implementor: the L-tromino chair.
    Chair(chair::ChairTiling),
    /// A direct `Tiling` implementor: the octiamond reptile.
    OctiamondReptile(octiamond_reptile::OctiamondReptileTiling),
    /// A direct `Tiling` implementor: the sphinx hexiamond.
    Sphinx(sphinx::SphinxTiling),
    /// A direct `Tiling` implementor: the P-pentomino.
    PPentomino(p_pentomino::PentPentominoTiling),
    /// A direct `Tiling` implementor: pregnant chairs (large + small).
    PregnantChair(pregnant_chair::PregnantChairTiling),
    /// A direct `Tiling` implementor: the tangram substitution set.
    Tangram(tangram::TangramTiling),
    /// A direct `Tiling` implementor: pentiamonds A + C, factor 2.
    PentiamondAc2(pentiamond_ac2::PentiamondAcFactor2Tiling),
    /// A direct `Tiling` implementor: pentiamonds A + C, factor 3.
    PentiamondAc3(pentiamond_ac3::PentiamondAcFactor3Tiling),
    /// A direct `Tiling` implementor: pentiamonds A + D, factor 2.
    PentiamondAd2(pentiamond_ad2::PentiamondAdFactor2Tiling),
    /// A direct `Tiling` implementor: the right-isosceles-triangle rep-4
    /// reptile (classic midpoint subdivision).
    RightIsoscelesRep4(right_isosceles_rep_4::RightIsoscelesRep4Tiling),
    /// A direct `Tiling` implementor: the 3×1 rhombus hexiamond rep-4
    /// reptile (unique translation-only cover — periodic lattice).
    RhombusHexiamondRep4(rhombus_hexiamond_rep_4::RhombusHexiamondRep4Tiling),
    /// A direct `Tiling` implementor: the (1,1,1,2) 3-triangle
    /// trapezoid rep-4 reptile (unique mixed-orientation cover —
    /// limit-periodic).
    Rep4Trapezoid(rep_4_trapezoid::Rep4TrapezoidTiling),
}

/// The table constructors — one per entry, each wrapping its module's
/// unit struct into the [`Built`] shape (the table itself holds no ids
/// or order beyond [`TILINGS`]: adding a tiling means adding one
/// variant, one wrapper and one [`TILINGS`] row).
fn built_armchair() -> Built {
    Built::Armchair(armchair::ArmchairTiling)
}
fn built_chair() -> Built {
    Built::Chair(chair::ChairTiling)
}
fn built_octiamond_reptile() -> Built {
    Built::OctiamondReptile(octiamond_reptile::OctiamondReptileTiling)
}
fn built_sphinx() -> Built {
    Built::Sphinx(sphinx::SphinxTiling)
}
fn built_p_pentomino() -> Built {
    Built::PPentomino(p_pentomino::PentPentominoTiling)
}
fn built_pregnant_chair() -> Built {
    Built::PregnantChair(pregnant_chair::PregnantChairTiling)
}
fn built_tangram() -> Built {
    Built::Tangram(tangram::TangramTiling)
}
fn built_pentiamond_ac2() -> Built {
    Built::PentiamondAc2(pentiamond_ac2::PentiamondAcFactor2Tiling)
}
fn built_pentiamond_ac3() -> Built {
    Built::PentiamondAc3(pentiamond_ac3::PentiamondAcFactor3Tiling)
}
fn built_pentiamond_ad2() -> Built {
    Built::PentiamondAd2(pentiamond_ad2::PentiamondAdFactor2Tiling)
}
fn built_right_isosceles_rep4() -> Built {
    Built::RightIsoscelesRep4(right_isosceles_rep_4::RightIsoscelesRep4Tiling)
}
fn built_rhombus_hexiamond_rep4() -> Built {
    Built::RhombusHexiamondRep4(rhombus_hexiamond_rep_4::RhombusHexiamondRep4Tiling)
}
fn built_rep4_trapezoid() -> Built {
    Built::Rep4Trapezoid(rep_4_trapezoid::Rep4TrapezoidTiling)
}

/// The family's tilings — the single source of truth for the family.
///
/// Each entry is `(registry id, lattice-culling label, constructor)`:
///
/// - `register` calls every constructor in this order, so registration
///   order is the table's order (the within-tab order the UIs render).
/// - the census derives its expected id set from column 0.
/// - the label column is `""` throughout: this family has no
///   lattice-culling entries — every member is a direct `Tiling`
///   implementor (rep-tile layouts, aperiodic), so there is no lattice
///   table to cull and no `lattice_tilings()` to feed. The column is
///   kept so the tuple shape stays uniform across families.
///
/// This is the uniform `TILINGS` const-array pattern adapted for a
/// non-uniform value type: the thirteen constructors return thirteen distinct
/// unit-struct types, so — following the pentagons/arrangements
/// precedent — the constructor column returns [`Built`] and
/// `register` matches the variants. The previous shape listed the
/// same ids twice (`register` and census `IDS`) plus a hard-coded
/// count; only the count remains hand-edited now (review X1).
pub(crate) const TILINGS: &[(&str, &str, fn() -> Built)] = &[
    ("armchair", "", built_armchair),
    ("chair", "", built_chair),
    ("octiamond-reptile", "", built_octiamond_reptile),
    ("sphinx", "", built_sphinx),
    ("p-pentomino", "", built_p_pentomino),
    ("pregnant-chair", "", built_pregnant_chair),
    ("tangram", "", built_tangram),
    ("pentiamond-ac-factor-2", "", built_pentiamond_ac2),
    ("pentiamond-ac-factor-3", "", built_pentiamond_ac3),
    ("pentiamond-ad-factor-2", "", built_pentiamond_ad2),
    ("right-isosceles-rep-4", "", built_right_isosceles_rep4),
    ("rhombus-hexiamond-rep-4", "", built_rhombus_hexiamond_rep4),
    ("rep-4-trapezoid", "", built_rep4_trapezoid),
];

/// The family's registry slice, in within-tab order (a by-value loop
/// over [`TILINGS`] — one source of truth).
pub fn register(mut r: Registry) -> Registry {
    for (_, _, make) in TILINGS {
        match make() {
            Built::Armchair(t) => r = r.register(t),
            Built::Chair(t) => r = r.register(t),
            Built::OctiamondReptile(t) => r = r.register(t),
            Built::Sphinx(t) => r = r.register(t),
            Built::PPentomino(t) => r = r.register(t),
            Built::PregnantChair(t) => r = r.register(t),
            Built::Tangram(t) => r = r.register(t),
            Built::PentiamondAc2(t) => r = r.register(t),
            Built::PentiamondAc3(t) => r = r.register(t),
            Built::PentiamondAd2(t) => r = r.register(t),
            Built::RightIsoscelesRep4(t) => r = r.register(t),
        Built::RhombusHexiamondRep4(t) => r = r.register(t),
        Built::Rep4Trapezoid(t) => r = r.register(t),
        }
    }
    r
}

/// The family's classification arms (see `crate::classify` for the
/// composer and the shared constructor helpers).
pub(crate) fn classification(id: &str) -> Option<TilingClass> {
    // Arms are verbatim from the pre-split table (they yield
    // `TilingClass`); an unknown id returns None so the composer can
    // fall through to later families.
    Some(match id {
        "armchair" => rep_tile("L-tetromino"),
        "chair" => rep_tile("L-tromino"),
        "sphinx" => rep_tile("sphinx hexiamond"),
        "p-pentomino" => rep_tile("P-pentomino"),
        "pregnant-chair" => rep_tile("pregnant chairs (large + small)"),
        "tangram" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            inflation: Some("√2"),
            prototiles: Some(5),
            tile_set: Some(
                "tangram: five pieces (two small triangles, medium triangle, large triangle, square, parallelogram)",
            ),
            translational: Some("limit-periodic"),
            chirality: Some("homochiral"),
            source: Some("Bielefeld substitution index"),
            ..TilingClass::EMPTY
        },
        "octiamond-reptile" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            inflation: Some("λ = 3"),
            prototiles: Some(1),
            tile_set: Some("octiamond reptile (trapezoidal 8-triomino of the triangular lattice)"),
            reflections: Some(true),
            chirality: Some("mixed"),
            translational: Some("aperiodic"),
            source: Some("Bielefeld substitution index"),
            ..TilingClass::EMPTY
        },
        "pentiamond-ac-factor-2" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            inflation: Some("λ = 2"),
            prototiles: Some(2),
            tile_set: Some(
                "pentiamonds A + C (5-triangle polyiamonds of the triangular lattice; chiral A, achiral C)",
            ),
            reflections: Some(true),
            chirality: Some("mixed"),
            translational: Some("aperiodic"),
            source: Some("Bielefeld substitution index"),
            ..TilingClass::EMPTY
        },
        "pentiamond-ac-factor-3" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            inflation: Some("λ = 3"),
            prototiles: Some(2),
            tile_set: Some(
                "pentiamonds A + C (5-triangle polyiamonds of the triangular lattice; chiral A, achiral C; the header's third prototile D is a blocker — its rule row is absent from the rule image and the patch)",
            ),
            reflections: Some(true),
            chirality: Some("mixed"),
            translational: Some("aperiodic"),
            source: Some("Bielefeld substitution index"),
            ..TilingClass::EMPTY
        },
        "pentiamond-ad-factor-2" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            inflation: Some("λ = 2"),
            prototiles: Some(2),
            tile_set: Some(
                "pentiamonds A + D (5-triangle polyiamonds of the triangular lattice; chiral A, achiral D whose rule is self-mirror — one table under both labels)",
            ),
            reflections: Some(true),
            chirality: Some("mixed"),
            translational: Some("aperiodic"),
            source: Some("Bielefeld substitution index"),
            ..TilingClass::EMPTY
        },
        "right-isosceles-rep-4" => TilingClass {
            // The right-isosceles triangle is congruent to its own mirror
            // image (achiral), and the classic midpoint rep-4 dissection is
            // a standard rep-tile-table entry.
            chirality: Some("achiral"),
            source: Some("standard rep-tile tables"),
            ..rep_tile("right-isosceles triangle")
        },
        "rhombus-hexiamond-rep-4" => TilingClass {
            // The 3×1 rhombus hexiamond is chiral, and its rep-4
            // dissection is unique (exhaustive enumeration — see the
            // module's census test): pure translation, so the generated
            // tiling is a periodic lattice tiling. The translational
            // tag overrides `rep_tile()`'s "limit-periodic" default
            // with the honest "periodic"; the card stays in the
            // Nonperiodic category per the program mandate, with the
            // periodic fact declared on the card itself.
            translational: Some("periodic"),
            chirality: Some("homochiral"),
            reflections: Some(false),
            source: Some(
                "standard rep-tile tables / hexiamond rep-4 census (sphinx.rs enumeration, M358)",
            ),
            ..rep_tile("3×1 rhombus hexiamond (6-triangle parallelogram of the triangular lattice)")
        },
        "rep-4-trapezoid" => TilingClass {
            // The 3-triangle trapezoid is achiral (isosceles), and its
            // rep-4 dissection is unique (exhaustive enumeration — see
            // the module's census test). The substitution mixes
            // orientations (the shape-class matrix is mixed and
            // primitive, not a scalar identity), so the generated
            // tiling is limit-periodic — `rep_tile()`'s default stands,
            // the sphinx convention.
            chirality: Some("achiral"),
            source: Some(
                "standard rep-tile tables (rep-n² trapezoid family) / rep-4 unique-dissection census (exhaustive enumeration)",
            ),
            ..rep_tile("3-triangle trapezoid of the triangular lattice (1,1,1,2) isosceles trapezoid")
        },
        _ => return None,
    })
}

#[cfg(test)]
mod census {
    use super::*;
    use std::collections::BTreeSet;

    /// The family's registry ids, by construction also its
    /// classification arm ids, derived from [`TILINGS`] column 0 (one
    /// source of truth). Only the count below is hand-edited: update it
    /// alongside any membership change. This test fails on drift in
    /// either direction — a tiling registered but not classified, or
    /// classified but not registered — and on a duplicated table id.
    ///
    /// Order note: the hand-written IDS this replaces already listed
    /// the ids in register order (verified against the old `register()`
    /// body, entry for entry), so deriving them from [`TILINGS`]
    /// column 0 preserves the pinned order exactly — there is no
    /// ordering change to prove out (unlike the pavers M353 case,
    /// where the IDS order differed from register order).
    #[test]
    fn family_census_matches() {
        let r = register(Registry::new());
        assert_eq!(
            r.len(),
            13,
            "reptiles family census — update when adding a tiling to this family"
        );
        let ids: Vec<&str> = TILINGS.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(
            r.len(),
            ids.len(),
            "reptiles family census: register() len vs TILINGS len"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(
            have, want,
            "reptiles family membership drift: register() vs TILINGS"
        );
        assert_eq!(
            want.len(),
            ids.len(),
            "reptiles family census: TILINGS carries a duplicated id"
        );
        for id in &ids {
            assert!(
                classification(id).is_some(),
                "{id} has no classification arm in this family"
            );
        }
    }
}

#[cfg(test)]
mod armchair_tests {
    use crate::armchair;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn armchair_covers_region() {
        let t = armchair::ArmchairTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "armchair", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    #[test]
    fn armchair_rotated_scaled() {
        check_rotated(
            &armchair::ArmchairTiling,
            "armchair(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn armchair_deterministic() {
        check_det(
            &armchair::ArmchairTiling,
            "armchair",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod chair_tests {
    use crate::chair;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn chair_covers_region() {
        let t = chair::ChairTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "chair", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    #[test]
    fn chair_rotated_scaled() {
        check_rotated(
            &chair::ChairTiling,
            "chair(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn chair_deterministic() {
        check_det(
            &chair::ChairTiling,
            "chair",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod octiamond_reptile_tests {
    use super::octiamond_reptile;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn octiamond_reptile_covers_region() {
        let t = octiamond_reptile::OctiamondReptileTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "octiamond-reptile",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn octiamond_reptile_rotated_scaled() {
        check_rotated(
            &octiamond_reptile::OctiamondReptileTiling,
            "octiamond-reptile(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn octiamond_reptile_deterministic() {
        check_det(
            &octiamond_reptile::OctiamondReptileTiling,
            "octiamond-reptile",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod sphinx_tests {
    use crate::sphinx;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn sphinx_covers_region() {
        let t = sphinx::SphinxTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "sphinx", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    #[test]
    fn sphinx_rotated_scaled() {
        check_rotated(
            &sphinx::SphinxTiling,
            "sphinx(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn sphinx_deterministic() {
        check_det(
            &sphinx::SphinxTiling,
            "sphinx",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod p_pentomino_tests {
    use crate::p_pentomino;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn p_pentomino_covers_region() {
        let t = p_pentomino::PentPentominoTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "p-pentomino",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn p_pentomino_rotated_scaled() {
        check_rotated(
            &p_pentomino::PentPentominoTiling,
            "p-pentomino(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn p_pentomino_deterministic() {
        check_det(
            &p_pentomino::PentPentominoTiling,
            "p-pentomino",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod tangram_tests {
    use super::tangram;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn tangram_covers_region() {
        let t = tangram::TangramTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "tangram", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    #[test]
    fn tangram_rotated_scaled() {
        check_rotated(
            &tangram::TangramTiling,
            "tangram(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn tangram_deterministic() {
        check_det(
            &tangram::TangramTiling,
            "tangram",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod pentiamond_ac2_tests {
    use super::pentiamond_ac2;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn pentiamond_ac2_covers_region() {
        let t = pentiamond_ac2::PentiamondAcFactor2Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "pentiamond-ac-factor-2",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn pentiamond_ac2_rotated_scaled() {
        check_rotated(
            &pentiamond_ac2::PentiamondAcFactor2Tiling,
            "pentiamond-ac-factor-2(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn pentiamond_ac2_deterministic() {
        check_det(
            &pentiamond_ac2::PentiamondAcFactor2Tiling,
            "pentiamond-ac-factor-2",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod pentiamond_ac3_tests {
    use super::pentiamond_ac3;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn pentiamond_ac3_covers_region() {
        let t = pentiamond_ac3::PentiamondAcFactor3Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "pentiamond-ac-factor-3",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn pentiamond_ac3_rotated_scaled() {
        check_rotated(
            &pentiamond_ac3::PentiamondAcFactor3Tiling,
            "pentiamond-ac-factor-3(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn pentiamond_ac3_deterministic() {
        check_det(
            &pentiamond_ac3::PentiamondAcFactor3Tiling,
            "pentiamond-ac-factor-3",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod pentiamond_ad2_tests {
    use super::pentiamond_ad2;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn pentiamond_ad2_covers_region() {
        let t = pentiamond_ad2::PentiamondAdFactor2Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "pentiamond-ad-factor-2",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn pentiamond_ad2_rotated_scaled() {
        check_rotated(
            &pentiamond_ad2::PentiamondAdFactor2Tiling,
            "pentiamond-ad-factor-2(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn pentiamond_ad2_deterministic() {
        check_det(
            &pentiamond_ad2::PentiamondAdFactor2Tiling,
            "pentiamond-ad-factor-2",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod right_isosceles_rep4_tests {
    use super::right_isosceles_rep_4;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn right_isosceles_rep4_covers_region() {
        let t = right_isosceles_rep_4::RightIsoscelesRep4Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "right-isosceles-rep-4",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn right_isosceles_rep4_rotated_scaled() {
        check_rotated(
            &right_isosceles_rep_4::RightIsoscelesRep4Tiling,
            "right-isosceles-rep-4(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn right_isosceles_rep4_deterministic() {
        check_det(
            &right_isosceles_rep_4::RightIsoscelesRep4Tiling,
            "right-isosceles-rep-4",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod rhombus_hexiamond_rep4_tests {
    use super::rhombus_hexiamond_rep_4;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn rhombus_hexiamond_rep4_covers_region() {
        let t = rhombus_hexiamond_rep_4::RhombusHexiamondRep4Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "rhombus-hexiamond-rep-4",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn rhombus_hexiamond_rep4_rotated_scaled() {
        check_rotated(
            &rhombus_hexiamond_rep_4::RhombusHexiamondRep4Tiling,
            "rhombus-hexiamond-rep-4(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn rhombus_hexiamond_rep4_deterministic() {
        check_det(
            &rhombus_hexiamond_rep_4::RhombusHexiamondRep4Tiling,
            "rhombus-hexiamond-rep-4",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod rep4_trapezoid_tests {
    use super::rep_4_trapezoid;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn rep4_trapezoid_covers_region() {
        let t = rep_4_trapezoid::Rep4TrapezoidTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "rep-4-trapezoid",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn rep4_trapezoid_rotated_scaled() {
        check_rotated(
            &rep_4_trapezoid::Rep4TrapezoidTiling,
            "rep-4-trapezoid(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn rep4_trapezoid_deterministic() {
        check_det(
            &rep_4_trapezoid::Rep4TrapezoidTiling,
            "rep-4-trapezoid",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}
