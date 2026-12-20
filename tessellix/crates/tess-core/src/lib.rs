//! tess-core: core abstractions for the tessellix tiling generator.
//!
//! * [`geometry`] — vectors, affine maps, polygons, bounding boxes
//! * [`params`] — typed, self-describing tiling parameters
//! * [`tiling`] — the [`Tiling`] trait and generation results
//! * [`symmetry`] — wallpaper groups and symmetry metadata
//! * [`category`] — canonical display categories (declared per tiling)
//! * [`registry`] — the tiling registry
//! * [`strapwork`] — Hankin PIC strapwork layer engine (wall overlay)
//! * [`view`] — viewport (pan/zoom) and color modes
//! * [`paint`] — shared color palette
//! * [`app`] — shared application state for the TUI and GUI
//! * [`svg`] — SVG export
//! * [`browse`] — the shared tab/card browser model for both UIs
//! * [`text`] — shared card-search / truncation / two-line-title helpers
//!   (the TUI and GUI both delegate here; REVIEW R5)
//! * [`raster`] — shared per-pixel rasterizer (TUI cells, GUI previews)
//! * [`abs`] — absolute-geometry substrate (sphere / hyperbolic / Euclid)

pub mod abs;
pub mod app;
pub mod browse;
pub mod category;
pub mod classify;
pub mod construction;
pub mod experimental;
pub mod geometry;
pub mod paint;
pub mod params;
pub mod previews;
pub mod raster;
pub mod registry;
pub mod strapwork;
pub mod symmetry;
pub mod svg;
pub mod text;
pub mod tiling;
pub mod view;

pub use app::App;
pub use category::TilingCategory;
pub use classify::TilingClass;
pub use geometry::{triangulate_with_holes, Affine, BBox, Point, Polygon, Vec2};
pub use params::{ParamId, ParamKind, ParamSet, ParamSpec, ParamValue};
pub use browse::{
    attr_lines, browse_tabs, browse_tabs_with, browse_tabs_with_parallel, card_meta,
    card_meta_with, section_key, wallpaper_gap_note, CardMeta, Tab,
};
pub use registry::Registry;
pub use symmetry::{LatticeKind, SymmetryMeta, WallpaperGroup};
pub use tiling::{Query, Tile, Tiling, TilingResult};
pub use view::{ColorMode, Viewport};
