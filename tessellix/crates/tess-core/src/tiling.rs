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

/// Guard for the trait-surface policy recorded in `AGENTS.md` §Architecture
/// ("Trait-surface policy") and `docs/DESIGN.md` §"Overlay/render surface:
/// outside the `Tiling` trait" (REVIEW E3, decided 2026-12-12).
///
/// The core trait stays at **generate + metadata** plus exactly four
/// documented **legacy carve-outs**; a new overlay/render feature registers
/// an id-keyed row in `medallion_layer_specs`
/// (`tess-tilings/src/medallion/weave.rs`) or a dedicated `OverlayTiling`
/// sub-trait, never a fifth core-trait method. The guard scans this source
/// file at test time so trait drift fails with the policy named — no
/// reflection, no registry construction.
#[cfg(test)]
mod trait_surface_policy {
    /// Generate + metadata methods — the sealed core surface.
    const CORE_SURFACE: &[&str] = &[
        "id",
        "name",
        "description",
        "category",
        "secondary_categories",
        "declared_symmetry",
        "lattice_basis",
        "params",
        "default_color_mode",
        "default_view_center",
        "generate",
    ];

    /// The four medallion/overlay hooks retained as documented carve-outs.
    /// Each is default-empty and already implemented across in-family
    /// modules; they are not moved in this pass.
    const LEGACY_OVERLAY_HOOKS: &[&str] =
        &["suppressed_seeds", "extra_walls", "tile_marks", "prototile_insets"];

    /// The trait header the scan anchors on.
    const TRAIT_HEADER: &str = "pub trait Tiling: Send + Sync {";

    /// Extract every method name declared in the trait body: lines beginning
    /// (after indentation) with `fn ` up to the first column-0 closing brace.
    fn declared_methods(source: &str) -> Vec<String> {
        let header_at = source.find(TRAIT_HEADER).unwrap_or_else(|| {
            panic!(
                "Tiling trait-surface policy: trait header {TRAIT_HEADER:?} not found in \
                 tess-core/src/tiling.rs — the scan cannot run"
            )
        });
        let mut methods = Vec::new();
        for line in source[header_at + TRAIT_HEADER.len()..].lines() {
            if line == "}" {
                break;
            }
            let trimmed = line.trim_start();
            if let Some(rest) = trimmed.strip_prefix("fn ") {
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                if !name.is_empty() {
                    methods.push(name);
                }
            }
        }
        methods
    }

    #[test]
    fn tiling_trait_surface_is_exactly_the_documented_inventory() {
        let source = include_str!("tiling.rs");
        let inventory = declared_methods(source);

        let mut expected: Vec<String> = CORE_SURFACE.iter().map(|s| s.to_string()).collect();
        expected.extend(LEGACY_OVERLAY_HOOKS.iter().map(|s| s.to_string()));

        let unexpected: Vec<&str> = inventory
            .iter()
            .map(String::as_str)
            .filter(|m| !expected.iter().any(|e| e == m))
            .collect();
        let missing: Vec<&str> = expected
            .iter()
            .map(String::as_str)
            .filter(|m| !inventory.iter().any(|got| got == m))
            .collect();

        assert!(
            unexpected.is_empty() && missing.is_empty() && inventory == expected,
            "Tiling trait-surface policy (REVIEW E3, decided 2026-12-12): the core trait holds \
             generate + metadata plus exactly the four documented legacy carve-outs \
             (suppressed_seeds, extra_walls, tile_marks, prototile_insets); a fifth overlay/render \
             hook must be an id-keyed row in medallion_layer_specs \
             (tess-tilings/src/medallion/weave.rs, MedallionLayerSpec) or a dedicated \
             OverlayTiling sub-trait, never a new core Tiling method. \
             Unexpected method(s): {unexpected:?}; missing documented method(s): {missing:?}. \
             Full inventory: {inventory:?}. If a method is genuinely metadata, extend \
             CORE_SURFACE deliberately after a policy review; if it is an overlay/render hook, \
             move it to the layer table or the sub-trait."
        );

        // The overlay-hook inventory is exactly the carve-out set: every
        // method outside the metadata surface must be one of the four hooks.
        let overlay: Vec<String> = inventory
            .iter()
            .filter(|m| !CORE_SURFACE.contains(&m.as_str()))
            .cloned()
            .collect();
        assert_eq!(
            overlay, LEGACY_OVERLAY_HOOKS,
            "Tiling trait-surface policy (REVIEW E3): overlay hooks in the core Tiling trait must \
             be exactly the documented carve-outs {:?}, got {:?}. New overlay/render features go \
             to medallion_layer_specs (tess-tilings/src/medallion/weave.rs) or an OverlayTiling \
             sub-trait — never a core Tiling method.",
            LEGACY_OVERLAY_HOOKS, overlay
        );
    }
}
