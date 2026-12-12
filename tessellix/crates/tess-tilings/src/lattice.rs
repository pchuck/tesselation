//! Data-driven generator for periodic (wallpaper) tilings.
//!
//! A [`LatticeTiling`] is fully described by:
//! * a lattice basis (two vectors in "cell space"),
//! * a set of cell polygons (prototiles, in cell space — they may extend
//!   beyond the unit cell, only their lattice translates must tile the plane),
//! * a cell-to-world map (default: uniform scale + rotation, but any
//!   affine map works, which is how anisotropic families are expressed),
//! * symmetry metadata (wallpaper group, lattice kind).
//!
//! Adding a new uniform / Archimedean / rectangular tiling is therefore a
//! small data table, not new code.

use tess_core::category::TilingCategory;
use tess_core::geometry::{Affine, BBox, Polygon, Vec2};
use tess_core::params::{ParamId, ParamSet, ParamSpec};
use tess_core::symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
use tess_core::tiling::{Query, Tile, Tiling, TilingResult};
use tess_core::view::ColorMode;

/// Upper bound on tiles generated for a single view.
pub const MAX_TILES: usize = 250_000;

/// How the `seed` (pattern color) is derived from lattice coordinates.
#[derive(Debug, Clone, Copy, Default)]
pub enum SeedPattern {
    /// Seed comes only from the per-cell value.
    #[default]
    Uniform,
    /// Seed parity alternates with `(i + j)` — checkerboard.
    Checker,
    /// Seed cycles with `(i - j)` — 3-coloring for hex/triangle lattices.
    Triad,
    /// Seed parity alternates with the lattice row index `j` — alternate
    /// courses for paver bonds.
    Rows,
}

impl SeedPattern {
    pub(crate) fn base(self, i: i64, j: i64) -> u32 {
        // Overflow-safe index arithmetic (M7): a window within the tile
        // budget can still sit at extreme lattice coordinates (a thin
        // sliver near the i64 edges), where plain `+`/`-` would
        // overflow-panic in debug builds. Reducing each index mod the
        // pattern period first is mathematically identical to the plain
        // form for every i, j whose difference/sum fits in i64 — so
        // normal regions are unaffected — and defined at the extremes
        // (rem_euclid never overflows for a positive divisor).
        match self {
            SeedPattern::Uniform => 0,
            SeedPattern::Checker => ((i.rem_euclid(2) + j.rem_euclid(2)) % 2) as u32,
            SeedPattern::Triad => {
                ((((i.rem_euclid(3) - j.rem_euclid(3)) % 3) + 3) % 3) as u32
            }
            SeedPattern::Rows => j.rem_euclid(2) as u32,
        }
    }
}

/// One prototile in cell space.
#[derive(Debug, Clone)]
pub struct Cell {
    pub poly: Polygon,
    /// Added to the lattice-derived seed; e.g. distinguishes octagon vs.
    /// square in the 4.8.8 tiling.
    pub seed: u32,
}

pub const SCALE_ID: ParamId = ParamId::new("scale");
pub const ROTATION_ID: ParamId = ParamId::new("rotation");

/// Standard parameters shared by all lattice tilings.
pub const SIMILARITY_PARAMS: [ParamSpec; 2] = [
    // Default scale 1.0: unit tiles at unit scale (a 0.1 default forced
    // Hirschhorn growth to a ~10× larger patch and hung the UIs).
    ParamSpec::float(SCALE_ID, "scale", 0.1, 50.0, 0.05, 1.0),
    ParamSpec::angle(ROTATION_ID, "rotation (deg)", 0.0, 360.0, 5.0, 0.0),
];

/// Default cell-space-to-world map: uniform scale then rotation.
pub fn similarity_map(p: &ParamSet) -> Affine {
    let s = p.float(SCALE_ID, 1.0);
    let r = p.angle(ROTATION_ID, 0.0).to_radians();
    Affine::scale(s).then(Affine::rotation(r))
}

/// A periodic tiling specified as (lattice basis, cells, map, symmetry).
pub struct LatticeTiling {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Lattice basis vectors, in cell space.
    pub lattice: [Vec2; 2],
    /// Prototiles, in cell space.
    pub cells: Vec<Cell>,
    /// Translation applied in cell space before the map.
    pub offset: Vec2,
    pub group: WallpaperGroup,
    pub lattice_kind: LatticeKind,
    /// Canonical display category (declared by each table — see
    /// [`TilingCategory`]).
    pub category: TilingCategory,
    /// Additional display categories (multi-tab membership, M76).
    /// `&[]` for most tilings; e.g. the three regular tilings also
    /// appear under Laves, and the wallpaper-group representatives
    /// also appear under the Wallpaper catalog tab.
    pub secondary: &'static [TilingCategory],
    pub seed_pattern: SeedPattern,
    pub params: &'static [ParamSpec],
    /// Builds the linear map from cell space to world space from params.
    pub make_map: fn(&ParamSet) -> Affine,
    /// Default color mode for UIs.
    pub color_mode: ColorMode,
}

impl Tiling for LatticeTiling {
    fn id(&self) -> &'static str {
        self.id
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn category(&self) -> TilingCategory {
        self.category
    }

    fn secondary_categories(&self) -> &'static [TilingCategory] {
        self.secondary
    }

    fn declared_symmetry(&self) -> Option<SymmetryMeta> {
        Some(SymmetryMeta::new(self.group, self.lattice_kind))
    }

    fn lattice_basis(&self) -> Option<[Vec2; 2]> {
        Some(self.lattice)
    }

    fn params(&self) -> &'static [ParamSpec] {
        self.params
    }

    fn default_color_mode(&self) -> ColorMode {
        self.color_mode
    }

    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult {
        let t = (self.make_map)(params);
        let l1 = t.transform(self.lattice[0]);
        let l2 = t.transform(self.lattice[1]);
        let origin = t.transform(self.offset);
        let det = l1.cross(l2);
        let meta = SymmetryMeta::new(self.group, self.lattice_kind);
        if det.abs() < 1e-12 {
            return TilingResult {
                tiles: Vec::new(),
                symmetry: meta,
                periodic: None,
                message: Some("degenerate parameter values"),
            };
        }

        // Inverse of the lattice map p -> origin + [l1 l2] * u.
        let inv = |p: Vec2| -> Vec2 {
            let q = p - origin;
            Vec2::new(
                (l2.y * q.x - l2.x * q.y) / det,
                (-l1.y * q.x + l1.x * q.y) / det,
            )
        };

        // Region corners in cell (lattice) coordinates.
        let mut u_min = inv(query.region.corners()[0]);
        let mut u_max = u_min;
        for &c in &query.region.corners()[1..] {
            let u = inv(c);
            u_min.x = u_min.x.min(u.x);
            u_min.y = u_min.y.min(u.y);
            u_max.x = u_max.x.max(u.x);
            u_max.y = u_max.y.max(u.y);
        }

        // Cells may extend outside the unit cell; pad the index ranges.
        //
        // The cell polygons live in cell space, but the index ranges live
        // in lattice coordinates (u space): the tile at index (i, j) is
        // the cell translated by `offset + i*a1 + j*a2` in cell space,
        // which in u space is exactly the cell shifted by (i, j). So the
        // per-cell extents must be measured in u space: map every cell
        // vertex through `u(p) = A⁻¹ p` (A = [a1 a2], the lattice basis as
        // columns) and take that bounding box. Using the cell-space AABB
        // here instead would only be safe when the basis happens to be
        // close to the standard basis — correctness must not depend on
        // that.
        let (a1, a2) = (self.lattice[0], self.lattice[1]);
        let det_a = a1.cross(a2);
        // det_a cannot be ~0 here: l1×l2 = det(map)·det_a was checked
        // above, and det(map) is finite and bounded away from zero only
        // via this same product — a singular basis trips that check.
        debug_assert!(det_a.abs() >= 1e-12, "degenerate lattice basis");
        let inv_det_a = 1.0 / det_a;
        let u_of = |p: Vec2| {
            Vec2::new(
                (a2.y * p.x - a2.x * p.y) * inv_det_a,
                (a1.x * p.y - a1.y * p.x) * inv_det_a,
            )
        };
        let mut cumin = Vec2::new(f64::MAX, f64::MAX);
        let mut cumax = Vec2::new(f64::MIN, f64::MIN);
        for cell in &self.cells {
            for p in &cell.poly.pts {
                let u = u_of(*p);
                cumin.x = cumin.x.min(u.x);
                cumin.y = cumin.y.min(u.y);
                cumax.x = cumax.x.max(u.x);
                cumax.y = cumax.y.max(u.y);
            }
        }

        // A tile at (i, j) has u-space extent `cell_u_aabb + (i, j)`, so
        // it can intersect the region (whose u bbox is [u_min, u_max])
        // only if
        //   i ∈ [u_min.x - cumax.x, u_max.x - cumin.x]  (componentwise in j).
        //
        // Bound extraction saturates (M7): Rust's float→int `as` casts
        // saturate by definition — NaN → 0, ±inf and anything beyond
        // ±2^63 → ±i64::MAX/MIN — and the ±1 index padding uses
        // saturating arithmetic, so extreme or non-finite region
        // coordinates can never overflow-panic here. Consequences, all
        // defined: a NaN-bound region collapses to the index-0 window
        // (the per-tile AABB filter below then drops every candidate —
        // an empty result); an enormous or infinite window saturates
        // the tile count below and refuses honestly.
        let i0 = ((u_min.x - cumax.x).floor() as i64).saturating_sub(1);
        let i1 = ((u_max.x - cumin.x).ceil() as i64).saturating_add(1);
        let j0 = ((u_min.y - cumax.y).floor() as i64).saturating_sub(1);
        let j1 = ((u_max.y - cumin.y).ceil() as i64).saturating_add(1);
        // Budget in i128 with saturating multiplication: the widest
        // possible window (i64::MIN..=i64::MAX) spans 2^64 indices per
        // axis, so the count is computed in 128 bits where it stays
        // exact; a saturated product is far beyond MAX_TILES and
        // refuses. Any window that passes (≤ MAX_TILES cells) is far
        // inside the exact range, so normal finite regions see
        // identical output.
        let n_i = (i1 as i128 - i0 as i128 + 1).max(0);
        let n_j = (j1 as i128 - j0 as i128 + 1).max(0);

        if n_i
            .saturating_mul(n_j)
            .saturating_mul(self.cells.len() as i128)
            > MAX_TILES as i128
        {
            return TilingResult {
                tiles: Vec::new(),
                symmetry: meta,
                periodic: Some([l1, l2]),
                message: Some("too many tiles for this view — zoom in"),
            };
        }

        // Transform cells to world space once (per cell), reuse for all (i, j).
        let world_cells: Vec<(Polygon, u32)> = self
            .cells
            .iter()
            .map(|c| (c.poly.transform(&t), c.seed))
            .collect();
        let cell_aabb: Vec<BBox> = world_cells.iter().map(|(p, _)| p.aabb()).collect();

        // Family palette identity derived from the card's registry
        // category: the Uniform / Two-Uniform polygon-type rule
        // (`paint::family_slot`) keys off this tag; every other category
        // (Laves duals, Islamic, pavers, …) sharing this emitter stays
        // untagged. `TilingCategory` and `FamilyTag` remain distinct
        // concepts — the mapping is deliberate and closed here.
        let family = match self.category {
            TilingCategory::Uniform => tess_core::tiling::FamilyTag::Uniform,
            TilingCategory::TwoUniform => tess_core::tiling::FamilyTag::TwoUniform,
            _ => tess_core::tiling::FamilyTag::None,
        };
        let mut tiles = Vec::new();
        for i in i0..=i1 {
            for j in j0..=j1 {
                let tr = origin + l1 * i as f64 + l2 * j as f64;
                let base = self.seed_pattern.base(i, j);
                for (ci, (poly, seed)) in world_cells.iter().enumerate() {
                    let b = cell_aabb[ci];
                    let bb = BBox::new(b.min + tr, b.max + tr);
                    if !bb.intersects(query.region) {
                        continue;
                    }
                    tiles.push(Tile { family, reflected: false,
                        proto: ci as u8,
                        poly: poly.translated(tr),
                        seed: base.wrapping_add(*seed), level: 0,
                    });
                }
            }
        }

        TilingResult {
            tiles,
            symmetry: meta,
            periodic: Some([l1, l2]),
            message: None,
        }
    }
}

/// M7 regression battery: the culling-budget arithmetic (bounds
/// extraction + tile-count comparison + seed pattern) must be
/// panic-free at the extremes of the input domain — huge, one-sided,
/// infinite and NaN bboxes, and thin slivers at extreme lattice
/// coordinates — while leaving normal finite regions untouched.
#[cfg(test)]
mod tests {
    use super::*;

    /// Unit-square lattice tiling with the given seed pattern — a
    /// minimal fixture for the budget arithmetic (one cell, unit basis,
    /// identity map at default params).
    fn square_tiling(seed: SeedPattern) -> LatticeTiling {
        LatticeTiling {
            id: "test-square",
            name: "Test square",
            description: "unit-square lattice tiling (M7 budget tests)",
            lattice: [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)],
            cells: vec![Cell {
                poly: Polygon::new(vec![
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(1.0, 1.0),
                    Vec2::new(0.0, 1.0),
                ]),
                seed: 0,
            }],
            offset: Vec2::new(0.0, 0.0),
            group: WallpaperGroup::P4m,
            lattice_kind: LatticeKind::Square,
            category: TilingCategory::Uniform,
            secondary: &[],
            seed_pattern: seed,
            params: &SIMILARITY_PARAMS,
            make_map: similarity_map,
            color_mode: ColorMode::Single,
        }
    }

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    const REFUSAL: &str = "too many tiles for this view — zoom in";

    /// Normal small region: window arithmetic unchanged — exactly the
    /// 3×3 cells touching [-0.5, 1.5]² generate.
    #[test]
    fn lattice_small_region_window_is_unchanged() {
        let lt = square_tiling(SeedPattern::Uniform);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(v2(-0.5, -0.5), v2(1.5, 1.5)),
            },
        );
        assert_eq!(r.message, None, "normal region must not refuse");
        assert_eq!(r.tiles.len(), 9, "3×3 cells touch [-0.5, 1.5]²");
    }

    /// Huge bbox: the index-window product overflows i64 (≈1.6e19 for
    /// ±2e9 with one cell — the old `n_i * n_j * cells` panicked in
    /// debug builds); the i128 saturating budget must refuse instead.
    #[test]
    fn lattice_huge_bbox_refuses_without_overflow_panic() {
        let lt = square_tiling(SeedPattern::Uniform);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(v2(-2e9, -2e9), v2(2e9, 2e9)),
            },
        );
        assert_eq!(r.message, Some(REFUSAL));
        assert!(r.tiles.is_empty());
    }

    /// One-sided unbounded span (-1e308..1e308): the saturating casts
    /// pin the window to the full i64 range and the budget refuses —
    /// an honest refusal, not a wrapped count.
    #[test]
    fn lattice_one_sided_huge_span_refuses() {
        let lt = square_tiling(SeedPattern::Uniform);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(v2(-1e308, -10.0), v2(1e308, 10.0)),
            },
        );
        assert_eq!(r.message, Some(REFUSAL));
        assert!(r.tiles.is_empty());
    }

    /// ±infinity region: `inv` collapses the corners through 0·∞ =
    /// NaN, the bounds extract as the index-0 window (NaN casts to 0,
    /// documented saturation), and every candidate intersects the
    /// infinite region — a defined small result, no panic.
    #[test]
    fn lattice_infinite_region_is_defined_not_panic() {
        let lt = square_tiling(SeedPattern::Uniform);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(
                    v2(f64::NEG_INFINITY, f64::NEG_INFINITY),
                    v2(f64::INFINITY, f64::INFINITY),
                ),
            },
        );
        assert_eq!(r.message, None, "defined result expected");
        assert_eq!(r.tiles.len(), 9, "index-0 window, all cells intersect");
    }

    /// NaN region: every downstream comparison is false, so the
    /// defined result is the empty set — no panic.
    #[test]
    fn lattice_nan_region_is_defined_empty() {
        let lt = square_tiling(SeedPattern::Uniform);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(v2(f64::NAN, f64::NAN), v2(f64::NAN, f64::NAN)),
            },
        );
        assert_eq!(r.message, None);
        assert!(r.tiles.is_empty(), "NaN region intersects nothing");
    }

    /// Thin sliver at extreme lattice coordinates (2^63 - 4096 .. 2^63
    /// in x) with a Checker seed: the window passes the budget
    /// (4097 × 6 cells), but the old `base(i, j)` `i + j`
    /// overflow-panicked in debug at i = i64::MAX, j = 2. The
    /// rem_euclid seed arithmetic must return a defined result.
    #[test]
    fn lattice_extreme_coordinate_sliver_seed_is_defined() {
        let lt = square_tiling(SeedPattern::Checker);
        let params = ParamSet::default_for(&SIMILARITY_PARAMS);
        let r = lt.generate(
            &params,
            &Query {
                region: BBox::new(
                    v2(9223372036854771712.0, -0.25),
                    v2(9223372036854775808.0, 0.25),
                ),
            },
        );
        assert_eq!(r.message, None, "budget passes, no refusal expected");
        assert!(!r.tiles.is_empty(), "sliver cells must generate");
        assert!(r.tiles.len() <= MAX_TILES, "budget respected");
    }
}
