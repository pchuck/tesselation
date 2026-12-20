//! Uniform family: the 22 uniform cards — the 11 Archimedean/regular
//! layouts (square, hexagon, triangle and the eight 2-uniform-in-one-orbit
//! Archimedeans), the mirror enantiomorph of the snub trihexagonal tiling,
//! and the ten uniform star tilings of the G&S Table 12.3.1 / McNeill
//! 22-form catalogue (star-dodecagonal, star-octagonal,
//! hexagram-hexagon-triangle, star-square-hexagon, tristar-dodecagonal,
//! dodecagram-triangle, dodecagram-triangle-square-hexagon,
//! heavy-star-square-triangle, heavy-star-tetrastar-triangle,
//! heavy-star-octagon-square-triangle),
//! each registered under the Experimental browse tab pending evaluation
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms, the family's
//! lattice-culling entries and the family census pin. The family doc is
//! `docs/families/uniform.md`.

use tess_core::Registry;
use tess_core::classify::{TilingClass, FAMILY_LAVES, FAMILY_UNIFORM, FAMILY_WALLPAPER};

use crate::lattice::LatticeTiling;

pub mod square;
pub mod hexagon;
pub mod triangle;
pub mod archimedean;
pub mod star_dodecagonal;
pub mod star_octagonal;
pub mod hexagram_hexagon_triangle;
pub mod star_square_hexagon;
pub mod tristar_dodecagonal;
pub mod dodecagram_triangle;
pub mod dodecagram_triangle_square_hexagon;
pub mod heavy_star_square_triangle;
pub mod heavy_star_tetrastar_triangle;
pub mod heavy_star_octagon_square_triangle;
/// Shared test machinery for the ten uniform-star cards (TEST-ONLY).
#[cfg(test)]
pub(crate) mod star_testkit;

/// The family's tilings — the single source of truth for the family.
///
/// Each entry is `(registry id, lattice-culling label, constructor)`:
///
/// - `register` calls every constructor in this order, so registration
///   order is the table's order (the within-tab order the UIs render).
/// - the census derives its expected id set from column 0.
/// - `lattice_tilings()` reproduces the global lattice-culling entries
///   from columns 1 and 2: the label is the message key the shared
///   `lattice_culling_tests` battery uses (the tiling id for the three
///   regulars, the face configuration for the eight Archimedean
///   tilings).
///
/// This is the isohedral `TILINGS` const-array pattern adapted for a
/// heap-bearing value type: [`LatticeTiling`] holds a `Vec<Cell>`, so it
/// cannot be built in a `const` context — the table stores constructor
/// `fn` pointers (which are const values) and each consumer calls them.
/// The previous shape listed the same ids three times (`register`,
/// `lattice_tilings()`, census `IDS`) plus a hard-coded count; only the
/// count remains hand-edited now (review X1).
pub(crate) const TILINGS: &[(&str, &str, fn() -> LatticeTiling)] = &[
    ("square", "square", square::spec),
    ("hexagon", "hexagon", hexagon::spec),
    ("triangle", "triangle", triangle::spec),
    ("truncated-square", "4.8.8", archimedean::truncated_square),
    ("trihexagonal", "3.6.3.6", archimedean::trihexagonal),
    ("snub-trihexagonal", "3.3.3.3.6", archimedean::snub_trihexagonal),
    ("snub-trihexagonal-mirror", "3.3.3.3.6 mirror", archimedean::snub_trihexagonal_mirror),
    ("elongated-triangular", "3.3.3.4.4", archimedean::elongated_triangular),
    ("rhombitrihexagonal", "3.4.6.4", archimedean::rhombitrihexagonal),
    ("truncated-trihexagonal", "4.6.12", archimedean::truncated_trihexagonal),
    ("truncated-hexagonal", "3.12.12", archimedean::truncated_hexagonal),
    ("snub-square", "3.3.4.3.4", archimedean::snub_square),
    // Uniform star tilings (G&S Table 12.3.1 / McNeill 22-form catalogue):
    // the periodic members, registered under the Experimental browse tab
    // (pending evaluation); the dense true-star {8/3,8} and {12/5,12}
    // forms have no periodic realization and are not buildable here, and
    // the (6.6*π/3)² form duplicates the islamic hexagram card — both
    // excluded (wave 1: o/l/f; wave 2: g/n; wave 3: a/d; wave 4: b/c/e).
    ("star-dodecagonal", "12.12.4*π/3", star_dodecagonal::spec),
    ("star-octagonal", "(8.4*π/4)²", star_octagonal::spec),
    ("hexagram-hexagon-triangle", "3.6.6*π/3.6", hexagram_hexagon_triangle::spec),
    ("star-square-hexagon", "4.6.4*π/6.6", star_square_hexagon::spec),
    ("tristar-dodecagonal", "(12.3*π/6)²", tristar_dodecagonal::spec),
    ("dodecagram-triangle", "3.3.3.12*π/6.3.3.12*π/6", dodecagram_triangle::spec),
    ("dodecagram-triangle-square-hexagon", "3.4.6.3.12*π/6", dodecagram_triangle_square_hexagon::spec),
    ("heavy-star-square-triangle", "3.3.8*π/12.3.4.3.8*π/12", heavy_star_square_triangle::spec),
    ("heavy-star-tetrastar-triangle", "3.3.8*π/12.4*π/3.8*π/12", heavy_star_tetrastar_triangle::spec),
    ("heavy-star-octagon-square-triangle", "3.4.8.3.8*π/12", heavy_star_octagon_square_triangle::spec),
];

/// The family's registry slice, in within-tab order (a by-value loop
/// over [`TILINGS`] — one source of truth).
pub fn register(mut r: Registry) -> Registry {
    for (_, _, make) in TILINGS {
        r = r.register(make());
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
        "square" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_LAVES],
            vertex_config: Some("4⁴"),
            schlafli: Some("{4,4}"),
            uniformity: Some("regular"),
            dual_of: Some("self-dual"),
            k: Some(1),
            laves_rank: Some(0),
            ..TilingClass::EMPTY
        },
        "triangle" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_LAVES],
            vertex_config: Some("3⁶"),
            schlafli: Some("{3,6}"),
            uniformity: Some("regular"),
            dual_of: Some("self-dual"),
            k: Some(1),
            laves_rank: Some(0),
            ..TilingClass::EMPTY
        },
        "hexagon" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_LAVES, FAMILY_WALLPAPER],
            vertex_config: Some("6³"),
            schlafli: Some("{6,3}"),
            uniformity: Some("regular"),
            dual_of: Some("self-dual"),
            k: Some(1),
            laves_rank: Some(0),
            ..TilingClass::EMPTY
        },
        "truncated-square" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_WALLPAPER],
            vertex_config: Some("4.8²"),
            schlafli: Some("t{4,4}"),
            uniformity: Some("semiregular"),
            dual_of: Some("tetrakis square"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "truncated-hexagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            vertex_config: Some("3.12²"),
            schlafli: Some("t{6,3}"),
            uniformity: Some("semiregular"),
            dual_of: Some("triakis triangular"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "truncated-trihexagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            vertex_config: Some("4.6.12"),
            schlafli: Some("tr{3,6}"),
            uniformity: Some("semiregular"),
            dual_of: Some("kisrhombille"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "rhombitrihexagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            vertex_config: Some("3.4.6.4"),
            schlafli: Some("rr{3,6}"),
            uniformity: Some("semiregular"),
            dual_of: Some("deltoidal trihexagonal"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "trihexagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            vertex_config: Some("3.6.3.6"),
            schlafli: Some("r{3,6}"),
            uniformity: Some("semiregular"),
            dual_of: Some("rhombille"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "elongated-triangular" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_WALLPAPER],
            vertex_config: Some("3³.4²"),
            uniformity: Some("semiregular"),
            dual_of: Some("prismatic pentagonal"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "snub-square" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_WALLPAPER],
            vertex_config: Some("3.3.4.3.4"),
            schlafli: Some("s{4,4}"),
            uniformity: Some("semiregular"),
            dual_of: Some("cairo pentagonal"),
            k: Some(1),
            ..TilingClass::EMPTY
        },
        "snub-trihexagonal" => TilingClass {
            families: &[FAMILY_UNIFORM, FAMILY_WALLPAPER],
            vertex_config: Some("3⁴.6"),
            schlafli: Some("sr{3,6}"),
            uniformity: Some("semiregular"),
            dual_of: Some("floret pentagonal"),
            k: Some(1),
            // The prototiles (regular triangle/hexagon) are achiral, so
            // "homochiral" would say nothing: the chirality here is the
            // tiling's own — no reflection symmetry (p6, not p6m).
            chirality: Some("chiral"),
            ..TilingClass::EMPTY
        },
        "snub-trihexagonal-mirror" => TilingClass {
            families: &[FAMILY_UNIFORM],
            vertex_config: Some("3⁴.6"),
            schlafli: Some("sr{3,6}"),
            uniformity: Some("semiregular"),
            dual_of: Some("floret pentagonal"),
            k: Some(1),
            // The mirror enantiomorph of `snub-trihexagonal`: same vertex
            // figure, same tiling-level chirality (p6, no mirrors) — this
            // card IS the reflected enantiomorph, reachable from the
            // original only by reflection, never by a p6 motion. Not a
            // Wallpaper-tab representative (the p6 slot belongs to
            // `snub-trihexagonal`), hence no "Wallpaper" family tag and
            // no Wallpaper secondary membership.
            chirality: Some("chiral"),
            ..TilingClass::EMPTY
        },
        // Uniform star tilings (G&S Table 12.3.1 / McNeill 22-form
        // catalogue): the ten periodic members (wave 1: o/l/f; wave 2:
        // g/n; wave 3: a/d; wave 4: b/c/e). Registered under the
        // Experimental browse tab (pending evaluation); the dense
        // true-star {8/3,8} and {12/5,12} forms have no periodic
        // realization. Vertex configs use the G&S star
        // notation (*π/n = star polygon of order n with notch angle π/n...
        // see the per-module docs for the exact reading).
        "star-dodecagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√3) closed forms"),
            base_tiling: Some("4*π/3 (12.12.4)"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "star-octagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√2) closed forms"),
            base_tiling: Some("4*π/4 (8.4)"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "hexagram-hexagon-triangle" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√3) closed forms"),
            base_tiling: Some("3.6.6*π/3.6"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "star-square-hexagon" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√3) closed forms"),
            base_tiling: Some("4.6.4*π/6.6"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "tristar-dodecagonal" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√2,√3) closed forms"),
            base_tiling: Some("(12.3*π/6)²"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "dodecagram-triangle" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√3) closed forms"),
            base_tiling: Some("3.3.3.12*π/6.3.3.12*π/6"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "dodecagram-triangle-square-hexagon" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√3) closed forms"),
            base_tiling: Some("3.4.6.3.12*π/6"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "heavy-star-square-triangle" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√2,√3) closed forms"),
            base_tiling: Some("3.3.8*π/12.3.4.3.8*π/12"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "heavy-star-tetrastar-triangle" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√2,√3,√6) closed forms"),
            base_tiling: Some("3.3.8*π/12.4*π/3.8*π/12"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        "heavy-star-octagon-square-triangle" => TilingClass {
            families: &[FAMILY_UNIFORM],
            method: Some("G&S Table 12.3.1 uniform star tiling; exact Q(√2,√3) closed forms, Σ areas over Q(√2)"),
            base_tiling: Some("3.4.8.3.8*π/12"),
            source: Some("McNeill 22-form catalogue (uniform star tilings)"),
            ..TilingClass::EMPTY
        },
        _ => return None,
    })
}

/// This family's entries for the global lattice-culling cross-check
/// (`lattice_culling_tests` in `lib.rs`), derived from [`TILINGS`]
/// (columns 1 and 2) — one source of truth.
#[cfg(test)]
pub(crate) fn lattice_tilings() -> Vec<(&'static str, LatticeTiling)> {
    TILINGS.iter().map(|(_, label, make)| (*label, make())).collect()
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
    #[test]
    fn family_census_matches() {
        let r = register(Registry::new());
        assert_eq!(
            r.len(),
            22,
            "uniform family census — update when adding a tiling to this family"
        );
        let ids: Vec<&str> = TILINGS.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(
            r.len(),
            ids.len(),
            "uniform family census: register() len vs TILINGS len"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(
            have, want,
            "uniform family membership drift: register() vs TILINGS"
        );
        assert_eq!(
            want.len(),
            ids.len(),
            "uniform family census: TILINGS carries a duplicated id"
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
mod square_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::square;
    use tess_core::geometry::{BBox, Vec2};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn square_covers_region() {
        check_covers(
            &square::spec(),
            "square",
            BBox::new(v2(-3.0, -2.0), v2(17.0, 13.0)),
        );
    }

    #[test]
    fn square_rotated_scaled() {
        check_rotated(
            &square::spec(),
            "square(rot30,scale0.7)",
            BBox::new(v2(-4.0, -4.0), v2(4.0, 4.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn square_deterministic() {
        check_det(
            &square::spec(),
            "square",
            BBox::new(v2(-2.0, -2.0), v2(12.0, 10.0)),
        );
    }
}

#[cfg(test)]
mod hexagon_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::hexagon;
    use tess_core::geometry::{BBox, Vec2};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn hexagon_covers_region() {
        check_covers(
            &hexagon::spec(),
            "hexagon",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 11.0)),
        );
    }

    #[test]
    fn hexagon_rotated_scaled() {
        check_rotated(
            &hexagon::spec(),
            "hexagon(rot20,scale1.5)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            1.5,
            20.0,
        );
    }

    #[test]
    fn hexagon_deterministic() {
        check_det(
            &hexagon::spec(),
            "hexagon",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }
}

#[cfg(test)]
mod triangle_tests {
    use crate::tests::{check_coverage, check_det, check_rotated};
    use crate::triangle;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn triangle_covers_region() {
        let t = triangle::spec();
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(
            &t,
            "triangle",
            &p,
            BBox::new(v2(-3.0, -2.0), v2(13.0, 11.0)),
        );
    }

    #[test]
    fn triangle_rotated_scaled() {
        check_rotated(
            &triangle::spec(),
            "triangle(rot15,scale0.6)",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
            0.6,
            15.0,
        );
    }

    #[test]
    fn triangle_deterministic() {
        check_det(
            &triangle::spec(),
            "triangle",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }
}

#[cfg(test)]
mod archimedean_tests {
    use crate::tests::{check_coverage, check_covers, check_det, check_rotated};
    use crate::archimedean;
    use crate::lattice::Cell;
    use tess_core::geometry::{BBox, Polygon, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn truncated_square_covers_region() {
        let t = archimedean::truncated_square();
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        check_coverage(&t, "4.8.8", &p, BBox::new(v2(-4.0, -3.0), v2(12.0, 12.0)));
    }

    #[test]
    fn truncated_square_rotated_scaled() {
        check_rotated(
            &archimedean::truncated_square(),
            "4.8.8(rot20,scale0.7)",
            BBox::new(v2(-5.0, -5.0), v2(5.0, 5.0)),
            0.7,
            20.0,
        );
    }

    #[test]
    fn truncated_square_deterministic() {
        check_det(
            &archimedean::truncated_square(),
            "4.8.8",
            BBox::new(v2(-2.0, -2.0), v2(8.0, 8.0)),
        );
    }

    #[test]
    fn trihexagonal_covers_region() {
        check_covers(
            &archimedean::trihexagonal(),
            "3.6.3.6",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn trihexagonal_rotated_scaled() {
        check_rotated(
            &archimedean::trihexagonal(),
            "3.6.3.6(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn trihexagonal_deterministic() {
        check_det(
            &archimedean::trihexagonal(),
            "3.6.3.6",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    #[test]
    fn snub_trihexagonal_covers_region() {
        check_covers(
            &archimedean::snub_trihexagonal(),
            "3.3.3.3.6",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn snub_trihexagonal_rotated_scaled() {
        check_rotated(
            &archimedean::snub_trihexagonal(),
            "3.3.3.3.6(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn snub_trihexagonal_deterministic() {
        check_det(
            &archimedean::snub_trihexagonal(),
            "3.3.3.3.6",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    #[test]
    fn snub_trihexagonal_mirror_covers_region() {
        check_covers(
            &archimedean::snub_trihexagonal_mirror(),
            "3.3.3.3.6 mirror",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn snub_trihexagonal_mirror_rotated_scaled() {
        check_rotated(
            &archimedean::snub_trihexagonal_mirror(),
            "3.3.3.3.6 mirror(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn snub_trihexagonal_mirror_deterministic() {
        check_det(
            &archimedean::snub_trihexagonal_mirror(),
            "3.3.3.3.6 mirror",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    /// Mirror-distinctness / orientation: the mirror cell set is the exact
    /// y -> -y reflection of the original (involution), the lattice
    /// orientation flips (det sign), and NO p6 motion — a rotation by
    /// k*60 degrees about the hexagon centre composed with a lattice
    /// translation — maps the mirror cell set onto the original. Both cell
    /// sets carry their unique hexagon at the origin, so any congruence
    /// between them fixes the origin and is a pure rotation by k*60; the
    /// translation search over both lattices is a generous superset (a
    /// nonzero translation moves the hexagon off the origin and cannot
    /// match — the search confirms this empirically).
    #[test]
    fn snub_trihexagonal_mirror_is_distinct_enantiomorph() {
        let orig = archimedean::snub_trihexagonal();
        let mir = archimedean::snub_trihexagonal_mirror();

        // Orientation flip: det(A1, A2) = +7*sqrt(3)/2 -> -7*sqrt(3)/2.
        let det_o = orig.lattice[0].cross(orig.lattice[1]);
        let det_m = mir.lattice[0].cross(mir.lattice[1]);
        assert!(
            det_o > 0.0 && det_m < 0.0,
            "the mirror must flip the lattice orientation"
        );
        assert!(
            (det_o + det_m).abs() < 1e-12,
            "|det| must be preserved by reflection"
        );
        let seven_sqrt3_half = 7.0 * 3.0f64.sqrt() / 2.0;
        assert!(
            (det_o.abs() - seven_sqrt3_half).abs() < 1e-12,
            "det must be 7*sqrt(3)/2"
        );

        // Same cell inventory and the same area multiset (reflection is an
        // isometry): one hexagon + eight triangles, areas preserved.
        assert_eq!(mir.cells.len(), orig.cells.len());
        let mut areas_o: Vec<f64> = orig.cells.iter().map(|c| c.poly.area()).collect();
        let mut areas_m: Vec<f64> = mir.cells.iter().map(|c| c.poly.area()).collect();
        areas_o.sort_by(|a, b| a.partial_cmp(b).unwrap());
        areas_m.sort_by(|a, b| a.partial_cmp(b).unwrap());
        for (a, b) in areas_o.iter().zip(&areas_m) {
            assert!(
                (a - b).abs() < 1e-12,
                "cell areas must be reflection-invariant"
            );
        }

        // Canonical polygon-set key: per cell, the sorted 6-digit-rounded
        // vertex set; the whole set sorted. Equality is set equality of
        // polygon vertex sets.
        let key = |cells: &[Cell]| -> Vec<Vec<(i64, i64)>> {
            let mut out: Vec<Vec<(i64, i64)>> = cells
                .iter()
                .map(|c| {
                    let mut v: Vec<(i64, i64)> = c
                        .poly
                        .pts
                        .iter()
                        .map(|p| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64))
                        .collect();
                    v.sort();
                    v
                })
                .collect();
            out.sort();
            out
        };

        // Involution: reflecting the mirror cells recovers the original
        // cell set exactly — the mirror IS the y -> -y reflection.
        let reflected: Vec<Cell> = mir
            .cells
            .iter()
            .map(|c| {
                Cell {
                    poly: Polygon::from_slice(
                        &c.poly
                            .pts
                            .iter()
                            .map(|p| Vec2::new(p.x, -p.y))
                            .collect::<Vec<Vec2>>(),
                    ),
                    seed: c.seed,
                }
            })
            .collect();
        assert_eq!(
            key(&reflected),
            key(&orig.cells),
            "reflect(mirror cells) must equal the original cell set"
        );

        // No p6 motion maps the mirror cell set onto the original.
        let orig_key = key(&orig.cells);
        for k in 0..6u32 {
            let th = f64::from(k) * std::f64::consts::FRAC_PI_3;
            let (cos_t, sin_t) = (th.cos(), th.sin());
            for lat in [orig.lattice, mir.lattice] {
                for i in -2..=2 {
                    for j in -2..=2 {
                        let dx = f64::from(i) * lat[0].x + f64::from(j) * lat[1].x;
                        let dy = f64::from(i) * lat[0].y + f64::from(j) * lat[1].y;
                        let mut moved: Vec<Vec<(i64, i64)>> = mir
                            .cells
                            .iter()
                            .map(|c| {
                                let mut v: Vec<(i64, i64)> = c
                                    .poly
                                    .pts
                                    .iter()
                                    .map(|p| {
                                        let x = cos_t * p.x - sin_t * p.y + dx;
                                        let y = sin_t * p.x + cos_t * p.y + dy;
                                        ((x * 1e6).round() as i64, (y * 1e6).round() as i64)
                                    })
                                    .collect();
                                v.sort();
                                v
                            })
                            .collect();
                        moved.sort();
                        assert_ne!(
                            moved,
                            orig_key,
                            "a p6 motion (rot {k}*60, translation ({dx}, {dy})) must NOT map the mirror cell set onto the original"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn elongated_triangular_covers_region() {
        check_covers(
            &archimedean::elongated_triangular(),
            "3.3.3.4.4",
            BBox::new(v2(-3.0, -2.0), v2(11.0, 10.0)),
        );
    }

    #[test]
    fn elongated_triangular_rotated_scaled() {
        check_rotated(
            &archimedean::elongated_triangular(),
            "3.3.3.4.4(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn elongated_triangular_deterministic() {
        check_det(
            &archimedean::elongated_triangular(),
            "3.3.3.4.4",
            BBox::new(v2(-3.0, -2.0), v2(10.0, 9.0)),
        );
    }

    #[test]
    fn rhombitrihexagonal_covers_region() {
        check_covers(
            &archimedean::rhombitrihexagonal(),
            "3.4.6.4",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn rhombitrihexagonal_rotated_scaled() {
        check_rotated(
            &archimedean::rhombitrihexagonal(),
            "3.4.6.4(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn rhombitrihexagonal_deterministic() {
        check_det(
            &archimedean::rhombitrihexagonal(),
            "3.4.6.4",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    #[test]
    fn truncated_trihexagonal_covers_region() {
        check_covers(
            &archimedean::truncated_trihexagonal(),
            "4.6.12",
            BBox::new(v2(-4.0, -4.0), v2(16.0, 16.0)),
        );
    }

    #[test]
    fn truncated_trihexagonal_rotated_scaled() {
        check_rotated(
            &archimedean::truncated_trihexagonal(),
            "4.6.12(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn truncated_trihexagonal_deterministic() {
        check_det(
            &archimedean::truncated_trihexagonal(),
            "4.6.12",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    #[test]
    fn truncated_hexagonal_covers_region() {
        check_covers(
            &archimedean::truncated_hexagonal(),
            "3.12.12",
            BBox::new(v2(-4.0, -4.0), v2(16.0, 16.0)),
        );
    }

    #[test]
    fn truncated_hexagonal_rotated_scaled() {
        check_rotated(
            &archimedean::truncated_hexagonal(),
            "3.12.12(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn truncated_hexagonal_deterministic() {
        check_det(
            &archimedean::truncated_hexagonal(),
            "3.12.12",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    #[test]
    fn snub_square_covers_region() {
        check_covers(
            &archimedean::snub_square(),
            "3.3.4.3.4",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn snub_square_rotated_scaled() {
        check_rotated(
            &archimedean::snub_square(),
            "3.3.4.3.4(rot30,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn snub_square_deterministic() {
        check_det(
            &archimedean::snub_square(),
            "3.3.4.3.4",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }
}

