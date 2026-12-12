//! Zellij star-8 + saft patch: the one finite-patch example region of the
//! 22h(a) Moroccan zellij piece library (`medallion::zellij_kit`).
//!
//! **Honest origin (verbatim, BRIEF §0):** *"Source-anchored 8-point/45°
//! skeleton family (Kaplan 2022, Castéra 2010); fill pieces derived, not
//! transcribed; saft proportions undocumented — pinned here as a derived
//! choice. This is a piece-library **foundation**, not Castéra's inventory
//! and not a 22h(a) card."*
//!
//! The card is the rendered evaluation surface of the kit: exactly the
//! nine pieces of the kit's example region ([`region_pieces`]) — one unit
//! 8-point star (R = 1, the two-overlapping-squares construction of
//! Kaplan 2022 / Castéra 2010) plus eight safts (two per cardinal-axis
//! tip, the saft shape class "square + two isosceles triangles" of
//! Castéra 2010, proportions pinned as a derived choice, s = 2 − √2,
//! h = s/2) — emitted as a Nonperiodic finite patch.
//!
//! Provenance classes, as the kit module doc: **source-anchored** — the
//! 8-point star (two squares rotated 45°), the saft shape class, the 45°
//! edge norm; **derived** — the star cusp radius √(2−√2) (two-square
//! line-intersection arithmetic), the tip→cusp side (√2−1)·R, and the
//! saft proportions (**undocumented** in the open sources). **Never
//! claimed**: Castéra's inventory, its exact vertex coordinates, or its
//! scale system (out-of-print book, ACR 1999 — do not fabricate).
//!
//! The region closes exactly in Q(√2) ⊂ K16 (the REGION-SPIKE pin, the
//! kit's G2 battery): 9 pieces, 52 unique segments, 12 shared (8
//! star-saft legs + 4 saft-saft long edges), 40 boundary segments, exact
//! area 80 − 52√2. As a finite patch the domain IS the nine-piece
//! union: views beyond the rim return no tiles (the `jeandel-rao` /
//! `girih-decagon-patch` precedent), and a view around the rim shows
//! the whole nine-tile patch. Floats appear only at the emission
//! boundary (`Piece::fl_vertices`); every correctness invariant is the
//! kit's exact Kq16 battery.

use std::sync::OnceLock;

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::params::{ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::TilingCategory;
use tess_core::tiling::{FamilyTag, Query, Tile, Tiling, TilingResult};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, SIMILARITY_PARAMS};
use crate::medallion::zellij_kit::pieces::region_pieces;

// =============================================================
// The emitted patch: the kit's nine example-region pieces, float
// polygons at the emission boundary, with the prototile indices.
// =============================================================

/// The output prototile index of a kit piece (main tile first):
/// star8 -> 0, every saft placement -> 1.
fn proto_of(id: &str) -> u8 {
    match id {
        "star8" => 0,
        _ => 1,
    }
}

/// The nine patch polygons in kit coordinates, built once:
/// `(proto index, float vertices)` for star8 + saft0..saft7.
fn patch_polys() -> &'static Vec<(u8, Vec<Vec2>)> {
    static PATCH: OnceLock<Vec<(u8, Vec<Vec2>)>> = OnceLock::new();
    PATCH.get_or_init(|| {
        region_pieces()
            .iter()
            .map(|p| {
                let pts = p
                    .fl_vertices()
                    .iter()
                    .map(|&(x, y)| Vec2::new(x, y))
                    .collect();
                (proto_of(p.id), pts)
            })
            .collect()
    })
}

/// Zellij Star-8 and Saft Patch — the kit's finite example region.
pub struct ZellijStar8SaftPatchTiling;

impl Tiling for ZellijStar8SaftPatchTiling {
    fn id(&self) -> &'static str {
        "zellij-star8-saft-patch"
    }

    fn name(&self) -> &'static str {
        "Zellij Star-8 and Saft Patch (finite)"
    }

    fn description(&self) -> &'static str {
        "Finite zellij example region of the 22h(a) piece library: one unit 8-point star (two overlapping squares, cusp radius sqrt(2-sqrt2), R = 1) plus eight safts (square + two isosceles triangles; s = 2-sqrt2, h = s/2 pinned as a derived choice), two per cardinal-axis star tip. Nine pieces, exact Q(sqrt2) geometry (K16-carried), edge-to-edge topological disk: 52 unique segments, 12 shared (8 star-saft legs + 4 saft-saft long edges), 40 boundary segments, area 80 - 52*sqrt2. Source-anchored 8-point/45-degree skeleton family (Kaplan 2022, Castéra 2010); saft proportions undocumented — derived, not transcribed."
    }

    fn category(&self) -> TilingCategory {
        // Classified Nonperiodic, not Islamic (the girih-decagon-patch
        // precedent): this is a FINITE patch, and the browse card renders
        // the wallpaper-group line for every periodic category. As a
        // Nonperiodic primary the card omits the meaningless group and
        // states the declared translational character instead
        // ("finite patch (non-periodic)"), consistent with the other
        // non-repeating cards; the Hirschhorn pentagon / girih-decagon
        // patch precede a non-repeating structure carried by a family
        // register (Islamic here) with a Nonperiodic primary tab. The
        // islamic family docs and registration are unchanged — the family
        // docs guard keys on the register function, not the category.
        TilingCategory::Nonperiodic
    }

    fn params(&self) -> &'static [ParamSpec] {
        &SIMILARITY_PARAMS
    }

    fn default_color_mode(&self) -> ColorMode {
        ColorMode::Proto
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let meta = SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None).with_notes(
            "finite patch; 8-point zellij star (R = 1) + eight safts; 9 tiles; \
             exact Q(sqrt2) edge-to-edge disk (52 segments, 12 shared, 40 boundary; \
             area 80 - 52*sqrt2)",
        );
        let map = similarity_map(params);
        let inv = map.inverse();

        // Degenerate-view guard (patch-coordinates hull of the query).
        let mut rmin = Vec2::new(f64::MAX, f64::MAX);
        let mut rmax = Vec2::new(f64::MIN, f64::MIN);
        for &corner in query.region.corners().iter() {
            let q = inv.transform(corner);
            rmin.x = rmin.x.min(q.x);
            rmin.y = rmin.y.min(q.y);
            rmax.x = rmax.x.max(q.x);
            rmax.y = rmax.y.max(q.y);
        }
        if BBox::new(rmin, rmax).area() <= 1e-12 {
            return TilingResult {
                tiles: Vec::new(),
                symmetry: meta,
                periodic: None,
                message: Some("empty view"),
            };
        }

        // Finite patch: emit exactly the pieces reaching the query box.
        let mut tiles = Vec::with_capacity(9);
        for (proto, pts) in patch_polys() {
            let poly = Polygon::from_slice(pts).transform(&map);
            if poly.aabb().intersects(query.region) {
                tiles.push(Tile {
                    family: FamilyTag::None,
                    reflected: false,
                    proto: *proto,
                    seed: u32::from(*proto),
                    level: 0,
                    poly,
                });
            }
        }
        TilingResult {
            tiles,
            symmetry: meta,
            periodic: None,
            message: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::medallion::zellij_kit::batteries::{g1_piece_invariants, g2_region_edge_mates};

    /// The whole-patch view: the nine-piece union is contained in
    /// ±(4 − 3√2/2) ≈ ±1.8787, so this window shows every tile.
    fn whole_patch_region() -> BBox {
        BBox::new(Vec2::new(-3.0, -3.0), Vec2::new(3.0, 3.0))
    }

    /// A central window fully inside the unit star (the star's inscribed
    /// axis-aligned square is ±(√2/2) ≈ ±0.7071), so coverage and the
    /// clipped-area identity are meaningful without sampling the patch's
    /// concave rim corners.
    fn inner_star_region() -> BBox {
        BBox::new(Vec2::new(-0.5, -0.5), Vec2::new(0.5, 0.5))
    }

    /// The 9-tile patch: exactly one star8 (proto 0) + eight safts
    /// (proto 1), in kit emission order.
    #[test]
    fn zellij_star8_saft_patch_tile_census() {
        let p = ParamSet::default_for(ZellijStar8SaftPatchTiling.params());
        let r = ZellijStar8SaftPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert_eq!(r.tiles.len(), 9, "the patch must emit exactly 9 tiles");
        let star = r.tiles.iter().filter(|t| t.proto == 0).count();
        let safts = r.tiles.iter().filter(|t| t.proto == 1).count();
        assert_eq!((star, safts), (1, 8), "one star8 + eight safts");
        assert_eq!(r.tiles[0].poly.pts.len(), 16, "star8 is a 16-gon");
        for t in &r.tiles[1..] {
            assert_eq!(t.poly.pts.len(), 6, "each saft is a 6-gon");
        }
        // Deterministic emission order: star first, then kit placements.
        let pieces = region_pieces();
        assert_eq!(r.tiles.len(), pieces.len());
        for (tile, piece) in r.tiles.iter().zip(pieces.iter()) {
            assert_eq!(tile.proto, proto_of(piece.id));
            let want: Vec<Vec2> = piece
                .fl_vertices()
                .iter()
                .map(|&(x, y)| Vec2::new(x, y))
                .collect();
            assert_eq!(tile.poly.pts, want, "tile geometry must match kit piece {}", piece.id);
        }
    }

    /// Exact kit geometry closure/area: the G1 piece invariants and the
    /// G2 region battery (52 unique segments / 12 shared / 40 boundary /
    /// exact area identity 80 − 52√2) re-run on the region the card
    /// emits.
    #[test]
    fn zellij_star8_saft_patch_region_geometry_closes() {
        g1_piece_invariants();
        g2_region_edge_mates();
    }

    /// A second, card-level float area check: the emitted nine polygons'
    /// shoelace areas sum to the REGION-SPIKE decimal constant
    /// 80 − 52√2 to < 1e-9 (the emission-boundary cross-check).
    #[test]
    fn zellij_star8_saft_patch_emitted_area_identity() {
        let p = ParamSet::default_for(ZellijStar8SaftPatchTiling.params());
        let r = ZellijStar8SaftPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert_eq!(r.tiles.len(), 9);
        let mut sum = 0.0;
        for t in &r.tiles {
            sum += t.poly.area();
        }
        let want = 80.0 - 52.0 * std::f64::consts::SQRT_2; // 6.46089475659905746
        assert!(
            (sum - want).abs() < 1e-9,
            "emitted patch area {sum} vs 80 − 52√2 {want}"
        );
    }

    #[test]
    fn zellij_star8_saft_patch_covers_region() {
        check_covers(&ZellijStar8SaftPatchTiling, "zellij-star8-saft-patch", inner_star_region());
    }

    #[test]
    fn zellij_star8_saft_patch_rotated_scaled() {
        check_rotated(
            &ZellijStar8SaftPatchTiling,
            "zellij-star8-saft-patch(rot22.5,scale0.7)",
            BBox::new(Vec2::new(-0.3, -0.3), Vec2::new(0.3, 0.3)),
            0.7,
            22.5,
        );
    }

    #[test]
    fn zellij_star8_saft_patch_deterministic() {
        check_det(&ZellijStar8SaftPatchTiling, "zellij-star8-saft-patch", whole_patch_region());
    }

    #[test]
    fn zellij_star8_saft_patch_empty_beyond_patch() {
        let region = BBox::new(Vec2::new(60.0, 60.0), Vec2::new(70.0, 70.0));
        let p = ParamSet::default_for(ZellijStar8SaftPatchTiling.params());
        let r = ZellijStar8SaftPatchTiling.generate(&p, &Query { region });
        assert!(r.tiles.is_empty(), "tiles generated outside the patch");
        assert!(r.message.is_none(), "{:?}", r.message);
    }

    #[test]
    fn default_view_shows_the_whole_patch() {
        let p = ParamSet::default_for(ZellijStar8SaftPatchTiling.params());
        let r = ZellijStar8SaftPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert_eq!(
            r.tiles.len(),
            9,
            "a view around the rim must show the whole nine-tile patch"
        );
    }

    /// Byte-determinism beyond the geometry tuple compare: a canonical
    /// serialization of the emitted tile poses is identical across two
    /// runs (the G4 byte-identity gate).
    #[test]
    fn zellij_star8_saft_patch_emission_is_byte_identical() {
        let p = ParamSet::default_for(ZellijStar8SaftPatchTiling.params());
        let q = Query { region: whole_patch_region() };
        let render = || {
            let r = ZellijStar8SaftPatchTiling.generate(&p, &q);
            let mut s = String::new();
            for t in &r.tiles {
                s.push_str(&format!(
                    "{}:{}:{}|",
                    t.proto, t.seed, t.level
                ));
                for v in &t.poly.pts {
                    s.push_str(&format!("{:.17},{:.17};", v.x, v.y));
                }
                s.push('\n');
            }
            s
        };
        assert_eq!(render(), render(), "emission bytes differ across two runs");
    }
}
