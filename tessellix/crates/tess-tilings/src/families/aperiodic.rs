//! Aperiodic family: aperiodic monotiles and forcing sets: hat, turtle,
//! spectre, Taylor-Socolar, Jeandel-Rao, half-hex, domino,
//! period-doubling, thue-morse, period-tripling
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms and the family
//! census pin — no lattice-culling entries: every member implements
//! `Tiling` directly (aperiodic — no lattice table anywhere in the
//! family). The family doc is `docs/families/aperiodic.md`.

use tess_core::classify::TilingClass;
use tess_core::Registry;

pub mod cap;
pub mod domino;
pub mod half_hex;
pub mod hat;
pub mod jr_aperiodic;
pub mod period_doubling;
pub mod period_tripling;
pub mod spectre;
pub mod taylor_socolar;
pub mod thue_morse;
pub mod turtle;

/// The family's constructor-result type — the [`TILINGS`] table stores
/// constructor fn pointers, and every member of this family implements
/// `Tiling` directly (aperiodic — no lattice table anywhere in the
/// family). Each of the eleven members is its own unit-struct type and
/// `Registry::register` takes `impl Tiling + 'static` by value, so the
/// enum carries one variant per direct implementor (the pentagons/
/// arrangements `Built` pattern: one variant per concrete type). Unlike
/// those families there is no `Lattice` variant and no
/// `LATTICE_EXCLUDED` counterpart — the family contributes nothing to
/// the global lattice-culling cross-check.
pub(crate) enum Built {
    Hat(hat::HatTiling),
    Cap(cap::CapTiling),
    Turtle(turtle::TurtleTiling),
    Spectre(spectre::SpectreTiling),
    TaylorSocolar(taylor_socolar::TaylorSocolarTiling),
    JeandelRao(jr_aperiodic::JeandelRaoTiling),
    HalfHex(half_hex::HalfHexTiling),
    Domino(domino::DominoTiling),
    PeriodDoubling(period_doubling::PeriodDoublingTiling),
    ThueMorse(thue_morse::ThueMorseTiling),
    PeriodTripling(period_tripling::PeriodTriplingTiling),
}

/// The table constructors — one per entry, each wrapping its module's
/// unit struct into the [`Built`] shape (the table itself holds no ids
/// or order beyond [`TILINGS`]: adding a tiling means adding one
/// wrapper and one [`TILINGS`] row).
fn built_hat() -> Built {
    Built::Hat(hat::HatTiling)
}
fn built_cap() -> Built {
    Built::Cap(cap::CapTiling)
}
fn built_turtle() -> Built {
    Built::Turtle(turtle::TurtleTiling)
}
fn built_spectre() -> Built {
    Built::Spectre(spectre::SpectreTiling)
}
fn built_taylor_socolar() -> Built {
    Built::TaylorSocolar(taylor_socolar::TaylorSocolarTiling)
}
fn built_jeandel_rao() -> Built {
    Built::JeandelRao(jr_aperiodic::JeandelRaoTiling)
}
fn built_half_hex() -> Built {
    Built::HalfHex(half_hex::HalfHexTiling)
}
fn built_domino() -> Built {
    Built::Domino(domino::DominoTiling)
}
fn built_period_doubling() -> Built {
    Built::PeriodDoubling(period_doubling::PeriodDoublingTiling)
}
fn built_thue_morse() -> Built {
    Built::ThueMorse(thue_morse::ThueMorseTiling)
}
fn built_period_tripling() -> Built {
    Built::PeriodTripling(period_tripling::PeriodTriplingTiling)
}

/// The family's tilings — the single source of truth for the family.
///
/// Each entry is `(registry id, constructor)`:
///
/// - `register` calls every constructor in this order, so registration
///   order is the table's order (the within-tab order the UIs render):
///   hat, cap, turtle, spectre, taylor-socolar, jeandel-rao, half-hex,
///   domino, period-doubling, thue-morse, period-tripling.
/// - the census derives its expected id set from column 0.
///
/// There is no lattice-culling label column (the uniform/pentagons/
/// arrangements pattern's second column): every member implements
/// `Tiling` directly, and the family contributes no entries to the
/// global lattice-culling cross-check (`lattice_culling_tests` in
/// `lib.rs` extends the six lattice-table families only).
///
/// This is the uniform `TILINGS` const-array pattern adapted for a
/// heterogeneous value type: each member is a distinct unit-struct
/// type, so the constructor column returns [`Built`] — one variant per
/// direct implementor (the pentagons/arrangements pattern). The
/// previous shape listed the same ids twice (`register`, census `IDS`)
/// plus a hard-coded count; only the count remains hand-edited now
/// (review X1).
pub(crate) const TILINGS: &[(&str, fn() -> Built)] = &[
    ("hat", built_hat),
    ("cap", built_cap),
    ("turtle", built_turtle),
    ("spectre", built_spectre),
    ("taylor-socolar", built_taylor_socolar),
    ("jeandel-rao", built_jeandel_rao),
    ("half-hex", built_half_hex),
    ("domino", built_domino),
    ("period-doubling", built_period_doubling),
    ("thue-morse", built_thue_morse),
    ("period-tripling", built_period_tripling),
];

/// The family's registry slice, in within-tab order (a by-value loop
/// over [`TILINGS`] — one source of truth).
pub fn register(mut r: Registry) -> Registry {
    for (_, make) in TILINGS {
        match make() {
            Built::Hat(t) => r = r.register(t),
            Built::Cap(t) => r = r.register(t),
            Built::Turtle(t) => r = r.register(t),
            Built::Spectre(t) => r = r.register(t),
            Built::TaylorSocolar(t) => r = r.register(t),
            Built::JeandelRao(t) => r = r.register(t),
            Built::HalfHex(t) => r = r.register(t),
            Built::Domino(t) => r = r.register(t),
            Built::PeriodDoubling(t) => r = r.register(t),
            Built::ThueMorse(t) => r = r.register(t),
            Built::PeriodTripling(t) => r = r.register(t),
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
        "hat" => TilingClass {
            families: &["Aperiodic"],
            method: Some("metatile substitution"),
            inflation: Some("φ²"),
            prototiles: Some(1),
            reflections: Some(true),
            chirality: Some("mixed"),
            source: Some("Smith et al."),
            year: Some("2023"),
            aperiodic_status: Some("einstein"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "cap" => TilingClass {
            families: &["Aperiodic"],
            method: Some("cut-and-project (deformed metatile substitution)"),
            inflation: Some("φ²"),
            prototiles: Some(4),
            reflections: Some(false),
            chirality: Some("homochiral"),
            source: Some("Baake, Gähler & Sadun"),
            year: Some("2023"),
            aperiodic_status: Some("aperiodic; pure point spectrum"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "turtle" => TilingClass {
            families: &["Aperiodic"],
            method: Some("9-label substitution"),
            prototiles: Some(1),
            chirality: Some("homochiral"),
            source: Some("Smith et al."),
            year: Some("2023"),
            aperiodic_status: Some("einstein"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "spectre" => TilingClass {
            families: &["Aperiodic"],
            method: Some("9-label substitution"),
            prototiles: Some(1),
            chirality: Some("homochiral"),
            source: Some("Smith et al."),
            year: Some("2023"),
            aperiodic_status: Some("chiral einstein"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "taylor-socolar" => TilingClass {
            families: &["Aperiodic"],
            method: Some("substitution"),
            prototiles: Some(1),
            source: Some("Taylor & Socolar"),
            year: Some("2010"),
            aperiodic_status: Some("strongly aperiodic"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "jeandel-rao" => TilingClass {
            families: &["Aperiodic"],
            method: Some("Wang tiles"),
            prototiles: Some(11),
            source: Some("Jeandel & Rao"),
            year: Some("2015"),
            aperiodic_status: Some("strongly aperiodic"),
            tile_set: Some("Wang tile set"),
            translational: Some("aperiodic"),
            ..TilingClass::EMPTY
        },
        "half-hex" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            source: Some("Grünbaum & Shephard; Frettlöh"),
            year: Some("1987"),
            translational: Some("non-periodic"),
            ..TilingClass::EMPTY
        },
        "domino" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            source: Some("Lançon"),
            translational: Some("non-periodic"),
            ..TilingClass::EMPTY
        },
        "period-doubling" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            source: Some("Frettlöh & Sing"),
            translational: Some("non-periodic"),
            ..TilingClass::EMPTY
        },
        "thue-morse" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            source: Some("Allouche & Shallit"),
            translational: Some("non-periodic"),
            ..TilingClass::EMPTY
        },
        // The Bielefeld entry "Period Tripling 2D" has an EMPTY Info
        // section — no references, nothing citable: source None.
        "period-tripling" => TilingClass {
            families: &["Nonperiodic"],
            method: Some("substitution"),
            source: None,
            translational: Some("non-periodic"),
            ..TilingClass::EMPTY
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
    /// The hand-written IDS this replaces already listed the ids in
    /// register order (verified live at refactor time), and the census
    /// only ever consumed IDS as a set (membership) plus an
    /// arm-existence loop, never in order — so deriving the ids from
    /// column 0 changes nothing observable (the pavers/arrangements X1
    /// precedent).
    #[test]
    fn family_census_matches() {
        let r = register(Registry::new());
        assert_eq!(
            r.len(),
            11,
            "aperiodic family census — update when adding a tiling to this family"
        );
        let ids: Vec<&str> = TILINGS.iter().map(|(id, _)| *id).collect();
        assert_eq!(
            r.len(),
            ids.len(),
            "aperiodic family census: register() len vs TILINGS len"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(
            have, want,
            "aperiodic family membership drift: register() vs TILINGS"
        );
        assert_eq!(
            want.len(),
            ids.len(),
            "aperiodic family census: TILINGS carries a duplicated id"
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
mod hat_tests {
    use crate::hat;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn hat_covers_region() {
        let t = hat::HatTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "hat", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// Seeded coverage generalizes across anchor cells: large and
    /// far-from-origin views (different 96-grid anchors) are covered
    /// too, each verified by the exact clipped-area accounting of
    /// `check_coverage`.
    #[test]
    fn hat_covers_large_and_distant_views() {
        let t = hat::HatTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (47.3, -91.2, 40.0, 30.0),
            (-133.0, 71.0, 60.0, 45.0),
            (90.0, -40.0, 90.0, 66.0),
            (483.0, 217.0, 30.0, 22.0),
        ] {
            check_coverage(
                &t,
                "hat",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn hat_rotated_scaled() {
        check_rotated(
            &hat::HatTiling,
            "hat(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn hat_deterministic() {
        check_det(
            &hat::HatTiling,
            "hat",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod cap_tests {
    use super::cap;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn cap_covers_region() {
        let t = cap::CapTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "cap", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// Seeded coverage generalizes across anchor cells: large and
    /// far-from-origin views (different 96-grid anchors, exercising the
    /// per-generation deformation gauge) are covered too.
    #[test]
    fn cap_covers_large_and_distant_views() {
        let t = cap::CapTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (47.3, -91.2, 40.0, 30.0),
            (-133.0, 71.0, 60.0, 45.0),
            (90.0, -40.0, 90.0, 66.0),
            (483.0, 217.0, 30.0, 22.0),
        ] {
            check_coverage(
                &t,
                "cap",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn cap_rotated_scaled() {
        check_rotated(
            &cap::CapTiling,
            "cap(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn cap_deterministic() {
        check_det(
            &cap::CapTiling,
            "cap",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod turtle_tests {
    use crate::tests::{check_coverage, check_det, check_rotated};
    use crate::turtle;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn turtle_covers_region() {
        let t = turtle::TurtleTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "turtle", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// Rigid-patch coverage generalizes across anchor cells and depths:
    /// large and far-from-origin views (different anchors and depths 4
    /// and 5) are covered too, each verified by the exact clipped-area
    /// accounting of `check_coverage`.
    #[test]
    fn turtle_covers_large_and_distant_views() {
        let t = turtle::TurtleTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (47.3, -91.2, 40.0, 30.0),
            (-133.0, 71.0, 60.0, 45.0),
            (90.0, -40.0, 90.0, 66.0),
            (483.0, 217.0, 30.0, 22.0),
        ] {
            check_coverage(
                &t,
                "turtle",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn turtle_rotated_scaled() {
        check_rotated(
            &turtle::TurtleTiling,
            "turtle(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn turtle_deterministic() {
        check_det(
            &turtle::TurtleTiling,
            "turtle",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod spectre_tests {
    use crate::spectre;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn spectre_covers_region() {
        let t = spectre::SpectreTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "spectre", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// Rigid-patch coverage generalizes across anchor cells and depths:
    /// large and far-from-origin views (different anchors and depth 5)
    /// are covered too, each verified by the exact clipped-area
    /// accounting of `check_coverage`.
    #[test]
    fn spectre_covers_large_and_distant_views() {
        let t = spectre::SpectreTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (47.3, -91.2, 40.0, 30.0),
            (-133.0, 71.0, 60.0, 45.0),
            (90.0, -40.0, 70.0, 45.0),
            (483.0, 217.0, 30.0, 22.0),
        ] {
            check_coverage(
                &t,
                "spectre",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn spectre_rotated_scaled() {
        check_rotated(
            &spectre::SpectreTiling,
            "spectre(rot25,scale0.6)",
            BBox::new(v2(-7.0, -7.0), v2(7.0, 7.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn spectre_deterministic() {
        check_det(
            &spectre::SpectreTiling,
            "spectre",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod half_hex_tests {
    use super::half_hex;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn half_hex_covers_region() {
        let t = half_hex::HalfHexTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "half-hex", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// The finite covered patch (2^d-scaled half-hexagon, d picked from
    /// the view diagonal) is view-anchored, so distant views are in-
    /// domain when their picked depth's patch contains them: three far
    /// windows (d = 7 / 8 / 8 respectively) verify the depth rule, the
    /// recentering and the clip-area accounting away from the origin.
    #[test]
    fn half_hex_covers_large_and_distant_views() {
        let t = half_hex::HalfHexTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (45.0, -12.0, 0.3, 0.2),
            (-85.0, 15.0, 0.15, 0.1),
            (150.0, 40.0, 0.06, 0.04),
        ] {
            check_coverage(
                &t,
                "half-hex",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn half_hex_rotated_scaled() {
        check_rotated(
            &half_hex::HalfHexTiling,
            "half-hex(rot25,scale0.6)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn half_hex_deterministic() {
        check_det(
            &half_hex::HalfHexTiling,
            "half-hex",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod domino_tests {
    use super::domino;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn domino_covers_region() {
        let t = domino::DominoTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "domino", &p, BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)));
    }

    /// The finite covered patch (the 2^d × 2^(d+1) block, d picked from
    /// the view diagonal, recentered on the origin) is view-anchored, so
    /// distant views are in-domain when their picked depth's block
    /// contains them: three far windows (d = 6 / 7 / 8 respectively —
    /// E² = 2 / 0.72 / 0.08) verify the depth rule, the recentering and
    /// the clip-area accounting away from the origin.
    #[test]
    fn domino_covers_large_and_distant_views() {
        let t = domino::DominoTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (20.0, 50.0, 0.5, 0.5),
            (50.0, 100.0, 0.3, 0.3),
            (100.0, 200.0, 0.1, 0.1),
        ] {
            check_coverage(
                &t,
                "domino",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn domino_rotated_scaled() {
        check_rotated(
            &domino::DominoTiling,
            "domino(rot25,scale0.6)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn domino_deterministic() {
        check_det(
            &domino::DominoTiling,
            "domino",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod period_doubling_tests {
    use super::period_doubling;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn period_doubling_covers_region() {
        let t = period_doubling::PeriodDoublingTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "period-doubling",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    /// The finite covered patch (the 2^d × 2^d block, d picked from the
    /// view diagonal, recentered on the origin) is view-anchored, so
    /// distant views are in-domain when their picked depth's block
    /// contains them: three far windows (d = 5 / 6 / 8 respectively —
    /// E² = 2 / 0.72 / 0.08, domains |x|, |y| ≤ 16 / 32 / 128) verify
    /// the depth rule, the recentering and the clip-area accounting away
    /// from the origin.
    #[test]
    fn period_doubling_covers_large_and_distant_views() {
        let t = period_doubling::PeriodDoublingTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (14.5, 14.5, 0.5, 0.5),
            (12.0, 24.0, 0.3, 0.3),
            (24.0, 48.0, 0.1, 0.1),
        ] {
            check_coverage(
                &t,
                "period-doubling",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn period_doubling_rotated_scaled() {
        check_rotated(
            &period_doubling::PeriodDoublingTiling,
            "period-doubling(rot25,scale0.6)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn period_doubling_deterministic() {
        check_det(
            &period_doubling::PeriodDoublingTiling,
            "period-doubling",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod thue_morse_tests {
    use super::thue_morse;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn thue_morse_covers_region() {
        let t = thue_morse::ThueMorseTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "thue-morse",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    /// The finite covered patch (the 2^d × 2^d block, d picked from the
    /// view diagonal, recentered on the origin) is view-anchored, so
    /// distant views are in-domain when their picked depth's block
    /// contains them: three far windows (d = 5 / 6 / 8 respectively —
    /// E² = 2 / 0.72 / 0.08, domains |x|, |y| ≤ 16 / 32 / 128) verify
    /// the depth rule, the recentering and the clip-area accounting away
    /// from the origin.
    #[test]
    fn thue_morse_covers_large_and_distant_views() {
        let t = thue_morse::ThueMorseTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (14.5, 14.5, 0.5, 0.5),
            (12.0, 24.0, 0.3, 0.3),
            (24.0, 48.0, 0.1, 0.1),
        ] {
            check_coverage(
                &t,
                "thue-morse",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn thue_morse_rotated_scaled() {
        check_rotated(
            &thue_morse::ThueMorseTiling,
            "thue-morse(rot25,scale0.6)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn thue_morse_deterministic() {
        check_det(
            &thue_morse::ThueMorseTiling,
            "thue-morse",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}

#[cfg(test)]
mod period_tripling_tests {
    use super::period_tripling;
    use crate::tests::{check_coverage, check_det, check_rotated};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn period_tripling_covers_region() {
        let t = period_tripling::PeriodTriplingTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "period-tripling",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    /// The finite covered patch (the 3^d × 3^d block, d = 5 at every
    /// view size — 9^5 ≤ MAX_TILES < 9^6 leaves a single band —
    /// recentered on the origin) covers [−121, 122)²: the three M141
    /// far windows (14.5, 14.5), (12, 24), (24, 48) are all well
    /// inside it and verify the recentering and the clip-area
    /// accounting away from the origin. (M141's own far-view
    /// coordinate (100, 100) is also inside this domain — the
    /// module-level `far_view_is_background` test uses (150, 150)
    /// instead.)
    #[test]
    fn period_tripling_covers_large_and_distant_views() {
        let t = period_tripling::PeriodTriplingTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        for (cx, cy, w, h) in [
            (14.5, 14.5, 0.5, 0.5),
            (12.0, 24.0, 0.3, 0.3),
            (24.0, 48.0, 0.1, 0.1),
        ] {
            check_coverage(
                &t,
                "period-tripling",
                &p,
                BBox::new(v2(cx - w, cy - w), v2(cx + w, cy + h)),
            );
        }
    }

    #[test]
    fn period_tripling_rotated_scaled() {
        check_rotated(
            &period_tripling::PeriodTriplingTiling,
            "period-tripling(rot25,scale0.6)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.6,
            25.0,
        );
    }

    #[test]
    fn period_tripling_deterministic() {
        check_det(
            &period_tripling::PeriodTriplingTiling,
            "period-tripling",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
        );
    }
}
