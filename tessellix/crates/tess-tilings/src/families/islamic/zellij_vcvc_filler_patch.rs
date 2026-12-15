//! Zellij VCVC filler patch: Kaplan's published GenerativeZellij filler
//! `VCVC:0` as a finite patch of the 22h(a) Moroccan zellij piece
//! library (`medallion::zellij_kit`).
//!
//! **Honest origin:** the patch is the published GenerativeZellij filler
//! library entry — key `VCVC`, cluster 0 (the companion library to
//! *"Generative Zellij"*, Bridges 2022, bridges2022-285). The published
//! table carries FLOAT vertices; the exact Q(√2) vertices emitted here
//! are **derived, not transcribed**: every published vertex was snapped
//! to the exact 45°-family Q(√2) lattice (merge tolerance swept over
//! {0.008, 0.012, 0.020}·lmin, lmin = 17.074 the published minimum edge
//! length; the snapped table is stable across the whole sweep, max
//! per-piece deviation 0.0096·lmin). Never claimed: that Kaplan
//! published exact vertex coordinates for these fillers (he does not —
//! the library is floats), or that the filler proportions are Castéra's
//! inventory.
//!
//! The composition: 4 unit 8-point stars (two overlapping squares,
//! R = 1, the source-anchored kit star8 — the four placements are pure
//! translations of it), 2 hexagon fillers (2 long + 4 unit edges), 4
//! hexagon fillers (2 √2 + 4 unit edges), 8 kite fillers (2 unit + 2
//! leg edges; all eight 45°-orientations), 2 dart fillers (2 long + 2
//! √2 edges) — the four filler classes are Kaplan's published design,
//! their exact coordinates derived here ([`fillers`](crate::medallion::zellij_kit::fillers)).
//!
//! The region closes exactly in Q(√2) ⊂ K16 (the F-batteries): 20
//! pieces, 100 unique segments, 40 shared + 60 boundary, 81 vertices
//! with 21 interior vertices at an exact 360° angle sum, exact area
//! 38 − 6√2. As a finite patch the domain IS the twenty-piece union:
//! views beyond the rim return no tiles (the
//! `zellij-star8-saft-patch` / `girih-decagon-patch` precedent), and a
//! view around the rim shows the whole twenty-tile patch. Floats appear
//! only at the emission boundary (`Piece::fl_vertices`); every
//! correctness invariant is the kit's exact Kq16 battery.

use std::sync::OnceLock;

use tess_core::geometry::{BBox, Polygon, Vec2};
use tess_core::params::{ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::TilingCategory;
use tess_core::tiling::{FamilyTag, Query, Tile, Tiling, TilingResult};
use tess_core::view::ColorMode;

use crate::lattice::{similarity_map, SIMILARITY_PARAMS};
use crate::medallion::zellij_kit::fillers::vcvc0_pieces;

// =============================================================
// The emitted patch: the VCVC:0 twenty pieces, float polygons at
// the emission boundary, with the prototile indices.
// =============================================================

/// The output prototile index of a VCVC:0 piece (class-prefix match,
/// main tile first): star8 -> 0, hexagon(long+unit) -> 1,
/// hexagon(√2+unit) -> 2, kite(unit+leg) -> 3, dart(long+√2) -> 4.
fn proto_of(id: &str) -> u8 {
    let class = id.rsplit_once('-').map(|(c, _)| c).unwrap_or(id);
    match class {
        "star8" => 0,
        "hex-long-unit" => 1,
        "hex-sq2-unit" => 2,
        "kite-leg-unit" => 3,
        "dart-long-sq2" => 4,
        _ => panic!("proto_of: unknown VCVC:0 piece id {id}"),
    }
}

/// The twenty patch polygons in kit coordinates, built once:
/// `(proto index, float vertices)` for the VCVC:0 si00..si19 order.
fn patch_polys() -> &'static Vec<(u8, Vec<Vec2>)> {
    static PATCH: OnceLock<Vec<(u8, Vec<Vec2>)>> = OnceLock::new();
    PATCH.get_or_init(|| {
        vcvc0_pieces()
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

/// Zellij VCVC Filler Patch — the published GenerativeZellij VCVC:0
/// filler cluster as a finite patch.
pub struct ZellijVcvcFillerPatchTiling;

impl Tiling for ZellijVcvcFillerPatchTiling {
    fn id(&self) -> &'static str {
        "zellij-vcvc-filler-patch"
    }

    fn name(&self) -> &'static str {
        "Zellij VCVC Filler Patch (finite)"
    }

    fn description(&self) -> &'static str {
        "Finite zellij patch of Kaplan's published GenerativeZellij filler library (key VCVC, cluster 0; Generative Zellij, Bridges 2022): four unit 8-point stars (two overlapping squares, R = 1), two hexagon fillers (2 long + 4 unit edges), four hexagon fillers (2 sqrt2 + 4 unit edges), eight kite fillers (2 unit + 2 leg edges, all eight 45-degree orientations), two dart fillers (2 long + 2 sqrt2 edges). Twenty pieces, edge-to-edge topological disk: 100 unique segments, 40 shared, 60 boundary, 21 interior vertices at exact 360 degrees, area 38 - 6*sqrt2. The published float table is snapped to exact Q(sqrt2) (K16-carried) - derived, not transcribed; the 8-point/45-degree skeleton family is source-anchored (Kaplan 2022, Castéra 2010)."
    }

    fn category(&self) -> TilingCategory {
        // Classified Nonperiodic, not Islamic (the girih-decagon-patch
        // / zellij-star8-saft-patch precedent): this is a FINITE patch,
        // and the browse card renders the wallpaper-group line for
        // every periodic category. As a Nonperiodic primary the card
        // omits the meaningless group and states the declared
        // translational character instead ("finite patch (non-periodic)"),
        // consistent with the other non-repeating cards; the islamic
        // family docs and registration are unchanged — the family docs
        // guard keys on the register function, not the category.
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
            "finite patch; GenerativeZellij VCVC:0 filler cluster 0; 20 tiles; \
             exact Q(sqrt2) edge-to-edge disk (100 segments, 40 shared, 60 boundary; \
             area 38 - 6*sqrt2)",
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
        let mut tiles = Vec::with_capacity(20);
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
    use crate::medallion::zellij_kit::fillers::{f1_filler_piece_invariants, f2_vcvc0_region};

    /// The whole-patch view: the patch bbox is x ∈ [−(6+3√2)/2,
    /// (6+3√2)/2] ≈ ±5.1213, y ∈ [−(6+√2)/2, (2+√2)/2] ≈ [−3.7071,
    /// 1.7071], so this window shows every tile.
    fn whole_patch_region() -> BBox {
        BBox::new(Vec2::new(-6.0, -4.5), Vec2::new(6.0, 2.5))
    }

    /// The verified interior window of the patch: BBox((-1,-2),(1,0))
    /// lies fully inside the twenty-piece union (faithful-replica
    /// verified before the card was written: 2000/2000 sample points
    /// covered, clipped-area identity green).
    fn covers_region() -> BBox {
        BBox::new(Vec2::new(-1.0, -2.0), Vec2::new(1.0, 0.0))
    }

    /// The 20-tile patch: exactly 4 star8 (proto 0) + 2
    /// hexagon(long+unit) (proto 1) + 4 hexagon(√2+unit) (proto 2) +
    /// 8 kite(unit+leg) (proto 3) + 2 dart(long+√2) (proto 4), in
    /// published si order.
    #[test]
    fn zellij_vcvc_filler_patch_tile_census() {
        let p = ParamSet::default_for(ZellijVcvcFillerPatchTiling.params());
        let r = ZellijVcvcFillerPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert_eq!(r.tiles.len(), 20, "the patch must emit exactly 20 tiles");
        let mut counts = [0usize; 5];
        for t in &r.tiles {
            counts[t.proto as usize] += 1;
        }
        assert_eq!(counts, [4, 2, 4, 8, 2], "VCVC:0 class census");
        // Per-class vertex counts: stars are 16-gons, hexagons 6-gons,
        // kites and darts 4-gons.
        let pieces = vcvc0_pieces();
        for (t, piece) in r.tiles.iter().zip(pieces.iter()) {
            let want_nv = match proto_of(piece.id) {
                0 => 16,
                1 | 2 => 6,
                _ => 4,
            };
            assert_eq!(t.poly.pts.len(), want_nv, "{} vertex count", piece.id);
        }
        // Deterministic emission order: published si order, geometry
        // byte-equal to the kit table at the emission boundary.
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

    /// Exact kit geometry closure/area: the F1 filler-class invariants
    /// and the F2 VCVC:0 region battery (100 unique segments / 40
    /// shared / 60 boundary / 21 exact-360° interior vertices / exact
    /// area identity 38 − 6√2) re-run on the region the card emits.
    #[test]
    fn zellij_vcvc_filler_patch_region_geometry_closes() {
        f1_filler_piece_invariants();
        f2_vcvc0_region();
    }

    /// A second, card-level float area check: the emitted twenty
    /// polygons' shoelace areas sum to the region decimal constant
    /// 38 − 6√2 to < 1e-9 (the emission-boundary cross-check).
    #[test]
    fn zellij_vcvc_filler_patch_emitted_area_identity() {
        let p = ParamSet::default_for(ZellijVcvcFillerPatchTiling.params());
        let r = ZellijVcvcFillerPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert_eq!(r.tiles.len(), 20);
        let mut sum = 0.0;
        for t in &r.tiles {
            sum += t.poly.area();
        }
        let want = 38.0 - 6.0 * std::f64::consts::SQRT_2; // 29.51471862576142971
        assert!(
            (sum - want).abs() < 1e-9,
            "emitted patch area {sum} vs 38 − 6√2 {want}"
        );
    }

    #[test]
    fn zellij_vcvc_filler_patch_covers_region() {
        check_covers(&ZellijVcvcFillerPatchTiling, "zellij-vcvc-filler-patch", covers_region());
    }

    #[test]
    fn zellij_vcvc_filler_patch_rotated_scaled() {
        // Scale 0.7 + rotation 22.5°: the sampled window is ±0.3
        // around the transformed centre of the covers region,
        // (0, −1) → M((0,−1)) = (0.7·sin22.5°, −0.7·cos22.5°).
        let a = 22.5_f64.to_radians();
        let c = Vec2::new(0.7 * a.sin(), -0.7 * a.cos());
        check_rotated(
            &ZellijVcvcFillerPatchTiling,
            "zellij-vcvc-filler-patch(rot22.5,scale0.7)",
            BBox::new(Vec2::new(c.x - 0.3, c.y - 0.3), Vec2::new(c.x + 0.3, c.y + 0.3)),
            0.7,
            22.5,
        );
    }

    #[test]
    fn zellij_vcvc_filler_patch_deterministic() {
        check_det(&ZellijVcvcFillerPatchTiling, "zellij-vcvc-filler-patch", whole_patch_region());
    }

    #[test]
    fn zellij_vcvc_filler_patch_empty_beyond_patch() {
        let region = BBox::new(Vec2::new(60.0, 60.0), Vec2::new(70.0, 70.0));
        let p = ParamSet::default_for(ZellijVcvcFillerPatchTiling.params());
        let r = ZellijVcvcFillerPatchTiling.generate(&p, &Query { region });
        assert!(r.tiles.is_empty(), "tiles generated outside the patch");
        assert!(r.message.is_none(), "{:?}", r.message);
    }

    #[test]
    fn default_view_shows_the_whole_patch() {
        let p = ParamSet::default_for(ZellijVcvcFillerPatchTiling.params());
        let r = ZellijVcvcFillerPatchTiling.generate(&p, &Query { region: whole_patch_region() });
        assert!(r.message.is_none(), "{:?}", r.message);
        assert_eq!(
            r.tiles.len(),
            20,
            "a view around the rim must show the whole twenty-tile patch"
        );
    }

    /// Byte-determinism beyond the geometry tuple compare: a canonical
    /// serialization of the emitted tile poses is identical across two
    /// runs (the G4 byte-identity gate).
    #[test]
    fn zellij_vcvc_filler_patch_emission_is_byte_identical() {
        let p = ParamSet::default_for(ZellijVcvcFillerPatchTiling.params());
        let q = Query { region: whole_patch_region() };
        let render = || {
            let r = ZellijVcvcFillerPatchTiling.generate(&p, &q);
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