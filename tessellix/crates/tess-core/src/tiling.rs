//! The core [`Tiling`] trait and output types.
//!
//! A tiling is anything that, given a bounded region and a set of
//! parameters, can produce the tiles intersecting that region. Periodic
//! tilings, substitution tilings (Penrose), and continuous families
//! (Hirschhorn) all fit this contract; UIs never need to know which one
//! they are dealing with.

use crate::category::TilingCategory;
use crate::geometry::{BBox, Polygon, Vec2};
use crate::params::ParamSet;
use crate::strapwork::Wall;
use crate::symmetry::SymmetryMeta;
use crate::view::ColorMode;

/// What to generate: the tiles intersecting this region.
#[derive(Debug, Clone, Copy)]
pub struct Query {
    pub region: BBox,
}

/// Per-family palette identity of a [`Tile`] — a coarse rendering
/// contract telling the color functions which fixed palette rule (if
/// any) shades this tile. **NOT the taxonomy category**
/// ([`TilingCategory`](crate::category::TilingCategory)): browse
/// grouping (Uniform/Two-Uniform/Laves/… tabs) and family palette
/// identity are different concepts — e.g. kuniform duals live in the
/// Duals-&-variants tab but carry no family tag, while every
/// Uniform-tab card does.
///
/// Closed enum — not `u8` — so `match`es are exhaustive and adding a
/// variant is a compiler-checked change. `None` (the `Default`) covers
/// every tiling outside the tagged families.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum FamilyTag {
    /// Untagged: every tiling that is not Penrose/Andritz/Uniform/
    /// TwoUniform/Isohedral (and not Hat/Turtle/Spectre until Landing B).
    #[default]
    None,
    /// The Penrose family (P1/P2/P3 rhomb-pentagon cards): per-card
    /// pinned proto→slot palette rule.
    Penrose,
    /// The Andritz bowtie-hexagon family: per-card pinned proto→slot
    /// palette rule.
    Andritz,
    /// The Uniform (archimedean) set: one color per polygon type.
    Uniform,
    /// The Two-Uniform (k=2) set: 20 kuniform — shares the Uniform
    /// polygon-type rule (one color per polygon type across both tabs).
    TwoUniform,
    /// The isohedral gallery (IH1–IH45 subset): the gate for the
    /// `Orbit` palette rule (`paint::orbit_class` reads `seed` as the
    /// orbit label only under this tag); identity-only for every other
    /// mode (colors unchanged).
    Isohedral,
    /// Hat aperiodic monotile (tag arrives with Landing B; no rule arm).
    Hat,
    /// Turtle aperiodic monotile (tag arrives with Landing B; no rule arm).
    Turtle,
    /// Spectre aperiodic monotile (tag arrives with Landing B; no rule arm).
    Spectre,
}

/// One tile.
///
/// * `proto` — index of the prototile (shape) this tile is a copy of.
///   Monohedral tilings use a single prototile; Penrose uses two rhombs.
/// * `poly`  — the concrete (transformed) polygon in world coordinates.
/// * `seed`  — small integer driving "pattern" coloring; chosen by the
///   generator so that symmetry-related tiles share structure
///   (e.g. checkerboard parity for the square grid).
/// * `level` — substitution level (hierarchy depth) of the tile, as
///   tracked by a substitution/expansion engine at emission time: the
///   number of refinement (deflation) rounds — or, in mixed-size
///   irreptile engines, the tile's lineage scale-steps — applied to
///   produce it. `0` = non-hierarchical: the generator knows no
///   substitution depth for this tile (every periodic/closed-form
///   family, and any engine whose depth is unavailable without deep
///   restructuring). Engines here select one expansion depth per view,
///   so in the uniform engines all tiles of one `generate` share that
///   engine depth — the level reads as the patch's position in the
///   family's hierarchy and steps as the view crosses substitution
///   octaves; the irreptile engines (golden bee, golden triangle)
///   carry genuinely mixed per-tile lineage depths within one view.
///   Drives [`ColorMode::Level`](crate::view::ColorMode::Level); never
///   affects any other mode's decision function.
/// * `family` — per-family palette identity ([`FamilyTag`]); `None` for
///   every tiling outside the palette-ruled families. **NOT the
///   taxonomy category** ([`TilingCategory`](crate::category::TilingCategory)):
///   a coarse rendering-contract label, independent of browse grouping.
///   Drives the family palette rule in [`tile_rgb`](crate::paint::tile_rgb)
///   and raster's `color_index`; never affects geometry.
/// * `reflected` — `true` iff this tile's polygon was mirrored
///   (handedness flipped) relative to the generator's emission, e.g.
///   by [`mirror_tiles`](crate::svg::mirror_tiles). Emission sites
///   write `false`. Pure metadata: no color or geometry function
///   branches on it today.
#[derive(Debug, Clone)]
pub struct Tile {
    pub proto: u8,
    pub poly: Polygon,
    pub seed: u32,
    pub level: u8,
    pub family: FamilyTag,
    pub reflected: bool,
}

/// The output of a generation.
#[derive(Debug, Clone)]
pub struct TilingResult {
    pub tiles: Vec<Tile>,
    /// Symmetry facts, known analytically by the generator.
    pub symmetry: SymmetryMeta,
    /// Lattice vectors in world coordinates if the tiling is periodic.
    pub periodic: Option<[Vec2; 2]>,
    /// Set when generation was refused (e.g. too many tiles for the view).
    pub message: Option<&'static str>,
}

/// A tiling generator.
///
/// Implementors are stateless; all variation comes from [`ParamSet`].
///
/// # Send + Sync supertraits
///
/// `Tiling` is `Send + Sync` so a registry of generators can be shared
/// across worker threads (e.g. the parallel tab-index fan-out in the
/// `browse` module). Implementors are plain stateless structs — no
/// interior mutability is required — so this is a cheap contract, not
/// an engine change.
///
/// # Adding a new tiling
///
/// 1. Implement this trait (usually by wrapping a helper generator from
///    `tess-tilings::lattice` for periodic tilings).
/// 2. Register it in the registry. Done — both UIs pick it up.
pub trait Tiling: Send + Sync {
    /// Short stable identifier, e.g. `"square"`.
    fn id(&self) -> &'static str;
    /// Human readable name, e.g. `"Square grid"`.
    fn name(&self) -> &'static str;
    /// One-line description shown in UIs.
    fn description(&self) -> &'static str;
    /// Canonical display category: how the UIs group their tiling
    /// lists. Declared per tiling — never derived from geometry or
    /// symmetry — so the taxonomy stays honest (see [`TilingCategory`]).
    fn category(&self) -> TilingCategory;
    /// Additional display categories this tiling also belongs to
    /// (multi-tab membership). Defaults to `&[]` — most tilings belong to
    /// exactly one tab. Used, for example, by the three regular tilings
    /// (which are their own Catalan duals, so they also appear under
    /// Laves), and by the wallpaper-group representatives (which also
    /// appear in the Wallpaper group catalog tab).
    fn secondary_categories(&self) -> &'static [TilingCategory] {
        &[]
    }
    /// The wallpaper group and lattice kind this tiling declares, or
    /// `None` for tilings that are not wallpaper tilings (aperiodic,
    /// quasiperiodic) or whose lattice kind varies with parameters.
    /// Defaults to `None`; the standard periodic generators override this
    /// so symmetry metadata can be queried without running `generate`.
    fn declared_symmetry(&self) -> Option<SymmetryMeta> {
        None
    }
    /// The declared lattice basis (cell space) for tilings with a fixed,
    /// parameter-independent lattice. `None` when the tiling has no fixed
    /// lattice or its lattice depends on parameters (e.g. Pythagorean).
    /// Defaults to `None`.
    fn lattice_basis(&self) -> Option<[Vec2; 2]> {
        None
    }
    /// Parameter declarations, discovered by UIs.
    fn params(&self) -> &'static [ParamSpec];
    /// Color mode the UI should start with for this tiling.
    fn default_color_mode(&self) -> ColorMode {
        ColorMode::Pattern
    }
    /// Default world-space center of the viewport when none is set by
    /// the user. `None` (the default) keeps the viewport origin-centered —
    /// byte-identical to the pre-hook behavior. Overridden by the unbounded
    /// (wedge / finite-patch) tilings whose origin-centered default frame
    /// cannot fill the pane; the center is applied at `App::new` and at
    /// `App::reset_view` only — never at selection time, so a user's
    /// pan/zoom across tiling switches is preserved.
    fn default_view_center(&self) -> Option<(f64, f64)> {
        None
    }
    /// Generate the tiles intersecting `query.region`.
    ///
    /// Implementors must return exactly the tiles (fully or partially)
    /// inside the region — no gaps, no overlaps, no outside tiles.
    ///
    /// Finite-patch generators are a documented exception: their patch
    /// *is* the covered domain, so a query reaching beyond it
    /// legitimately returns only the patch tiles that intersect the
    /// region, and UIs render background for the rest.
    fn generate(&self, params: &ParamSet, query: &Query) -> TilingResult;

    /// Medallion third-layer hook (design doc
    /// `docs/medallion-third-layer-design.md` §5.2): the seeds of the
    /// faces whose generic strapwork firing is replaced by the record
    /// layer supplied through [`Tiling::extra_walls`]. The seed *is*
    /// the hull footprint (design §9.3): suppression never needs a
    /// clipper. Defaults to empty — every existing tiling keeps the
    /// standard two-layer pipeline byte-identically.
    fn suppressed_seeds(&self) -> Vec<u32> {
        Vec::new()
    }

    /// Medallion third-layer hook (design doc §5.1): additional wall
    /// segments for the fused map — literally "more walls", the `Wall`
    /// currency and nothing else (design F1). Receives the freshly
    /// emitted `tiles` alongside the `region` so a composition tiling
    /// derives the layer geometry from the same polygons it emitted
    /// (this is a deliberate deviation from the doc's region-only
    /// signature: it keeps layer placement correct under the
    /// scale/rotation parameters without a second source of truth).
    /// Defaults to empty.
    fn extra_walls(&self, _tiles: &[Tile], _region: &BBox) -> Vec<Wall> {
        Vec::new()
    }

    /// Per-tile identity marks for the C4 `--tile-marks` overlay (see
    /// [`TileMark`](crate::svg::TileMark)): the tiles arrive exactly as
    /// this generator emitted them for the render, so a family that knows
    /// what its copies *are* (which aspect class, which copy sits across
    /// each edge) can place the annotation geometry on the polygons it
    /// already produced — the same "one source of truth" reason
    /// [`Tiling::extra_walls`] receives the tiles. Defaults to empty: every
    /// family without a copy-identity model renders no marks, byte-identical.
    fn tile_marks(&self, _tiles: &[Tile], _params: &crate::params::ParamSet) -> Vec<crate::svg::TileMark> {
        Vec::new()
    }

    /// Prototile-inset overlay for the shaped substitution cards (D4's
    /// `--prototile-insets`): for each parent tile, the substitution
    /// children of that tile's prototile placed inside the parent's own
    /// frame at child scale — the card's dissection, drawn inside every
    /// emitted copy. The insets arrive already placed in world
    /// coordinates ([`InsetSpec`](crate::svg::InsetSpec)): the tiles come
    /// exactly as this generator emitted them for the render (the same
    /// "one source of truth" reason [`Tiling::extra_walls`] receives them),
    /// so a family that knows its own dissection places the child
    /// outlines on the polygons it already produced. Defaults to empty:
    /// every family without a substitution model renders nothing,
    /// byte-identical.
    fn prototile_insets(
        &self,
        _tiles: &[Tile],
        _params: &crate::params::ParamSet,
    ) -> Vec<crate::svg::InsetSpec> {
        Vec::new()
    }
}

// Re-export for convenience in trait signature.
use crate::params::ParamSpec;
