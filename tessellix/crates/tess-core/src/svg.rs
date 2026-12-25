//! SVG rendering of a tiling (shared by CLI export).

use crate::geometry::{BBox, Polygon, Vec2};
use crate::paint::{rgb, tile_rgb_guarded, PatternGuard, BORDER, BACKGROUND, STRAP_LINE_STROKE_FACTOR};
use crate::strapwork::{DecorationPlan, Wall};
use crate::symmetry::overlay::SymmetryOverlay;
use crate::tiling::Tile;
use crate::view::ColorMode;

mod orbits;
pub use orbits::{vertex_orbits, VertexOrbit};

/// The render options of the consolidated tiling-render entry
/// ([`render_svg_with_options`], E2). One struct replaces the retired
/// fourteen-entry positional ladder — `render_svg` →
/// `render_svg_with_walls` → `render_svg_with_walls_highlight` →
/// `render_svg_with_walls_highlight_mirrored` →
/// `render_svg_with_walls_overlay` → `render_svg_with_walls_orbits` →
/// `render_svg_with_walls_orbits_aperiodic` →
/// `render_svg_with_walls_orbits_aperiodic_marks` →
/// `render_svg_with_walls_orbits_aperiodic_marks_insets` →
/// `render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines`
/// (63 chars, 13 positional arguments), plus the dual pair
/// `render_svg_dual_overlay` / `render_svg_dual_overlay_aperiodic`.
///
/// [`RenderOptions::default`] is the plain render: no walls, every
/// annotation off — byte-for-byte what the retired `render_svg` emitted.
/// Each field's off-state keeps the byte-identity contract its retired
/// rung held (the M205 off-state pin, the C5 overlay / C1 orbits /
/// Landing B toggles / C4 marks / D4 insets off-state contracts, the
/// strap-lines ruling of 2026-12-04, the C6 mirror and C2 dual shapes):
/// with the field at its default, the consolidated entry emits exactly
/// the bytes the corresponding ladder rung emitted for every input.
///
/// `Copy` like [`AperiodicToggles`] — every field is a reference or a
/// scalar, so options can be built inline at the call site and passed by
/// value.
#[derive(Clone, Copy, Debug)]
pub struct RenderOptions<'a> {
    /// Strapwork wall overlay ([`crate::strapwork::walls`]), stroked on
    /// top of the grout in the border color. Empty ⇒ no wall group —
    /// byte-identical to the pre-walls render.
    pub walls: &'a [Wall],
    /// Supertile highlight: the outline pass splits by substitution
    /// depth — level-0 cells at the base stroke, `tile.level > 0`
    /// members at [`SUPERTILE_STROKE_FACTOR`]×, heavy painted last — so
    /// the heavier grout wins shared edges. A flat tiling emits exactly
    /// the legacy single group either way (byte-identical).
    pub highlight_supertiles: bool,
    /// Mirror-image export (C6): every emitted coordinate — tile polygon
    /// vertices and strapwork wall endpoints — reflected about the frame
    /// center (`x → 2·cx − x`, y unchanged) BEFORE path stringification,
    /// and each tile's `reflected` flag flipped (an involution on the
    /// flag). Never an SVG-level `transform` attribute.
    pub mirror: bool,
    /// Certified-symmetry overlay (C5): after the wall group, a
    /// `<g data-symmetry-overlay="true">` block — the unit-cell
    /// parallelogram, the certified rotation centers, mirror lines and
    /// glide axes — in world coordinates inside the y-flipped group.
    /// `None` ⇒ nothing appended, byte-identical.
    pub overlay: Option<&'a SymmetryOverlay>,
    /// Vertex-figure orbit dots (C1), appended after the symmetry overlay
    /// (or after the walls when the overlay is absent). `None` ⇒ no
    /// group; `Some(&[])` is the same no-op (an empty list emits nothing).
    pub orbits: Option<&'a [VertexOrbit]>,
    /// The Landing B toggles ([`AperiodicToggles`]): reflected-tile fill
    /// lightening + the family-keyed large-tile accent outline. Default ⇒
    /// both off, byte-identical.
    pub toggles: AperiodicToggles,
    /// Per-tile identity marks (C4), appended after the walls and BEFORE
    /// the overlay/orbits, so the identity marks read as part of the
    /// tiling and the geometric annotation layers stay on top. `None` ⇒
    /// no group; `Some(&[])` is the same no-op.
    pub marks: Option<&'a [TileMark]>,
    /// Prototile insets (D4): the substitution children of each parent
    /// tile, appended after the tile-marks group and before the overlay /
    /// orbits. `None` ⇒ no group; `Some(&[])` is the same no-op.
    pub insets: Option<&'a [InsetSpec]>,
    /// Strap-line style (user ruling 2026-12-04): the face boundaries
    /// ride as THIN pen lines — the base border stroke scaled by
    /// [`crate::paint::STRAP_LINE_STROKE_FACTOR`], ink unchanged
    /// (`BORDER`) — instead of the heavy grout border, with the fills
    /// exactly as in the base render. The supertile-heavy and
    /// large-tile accents derive from the base stroke, so they thin
    /// proportionally. Inert in the dual shape (see [`Self::dual`]).
    pub strap_lines: bool,
    /// Dual overlay (C2): `Some(dual_tiles)` switches the render to the
    /// two-group shape — `<g id="primal">` over the primal tiles, then
    /// `<g id="dual">` over `dual_tiles` (the dual paints on top) —
    /// sharing the scaffolding, with `walls` emitted once on top of both
    /// groups. `highlight_supertiles`, `mirror` and `toggles` apply to
    /// both groups identically. The annotation layers (`marks`,
    /// `insets`, `overlay`, `orbits`) and `strap_lines` are NOT emitted
    /// in this shape — exactly as the retired dual entries took no such
    /// parameters. `None` ⇒ the single-tiling shape.
    pub dual: Option<&'a [Tile]>,
}

impl Default for RenderOptions<'_> {
    fn default() -> Self {
        RenderOptions {
            walls: &[],
            highlight_supertiles: false,
            mirror: false,
            overlay: None,
            orbits: None,
            toggles: AperiodicToggles::default(),
            marks: None,
            insets: None,
            strap_lines: false,
            dual: None,
        }
    }
}

/// The single consolidated tiling-render entry (E2): tiles plus every
/// annotation the retired ladder family carried, selected through
/// [`RenderOptions`]. The y-axis is flipped so that the SVG matches the
/// math orientation (y up).
///
/// Document order, single shape (`opts.dual = None`): scaffolding → body
/// (fills, outlines, optional large-tile-outline group) → walls → tile
/// marks → prototile insets → symmetry overlay → vertex orbits → closing
/// tags. Dual shape (`opts.dual = Some`): scaffolding →
/// `<g id="primal">`body`</g>` → `<g id="dual">`body`</g>` → walls →
/// closing tags. Both shapes are the retired ladder's compositions
/// verbatim over the same shared helpers ([`svg_body_aperiodic`],
/// [`svg_walls`], [`svg_scaffold`], [`svg_close`], the `append_*`
/// emitters), so every rung's off-state contract holds field by field.
pub fn render_svg_with_options(
    tiles: &[Tile],
    bbox: &BBox,
    mode: ColorMode,
    opts: RenderOptions<'_>,
) -> String {
    if let Some(dual_tiles) = opts.dual {
        // C2 dual shape: two body groups over the shared scaffolding,
        // the primal's walls once on top of both. The annotation layers
        // are not part of this shape (see `RenderOptions::dual`).
        let mut s = svg_scaffold(bbox);
        s.push_str(r#"<g id="primal">"#);
        s.push_str(&svg_body_aperiodic(
            tiles,
            bbox,
            mode,
            opts.highlight_supertiles,
            opts.mirror,
            opts.toggles,
            false,
        ));
        s.push_str("</g>");
        s.push_str(r#"<g id="dual">"#);
        s.push_str(&svg_body_aperiodic(
            dual_tiles,
            bbox,
            mode,
            opts.highlight_supertiles,
            opts.mirror,
            opts.toggles,
            false,
        ));
        s.push_str("</g>");
        s.push_str(&svg_walls(opts.walls, bbox, opts.mirror));
        s.push_str(svg_close());
        return s;
    }
    let mut s = svg_scaffold(bbox);
    s.push_str(&svg_body_aperiodic(
        tiles,
        bbox,
        mode,
        opts.highlight_supertiles,
        opts.mirror,
        opts.toggles,
        opts.strap_lines,
    ));
    s.push_str(&svg_walls(opts.walls, bbox, opts.mirror));
    if let Some(ms) = opts.marks {
        append_tile_marks(&mut s, ms, bbox, opts.mirror);
    }
    if let Some(is) = opts.insets {
        append_prototile_insets(&mut s, is, bbox, opts.mirror);
    }
    if let Some(ov) = opts.overlay {
        append_symmetry_overlay(&mut s, ov, bbox);
    }
    if let Some(os) = opts.orbits {
        append_vertex_orbits(&mut s, os, bbox, opts.mirror);
    }
    s.push_str(svg_close());
    s
}

/// Stroke-weight multiplier for the supertile-highlight pass of
/// [`RenderOptions::highlight_supertiles`]: tiles carrying substitution
/// depth (`tile.level > 0` — members of a supertile, not flat-tiling
/// cells) are outlined at `SUPERTILE_STROKE_FACTOR ×` the base
/// tile-border stroke. 2× keeps the highlight emphatic without
/// swallowing thin cells: the base stroke is already
/// `0.004·min(w, h)` (0.08 world units ≈ 3.2 px at the 1200×800
/// default export).
pub const SUPERTILE_STROKE_FACTOR: f64 = 2.0;

/// Accent color of the Landing B large-tile outline pass
/// ([`AperiodicToggles::large_tile_outline`]): vivid orange. Deliberately a
/// hue NO tiling ramp uses and distinct from every annotation accent already
/// in the file ([`OVERLAY_CELL_GOLD`], [`OVERLAY_ROT_ROSE`],
/// [`OVERLAY_MIRROR_GREEN`], [`OVERLAY_GLIDE_CYAN`], [`ORBIT_A`],
/// [`ORBIT_B`]), so the outline stays readable when the flags compose with
/// `--symmetry-overlay` or `--vertex-orbits`.
pub const LARGE_TILE_ACCENT: u32 = 0xFF7A1A;

/// Stroke-weight multiplier of that pass against the base tile-border
/// stroke. Its own constant (the same value as
/// [`SUPERTILE_STROKE_FACTOR`] today) because the two passes are keyed
/// differently — substitution depth vs. family — and must be able to diverge
/// without touching each other.
pub const LARGE_TILE_STROKE_FACTOR: f64 = 2.0;

/// The Landing B render toggles: the two passes that read per-tile family
/// and chirality facts. Bundled into one `Copy` struct so the full render
/// entries stay readable instead of growing a seventh and eighth positional
/// `bool`, and so `Default` is exactly "both off = the pre-Landing-B render".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AperiodicToggles {
    /// `--highlight-reflected`: fill reflected tiles (`tile.reflected`) in
    /// the lightened accent of their own mode color
    /// ([`crate::paint::tile_rgb_reflected`]). Off ⇒ byte-identical.
    pub highlight_reflected: bool,
    /// `--large-tile-outline`: append a family-keyed accent outline group
    /// over the whole render (see [`large_tile_outlined`]). Off ⇒ nothing is
    /// appended, byte-identical.
    pub large_tile_outline: bool,
}

/// Which tiles the [`AperiodicToggles::large_tile_outline`] pass marks —
/// the "large tile" of each aperiodic family, i.e. the tile the family card
/// is ABOUT. Public because the TUI canvas marks exactly the same set
/// ([`crate::raster::raster_aperiodic`]): one law, both surfaces:
///
/// * `FamilyTag::Hat` / `FamilyTag::Spectre`: monohedral cards — every
///   tile is the prototile, so every tile is outlined.
/// * [`FamilyTag::Turtle`]: the turtle shape (`proto == 0`) only. The Mystic
///   Sigma's companion hat (`proto == 1`) is the other tile type, not the
///   card's subject, and stays unoutlined.
/// * Any other family (untagged cards included): nothing. The flag is a
///   no-op rather than an error, so a script can pass it uniformly.
pub fn large_tile_outlined(tile: &Tile) -> bool {
    use crate::tiling::FamilyTag;
    match tile.family {
        FamilyTag::Hat | FamilyTag::Spectre => true,
        FamilyTag::Turtle => tile.proto == 0,
        _ => false,
    }
}

/// Which class of mark a [`TileMark`] is (C4). The attribute name emitted
/// in the SVG (`data-mark`) is the lowercase form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileMarkKind {
    /// The aspect-class glyph: a star of `aspect + 1` rays centred on the
    /// tile, spoke 0 along the copy's own aspect x-axis.
    Glyph,
    /// An edge-pair arrow: from the edge's chord midpoint toward the
    /// neighbour copy across that edge, with a single barb.
    Pair,
}

impl TileMarkKind {
    /// The `data-mark` attribute value.
    pub fn attr(self) -> &'static str {
        match self {
            TileMarkKind::Glyph => "glyph",
            TileMarkKind::Pair => "pair",
        }
    }
}

/// One polyline of the C4 tile-marks overlay (`data-tile-marks`): a
/// per-tile identity mark of an isohedral card — which aspect class the
/// copy belongs to, and which copy its neighbour across each edge is.
///
/// A pure renderer type, like [`SymmetryOverlay`] and [`VertexOrbit`]:
/// `tess-core` knows nothing about isohedral type records, so the marks are
/// built by the family that owns them
/// (`tess_tilings::families::isohedral::marks`, reached through the
/// [`Tiling::tile_marks`](crate::tiling::Tiling::tile_marks) hook) and
/// handed to the renderer already placed in world coordinates.
///
/// * `aspect` — 0-based aspect-class index of the tile this mark belongs to.
/// * `edge` / `paired` — for [`TileMarkKind::Pair`]: the edge index on this
///   tile and the edge index of the neighbour's matched edge;
///   `u8::MAX` for a glyph.
/// * `reversed` — for a pair mark: the pairing reverses orientation
///   (the neighbour copy is met through a reflection-type edge map).
/// * `color` — packed `0xRRGGBB` stroke color, decided by the builder.
/// * `pts` — the polyline in world coordinates (at least two finite
///   points, or the renderer drops the mark).
#[derive(Clone, Debug, PartialEq)]
pub struct TileMark {
    pub aspect: u8,
    pub kind: TileMarkKind,
    pub edge: u8,
    pub paired: u8,
    pub reversed: bool,
    pub color: u32,
    pub pts: Vec<Vec2>,
}

/// One inset polygon of the D4 `--prototile-insets` overlay: a
/// substitution child of a parent tile's prototile, placed in world
/// coordinates by the family's
/// [`Tiling::prototile_insets`](crate::tiling::Tiling::prototile_insets)
/// hook — the card's dissection, drawn inside the parent's own frame at
/// child scale.
///
/// A pure renderer type, like [`TileMark`]: `tess-core` knows nothing
/// about substitution rules, so the insets are built by the family that
/// owns the dissection (reconstructing each parent from the emitted
/// `Tile`'s `proto`/`seed`/`poly` and running its own `children()` rule)
/// and handed to the renderer already placed.
///
/// * `parent` — index of the owning parent tile in the emitted slice (the
///   girih-decagon patch's synthetic large-slot indices excepted: that
///   card's hook defines the semantics, the renderer just reports them).
/// * `proto` — the child's proto class in the family's own `u8` taxonomy.
/// * `poly` — the child's outline in world coordinates (finite, ≥3
///   vertices; a degenerate polygon is dropped, never partially emitted).
#[derive(Clone, Debug, PartialEq)]
pub struct InsetSpec {
    pub parent: u32,
    pub proto: u8,
    pub poly: Polygon,
}

/// Path data (SVG `d`) for a tile's polygon, or `None` for degenerate
/// tiles. Shared by the fill pass and the outline pass(es) so both emit
/// identical geometry.
fn path_d(tile: &Tile) -> Option<String> {
    let pts = &tile.poly.pts;
    if pts.len() < 3 {
        return None;
    }
    let mut d = format!("M{:.4} {:.4}", pts[0].x, pts[0].y);
    for p in &pts[1..] {
        d.push_str(&format!("L{:.4} {:.4}", p.x, p.y));
    }
    d.push('Z');
    Some(d)
}

/// Reflection about the frame center x (`x → 2·cx − x`, y unchanged) —
/// the enantiomorph transform (C6). The reflection axis is the vertical
/// line through the frame center: every emitted coordinate is
/// mirrored, not the view or an SVG `<g transform>`.
fn mirror_point(p: Vec2, cx: f64) -> Vec2 {
    Vec2::new(2.0 * cx - p.x, p.y)
}

/// The mirror images of every tile of the render: polygon vertices
/// reflected about the frame center, everything else untouched except
/// the `reflected` flag, which flips — a mirror adds one y-axis
/// reflection to each placement (the mirror pass is an involution on
/// the flag: canonical ↔ reflected).
fn mirror_tiles(tiles: &[Tile], cx: f64) -> Vec<Tile> {
    tiles
        .iter()
        .map(|t| Tile { family: t.family, reflected: !t.reflected,
            proto: t.proto,
            seed: t.seed,
            level: t.level,
            poly: Polygon::from_slice(
                &t.poly.pts.iter().map(|&p| mirror_point(p, cx)).collect::<Vec<_>>(),
            ),
        })
        .collect()
}

/// The mirror images of every wall segment (endpoints reflected).
fn mirror_walls(walls: &[Wall], cx: f64) -> Vec<Wall> {
    walls
        .iter()
        .map(|w| Wall {
            a: mirror_point(w.a, cx),
            b: mirror_point(w.b, cx),
        })
        .collect()
}

/// The SVG scaffolding shared by every tiling render: the `<svg>` element
/// with the y-axis flipped viewBox, the `<g transform="...">` y-flip group
/// and the paper background rect. Shared by the single-tiling and the
/// two-layer primal+dual renders so both emit identical scaffolding bytes,
/// and by the absolute-geometry renderer ([`crate::abs::svg_abs`]).
/// Crate-internal: the public `render_svg_*` entries own the SVG surface.
pub(crate) fn svg_scaffold(bbox: &BBox) -> String {
    let w = bbox.size().x;
    let h = bbox.size().y;
    let (ar, ag, ab) = rgb(BACKGROUND);
    let mut s = String::new();
    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.4} {h:.4}">"#
    ));
    // Maps world (x, y) -> svg (x - min.x, max.y - y).
    s.push_str(&format!(
        r#"<g transform="translate({:.4} {:.4}) scale(1 -1)">"#,
        -bbox.min.x, bbox.max.y
    ));
    s.push_str(&format!(
        r#"<rect x="{:.4}" y="{:.4}" width="{w:.4}" height="{h:.4}" fill="rgb({ar},{ag},{ab})"/>"#,
        bbox.min.x, bbox.min.y
    ));
    s
}

/// The closing tag of the y-flip group and the `<svg>` element. The
/// counterpart of [`svg_scaffold`] for every renderer that emits it.
pub(crate) fn svg_close() -> &'static str {
    "</g></svg>"
}

/// The two-pass body of one tiling render: every tile fill first, then
/// every tile outline (SVG paints each element's fill and stroke in
/// document order, so a single interleaved pass lets a later tile's fill
/// cover the earlier tile's stroke half, making the visible border depend
/// on draw order — thin decorated bands, e.g. taylor-socolar's chord
/// strips, get eaten by later-drawn neighbours at shared corners.
/// Emitting all outlines after all fills makes the border symmetric and
/// order-independent).
///
/// Supertile highlight (`highlight_supertiles = true`): the outline pass
/// splits into up to two groups in stroke-weight order — level-0 cells at
/// the base stroke, then supertile members (`tile.level > 0`) at
/// [`SUPERTILE_STROKE_FACTOR`]× base — so the heavier grout paints over
/// shared edges. Empty groups are skipped: a flat tiling (every tile
/// level 0) emits exactly the legacy single group, making the flag a
/// byte-for-byte no-op there.
///
/// `mirror = true`: every emitted coordinate is reflected about the frame
/// center first (see [`RenderOptions::mirror`]).
///
/// The Landing B toggles ([`AperiodicToggles`]). Both off (the default)
/// is byte-identical by construction: `highlight_reflected = false` makes
/// [`tile_rgb_reflected`] read exactly [`crate::paint::tile_rgb`], and
/// `large_tile_outline = false` appends no group at all — every existing
/// byte golden (the M205 off-state pin included) stays green.
///
/// On-states, and why they sit where they do:
///
/// * `highlight_reflected` changes only the fill colors of pass 1, so the
///   outline passes (legacy single group or M205 level split) are untouched
///   and keep their own geometry and stroke weights. The two highlights are
///   orthogonal: M205 keys on `tile.level` (stroke weight), this keys on
///   `tile.reflected` (fill).
/// * `large_tile_outline` is a THIRD group appended after the last outline
///   pass, never a re-split of pass 2 — it must paint over every tile
///   border (that is the point of an outline of a whole patch region) and it
///   must not disturb the level split above it. Family-keyed membership
///   ([`large_tile_outlined`]); empty membership emits nothing, so the flag
///   is a no-op for every non-aperiodic card.
///
/// `mirror` reflects everything, including both new passes (the tiles slice
/// below is already the mirrored one).
///
/// `strap_lines = true` (user ruling 2026-12-04): the face boundaries ride
/// as THIN pen lines — the base border stroke scaled by
/// [`STRAP_LINE_STROKE_FACTOR`] — instead of the heavy grout border; the
/// supertile-heavy and large-tile accents derive from the base stroke, so
/// they thin proportionally. Off: the base law untouched, byte for byte.
fn svg_body_aperiodic(
    tiles: &[Tile],
    bbox: &BBox,
    mode: ColorMode,
    highlight_supertiles: bool,
    mirror: bool,
    toggles: AperiodicToggles,
    strap_lines: bool,
) -> String {
    let cx = bbox.center().x;
    let owned_tiles;
    let tiles: &[Tile] = if mirror {
        owned_tiles = mirror_tiles(tiles, cx);
        &owned_tiles
    } else {
        tiles
    };
    let w = bbox.size().x;
    let h = bbox.size().y;
    // Strap-line style (user ruling 2026-12-04): the face boundaries ride
    // as THIN pen lines — the base border stroke scaled by
    // [`STRAP_LINE_STROKE_FACTOR`] (the supertile-heavy and large-tile
    // accents derive from `stroke` below, so the whole boundary network
    // thins together, proportionally). Off: the base law untouched, byte
    // for byte.
    let stroke = if strap_lines {
        (0.004 * w.min(h)).max(0.001) * STRAP_LINE_STROKE_FACTOR
    } else {
        (0.004 * w.min(h)).max(0.001)
    };
    let heavy = stroke * SUPERTILE_STROKE_FACTOR;
    let (br, bg_, bb) = rgb(BORDER);

    let mut s = String::with_capacity(tiles.len() * 300 + 256);
    // The pattern-mode gray-collapse guard, detected once on the tile set
    // this render is about to fill (see [`crate::paint::PatternGuard`]).
    // Inactive for every render that shows more than one pattern class —
    // which is all of them except the 18 collapsed registry cards — and then
    // pass 1 below is byte-for-byte what it always was.
    let guard = PatternGuard::detect(mode, tiles);
    // Pass 1: all fills, no outlines.
    for tile in tiles {
        if let Some(d) = path_d(tile) {
            let (r, g, b) = rgb(tile_rgb_guarded(mode, tile, toggles.highlight_reflected, guard));
            s.push_str(&format!(r#"<path d="{}" fill="rgb({},{},{})"/>"#, d, r, g, b));
        }
    }
    // Pass 2: all outlines, over every fill.
    if !highlight_supertiles {
        // Single uniform group — the pre-highlight output, byte for byte.
        s.push_str(&format!(
            r#"<g fill="none" stroke="rgb({br},{bg_},{bb})" stroke-width="{stroke:.4}" stroke-linejoin="round">"#
        ));
        for tile in tiles {
            if let Some(d) = path_d(tile) {
                s.push_str(&format!(r#"<path d="{}"/>"#, d));
            }
        }
        s.push_str("</g>");
    } else {
        // Supertile highlight: split the outline pass by substitution
        // depth — level-0 cells at the base stroke first, supertile
        // members (level > 0) at the heavy stroke last — so the heavier
        // grout paints over the shared edges. Empty groups are skipped:
        // a flat tiling emits exactly the legacy single group, a uniform
        // supertile view exactly one (heavy) group.
        let base_tiles: Vec<&Tile> = tiles.iter().filter(|t| t.level == 0).collect();
        let heavy_tiles: Vec<&Tile> = tiles.iter().filter(|t| t.level > 0).collect();
        if !base_tiles.is_empty() {
            s.push_str(&format!(
                r#"<g fill="none" stroke="rgb({br},{bg_},{bb})" stroke-width="{stroke:.4}" stroke-linejoin="round">"#
            ));
            for tile in base_tiles {
                if let Some(d) = path_d(tile) {
                    s.push_str(&format!(r#"<path d="{}"/>"#, d));
                }
            }
            s.push_str("</g>");
        }
        if !heavy_tiles.is_empty() {
            s.push_str(&format!(
                r#"<g fill="none" stroke="rgb({br},{bg_},{bb})" stroke-width="{heavy:.4}" stroke-linejoin="round">"#
            ));
            for tile in heavy_tiles {
                if let Some(d) = path_d(tile) {
                    s.push_str(&format!(r#"<path d="{}"/>"#, d));
                }
            }
            s.push_str("</g>");
        }
    }
    // Pass 3 (Landing B): the large-tile outline, over everything above.
    // Appended, never interleaved: the two-pass discipline (all fills, then
    // all grout) stays exactly as it was, and this reads as one clearly
    // marked annotation group — `data-large-tile-outline` — that a test or a
    // stylesheet can address. Off, or for a family with no marked tile,
    // nothing is emitted at all.
    if toggles.large_tile_outline {
        let marked: Vec<&Tile> = tiles.iter().filter(|t| large_tile_outlined(t)).collect();
        if !marked.is_empty() {
            let (ar, ag, ab) = rgb(LARGE_TILE_ACCENT);
            let accent = stroke * LARGE_TILE_STROKE_FACTOR;
            s.push_str(&format!(
                r#"<g data-large-tile-outline="true" fill="none" stroke="rgb({ar},{ag},{ab})" stroke-width="{accent:.4}" stroke-linejoin="round">"#
            ));
            for tile in marked {
                if let Some(d) = path_d(tile) {
                    s.push_str(&format!(r#"<path d="{}"/>"#, d));
                }
            }
            s.push_str("</g>");
        }
    }
    s
}

/// The strapwork wall pass (round caps, on top of the grout): stroked in
/// the border color at a width proportional to the view extent
/// (`0.012·min(w, h)`, floored at `0.003`) — three times the tile-border
/// stroke — so the ribbons stay clearly readable above the fills at any
/// export size without swallowing thin cells. Empty input emits nothing.
fn svg_walls(walls: &[Wall], bbox: &BBox, mirror: bool) -> String {
    let cx = bbox.center().x;
    let owned_walls;
    let walls: &[Wall] = if mirror {
        owned_walls = mirror_walls(walls, cx);
        &owned_walls
    } else {
        walls
    };
    if walls.is_empty() {
        return String::new();
    }
    let w = bbox.size().x;
    let h = bbox.size().y;
    let wall_stroke = (0.012 * w.min(h)).max(0.003);
    let (br, bg_, bb) = rgb(BORDER);
    let mut s = String::with_capacity(walls.len() * 64 + 256);
    s.push_str(&format!(
        r#"<g fill="none" stroke="rgb({br},{bg_},{bb})" stroke-width="{wall_stroke:.4}" stroke-linecap="round">"#
    ));
    for wall in walls {
        s.push_str(&format!(
            r#"<line x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}"/>"#,
            wall.a.x, wall.a.y, wall.b.x, wall.b.y
        ));
    }
    s.push_str("</g>");
    s
}

/// Symmetry-overlay accent colours (C5) — high-saturation annotations in
/// hues the tiling palette never uses:
///
/// * unit cell — gold outline;
/// * rotation centers — rose filled circle + `fold` spokes;
/// * mirror lines — solid green;
/// * glide axes — dashed cyan.
pub const OVERLAY_CELL_GOLD: u32 = 0xFFC107;
pub const OVERLAY_ROT_ROSE: u32 = 0xF43F5E;
pub const OVERLAY_MIRROR_GREEN: u32 = 0x10B981;
pub const OVERLAY_GLIDE_CYAN: u32 = 0x22D3EE;

/// Vertex-orbit accent colours (C1) — high-saturation filled dots for the
/// two vertex-figure classes a 2-uniform card displays. The hues are
/// chosen to sit clear of both the tile palette and the C5 overlay
/// accents, and to be maximally separable from each other (pink ≈ 330° vs
/// lime ≈ 83°) so the two classes read apart on the dark background at
/// the dot's small radius:
///
/// * [`ORBIT_A`] — the lexicographically first figure class;
/// * [`ORBIT_B`] — the lexicographically second figure class.
///
/// A 2-uniform tiling always yields exactly two classes, so the
/// two-colour scheme is complete; if a card ever produced more than two
/// classes, the colours alternate A/B/A/... in orbit order (documented
/// behaviour, not a claim about the current registry).
pub const ORBIT_A: u32 = 0xEC4899;
pub const ORBIT_B: u32 = 0xA3E635;

// ──────────────────────────────────────────────────────────────────────────
// Symmetry overlay emission (C5).
// ──────────────────────────────────────────────────────────────────────────

/// Endpoints of the segment of the infinite line (point `p`, unit
/// direction `u`) that crosses the axis-aligned `bbox` — `None` when the
/// intersection has zero length (e.g. it only touches a corner, which the
/// derivation already drops).
///
/// This is the shared clipping law: the SVG export's symmetry-overlay
/// mirrors/glides and the tess-gui canvas overlay both call THIS function
/// (the GUI's private copy was retired in the REVIEW-current sweep —
/// parity is pinned by `line_bbox_endpoints_matches_retired_gui_copy`
/// in this module's tests), so a mirror/glide clips identically on the
/// canvas and in the exported file by construction, not by coincidence.
pub fn line_bbox_endpoints(p: Vec2, u: Vec2, bbox: &BBox) -> Option<(Vec2, Vec2)> {
    let mut tlo = f64::NEG_INFINITY;
    let mut thi = f64::INFINITY;
    for (lo, hi, cu, c0) in [
        (bbox.min.x, bbox.max.x, u.x, p.x),
        (bbox.min.y, bbox.max.y, u.y, p.y),
    ] {
        if cu.abs() < 1e-12 {
            if !(lo - 1e-9 <= c0 && c0 <= hi + 1e-9) {
                return None;
            }
        } else {
            let a = (lo - c0) / cu;
            let b = (hi - c0) / cu;
            tlo = tlo.max(a.min(b));
            thi = thi.min(a.max(b));
        }
    }
    if thi - tlo < 1e-9 {
        return None;
    }
    Some((p + u * tlo, p + u * thi))
}

/// Closed four-point path data for a unit cell, `None` if any corner is
/// non-finite.
fn cell_path(cell: &[Vec2; 4]) -> Option<String> {
    for p in cell {
        if !p.x.is_finite() || !p.y.is_finite() {
            return None;
        }
    }
    let mut d = format!("M{:.4} {:.4}", cell[0].x, cell[0].y);
    for p in &cell[1..] {
        d.push_str(&format!("L{:.4} {:.4}", p.x, p.y));
    }
    d.push('Z');
    Some(d)
}

/// Emit the `<g data-symmetry-overlay="true">` block: unit cell, rotation
/// centers, mirrors, glides — in that order, in world coordinates inside
/// the y-flipped group. Deterministic: centers sorted by (x, y, fold);
/// lines sorted by (direction, offset).
fn append_symmetry_overlay(s: &mut String, ov: &SymmetryOverlay, bbox: &BBox) {
    let w = bbox.size().x;
    let h = bbox.size().y;
    let stroke = (0.008 * w.min(h)).max(0.002);
    let (cr, cg, cb) = rgb(OVERLAY_CELL_GOLD);
    let (rr, rg, rb) = rgb(OVERLAY_ROT_ROSE);
    let (mr, mg, mb) = rgb(OVERLAY_MIRROR_GREEN);
    let (gr, gg, gb) = rgb(OVERLAY_GLIDE_CYAN);
    let radius = 0.12 * ov.scale;
    let spoke = 0.28 * ov.scale;

    s.push_str("<g data-symmetry-overlay=\"true\" fill=\"none\" stroke-linecap=\"round\">");

    // Unit cell: closed gold parallelogram.
    if let Some(d) = cell_path(&ov.cell) {
        s.push_str(&format!(
            r#"<path data-sym="cell" d="{}" stroke="rgb({},{},{})" stroke-width="{:.4}" stroke-linejoin="round"/>"#,
            d, cr, cg, cb, stroke
        ));
    }

    // Rotation centers: rose filled circle + `fold` spokes at 2πk/fold.
    let mut centers = ov.centers.clone();
    // M2 follow-up: `total_cmp` (total order, never panics on NaN) replaces
    // `partial_cmp(..).unwrap()`; the ascending `.then_with` chain is unchanged.
    centers.sort_by(|a, b| {
        a.point.x.total_cmp(&b.point.x)
            .then_with(|| a.point.y.total_cmp(&b.point.y))
            .then_with(|| a.fold.cmp(&b.fold))
    });
    for c in &centers {
        s.push_str(&format!(
            r#"<g data-sym="rot-{}" stroke="rgb({},{},{})" stroke-width="{:.4}">"#,
            c.fold, rr, rg, rb, stroke
        ));
        s.push_str(&format!(
            r#"<circle cx="{:.4}" cy="{:.4}" r="{:.4}" fill="rgb({},{},{})"/>"#,
            c.point.x, c.point.y, radius, rr, rg, rb
        ));
        let n = c.fold as i64;
        for k in 0..n {
            let ang = std::f64::consts::TAU * k as f64 / n as f64;
            s.push_str(&format!(
                r#"<line x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}"/>"#,
                c.point.x,
                c.point.y,
                c.point.x + spoke * ang.cos(),
                c.point.y + spoke * ang.sin()
            ));
        }
        s.push_str("</g>");
    }

    // Mirrors: solid green lines clipped to the bbox.
    let mut mirrors = ov.mirrors.clone();
    mirrors.sort_by(|a, b| {
        let sa = a.point.dot(Vec2::new(-a.direction.y, a.direction.x));
        let sb = b.point.dot(Vec2::new(-b.direction.y, b.direction.x));
        a.direction.x.total_cmp(&b.direction.x)
            .then_with(|| a.direction.y.total_cmp(&b.direction.y))
            .then_with(|| sa.total_cmp(&sb))
    });
    for m in &mirrors {
        if let Some((a, b)) = line_bbox_endpoints(m.point, m.direction, bbox) {
            s.push_str(&format!(
                r#"<line data-sym="mirror" x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}" stroke="rgb({},{},{})" stroke-width="{:.4}"/>"#,
                a.x, a.y, b.x, b.y, mr, mg, mb, stroke
            ));
        }
    }

    // Glides: dashed cyan lines (dasharray 3:2 of the stroke).
    let mut glides = ov.glides.clone();
    glides.sort_by(|a, b| {
        let sa = a.point.dot(Vec2::new(-a.direction.y, a.direction.x));
        let sb = b.point.dot(Vec2::new(-b.direction.y, b.direction.x));
        a.direction.x.total_cmp(&b.direction.x)
            .then_with(|| a.direction.y.total_cmp(&b.direction.y))
            .then_with(|| sa.total_cmp(&sb))
    });
    let dash_on = (3.0 * stroke).max(0.001);
    let dash_off = (2.0 * stroke).max(0.001);
    for g in &glides {
        if let Some((a, b)) = line_bbox_endpoints(g.point, g.direction, bbox) {
            s.push_str(&format!(
                r#"<line data-sym="glide" x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}" stroke="rgb({},{},{})" stroke-width="{:.4}" stroke-dasharray="{:.4} {:.4}"/>"#,
                a.x, a.y, b.x, b.y, gr, gg, gb, stroke, dash_on, dash_off
            ));
        }
    }

    s.push_str("</g>");
}

// ──────────────────────────────────────────────────────────────────────────
// Vertex figure orbit dots (C1).
// ──────────────────────────────────────────────────────────────────────────

/// Emit the `<g data-vertex-orbits="true">` block (C1): one inner
/// `<g data-orbit-figure="...">` per orbit (in orbit order — lexicographic
/// figure order, so orbit 0 = [`ORBIT_A`], orbit 1 = [`ORBIT_B`]; extras
/// alternate A/B/A/…), then one filled circle per vertex. Deterministic:
/// orbits arrive sorted by figure key and each orbit's points are sorted
/// by (x, y). Empty `orbits` emits nothing.
///
/// [mirror = true]: every dot is reflected about the frame center
/// (`x → 2·cx − x`) — the same convention the tile and wall passes apply,
/// so the dots track the mirrored geometry (not an SVG `transform`).
fn append_vertex_orbits(s: &mut String, orbits: &[VertexOrbit], bbox: &BBox, mirror: bool) {
    if orbits.is_empty() {
        return;
    }
    let w = bbox.size().x;
    let h = bbox.size().y;
    let radius = (0.008 * w.min(h)).max(0.003);
    let cx = bbox.center().x;
    s.push_str(r#"<g data-vertex-orbits="true">"#);
    for (i, orbit) in orbits.iter().enumerate() {
        let (r, g, b) = rgb(if i % 2 == 0 { ORBIT_A } else { ORBIT_B });
        s.push_str(&format!(
            r#"<g data-orbit-figure="{}" fill="rgb({},{},{})">"#,
            orbit.figure, r, g, b
        ));
        for p in &orbit.points {
            let p = if mirror { mirror_point(*p, cx) } else { *p };
            s.push_str(&format!(
                r#"<circle cx="{:.4}" cy="{:.4}" r="{:.4}"/>"#,
                p.x, p.y, radius
            ));
        }
        s.push_str("</g>");
    }
    s.push_str("</g>");
}

// ──────────────────────────────────────────────────────────────────────────
// Tile identity marks (C4).
// ──────────────────────────────────────────────────────────────────────────

/// Stroke weight of the [`TileMark`] group, as a factor of the base
/// tile-border stroke (`0.004·min(w, h)`, `svg_body_aperiodic`): 0.75× keeps the
/// identity marks thinner than the grout they cross, so an arrow reads as
/// an annotation on the wall rather than as another wall. Floored at the
/// same `0.001` as the base stroke.
pub const TILE_MARK_STROKE_FACTOR: f64 = 0.75;

/// Accent colour of the D4 prototile-insets group: violet. Deliberately
/// a hue no tiling ramp uses and distinct from every annotation accent
/// already in the file ([`OVERLAY_CELL_GOLD`], [`OVERLAY_ROT_ROSE`],
/// [`OVERLAY_MIRROR_GREEN`], [`OVERLAY_GLIDE_CYAN`], [`ORBIT_A`],
/// [`ORBIT_B`], [`LARGE_TILE_ACCENT`], the C4 mark colours), so the
/// dissection lines stay readable when the flag composes with
/// `--symmetry-overlay` or `--vertex-orbits`.
pub const PROTOTILE_INSET_ACCENT: u32 = 0x8B5CF6;

/// Stroke weight of the [`InsetSpec`] group, as a factor of the base
/// tile-border stroke (`0.004·min(w, h)`, `svg_body_aperiodic`): 0.6× keeps the
/// dissection lines thinner than the grout they sit inside, so an inset
/// reads as an annotation within its parent tile rather than as another
/// wall. Floored at the same `0.001` as the base stroke.
pub const PROTOTILE_INSET_STROKE_FACTOR: f64 = 0.6;

/// Emit the `<g data-tile-marks="true">` block (C4): one `<path>` per mark,
/// in the builder's order (per emitted tile: the glyph, then edges 0..n) —
/// the builder is deterministic, so the group is byte-reproducible. Every
/// path carries `data-mark` (kind), `data-aspect` and, for pair arrows,
/// `data-edge` / `data-pair` / `data-reversed`, so a census can be parsed
/// straight out of the SVG. Marks with fewer than two finite points are
/// dropped by [`deco_d`] (never emitted as a partial path).
///
/// [mirror = true]: every point is reflected about the frame center
/// (`x → 2·cx − x`) like the tile, wall and orbit passes, so the marks track
/// the mirrored geometry instead of an SVG `transform`. Empty `marks` emits
/// nothing.
fn append_tile_marks(s: &mut String, marks: &[TileMark], bbox: &BBox, mirror: bool) {
    if marks.is_empty() {
        return;
    }
    let w = bbox.size().x;
    let h = bbox.size().y;
    let stroke = (TILE_MARK_STROKE_FACTOR * 0.004 * w.min(h)).max(0.001);
    let cx = bbox.center().x;
    s.push_str(
        r#"<g data-tile-marks="true" fill="none" stroke-linecap="round" stroke-linejoin="round">"#,
    );
    for m in marks {
        let pts: Vec<Vec2> = if mirror {
            m.pts.iter().map(|p| mirror_point(*p, cx)).collect()
        } else {
            m.pts.clone()
        };
        let Some(d) = deco_d(&pts, false) else {
            continue;
        };
        let (r, g, b) = rgb(m.color);
        let pair_attr = if m.kind == TileMarkKind::Pair {
            format!(
                r#" data-edge="{}" data-pair="{}" data-reversed="{}""#,
                m.edge, m.paired, m.reversed
            )
        } else {
            String::new()
        };
        s.push_str(&format!(
            r#"<path data-mark="{}" data-aspect="{}"{pair_attr} stroke="rgb({},{},{})" stroke-width="{:.4}" d="{d}"/>"#,
            m.kind.attr(),
            m.aspect,
            r,
            g,
            b,
            stroke
        ));
    }
    s.push_str("</g>");
}

/// Emit the `<g data-prototile-insets="true">` block (D4): one `<path>`
/// per inset spec, in the builder's order (per parent tile, the
/// substitution children in the family's own dissection order) — the
/// builder is deterministic, so the group is byte-reproducible. Every
/// path carries `data-parent` and `data-proto`, so a census can be parsed
/// straight out of the SVG. Inset polygons with fewer than three finite
/// vertices are dropped by [`deco_d`] (never emitted as a partial path).
///
/// [mirror = true]: every point is reflected about the frame center
/// (`x → 2·cx − x`) like the tile, wall and orbit passes, so the insets
/// track the mirrored geometry instead of an SVG `transform`. Empty
/// `insets` emits nothing.
fn append_prototile_insets(s: &mut String, insets: &[InsetSpec], bbox: &BBox, mirror: bool) {
    if insets.is_empty() {
        return;
    }
    let w = bbox.size().x;
    let h = bbox.size().y;
    let stroke = (PROTOTILE_INSET_STROKE_FACTOR * 0.004 * w.min(h)).max(0.001);
    let cx = bbox.center().x;
    let (r, g, b) = rgb(PROTOTILE_INSET_ACCENT);
    s.push_str(
        r#"<g data-prototile-insets="true" fill="none" stroke-linecap="round" stroke-linejoin="round">"#,
    );
    for ins in insets {
        let pts: Vec<Vec2> = if mirror {
            ins.poly
                .pts
                .iter()
                .map(|p| mirror_point(*p, cx))
                .collect()
        } else {
            ins.poly.pts.clone()
        };
        if pts.len() < 3 {
            continue;
        }
        let Some(d) = deco_d(&pts, true) else {
            continue;
        };
        s.push_str(&format!(
            r#"<path data-parent="{}" data-proto="{}" stroke="rgb({},{},{})" stroke-width="{:.4}" d="{d}"/>"#,
            ins.parent,
            ins.proto,
            r,
            g,
            b,
            stroke
        ));
    }
    s.push_str("</g>");
}

// ──────────────────────────────────────────────────────────────────────────
// Kaplan §3.7 decoration rendering.
//
// Paint order (each element carries a `data-deco` attribute naming its
// layer, so the z-order is parseable and testable):
//
//   paper → face0/face1 (fill) → trimpatch (trim-exposure band ink,
//         bottom layer — bandsplit stage 3) → band (band fill) → side
//         (side lines) → break (background-coloured breaks) → patch
//         (over-strand repaint) → over (over-strand side-line segments)
//
// The decoration replaces the tile rendering: the tiling grout is not
// drawn, only the paper and the woven/coloured wall pattern (Kaplan's
// plates are figures of the decoration alone).
// ──────────────────────────────────────────────────────────────────────────

/// Band fill colour (ochre).
pub const DECOR_BAND: u32 = 0xC68A3D;
/// Face colour class 0 (lapis).
pub const DECOR_FACE_A: u32 = 0x2A5284;
/// Face colour class 1 (bone).
pub const DECOR_FACE_B: u32 = 0xE2D5BA;

// ──────────────────────────────────────────────────────────────────────────
// Fused B3 palette (M245): the islamic-scoped strapwork mode's 3-tone face
// paint. The wall map's 2-coloring classes read as the restrained islamic
// star / petal / background triple under [`FacePaint::ThreeTone`].
//
// The rule shipped here is the face-class selector on the wall map:
// class 0 → star, class 1 → petal, any other class the engine emitted
// (defensive — the engine's BFS 2-coloring only ever produces 0/1) →
// background. This IS the rule the mode ships; there is no deeper
// per-card star/petal/background classifier in the repo (the engine
// cannot emit a third class in-scope), and that is recorded honestly in
// the landing record rather than fabricated.
// ──────────────────────────────────────────────────────────────────────────

/// 3-tone **star** tone (lapis) — class 0. Reuses the two-tone class-0
/// lapis (see [`DECOR_FACE_A`]) so the star reads as the same blue the
/// two-tone scheme already paints class 0.
pub const DECOR_FACE_STAR: u32 = DECOR_FACE_A; // 0x2A5284
/// 3-tone **petal** tone (ochre) — class 1. Reuses the band ochre (see
/// [`DECOR_BAND`]) so the petal reads as the same warm accent the band
/// fills already use.
pub const DECOR_FACE_PETAL: u32 = DECOR_BAND; // 0xC68A3D
/// 3-tone **background** tone (charcoal) — the defensive else class.
/// Reuses the canvas background (see [`crate::paint::BACKGROUND`]) so an
/// unexpected class falls back to the paper rather than a fabricated
/// accent.
pub const DECOR_FACE_BG: u32 = 0x282A3A;

/// Face-paint scheme for [`render_svg_decorated`].
///
/// [`FacePaint::TwoTone`] is the pre-B3 behaviour: the wall map's two
/// 2-coloring classes are painted lapis (class 0, [`DECOR_FACE_A`]) and
/// bone (class 1, [`DECOR_FACE_B`]). [`FacePaint::ThreeTone`] is the
/// fused B3 deliverable: the same classes are painted with the restrained
/// islamic palette — class 0 reads as the **star** ([`DECOR_FACE_STAR`],
/// lapis), class 1 as the **petal** ([`DECOR_FACE_PETAL`], ochre), and any
/// class the engine did not emit falls back to the **background**
/// ([`DECOR_FACE_BG`]). The two [`--palette`][Palette] modes extend the
/// three-tone scheme only: [`FacePaint::ThreeToneInvert`] swaps its star
/// and petal arms and [`FacePaint::ThreeToneMonoOchre`] collapses both
/// roles to ochre (see [`Palette`] for the closed role→color taxonomy).
/// One renderer, a closed scheme set: the default
/// ([`FacePaint::TwoTone`]) is byte-identical to the pre-B3 render at
/// every call site, so the flag's absence leaves every existing surface
/// untouched — and every [`Palette`] variant other than
/// [`Palette::Classic`] requires the strapwork-bands carrier.
///
/// [`--palette`]: Palette
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FacePaint {
    /// Pre-B3: class 0 = lapis, class 1 = bone. The default.
    TwoTone,
    /// Fused B3: class 0 = star (lapis), class 1 = petal (ochre), else = background.
    ThreeTone,
    /// `--palette invert`: the arm-pair swap of [`FacePaint::ThreeTone`] —
    /// class 0 = ochre, class 1 = lapis, else = background. Nothing in the
    /// engine ties BFS class 0 to "star"; this is the only alternative
    /// reading of the wall map's 2-coloring the mathematics itself
    /// supports (exp-palette finding, landed).
    ThreeToneInvert,
    /// `--palette mono-ochre`: the flat-strap reading — both face roles
    /// collapse to the band ochre (distinct fills 3 → 2), else =
    /// background. The face layer reads as pure strap on paper.
    ThreeToneMonoOchre,
}

impl Default for FacePaint {
    fn default() -> Self {
        FacePaint::TwoTone
    }
}

/// The `--palette` taxonomy of the [`FacePaint::ThreeTone`] role table —
/// the operator-chosen role→color reading of a strapwork-bands render.
/// Every mode re-combines only the existing named tones ([`DECOR_FACE_A`]
/// lapis, [`DECOR_FACE_B`] bone, [`DECOR_BAND`] ochre, [`DECOR_FACE_BG`]
/// charcoal); no mode invents a tone, and the background role gains no
/// mode: it stays charcoal everywhere (exp-palette finding: both face
/// classes are non-empty in every in-scope band cell, so the defensive
/// background arm never fires there — a mode repainting only `bg` is
/// untestable through the CLI and was not landed; `night`, `mono-lapis`
/// and `bone-bg` are likewise refused by name).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Palette {
    /// The shipped M245 rule: star = lapis, petal = ochre, background =
    /// charcoal. The default — flag absent is `classic`.
    Classic,
    /// Star↔petal arm-pair swap: class 0 = ochre, class 1 = lapis.
    Invert,
    /// Flat strap: both face roles = ochre (distinct fills 3 → 2).
    MonoOchre,
}

/// The `--palette` mode names, in refusal-text order.
pub const PALETTE_MODES: &[&str] = &["classic", "invert", "mono-ochre"];

impl Palette {
    /// Parse a `--palette` mode name; `None` for unknown names (the CLI
    /// refuses them by name, mirroring `--decoration`).
    pub fn parse(v: &str) -> Option<Self> {
        match v {
            "classic" => Some(Self::Classic),
            "invert" => Some(Self::Invert),
            "mono-ochre" => Some(Self::MonoOchre),
            _ => None,
        }
    }

    /// The mode's canonical name (the parse surface, round-trips
    /// [`Palette::parse`]).
    pub fn name(self) -> &'static str {
        match self {
            Self::Classic => "classic",
            Self::Invert => "invert",
            Self::MonoOchre => "mono-ochre",
        }
    }

    /// The face-paint scheme this mode selects on a ThreeTone carrier.
    /// `Classic` is the shipped rule, so both the flag's absence and an
    /// explicit `--palette classic` route to [`FacePaint::ThreeTone`] —
    /// byte-identical by construction.
    pub fn face_paint(self) -> FacePaint {
        match self {
            Self::Classic => FacePaint::ThreeTone,
            Self::Invert => FacePaint::ThreeToneInvert,
            Self::MonoOchre => FacePaint::ThreeToneMonoOchre,
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        Palette::Classic
    }
}

/// `d` attribute for one polyline ring (closed with `Z` when `closed`).
fn deco_d(ring: &[Vec2], closed: bool) -> Option<String> {
    if ring.len() < 2 {
        return None;
    }
    // Defense-in-depth: a ring containing any non-finite coordinate is
    // invalid SVG and would abort parsers at its first NaN, silently
    // dropping the whole layer — drop the ring whole instead of
    // emitting a partial one. (Geometry must stay finite; this guards
    // against any future emission path regression.)
    if ring.iter().any(|p| !p.x.is_finite() || !p.y.is_finite()) {
        return None;
    }
    let mut d = format!("M{:.4} {:.4}", ring[0].x, ring[0].y);
    for p in &ring[1..] {
        d.push_str(&format!("L{:.4} {:.4}", p.x, p.y));
    }
    if closed {
        d.push('Z');
    }
    Some(d)
}

/// The decorated renders' face-fill colour law: `(paint, face class) →
/// (r, g, b)`. The BFS 2-coloring emits classes 0/1 only; classes
/// outside that set take `background` (the defensive arm — the SVG
/// render passes its paper tone, the GUI canvas twin its own charcoal,
/// so the shared law stays honest about which tone each renderer
/// uses). SHARED by [`render_svg_decorated`] and the GUI canvas bands
/// twin (tess-gui) so the two never drift on a face colour.
pub fn face_paint_rgb(paint: FacePaint, cls: u8, background: (u8, u8, u8)) -> (u8, u8, u8) {
    let (wr, wg, wb) = rgb(DECOR_BAND);
    let (a_r, a_g, a_b) = rgb(DECOR_FACE_A);
    let (b_r, b_g, b_b) = rgb(DECOR_FACE_B);
    match paint {
        FacePaint::TwoTone if cls == 0 => (a_r, a_g, a_b),
        FacePaint::TwoTone => (b_r, b_g, b_b),
        FacePaint::ThreeTone if cls == 0 => (a_r, a_g, a_b),   // star (lapis = DECOR_FACE_A)
        FacePaint::ThreeTone if cls == 1 => (wr, wg, wb),      // petal (ochre = DECOR_BAND)
        FacePaint::ThreeTone => background,                    // defensive: background
        FacePaint::ThreeToneInvert if cls == 0 => (wr, wg, wb),    // star slot ← ochre
        FacePaint::ThreeToneInvert if cls == 1 => (a_r, a_g, a_b), // petal slot ← lapis
        FacePaint::ThreeToneInvert => background,                  // defensive: background
        FacePaint::ThreeToneMonoOchre if cls == 0 => (wr, wg, wb), // flat strap: ochre
        FacePaint::ThreeToneMonoOchre if cls == 1 => (wr, wg, wb), // flat strap: ochre
        FacePaint::ThreeToneMonoOchre => background,               // defensive: background
    }
}

/// The bands' strand-class colour law (strapwork bands v2, D3):
/// `(paint, strand class) → (r, g, b)` for the band fills and the
/// over-strand break patches of a [`crate::strapwork::plan_decoration_bands`]
/// plan. SHARED by [`render_svg_decorated`] and the GUI canvas bands twin
/// (tess-gui) so the two never drift on a band colour — the same contract
/// [`face_paint_rgb`] carries for the face layer.
///
/// The strand class is the direction arm from
/// `strapwork::strand_classes`: the arm (0..2) of the strap's dominant
/// travel direction on a FIXED absolute angle grid — pattern-global and
/// cut-tolerant (the same direction carries the same arm in every view
/// window; on periodic cards the arm rides the canonical torus census
/// (`strapwork::torus_classes`), so it is view-invariant by
/// construction). Maps whose straps run in several direction families
/// weave the arms; the palette re-combines only the existing named tones:
///
/// * **classic**: class 0 ochre, class 1 lapis, higher classes bone.
/// * **invert**: the arm-pair swap — class 0 lapis, class 1 ochre, higher
///   bone. (On a single-direction map the swap is a no-op: there is only
///   one arm — honest and documented, the same spirit as the untestable
///   face-background mode the exp-palette audit refused.)
/// * **mono-ochre**: every class ochre — the flat-strap reading.
/// * **TwoTone**: the bands carrier never selects it (the `--palette`
///   modes all route through the three-tone scheme); the law stays total
///   by falling back to the classic band arms.
///
/// The strict `--decoration` plans carry no classes and never consult
/// this law — their bands stay the fixed [`DECOR_BAND`] ochre, byte for
/// byte.
pub fn band_paint_rgb(paint: FacePaint, cls: u8, background: (u8, u8, u8)) -> (u8, u8, u8) {
    let (wr, wg, wb) = rgb(DECOR_BAND);
    let (a_r, a_g, a_b) = rgb(DECOR_FACE_A);
    let (b_r, b_g, b_b) = rgb(DECOR_FACE_B);
    match paint {
        FacePaint::ThreeToneInvert if cls == 0 => (a_r, a_g, a_b), // arm 0 ← lapis
        FacePaint::ThreeToneInvert if cls == 1 => (wr, wg, wb),    // arm 1 ← ochre
        FacePaint::ThreeToneMonoOchre => (wr, wg, wb),             // flat strap: all ochre
        _ if cls == 0 => (wr, wg, wb),                             // classic arm 0: ochre
        _ if cls == 1 => (a_r, a_g, a_b),                          // classic arm 1: lapis
        _ => {
            // Defensive higher-class arm: bone (a named decorative tone),
            // never the paper — an unexpected class must still read as a
            // strap. (`background` is accepted for signature parity with
            // face_paint_rgb; the bands law has no paper arm.)
            let _ = background;
            (b_r, b_g, b_b)
        }
    }
}

/// Rec.709 luma desaturation of one decoration tone — the SAME formula
/// that pins [`crate::paint::PATTERN_GRAY_PALETTE`]:
/// `L = 0.2126·R + 0.7152·G + 0.0722·B` on 8-bit sRGB values (not
/// linearized, not Rec.601), rounded half away from zero — returned as
/// the neutral `(L, L, L)`. The weights sum to 1.0, so the output always
/// lies in [0, 255] (no clamp); neutral inputs are fixed points, and
/// the map is idempotent.
///
/// This is the grayscale reading of the named strap tones: under the
/// gray color modes, every decoration law output reads by its luma —
/// the luma ORDER (and so the strand-class / face-class structure) of
/// the colored reading survives, the hue does not. The strapwork twin
/// of the tile gray ramps' own luma certificate.
pub fn gray_tone(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    let (r, g, b) = rgb;
    // floor(x + 0.5) == round half away from zero for x ≥ 0 (the cast
    // truncates): the PATTERN_GRAY_PALETTE certificate's rounding law.
    let l =
        (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b) + 0.5) as u32;
    let l = l as u8;
    (l, l, l)
}

/// The color-selector-aware face law: [`face_paint_rgb`] under the color
/// selector. The two gray modes ([`ColorMode::Gray`],
/// [`ColorMode::PatternGray`] — the modes whose contract is "structure
/// without hue") read every law output through [`gray_tone`], so
/// decorated faces obey the selector like every other surface; every
/// other mode delegates to the bare law unchanged (byte-identical).
/// SHARED by [`render_svg_decorated_in_mode`] and the GUI canvas twin
/// (tess-gui), so the two never drift on a face colour — the same
/// contract [`face_paint_rgb`] carries.
pub fn face_paint_rgb_mode(
    paint: FacePaint,
    cls: u8,
    background: (u8, u8, u8),
    mode: ColorMode,
) -> (u8, u8, u8) {
    let tone = face_paint_rgb(paint, cls, background);
    if matches!(mode, ColorMode::Gray | ColorMode::PatternGray) {
        gray_tone(tone)
    } else {
        tone
    }
}

/// The color-selector-aware bands law: [`band_paint_rgb`] under the color
/// selector — the strapwork-bands twin of [`face_paint_rgb_mode`]: the
/// gray modes read every strand-class output through [`gray_tone`] (the
/// named tones lose hue; their luma order — and so the strand-class
/// structure — survives), every other mode delegates byte-identically.
/// SHARED by [`render_svg_decorated_in_mode`] and the GUI canvas bands
/// twin, so the two never drift on a band colour.
pub fn band_paint_rgb_mode(
    paint: FacePaint,
    cls: u8,
    background: (u8, u8, u8),
    mode: ColorMode,
) -> (u8, u8, u8) {
    let tone = band_paint_rgb(paint, cls, background);
    if matches!(mode, ColorMode::Gray | ColorMode::PatternGray) {
        gray_tone(tone)
    } else {
        tone
    }
}

/// Render a [`DecorationPlan`] (see [`crate::strapwork::plan_decoration`])
/// on a plain paper background.
///
/// `paint` selects the face scheme (see [`FacePaint`]): the default
/// [`FacePaint::TwoTone`] is byte-identical to the pre-B3 render, and
/// [`FacePaint::ThreeTone`] paints the face classes with the restrained
/// islamic star/petal/background palette (the islamic-scoped strapwork
/// mode). Every other layer — paper, band fills, side lines, interlace
/// breaks — is painted identically under both schemes.
///
/// This is the color-selector-NEUTRAL reading: the decoration tones
/// ignore the mode selector (byte-identical to the pre-mode-entry
/// render — [`render_svg_decorated_in_mode`] under any non-gray mode
/// produces the same bytes). The strapwork-bands production surface
/// routes through [`render_svg_decorated_in_mode`], which makes the gray
/// color modes obey the selector; the strict `--decoration` plate arms
/// keep this entry and its documented fixed reading.
pub fn render_svg_decorated(bbox: &BBox, plan: &DecorationPlan, paint: FacePaint) -> String {
    // The neutral reading: a non-gray mode delegates the desaturation
    // arms to the bare laws, so the output is byte-identical to the
    // pre-mode-entry render (pinned: the mode entry under Single).
    render_svg_decorated_in_mode(bbox, plan, paint, ColorMode::Single)
}

/// The color-selector-aware decorated render: identical to
/// [`render_svg_decorated`] except that the face / band / trim-patch /
/// break-patch tones read through the mode-aware laws
/// ([`face_paint_rgb_mode`], [`band_paint_rgb_mode`]) — under
/// `gray`/`pattern-gray` the named strap tones lose hue and read by
/// their Rec.709 luma ([`gray_tone`]); every other mode is
/// byte-identical to [`render_svg_decorated`].
///
/// The render-SURFACE tones stay fixed under every mode, exactly as
/// they do in the tile render: the paper rect and the interlace break
/// cuts keep the paper background, the side / over lines keep the
/// border tone — those are the grout/ink surfaces, not the strap tones.
///
/// Strict `--decoration` plans keep their documented fixed reading even
/// here (their bands never consult the band law, so they stay the fixed
/// [`DECOR_BAND`] ochre; only their face layer would follow the
/// selector) — production routes the strapwork-bands carrier through
/// this entry, never a strict plan.
pub fn render_svg_decorated_in_mode(
    bbox: &BBox,
    plan: &DecorationPlan,
    paint: FacePaint,
    mode: ColorMode,
) -> String {
    let w = bbox.size().x;
    let h = bbox.size().y;
    let (pr, pg, pb) = rgb(BACKGROUND);
    let (br, bg_, bb) = rgb(BORDER);
    let (wr, wg, wb) = rgb(DECOR_BAND);
    let lw = plan.line_w;

    let mut s = String::with_capacity(1024);
    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.4} {h:.4}">"#
    ));
    // The bands verdict rides as an SVG comment (D4, honest annotation —
    // the same string the GUI canvas note and the TUI stderr note carry).
    // Strict plans carry no verdict: no comment, byte-identical output.
    if let Some(note) = crate::strapwork::bands_annotation(plan) {
        s.push_str(&format!("<!-- {note} -->"));
    }
    s.push_str(&format!(
        r#"<g transform="translate({:.4} {:.4}) scale(1 -1)">"#,
        -bbox.min.x, bbox.max.y
    ));
    s.push_str(&format!(
        r#"<rect data-deco="paper" x="{:.4}" y="{:.4}" width="{w:.4}" height="{h:.4}" fill="rgb({pr},{pg},{pb})"/>"#,
        bbox.min.x, bbox.min.y
    ));
    // Face fills: the two face colour classes of the wall map (the BFS
    // 2-coloring emits classes 0/1 only; the `_` arm below is defensive).
    for (ring, cls) in &plan.faces {
        if let Some(d) = deco_d(ring, true) {
            let (r, g, b) = face_paint_rgb_mode(paint, *cls, (pr, pg, pb), mode);
            s.push_str(&format!(
                r#"<path data-deco="face{}" d="{}" fill="rgb({},{},{})"/>"#,
                cls, d, r, g, b
            ));
        }
    }
    // Trim-exposure patches (bandsplit stage 3): bottom-layer band ink
    // re-covering the slabs a phase-3 trim cut removed while no
    // surviving fill covered them. Painted UNDER every band fill: a
    // host's ink always wins where the host overlaps the slab (no
    // colour seam), only the genuinely exposed region shows. Strict
    // plans and covered-trim cards carry none (byte-identical).
    for (poly, cls) in &plan.trim_patches {
        if let Some(d) = deco_d(poly, true) {
            let (r, g, b) = if plan.bands.is_some() {
                band_paint_rgb_mode(paint, *cls, (pr, pg, pb), mode)
            } else {
                (wr, wg, wb)
            };
            s.push_str(&format!(
                r#"<path data-deco="trimpatch" d="{}" fill="rgb({},{},{})"/>"#,
                d, r, g, b
            ));
        }
    }
    // Band fills: outer ring plus optional hole (closed strand), even-odd
    // so the ring around a cycle shows the paper inside. Bands plans
    // (strapwork bands v2) colour each ribbon by its strand class
    // ([band_paint_rgb_mode] — the gray color modes read the class tones
    // by luma); strict plans keep the fixed DECOR_BAND ochre.
    for (bi, (outer, hole)) in plan.band_fills.iter().enumerate() {
        let Some(mut d) = deco_d(outer, true) else {
            continue;
        };
        if let Some(ho) = hole {
            if let Some(hd) = deco_d(ho, true) {
                d.push_str(&hd); // second M starts the hole subpath (evenodd)
            }
        }
        // Extra subtractive holes of a regularized OPEN band fill (see
        // DecorationPlan::band_holes): each ring is another even-odd hole
        // subpath, the SVG twin of the canvas slab triangulation.
        if let Some(extra) = plan.band_holes.get(bi) {
            for ho in extra {
                if let Some(hd) = deco_d(ho, true) {
                    d.push_str(&hd);
                }
            }
        }
        let (r, g, b) = if plan.bands.is_some() {
            let cls = plan.band_classes.get(bi).copied().unwrap_or(0);
            band_paint_rgb_mode(paint, cls, (pr, pg, pb), mode)
        } else {
            (wr, wg, wb)
        };
        s.push_str(&format!(
            r#"<path data-deco="band" d="{}" fill="rgb({r},{g},{b})" fill-rule="evenodd"/>"#,
            d
        ));
    }
    // Side lines of every band.
    for (ring, closed) in &plan.side_lines {
        if let Some(d) = deco_d(ring, *closed) {
            s.push_str(&format!(
                r#"<path data-deco="side" d="{d}" fill="none" stroke="rgb({br},{bg_},{bb})" stroke-width="{lw:.4}" stroke-linejoin="round" stroke-linecap="round"/>"#
            ));
        }
    }
    // Interlace: background-coloured breaks cut into the under strand…
    for quad in &plan.break_quads {
        if let Some(d) = deco_d(quad, true) {
            s.push_str(&format!(
                r#"<path data-deco="break" d="{}" fill="rgb({pr},{pg},{pb})"/>"#,
                d
            ));
        }
    }
    // …then the over strand repainted across the break… Bands plans
    // repaint with the OVER strand's class (parallel to break_patch);
    // strict plans keep the fixed ochre.
    for (pi, patch) in plan.break_patch.iter().enumerate() {
        if let Some(d) = deco_d(patch, true) {
            let (r, g, b) = if plan.bands.is_some() {
                let cls = plan.patch_classes.get(pi).copied().unwrap_or(0);
                band_paint_rgb_mode(paint, cls, (pr, pg, pb), mode)
            } else {
                (wr, wg, wb)
            };
            s.push_str(&format!(
                r#"<path data-deco="patch" d="{}" fill="rgb({r},{g},{b})"/>"#,
                d
            ));
        }
    }
    // …and its side lines redrawn, so the over band reads continuous.
    for segs in &plan.over_lines {
        for (a, b) in segs {
            // Same non-finite guard as deco_d: skip bad segments rather
            // than emit NaN coordinates into the `<line>` attribute.
            if !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite() {
                continue;
            }
            s.push_str(&format!(
                r#"<line data-deco="over" x1="{:.4}" y1="{:.4}" x2="{:.4}" y2="{:.4}" stroke="rgb({br},{bg_},{bb})" stroke-width="{lw:.4}" stroke-linecap="butt"/>"#,
                a.x, a.y, b.x, b.y
            ));
        }
    }
    s.push_str("</g></svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Polygon;
    use crate::strapwork::{
        bands_annotation, plan_decoration, plan_decoration_bands, walls, BandsMode, Decoration,
    };

    fn pt(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }
    fn tile(pts: &[(f64, f64)]) -> Tile {
        Tile { family: crate::tiling::FamilyTag::None, reflected: false,
            proto: 0,
            seed: 0, level: 0,
            poly: Polygon::from_slice(&pts.iter().map(|&(x, y)| pt(x, y)).collect::<Vec<_>>()),
        }
    }
    fn square_grid(n: i64) -> Vec<Tile> {
        let mut v = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let (x, y) = (i as f64, j as f64);
                v.push(tile(&[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)]));
            }
        }
        v
    }

    #[test]
    fn mirror_tiles_forwards_family_and_flips_reflected() {
        // Landing A contract: the mirror pass keeps `proto`/`seed`/
        // `level`/`family` untouched and FLIPS `reflected` — a mirror
        // adds one y-axis reflection to each placement (the field's
        // definition), so the pass is an involution on the flag.
        let mut base = tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        base.family = crate::tiling::FamilyTag::Penrose;
        base.proto = 7;
        base.seed = 42;
        base.level = 3;
        assert!(!base.reflected);
        let mirrored = mirror_tiles(&[base.clone()], 0.5);
        assert_eq!(mirrored.len(), 1);
        let m = &mirrored[0];
        assert_eq!(m.family, crate::tiling::FamilyTag::Penrose, "family must survive the mirror");
        assert!(m.reflected, "mirror must flip false -> true");
        assert_eq!(m.proto, base.proto);
        assert_eq!(m.seed, base.seed);
        assert_eq!(m.level, base.level);
        // The flip is an involution: mirroring a `reflected` tile yields
        // a canonical one again (Landing B's Hat tagging will produce
        // such inputs; set-true semantics would corrupt them).
        let mut refl = tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        refl.reflected = true;
        let rm = mirror_tiles(&[refl], 0.5);
        assert!(!rm[0].reflected, "mirror must flip true -> false");
        // An untagged tile mirrors to an untagged (but reflected) tile.
        let plain = tile(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let pm = mirror_tiles(&[plain], 0.0);
        assert_eq!(pm[0].family, crate::tiling::FamilyTag::None);
        assert!(pm[0].reflected);
    }

    #[test]
    fn mirrored_ih_tiles_render_the_darkened_orbit_shade() {
        // B1 reflected-shade pin through the REAL mirror mechanism:
        // `--mirror` exports run every tile through `mirror_tiles` —
        // the only production route that raises `reflected` on an IH
        // tile (the IH engine itself emits `false`; no emitter is
        // fabricated here). The fill path (`tile_rgb`) must paint the
        // mirrored copy as the darkened shade of its OWN orbit slot:
        // a luma claim plus the exact slot-shade identity, never a
        // color equality with another slot.
        use crate::paint::{orbit_shade, tile_rgb, ORBIT_PALETTE};
        let luma = |c: u32| {
            let (r, g, b) = rgb(c);
            0.2126 * r as f64 + 0.7152 * g as f64 + 0.0722 * b as f64
        };
        let bbox = BBox::new(Vec2::new(-1.0, -1.0), Vec2::new(3.0, 3.0));
        for seed in 0..4u32 {
            let mut base = tile(&[(0.0, 0.0), (1.0, 0.0), (1.5, 0.5), (1.0, 1.0), (0.0, 1.0)]);
            base.family = crate::tiling::FamilyTag::Isohedral;
            base.seed = seed;
            let mirrored = mirror_tiles(&[base.clone()], 1.0);
            assert!(mirrored[0].reflected, "mirror must raise the flag");
            assert_eq!(mirrored[0].family, crate::tiling::FamilyTag::Isohedral);
            let base_c = tile_rgb(ColorMode::Orbit, &base);
            let mir_c = tile_rgb(ColorMode::Orbit, &mirrored[0]);
            assert_eq!(base_c, ORBIT_PALETTE[seed as usize], "unmirrored orbit {seed}");
            assert_eq!(mir_c, orbit_shade(ORBIT_PALETTE[seed as usize]), "mirrored orbit {seed}");
            assert!(
                luma(base_c) - luma(mir_c) >= 20.0,
                "orbit {seed}: the mirrored fill must read darker"
            );
            // End-to-end through the fill pass: the mirrored
            // svg_body_aperiodic carries the shade color, the plain one
            // never does.
            let want = {
                let (r, g, b) = rgb(mir_c);
                format!("rgb({r},{g},{b})")
            };
            let plain_body = svg_body_aperiodic(&[base.clone()], &bbox, ColorMode::Orbit, false, false, AperiodicToggles::default(), false);
            let mir_body = svg_body_aperiodic(&[base.clone()], &bbox, ColorMode::Orbit, false, true, AperiodicToggles::default(), false);
            assert!(mir_body.contains(&want), "mirrored export missing shade {want}");
            assert!(!plain_body.contains(&want), "plain export leaked the shade {want}");
        }
    }

    #[test]
    fn pattern_gray_emission_is_gray_only() {
        // End-to-end SVG emission through tile_rgb: one tile per seed
        // 0..8 → the eight PATTERN_GRAY_PALETTE values, no hue palette
        // value anywhere.
        let tiles: Vec<Tile> = (0..8u32)
            .map(|seed| {
                let x = seed as f64;
                Tile { family: crate::tiling::FamilyTag::None, reflected: false,
                    proto: 0,
                    seed, level: 0,
                    poly: Polygon::from_slice(&[
                        pt(x, 0.0),
                        pt(x + 0.9, 0.0),
                        pt(x + 0.9, 0.9),
                        pt(x, 0.9),
                    ]),
                }
            })
            .collect();
        let bbox = BBox::new(pt(-0.5, -0.5), pt(9.0, 1.0));
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::PatternGray, RenderOptions::default());

        let table = crate::paint::PATTERN_GRAY_PALETTE;
        let hue: std::collections::BTreeSet<(u8, u8, u8)> = crate::paint::PALETTE
            .iter()
            .skip(1) // index 0 is the monochrome light gray; checked separately
            .map(|&c| crate::paint::rgb(c))
            .collect();
        let mut seen = std::collections::BTreeSet::new();
        let mut fill_count = 0usize;
        for fragment in svg.split("<path ").skip(1) {
            let Some(i) = fragment.find("fill=\"rgb(") else { continue };
            let rest = &fragment[i + "fill=\"rgb(".len()..];
            let end = rest.find(')').unwrap();
            let v: Vec<u8> = rest[..end]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(v.len(), 3, "fill must be rgb(r,g,b)");
            assert_eq!(v[0], v[1], "fill not monochrome: {v:?}");
            assert_eq!(v[1], v[2], "fill not monochrome: {v:?}");
            assert!(
                !hue.contains(&(v[0], v[1], v[2])),
                "hue palette value leaked: {v:?}"
            );
            let hex = (v[0] as u32) << 16 | (v[1] as u32) << 8 | v[2] as u32;
            assert!(
                table.contains(&hex),
                "fill {hex:#x} not in PATTERN_GRAY_PALETTE"
            );
            seen.insert(hex);
            fill_count += 1;
        }
        assert_eq!(fill_count, tiles.len(), "every tile must emit a fill");
        assert_eq!(
            seen.len(),
            8,
            "every PATTERN_GRAY_PALETTE value must appear (seeds 0..8 → 8 entries)"
        );
    }

    #[test]
    fn plain_render_is_untouched_by_decoration() {
        let tiles = square_grid(2);
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 3.0));
        // Plain export is byte-identical with and without an empty wall
        // slice, and carries no decoration markup whatsoever.
        let plain = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions::default());
        assert_eq!(plain, render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() }));
        assert!(!plain.contains("data-deco"));
    }

    // ---- supertile highlight (RenderOptions::highlight_supertiles) ----

    /// A mixed-level tiling: one level-0 tile (flat-tiling cell) and one
    /// level-2 tile (supertile member), side by side.
    fn mixed_level_tiles() -> Vec<Tile> {
        vec![
            Tile { family: crate::tiling::FamilyTag::None, reflected: false,
                proto: 0,
                seed: 0,
                level: 0,
                poly: Polygon::from_slice(&[
                    pt(0.0, 0.0),
                    pt(1.0, 0.0),
                    pt(1.0, 1.0),
                    pt(0.0, 1.0),
                ]),
            },
            Tile { family: crate::tiling::FamilyTag::None, reflected: false,
                proto: 1,
                seed: 1,
                level: 2,
                poly: Polygon::from_slice(&[
                    pt(1.0, 0.0),
                    pt(2.0, 0.0),
                    pt(2.0, 1.0),
                    pt(1.0, 1.0),
                ]),
            },
        ]
    }

    /// The outline `<g>` blocks of a rendered SVG (outline and wall
    /// groups only — the sole `<g fill="none" ...>` openers), as
    /// (start, end) byte ranges in document order.
    fn outline_group_spans(svg: &str) -> Vec<(usize, usize)> {
        svg.match_indices("<g fill=\"none\"")
            .map(|(i, _)| {
                let end = i
                    + svg[i..]
                        .find("</g>")
                        .expect("outline/wall group is closed");
                (i, end + "</g>".len())
            })
            .collect()
    }

    #[test]
    fn highlight_off_output_is_byte_pinned() {
        // Full golden pin of the toggle-off output on a mixed-level
        // tiling: any change to the default export's markup, attribute
        // order or number formatting breaks this. Bbox 4×3 → base stroke
        // 0.004·3 = 0.012; Single mode → PALETTE[0] light gray.
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let expected = concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4.0000 3.0000">"#,
            r#"<g transform="translate(1.0000 2.0000) scale(1 -1)">"#,
            r#"<rect x="-1.0000" y="-1.0000" width="4.0000" height="3.0000" fill="rgb(40,42,58)"/>"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<g fill="none" stroke="rgb(30,30,46)" stroke-width="0.0120" stroke-linejoin="round">"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z"/>"#,
            r#"</g></g></svg>"#
        );
        assert_eq!(render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], ..Default::default() }), expected);
        assert_eq!(
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, ..Default::default() }),
            expected,
            "flag-off must be the legacy bytes, not merely equivalent"
        );
    }

    #[test]
    fn highlight_on_weights_supertile_members_only() {
        // On-state on the same mixed tiling: the fill pass is untouched,
        // the outline pass splits into a base group (exactly the level-0
        // path) and a heavy group at 2× width (exactly the level-2
        // path), base before heavy.
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], ..Default::default() });
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        let d0 = "M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z";
        let d2 = "M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z";

        // Fill pass byte-identical: everything up to the first outline
        // group is unchanged.
        let cut_off = off.find("<g fill=\"none\"").unwrap();
        let cut_on = svg.find("<g fill=\"none\"").unwrap();
        assert_eq!(&off[..cut_off], &svg[..cut_on], "fill pass must be untouched");

        // Exactly one group per weight class, base at 0.0120, heavy at
        // 2× = 0.0240.
        let base_attr = r#"stroke-width="0.0120""#;
        let heavy_attr = r#"stroke-width="0.0240""#;
        assert_eq!(svg.matches(base_attr).count(), 1, "{svg}");
        assert_eq!(svg.matches(heavy_attr).count(), 1, "{svg}");

        // Group contents: group 0 (base) carries exactly the level-0
        // path; group 1 (heavy) exactly the level-2 path.
        let spans = outline_group_spans(&svg);
        assert_eq!(spans.len(), 2, "base + heavy group, no walls: {svg}");
        let g0 = &svg[spans[0].0..spans[0].1];
        let g1 = &svg[spans[1].0..spans[1].1];
        assert!(g0.contains(base_attr) && !g0.contains(heavy_attr), "{g0}");
        assert!(g1.contains(heavy_attr) && !g1.contains(base_attr), "{g1}");
        assert_eq!(g0.matches("<path ").count(), 1);
        assert!(g0.contains(d0) && !g0.contains(d2), "base group must hold the level-0 path only");
        assert_eq!(g1.matches("<path ").count(), 1);
        assert!(g1.contains(d2) && !g1.contains(d0), "heavy group must hold the level-2 path only");
    }

    #[test]
    fn highlight_on_flat_tiling_is_byte_identical_to_off() {
        // No tile carries substitution depth: the heavy group is empty
        // and skipped, so flag-on must be the flag-off bytes — the
        // highlight is a pure no-op outside the substitution hierarchy.
        let tiles = square_grid(3);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(4.0, 4.0));
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        assert_eq!(on, off, "flat tiling: highlight must be a byte-for-byte no-op");
        assert_eq!(on.matches("<g fill=\"none\"").count(), 1, "one base group only");
    }

    #[test]
    fn highlight_on_uniform_supertile_is_single_heavy_group() {
        // Every tile is a supertile member (a uniform-depth view, the
        // shape of every substitution engine's default view): the base
        // group is empty and skipped — the on-state is the legacy bytes
        // with the outline width scaled by SUPERTILE_STROKE_FACTOR and
        // nothing else. Bbox 4×4 → base 0.0160, heavy 0.0320.
        let mut tiles = square_grid(2);
        for t in &mut tiles {
            t.level = 3;
        }
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 3.0));
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        let base_attr = r#"stroke-width="0.0160""#;
        let heavy_attr = r#"stroke-width="0.0320""#;
        assert_eq!(off.matches(base_attr).count(), 1, "one base group in the off state");
        assert_eq!(on.matches(heavy_attr).count(), 1, "{on}");
        assert!(!on.contains(base_attr), "no base stroke in the on state: {on}");
        assert_eq!(on, off.replace(base_attr, heavy_attr));
        assert_eq!(on.matches("<g fill=\"none\"").count(), 1, "single heavy group");
    }

    #[test]
    fn highlight_on_mixed_tiles_skips_degenerate_in_heavy_group() {
        // A degenerate (2-vertex) supertile member contributes no path
        // anywhere: the heavy group holds only the non-degenerate level-2
        // tile's path.
        let mut tiles = mixed_level_tiles();
        tiles.push(Tile { family: crate::tiling::FamilyTag::None, reflected: false,
            proto: 2,
            seed: 2,
            level: 2,
            poly: Polygon::from_slice(&[pt(2.0, 0.0), pt(3.0, 0.0)]),
        });
        let bbox = BBox::new(pt(-1.0, -1.0), pt(4.0, 2.0));
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        let spans = outline_group_spans(&svg);
        assert_eq!(spans.len(), 2, "base + heavy group: {svg}");
        let g1 = &svg[spans[1].0..spans[1].1];
        assert_eq!(g1.matches("<path ").count(), 1, "degenerate tile must emit no path: {g1}");
        // Fill pass: the degenerate tile gets no fill either (path_d
        // None) — exactly the two non-degenerate tiles carry the Single
        // fill (PALETTE[0] light gray), not the background rect.
        assert_eq!(
            svg.matches(r#"fill="rgb(212,212,212)""#).count(),
            2,
            "only the two non-degenerate tiles get a fill: {svg}"
        );
    }

    #[test]
    fn highlight_on_keeps_walls_on_top() {
        // The wall pass stays last regardless of the highlight: every
        // wall line follows the last (heavy) outline path, and the two
        // outline groups (here just the heavy one) precede the wall
        // group. Bbox 8×8 → base 0.0320, heavy 0.0640, walls 0.0960.
        let mut tiles = square_grid(4);
        for t in &mut tiles {
            t.level = 2;
        }
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, ..Default::default() });
        let spans = outline_group_spans(&svg);
        assert_eq!(spans.len(), 2, "heavy outline group + wall group: {svg}");
        let heavy = &svg[spans[0].0..spans[0].1];
        let wallg = &svg[spans[1].0..spans[1].1];
        assert!(heavy.contains(r#"stroke-width="0.0640""#), "{heavy}");
        assert_eq!(heavy.matches("<path ").count(), tiles.len(), "every tile in the heavy group");
        assert!(!heavy.contains(r#"stroke-width="0.0320""#), "no base group when all tiles are supertile members");
        assert!(wallg.contains(r#"stroke-width="0.0960""#), "{wallg}");
        assert_eq!(wallg.matches("<line ").count(), ws.len());
        // Every fill precedes the first outline group.
        let mut last_fill = 0usize;
        for (i, _) in svg.match_indices("<path ") {
            let rest = &svg[i..];
            let tag_end = rest.find('>').unwrap();
            if rest[..tag_end].contains("fill=\"rgb(") {
                last_fill = i;
            }
        }
        assert!(last_fill < spans[0].0, "fills must precede the outline groups");
    }

    // ---- symmetry overlay (RenderOptions::overlay, C5) ----

    use crate::symmetry::overlay::{GlideAxis, MirrorLine, RotationCenter};
    use crate::symmetry::WallpaperGroup;

    /// A small synthetic overlay: one unit cell, one 4-fold center, one
    /// mirror and one glide. Enough structure to exercise every glyph
    /// class in the emitter.
    fn synth_overlay() -> SymmetryOverlay {
        SymmetryOverlay {
            group: WallpaperGroup::P4m,
            cell: [pt(0.0, 0.0), pt(1.0, 0.0), pt(1.0, 1.0), pt(0.0, 1.0)],
            centers: vec![RotationCenter {
                point: pt(0.5, 0.5),
                fold: 4,
            }],
            mirrors: vec![MirrorLine {
                point: pt(0.0, 0.5),
                direction: Vec2::new(1.0, 0.0),
            }],
            glides: vec![GlideAxis {
                point: pt(0.0, 1.5),
                direction: Vec2::new(1.0, 0.0),
                glide: Vec2::new(0.5, 0.0),
            }],
            scale: 1.0,
        }
    }

    /// M2 follow-up (review-m2svg): the three production overlay sort
    /// comparators in `append_symmetry_overlay` moved from
    /// `f64::partial_cmp(..).unwrap()` (panics on NaN) to `f64::total_cmp`
    /// (total order, never panics). This battery pins the equivalence over a
    /// finite sample: the two orderings agree on every pair except the
    /// signed-zero tie (-0.0 vs +0.0), where `partial_cmp` reports Equal and
    /// `total_cmp` deliberately separates them (-0.0 < +0.0). That bounded
    /// divergence is immaterial to rendering — the export byte-identity check
    /// on square/triangle/hat confirms identical output.
    #[test]
    fn total_cmp_matches_partial_cmp_on_finite_sample() {
        let sample: [f64; 12] = [
            -7.0, -2.5, -1.0, -0.25, -0.0, 0.0, 0.25, 1.0, 1.0, 2.5, 7.0, 100.0,
        ];
        for &a in &sample {
            for &b in &sample {
                let legacy = a.partial_cmp(&b).unwrap();
                let total = a.total_cmp(&b);
                let signed_zero_tie =
                    a == 0.0 && b == 0.0 && a.is_sign_negative() != b.is_sign_negative();
                if signed_zero_tie {
                    // Documented, bounded divergence: partial_cmp conflates
                    // -0.0 and +0.0 (Equal); total_cmp orders -0.0 < +0.0.
                    assert_eq!(legacy, std::cmp::Ordering::Equal, "a={a} b={b}");
                    let expect = if a.is_sign_negative() {
                        std::cmp::Ordering::Less
                    } else {
                        std::cmp::Ordering::Greater
                    };
                    assert_eq!(total, expect, "a={a} b={b}");
                } else {
                    // Every other finite pair: identical ordering.
                    assert_eq!(legacy, total, "a={a} b={b}");
                }
            }
        }
    }

    #[test]
    fn overlay_off_output_is_byte_pinned() {
        // Full golden pin of the new entry with `overlay = None`: byte
        // identical to the legacy M205 off-state bytes, so the new
        // delegation cannot drift the default export. Same tiling and
        // bbox as highlight_off_output_is_byte_pinned.
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let expected = concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4.0000 3.0000">"#,
            r#"<g transform="translate(1.0000 2.0000) scale(1 -1)">"#,
            r#"<rect x="-1.0000" y="-1.0000" width="4.0000" height="3.0000" fill="rgb(40,42,58)"/>"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<g fill="none" stroke="rgb(30,30,46)" stroke-width="0.0120" stroke-linejoin="round">"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z"/>"#,
            r#"</g></g></svg>"#
        );
        assert_eq!(
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, ..Default::default() }),
            expected,
            "None overlay must be the legacy bytes"
        );
        // The delegation is exact: the legacy entry and the new entry with
        // None produce the same bytes.
        assert_eq!(
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: true, mirror: false, overlay: None, ..Default::default() }),
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() }),
        );
    }

    #[test]
    fn overlay_on_structure_and_zorder() {
        // On-state: one element per site type, correct z-order (after the
        // wall group), and on == off with the overlay group stripped.
        let tiles = square_grid(4);
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let ov = synth_overlay();
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: None, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: Some(&ov), ..Default::default() });

        // Element inventory (one per site type in the synthetic overlay).
        assert_eq!(on.matches(r#"data-sym="cell""#).count(), 1);
        assert_eq!(on.matches(r#"data-sym="rot-4""#).count(), 1);
        assert_eq!(on.matches(r#"data-sym="mirror""#).count(), 1);
        assert_eq!(on.matches(r#"data-sym="glide""#).count(), 1);
        assert_eq!(on.matches(r#"<g data-symmetry-overlay="true""#).count(), 1);

        // The rot-4 group holds exactly one filled circle plus 4 spokes.
        let g0 = on.find(r#"<g data-sym="rot-4""#).unwrap();
        let g1 = &on[g0..];
        let gend = g1.find("</g>").unwrap() + "</g>".len();
        let gblock = &g1[..gend];
        assert_eq!(gblock.matches("<circle").count(), 1, "{gblock}");
        assert_eq!(gblock.matches("<line").count(), 4, "4 spokes for a 4-fold center: {gblock}");
        assert!(gblock.contains("fill=\"rgb(244,63,94)\""), "rot circle is rose: {gblock}");

        // Z-order: the overlay group is the LAST group in the document —
        // it follows every wall line and every outline. The wall group is
        // the second `<g fill="none">` span (outline group + wall group;
        // the overlay group does not match that opener, so it is excluded).
        let tail = "</g></svg>";
        assert!(on.ends_with(tail), "{on}");
        let marker = r#"<g data-symmetry-overlay="true""#;
        let idx = on.find(marker).unwrap();
        let spans = outline_group_spans(&on);
        assert_eq!(spans.len(), 2, "outline group + wall group (overlay excluded): {on}");
        let wall_end = spans[1].1;
        // The wall group's closing `</g>` ends exactly where the overlay
        // group begins (or the wall group is absent and the overlay
        // follows the outline group directly).
        assert!(wall_end <= idx, "overlay must be appended after the wall group");

        // on == off with the overlay block stripped: the overlay is the
        // tail group, so removing it recovers the off-state bytes exactly.
        assert_eq!(&on[..idx], &off[..off.len() - tail.len()], "on minus overlay == off");
    }

    #[test]
    fn fills_precede_outlines_precede_walls() {
        // Document order pin (the two-pass discipline the module docs
        // document): every tile fill is emitted before every tile outline,
        // and every wall is emitted after every outline. A single
        // interleaved pass would let a later tile's fill cover the earlier
        // tile's stroke half; walls drawn before the outlines would drop
        // the ribbons below the grout.
        let tiles = square_grid(4);
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, ..Default::default() });

        // Pass 1 fills: `<path d="..." fill="rgb(r,g,b)"/>` — the only
        // paths carrying a fill attribute.
        // Pass 2 outlines: `<path d="..."/>` — no fill attribute (stroke
        // inherited from the `<g fill="none" ...>` wrapper).
        let mut fill_pos = Vec::new();
        let mut outline_pos = Vec::new();
        for (i, _) in svg.match_indices("<path ") {
            let rest = &svg[i..];
            let tag_end = rest.find('>').unwrap();
            if rest[..tag_end].contains("fill=\"rgb(") {
                fill_pos.push(i);
            } else {
                outline_pos.push(i);
            }
        }
        // Walls: `<line .../>` — unique to the wall pass (the decorated
        // renderer's `<line data-deco="over">` belongs to a different
        // function and is absent here).
        let wall_pos: Vec<usize> = svg.match_indices("<line ").map(|(i, _)| i).collect();

        assert_eq!(fill_pos.len(), tiles.len(), "every tile gets a fill");
        assert_eq!(outline_pos.len(), tiles.len(), "every tile gets an outline");
        assert_eq!(wall_pos.len(), ws.len(), "every wall gets a line");

        let last_fill = *fill_pos.iter().max().unwrap();
        let first_outline = *outline_pos.iter().min().unwrap();
        let first_wall = *wall_pos.iter().min().unwrap();
        assert!(
            last_fill < first_outline,
            "last fill at {last_fill} must precede first outline at {first_outline}"
        );
        assert!(
            first_outline < first_wall,
            "first outline at {first_outline} must precede first wall at {first_wall}"
        );
    }

    #[test]
    fn decorated_layers_and_zorder() {
        let ws = walls(&square_grid(4), 45.0);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let core = BBox::new(pt(1.0, 1.0), pt(3.0, 3.0));
        let plan = plan_decoration(&ws, 0.12, Decoration::Interlace, &core).unwrap();
        let svg = render_svg_decorated(&bbox, &plan, FacePaint::TwoTone);
        let count = |tag: &str| svg.matches(tag).count();
        assert_eq!(count(r#"data-deco="paper""#), 1);
        assert_eq!(count(r#"data-deco="face"#), plan.faces.len());
        assert_eq!(count(r#"data-deco="band""#), plan.band_fills.len());
        assert_eq!(count(r#"data-deco="side""#), plan.side_lines.len());
        assert_eq!(count(r#"data-deco="break""#), plan.break_quads.len());
        assert_eq!(count(r#"data-deco="patch""#), plan.break_patch.len());
        // Two over-side-line segments per crossing.
        assert_eq!(count(r#"data-deco="over""#), plan.over_lines.len() * 2);
        // Z-order: the first element of each layer paints after the
        // previous layer's first element (paper → band → side → break →
        // patch → over).
        let first = |tag: &str| svg.find(&format!(r#"data-deco="{tag}""#));
        let seq = ["paper", "band", "side", "break", "patch", "over"]
            .map(|t| first(t).expect("layer present"));
        assert!(seq.windows(2).all(|w| w[0] < w[1]), "layer order {seq:?}");
    }

    #[test]
    fn decorated_fill_style_layers_faces_only() {
        let ws = walls(&square_grid(4), 45.0);
        let bbox = BBox::new(pt(-1.0, -1.0), pt(5.0, 5.0));
        let core = BBox::new(pt(1.0, 1.0), pt(3.0, 3.0));
        let plan = plan_decoration(&ws, 0.12, Decoration::Fill, &core).unwrap();
        assert!(!plan.faces.is_empty());
        let svg = render_svg_decorated(&bbox, &plan, FacePaint::TwoTone);
        let f0 = svg.matches(r#"data-deco="face0""#).count();
        let f1 = svg.matches(r#"data-deco="face1""#).count();
        assert_eq!(f0 + f1, plan.faces.len());
        assert!(f0 > 0 && f1 > 0);
        // No interlace or band geometry in a pure fill rendering.
        for tag in ["band", "side", "break", "patch", "over"] {
            assert_eq!(svg.matches(&format!(r#"data-deco="{tag}""#)).count(), 0, "{tag}");
        }
    }

    #[test]
    fn decorated_layer_blocks_maxima_precede_minima() {
        // Document-order pin for the decorated renderer. The module docs
        // (svg.rs, Kaplan section) claim:
        //
        //   paper → face0/face1 (fill) → band (band fill) → side (side
        //   lines) → break (background-coloured breaks) → patch (over-
        //   strand repaint) → over (over-strand side-line segments)
        //
        // Interlace never emits faces and Fill never emits anything but
        // faces, so merge a Fill plan's face set with an Interlace plan's
        // other geometry to exercise the full documented order in one
        // render. The renderer treats the plan as pure data (it walks each
        // layer's vec in fixed document order), so the merge is valid.
        let ws = walls(&square_grid(4), 45.0);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let core = BBox::new(pt(1.0, 1.0), pt(3.0, 3.0));
        let mut plan = plan_decoration(&ws, 0.12, Decoration::Interlace, &core).unwrap();
        let fill_faces = plan_decoration(&ws, 0.12, Decoration::Fill, &core)
            .unwrap()
            .faces;
        assert!(!fill_faces.is_empty(), "need non-empty fill faces");
        plan.faces = fill_faces;

        let svg = render_svg_decorated(&bbox, &plan, FacePaint::TwoTone);

        // Positions of each layer's elements in document order. The
        // `face` tag matches both `face0` and `face1`, as in the
        // existing layers test.
        let positions = |tag: &str| -> Vec<usize> {
            svg.match_indices(&format!(r#"data-deco="{tag}"#))
                .map(|(i, _)| i)
                .collect()
        };
        let paper = positions("paper");
        let faces = positions("face");
        let bands = positions("band");
        let sides = positions("side");
        let breaks = positions("break");
        let patches = positions("patch");
        let overs = positions("over");

        // Counts per layer class, then per face class.
        assert_eq!(paper.len(), 1, "one paper rect");
        assert_eq!(
            faces.len(),
            plan.faces.len(),
            "one face path per plan face"
        );
        assert_eq!(
            bands.len(),
            plan.band_fills.len(),
            "one band path per band fill"
        );
        assert_eq!(
            sides.len(),
            plan.side_lines.len(),
            "one side path per side line"
        );
        assert_eq!(
            breaks.len(),
            plan.break_quads.len(),
            "one break path per break quad"
        );
        assert_eq!(
            patches.len(),
            plan.break_patch.len(),
            "one patch path per break patch"
        );
        // Two over-side-line segments per crossing.
        assert_eq!(
            overs.len(),
            plan.over_lines.len() * 2,
            "two over segments per crossing"
        );
        assert!(
            !faces.is_empty()
                && !bands.is_empty()
                && !sides.is_empty()
                && !breaks.is_empty()
                && !patches.is_empty()
                && !overs.is_empty(),
            "every non-paper layer must be non-empty for this setup"
        );
        let f0 = svg.matches(r#"data-deco="face0""#).count();
        let f1 = svg.matches(r#"data-deco="face1""#).count();
        assert!(f0 > 0 && f1 > 0, "both face colour classes must appear");

        // Document order as blocks: every element of layer N precedes
        // every element of layer N+1 (max(layer N) < min(layer N+1)) —
        // the same pairing fills_precede_outlines_precede_walls uses,
        // extended from fills/outlines to the deco classes. This is
        // strictly stronger than the first-of-each-layer ordering the
        // existing decorated_layers_and_zorder test asserts: it also
        // catches, e.g., a band fill emitted late between side lines.
        let last = |v: &Vec<usize>| *v.iter().max().unwrap();
        let first = |v: &Vec<usize>| *v.iter().min().unwrap();
        assert!(last(&paper) < first(&faces), "paper must precede faces");
        assert!(last(&faces) < first(&bands), "faces must precede band fills");
        assert!(last(&bands) < first(&sides), "band fills must precede side lines");
        assert!(last(&sides) < first(&breaks), "side lines must precede breaks");
        assert!(last(&breaks) < first(&patches), "breaks must precede patches");
        assert!(last(&patches) < first(&overs), "patches must precede over lines");
    }

    #[test]
    fn decorated_empty_plan_emits_only_paper() {
        // Degenerate-claim pin: the decoration replaces the tile
        // rendering ("only the paper and the woven/coloured wall
        // pattern"), so an empty plan must emit the paper rect and
        // nothing else — no stray decoration markup.
        let bbox = BBox::new(pt(0.0, 0.0), pt(1.0, 1.0));
        let svg = render_svg_decorated(&bbox, &DecorationPlan::default(), FacePaint::TwoTone);
        assert_eq!(svg.matches("data-deco=").count(), 1);
        assert!(svg.contains(r#"data-deco="paper""#));
        for tag in ["face", "band", "side", "break", "patch", "over"] {
            assert!(
                !svg.contains(&format!(r#"data-deco="{tag}"#)),
                "empty plan must not emit the {tag} layer"
            );
        }
    }
    // ---- mirror (RenderOptions::mirror, C6) ----

    /// Every `<path ...>` tag of the SVG, as (d, filled_with_rgb_fill) in
    /// document order (fills first, then outlines).
    fn path_tags(svg: &str) -> Vec<(String, bool)> {
        svg.match_indices("<path ")
            .filter_map(|(i, _)| {
                let rest = &svg[i..];
                let tag_end = rest.find('>')?;
                let tag = &rest[..tag_end];
                let d_start = tag.find("d=\"")? + 3;
                let d_end = tag[d_start..].find('"')?;
                let filled = tag.contains("fill=\"rgb(");
                Some((tag[d_start..d_start + d_end].to_string(), filled))
            })
            .collect()
    }

    /// Points of a path `d` ("M x yL x yL x y...Z").
    fn d_points(d: &str) -> Vec<(f64, f64)> {
        let body = d.strip_suffix('Z').unwrap_or(d);
        let mut pts = Vec::new();
        for seg in body.split(|c| c == 'M' || c == 'L') {
            let seg = seg.trim();
            if seg.is_empty() {
                continue;
            }
            let mut toks = seg.split_whitespace();
            let x: f64 = toks.next().unwrap().parse().unwrap();
            let y: f64 = toks.next().unwrap().parse().unwrap();
            pts.push((x, y));
        }
        pts
    }

    /// Wall `<line .../>` endpoints (x1, y1, x2, y2) in document order.
    fn line_endpoints(svg: &str) -> Vec<(f64, f64, f64, f64)> {
        svg.match_indices("<line ")
            .filter_map(|(i, _)| {
                let rest = &svg[i..];
                let tag_end = rest.find('>')?;
                let tag = &rest[..tag_end];
                let get = |attr: &str| -> f64 {
                    let at = tag.find(attr).unwrap() + attr.len();
                    let rest = &tag[at..];
                    let end = rest.find('"').unwrap();
                    rest[..end].parse().unwrap()
                };
                Some((get("x1=\""), get("y1=\""), get("x2=\""), get("y2=\"")))
            })
            .collect()
    }

    /// Assert the `on` state is exactly the `off` state reflected about the
    /// vertical axis through `cx`: identical path/line census and order,
    /// every x mirrored (`x -> 2*cx - x`), every y unchanged.
    fn assert_reflected(off: &str, on: &str, cx: f64) {
        let off_paths = path_tags(off);
        let on_paths = path_tags(on);
        assert_eq!(
            on_paths.len(),
            off_paths.len(),
            "on/off path count must match"
        );
        for (i, ((od, of), (nd, nf))) in off_paths.iter().zip(on_paths.iter()).enumerate() {
            assert_eq!(of, nf, "path {i}: fill/outline role must match");
            let op = d_points(od);
            let np = d_points(nd);
            assert_eq!(op.len(), np.len(), "path {i}: vertex count must match");
            for ((ox, oy), (nx, ny)) in op.iter().zip(np.iter()) {
                let want = 2.0 * cx - ox;
                assert!(
                    (nx - want).abs() < 1e-3,
                    "path {i}: x {ox} mirrored to {nx}, expected {want}"
                );
                assert!(
                    (ny - oy).abs() < 1e-3,
                    "path {i}: y must be unchanged ({oy} -> {ny})"
                );
            }
        }
        let off_lines = line_endpoints(off);
        let on_lines = line_endpoints(on);
        assert_eq!(
            on_lines.len(),
            off_lines.len(),
            "on/off wall line count must match"
        );
        for ((ax, ay, bx, by), (kx, ky, dx, dy)) in off_lines.iter().zip(on_lines.iter()) {
            assert!(
                (kx - (2.0 * cx - ax)).abs() < 1e-3,
                "wall endpoint x must mirror: {ax} -> {kx}"
            );
            assert!(
                (ky - ay).abs() < 1e-3,
                "wall endpoint y must be unchanged: {ay} -> {ky}"
            );
            assert!(
                (dx - (2.0 * cx - bx)).abs() < 1e-3,
                "wall endpoint x must mirror: {bx} -> {dx}"
            );
            assert!(
                (dy - by).abs() < 1e-3,
                "wall endpoint y must be unchanged: {by} -> {dy}"
            );
        }
    }

    #[test]
    fn mirror_off_render_is_byte_identical_to_pre_c6_output() {
        // The mirror refactor must leave the flag-off path exactly as it
        // was: render_svg_with_walls_highlight(.., false) == the legacy
        // render_svg_with_walls (the golden pin above it is one of the
        // pre-C6 full-string tests in this file).
        let tiles = square_grid(3);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(4.0, 4.0));
        let legacy = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        assert_eq!(
            legacy,
            render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, ..Default::default() }),
            "flag-off must be the legacy bytes"
        );
    }

    #[test]
    fn mirror_on_reflects_fill_and_outline_and_preamble() {
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, ..Default::default() });
        assert_ne!(on, off, "mirror must change at least one coordinate");
        assert_reflected(&off, &on, cx);
        // The preamble (viewBox / flip transform / paper rect) is byte-identical.
        let cut = off.find("<path ").unwrap();
        assert_eq!(
            &off[..cut],
            &on[..cut],
            "the preamble must be byte-identical"
        );
        // The closing tag is unchanged too (same total size).
        assert!(on.ends_with("</g></svg>"), "{on}");
    }

    #[test]
    fn mirror_on_flat_tiling_is_the_reflected_copy() {
        let tiles = square_grid(3);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(4.0, 4.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, ..Default::default() });
        assert_reflected(&off, &on, cx);
        // Mirroring the flat tiling does move real bytes (the grid is not
        // symmetric about the frame center).
        assert_ne!(on, off, "the flat copy must differ from the off-state");
    }

    #[test]
    fn mirror_on_with_walls_reflects_line_endpoints() {
        let mut tiles = square_grid(4);
        for t in &mut tiles {
            t.level = 2;
        }
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: true, ..Default::default() });
        assert_reflected(&off, &on, cx);
    }

    #[test]
    fn mirror_on_composes_with_highlight_supertiles() {
        // highlight=true splits the outline pass into base + heavy groups;
        // the mirrored on-state must reflect every path of both groups,
        // keep both groups and the stroke weights, and leave the preamble
        // and the closing tag byte-identical.
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: true, ..Default::default() });
        assert_reflected(&off, &on, cx);
        let spans = outline_group_spans(&on);
        assert_eq!(spans.len(), 2, "base + heavy group: {on}");
        let base = &on[spans[0].0..spans[0].1];
        let heavy = &on[spans[1].0..spans[1].1];
        assert!(base.contains(r#"stroke-width="0.0120""#), "{base}");
        assert!(heavy.contains(r#"stroke-width="0.0240""#), "{heavy}");
        assert!(!base.contains(r#"stroke-width="0.0240""#), "{base}");
        assert!(!heavy.contains(r#"stroke-width="0.0120""#), "{heavy}");
        let cut = off.find("<path ").unwrap();
        assert_eq!(&off[..cut], &on[..cut], "the preamble must be byte-identical");
    }

    #[test]
    fn mirror_on_flat_tiling_under_highlight_is_the_reflected_single_group() {
        // Flat tiling + highlight = the legacy single group; mirroring it
        // must reflect every path and keep exactly one group.
        let tiles = square_grid(2);
        let bbox = BBox::new(pt(0.0, 0.0), pt(2.0, 2.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: true, ..Default::default() });
        assert_reflected(&off, &on, cx);
        assert_eq!(on.matches("<g fill=\"none\"").count(), 1, "single group");
    }

    #[test]
    fn dual_overlay_marks_the_two_groups_and_shares_the_scaffolding() {
        // Two tile sets (a flat primal grid and a different dual set),
        // a non-empty wall list — the output must be:
        //   scaffolding + <g id="primal"> body(primal) </g>
        //               + <g id="dual"> body(dual) </g> + walls + close
        // byte-for-byte, with both groups' bodies and the single wall
        // pass re-derived from the same helpers.
        let primal = square_grid(2); // 4 tiles
        let dual = vec![
            tile(&[(0.0, 0.0), (1.5, 0.0), (1.5, 1.5), (0.0, 1.5)]),
            tile(&[(1.5, 1.5), (3.0, 1.5), (3.0, 3.0), (1.5, 3.0)]),
            tile(&[(0.0, 1.5), (1.5, 1.5), (1.5, 3.0), (0.0, 3.0)]),
        ]; // 3 tiles
        let walls = vec![
            Wall { a: pt(0.5, -0.5), b: pt(1.5, 1.5) },
            Wall { a: pt(2.0, 0.5), b: pt(2.5, 2.0) },
        ];
        let bbox = BBox::new(pt(-0.5, -0.5), pt(3.5, 3.5));

        let svg = render_svg_with_options(&primal, &bbox, ColorMode::Pattern, RenderOptions { walls: &walls, highlight_supertiles: false, mirror: false, dual: Some(&dual), ..Default::default() });

        // Byte-for-byte against the shared scaffold + bodies + walls.
        let expected = format!(
            "{}<g id=\"primal\">{}</g><g id=\"dual\">{}</g>{}{}",
            svg_scaffold(&bbox),
            svg_body_aperiodic(&primal, &bbox, ColorMode::Pattern, false, false, AperiodicToggles::default(), false),
            svg_body_aperiodic(&dual, &bbox, ColorMode::Pattern, false, false, AperiodicToggles::default(), false),
            svg_walls(&walls, &bbox, false),
            svg_close(),
        );
        assert_eq!(svg, expected, "overlay output must equal the composed scaffolding");

        // Group layout: primal paints before dual, walls after both.
        let p = svg.find(r#"<g id="primal">"#).unwrap();
        let d = svg.find(r#"<g id="dual">"#).unwrap();
        assert!(p < d, "primal group must come before the dual group");

        // Balanced-tag interior of the first <g id="NAME"> group.
        fn group_slice<'a>(svg: &'a str, marker: &'a str) -> &'a str {
            let start = svg.find(marker).unwrap() + marker.len();
            let mut depth = 1usize;
            let mut pos = start;
            loop {
                let next_open = svg[pos..].find("<g ").map(|i| pos + i);
                let next_close = svg[pos..].find("</g>").map(|i| pos + i);
                match (next_open, next_close) {
                    (Some(o), Some(c)) if c < o => { depth -= 1; pos = c + 4; }
                    (Some(o), _) => { depth += 1; pos = o + 3; }
                    (None, Some(c)) => { depth -= 1; pos = c + 4; }
                    (None, None) => panic!("unbalanced group {marker:?}"),
                }
                if depth == 0 {
                    return &svg[start..pos - 4];
                }
            }
        }

        let walls_at = svg.rfind("<g fill=\"none\" stroke=\"rgb(") .unwrap();
        assert!(d < walls_at, "walls must come after the dual group");

        // Scaffolding prefix is byte-identical to the plain render's.
        let plain = render_svg_with_options(&primal, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let prefix = svg[..p].to_string();
        let plain_prefix = plain[..plain.find("<path ").unwrap()].to_string();
        assert_eq!(prefix, plain_prefix, "overlay scaffolding must be the plain render's scaffolding");

        // Per-group counts: one fill path and one outline path per tile.
        let p_slice = group_slice(&svg, r#"<g id="primal">"#);
        assert_eq!(p_slice.matches(r#"fill="rgb("#).count(), primal.len());
        assert_eq!(p_slice.matches("<path ").count(), 2 * primal.len());
        let d_slice = group_slice(&svg, r#"<g id="dual">"#);
        assert_eq!(d_slice.matches(r#"fill="rgb("#).count(), dual.len());
        assert_eq!(d_slice.matches("<path ").count(), 2 * dual.len());

        // Walls: exactly one line per wall, emitted once.
        assert_eq!(svg.matches("<line ").count(), walls.len());

        // Ends like the plain render.
        assert!(svg.ends_with("</g></svg>"), "overlay must end with the svg close tags");
    }

    #[test]
    fn mirror_on_degenerate_tiles_stay_degenerate() {
        let mut tiles = mixed_level_tiles();
        tiles.push(Tile { family: crate::tiling::FamilyTag::None, reflected: false,
            proto: 2,
            seed: 2,
            level: 0,
            poly: Polygon::from_slice(&[pt(2.0, 0.0), pt(3.0, 0.0)]),
        });
        let bbox = BBox::new(pt(-1.0, -1.0), pt(4.0, 2.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, ..Default::default() });
        assert_reflected(&off, &on, cx);
        // Degenerate tiles emit no path anywhere (fill or outline).
        assert_eq!(path_tags(&on).len(), path_tags(&off).len());
        assert_eq!(path_tags(&on).iter().filter(|(_, f)| *f).count(), 2, "only the two non-degenerate tiles carry a fill");
    }

    // ---- vertex figure orbits (C1) ---------------------------------------

    /// A 21-tile 2-uniform-shaped tiling: a 3×3 grid of unit squares, the
    /// four corner squares split into four triangles each by both
    /// diagonals. The complete vertices (wedges summing to 2π) are exactly
    /// the four split-square centers (figure "3.3.3.3": four 90° triangle
    /// wedges) and the four interior grid junctions (figure
    /// "3.3.4.4.4": the split corner square contributes two 45° triangle
    /// wedges, the three unsplit squares one 90° wedge each); every
    /// patch-boundary vertex has angle sum < 2π and drops out.
    fn two_class_tiles() -> Vec<Tile> {
        let mut v: Vec<Tile> = Vec::new();
        for (i, j) in [
            (0i64, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2),
        ] {
            let (x, y) = (i as f64, j as f64);
            let is_corner = (i == 0 || i == 2) && (j == 0 || j == 2);
            if !is_corner {
                v.push(tile(&[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)]));
                continue;
            }
            let c = pt(x + 0.5, y + 0.5);
            v.push(tile(&[(x, y), (x + 1.0, y), (c.x, c.y)]));
            v.push(tile(&[(x + 1.0, y), (x + 1.0, y + 1.0), (c.x, c.y)]));
            v.push(tile(&[(x + 1.0, y + 1.0), (x, y + 1.0), (c.x, c.y)]));
            v.push(tile(&[(x, y + 1.0), (x, y), (c.x, c.y)]));
        }
        v
    }

    /// The same 3×3 grid but with only the (0,0) corner split: a 12-tile
    /// tiling carrying three vertex classes ("3.3.3.3" the single center,
    /// "3.3.4.4" the (1,1) junction, "4.4.4.4" the other three junctions),
    /// and an asymmetric dot set (good for the mirror-reflection test).
    fn single_split_tiles() -> Vec<Tile> {
        let mut v: Vec<Tile> = Vec::new();
        for (i, j) in [
            (0i64, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2), (2, 0), (2, 1), (2, 2),
        ] {
            let (x, y) = (i as f64, j as f64);
            if i == 0 && j == 0 {
                let c = pt(x + 0.5, y + 0.5);
                v.push(tile(&[(x, y), (x + 1.0, y), (c.x, c.y)]));
                v.push(tile(&[(x + 1.0, y), (x + 1.0, y + 1.0), (c.x, c.y)]));
                v.push(tile(&[(x + 1.0, y + 1.0), (x, y + 1.0), (c.x, c.y)]));
                v.push(tile(&[(x, y + 1.0), (x, y), (c.x, c.y)]));
                continue;
            }
            v.push(tile(&[(x, y), (x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)]));
        }
        v
    }

    /// Every `<circle cx cy .../>` in `svg` (the orbit dots carry the only
    /// `<circle>` elements when no symmetry overlay is present), as a
    /// sorted (x, y) point list.
    fn circle_points(svg: &str) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for (i, _) in svg.match_indices("<circle ") {
            let rest = &svg[i..];
            let end = rest.find("/>").unwrap();
            let tag = &rest[..end];
            let get = |k: &str| -> f64 {
                let needle = format!("{k}=\"");
                let p = tag.find(&needle).unwrap() + needle.len();
                let s = &tag[p..];
                let e = s.find('"').unwrap();
                s[..e].parse().unwrap()
            };
            out.push((get("cx"), get("cy")));
        }
        out.sort_by(|a, b| {
            a.0.partial_cmp(&b.0)
                .unwrap()
                .then_with(|| a.1.partial_cmp(&b.1).unwrap())
        });
        out
    }

    /// The dedup key the orbit derivation uses, restated here for the
    /// census assertions.
    fn vk(p: Vec2) -> (i64, i64) {
        ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
    }

    #[test]
    fn orbits_off_output_is_byte_pinned() {
        // `orbits = None` must be byte-identical to the legacy C5 entry and
        // to the exact legacy golden: the new parameter cannot drift the
        // default export's preamble or body.
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let legacy =
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, ..Default::default() });
        let got =
            render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, ..Default::default() });
        assert_eq!(got, legacy, "None orbits must be the C5 bytes");
        let expected = concat!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4.0000 3.0000">"#,
            r#"<g transform="translate(1.0000 2.0000) scale(1 -1)">"#,
            r#"<rect x="-1.0000" y="-1.0000" width="4.0000" height="3.0000" fill="rgb(40,42,58)"/>"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z" fill="rgb(212,212,212)"/>"#,
            r#"<g fill="none" stroke="rgb(30,30,46)" stroke-width="0.0120" stroke-linejoin="round">"#,
            r#"<path d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z"/>"#,
            r#"<path d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z"/>"#,
            r#"</g></g></svg>"#
        );
        assert_eq!(got, expected, "off-state golden");
        assert!(!got.contains("data-vertex-orbits"), "no orbit markup when off");
    }

    #[test]
    fn orbits_on_structure_and_zorder() {
        // On-state: one orbit group (last in the document), two inner
        // figure groups with the expected dot counts and two distinct
        // accent fills, on == off with the orbit group stripped.
        let tiles = two_class_tiles();
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let orbits = vertex_orbits(&tiles);
        assert_eq!(orbits.len(), 2, "the synthetic tiling has two classes");
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: None, orbits: Some(&orbits), ..Default::default() });

        let marker = r#"<g data-vertex-orbits="true">"#;
        assert_eq!(on.matches(marker).count(), 1, "one orbit group");
        let tail = "</g></svg>";
        assert!(on.ends_with(tail), "{on}");
        let idx = on.find(marker).unwrap();
        assert_eq!(&on[..idx], &off[..off.len() - tail.len()], "on minus orbit group == off");

        // Z-order: the orbit group is the LAST group — after the wall group.
        let spans = outline_group_spans(&on);
        assert_eq!(spans.len(), 2, "outline + wall groups only (orbit excluded): {on}");
        assert!(spans[1].1 <= idx, "orbit group must follow the wall group");

        // Two inner figure groups, the census, and the two accent fills.
        assert_eq!(on.matches(r#"<g data-orbit-figure="#).count(), 2, "two figure groups");
        let (ar, ag, ab) = rgb(ORBIT_A);
        let (br, bg_, bb) = rgb(ORBIT_B);
        assert!(on.contains(&format!("fill=\"rgb({},{},{})\"", ar, ag, ab)), "ORBIT_A present");
        assert!(on.contains(&format!("fill=\"rgb({},{},{})\"", br, bg_, bb)), "ORBIT_B present");
        let a_idx = on.find(&format!(r#"<g data-orbit-figure="{}" fill="rgb({},{},{})">"#, orbits[0].figure, ar, ag, ab)).unwrap();
        let b_idx = on.find(&format!(r#"<g data-orbit-figure="{}" fill="rgb({},{},{})">"#, orbits[1].figure, br, bg_, bb)).unwrap();
        // Inner figure groups contain only self-closing circles, so the
        // first `</g>` after each opener is its own close.
        let a_block_end = on[a_idx..].find("</g>").unwrap() + a_idx;
        let a_block = &on[a_idx..a_block_end];
        let b_block_end = on[b_idx..].find("</g>").unwrap() + b_idx;
        let b_block = &on[b_idx..b_block_end];
        assert_eq!(a_block.matches("<circle").count(), orbits[0].points.len(), "orbit 0 dot count");
        assert_eq!(b_block.matches("<circle").count(), orbits[1].points.len(), "orbit 1 dot count");
    }

    #[test]
    fn vertex_orbits_census_two_classes() {
        // The 21-tile synthetic: exactly two classes with the declared
        // figure keys, the right point counts, the exact point sets, and
        // deterministic (x, y) order.
        let tiles = two_class_tiles();
        assert_eq!(tiles.len(), 21, "five whole squares + four split corners (16 triangles)");
        let orbits = vertex_orbits(&tiles);
        assert_eq!(orbits.len(), 2, "exactly two vertex classes");
        assert_eq!(orbits[0].figure, "3.3.3.3", "lex-first class is the triangle center");
        assert_eq!(orbits[1].figure, "3.3.4.4.4", "the grid junctions");
        assert_eq!(orbits[0].points.len(), 4, "four split-square centers");
        assert_eq!(orbits[1].points.len(), 4, "four interior junctions");

        let centers: std::collections::BTreeSet<(i64, i64)> = orbits[0].points.iter().map(|p| vk(*p)).collect();
        assert_eq!(
            centers,
            std::collections::BTreeSet::from([
                (500000, 500000), (2500000, 500000), (500000, 2500000), (2500000, 2500000),
            ]),
            "the 3.3.3.3 points are exactly the four split-square centers"
        );
        let junctions: std::collections::BTreeSet<(i64, i64)> = orbits[1].points.iter().map(|p| vk(*p)).collect();
        assert_eq!(
            junctions,
            std::collections::BTreeSet::from([
                (1000000, 1000000), (2000000, 1000000), (1000000, 2000000), (2000000, 2000000),
            ]),
            "the 3.3.4.4.4 points are exactly the four interior junctions"
        );

        // Deterministic emission order: strictly increasing (x, y).
        for o in &orbits {
            for pair in o.points.windows(2) {
                let (a, b) = (&pair[0], &pair[1]);
                assert!(a.x < b.x || (a.x == b.x && a.y < b.y), "orbit not (x, y) sorted: {a:?} then {b:?}");
            }
        }

        // Boundary vertices are excluded: total dots = 8, not the ~25 raw
        // grid/center vertex positions.
        assert_eq!(orbits.iter().map(|o| o.points.len()).sum::<usize>(), 8);
    }

    #[test]
    fn vertex_orbits_mirrored_composition() {
        // Mirror composes with the dots: the on-state dot set is the
        // exact reflection of the off-state dot set about the frame
        // center (x → 2·cx − x, y unchanged), a bijection at 4-decimal
        // precision. Uses the asymmetric single-split tiling.
        let tiles = single_split_tiles();
        let orbits = vertex_orbits(&tiles);
        assert_eq!(orbits.len(), 3, "the asymmetric tiling has three classes");
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let cx = bbox.center().x;
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: Some(&orbits), ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, overlay: None, orbits: Some(&orbits), ..Default::default() });

        // The reflection x → 2·cx − x reverses the x-order, so the
        // (x, y)-sorted off list, re-sorted by (−x, y), must equal the
        // (x, y)-sorted on list. Both lists parse the same 4-decimal
        // emissions, so a 5e-4 margin is exact for these values.
        let mut off_pts = circle_points(&off);
        let on_pts = circle_points(&on);
        assert_eq!(off_pts.len(), on_pts.len(), "mirror preserves the dot count");
        assert!(off_pts.len() >= 3, "at least one dot per class");
        off_pts.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap()
                .then_with(|| a.1.partial_cmp(&b.1).unwrap())
        });
        for (a, b) in off_pts.iter().zip(&on_pts) {
            assert!(
                (2.0 * cx - a.0 - b.0).abs() < 5e-4,
                "dot x {} must reflect to {}",
                a.0, b.0
            );
            assert!((a.1 - b.1).abs() < 5e-4, "dot y is unchanged under mirror");
        }
    }

    #[test]
    fn vertex_orbits_empty_noop() {
        // Some(&[]) is the same byte no-op as None: an empty orbit list
        // emits no group at all.
        let tiles = two_class_tiles();
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let none = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let empty = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: Some(&[]), ..Default::default() });
        assert_eq!(none, empty, "Some(&[]) must be byte-identical to None");
        assert!(!none.contains("data-vertex-orbits"), "no orbit group when empty");
    }

    // ---- Landing B: aperiodic toggles ---------------------------------

    /// A tile with the emitted hat/spectre/turtle signature at `x`:
    /// `proto` as asked, `seed` = matching-rule label + 1.
    fn fam_tile(family: crate::tiling::FamilyTag, proto: u8, seed: u32, x: f64) -> Tile {
        Tile {
            family,
            reflected: false,
            proto,
            seed,
            level: 0,
            poly: Polygon::from_slice(&[pt(x, 0.0), pt(x + 1.0, 0.0), pt(x + 1.0, 1.0), pt(x, 1.0)]),
        }
    }

    /// `fill="rgb(...)"` values in document order (pass-1 fills only: the
    /// groups and wall lines carry `fill="none"`, pass-2 paths carry none).
    /// The background rect's fill is skipped: it is scaffold, not a tile.
    fn fills(svg: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut rest = &svg[svg.find("/>").unwrap() + 2..];
        while let Some(i) = rest.find(r#"fill="rgb("#) {
            let r = &rest[i + r#"fill="rgb("#.len()..];
            let end = r.find(')').unwrap();
            out.push(format!("rgb({})", &r[..end]));
            rest = &r[end + 1..];
        }
        out
    }

    /// Every byte except the pass-1 fill values (geometry + groups + tail).
    fn without_fills(svg: &str) -> String {
        let mut out = String::with_capacity(svg.len());
        let mut rest = svg;
        while let Some(i) = rest.find(r#"fill="rgb("#) {
            let r = &rest[i + r#"fill="rgb("#.len()..];
            let end = r.find(')').unwrap();
            out.push_str(&rest[..i]);
            rest = &r[end + 1..];
        }
        out.push_str(rest);
        out
    }

    /// The contents of the large-tile-outline group (empty `String` when the
    /// group is absent).
    fn outline_group(svg: &str) -> String {
        let Some(start) = svg.find(r#"<g data-large-tile-outline="true""#) else {
            return String::new();
        };
        let tail = &svg[start..];
        let end = tail.find("</g>").unwrap() + "</g>".len();
        tail[..end].to_string()
    }

    /// The large-tile-outline group removed: every other byte kept.
    fn without_outline_group(svg: &str) -> String {
        let Some(start) = svg.find(r#"<g data-large-tile-outline="true""#) else {
            return svg.to_string();
        };
        let tail = &svg[start..];
        let end = tail.find("</g>").unwrap() + "</g>".len();
        let mut out = String::with_capacity(svg.len());
        out.push_str(&svg[..start]);
        out.push_str(&tail[end..]);
        out
    }

    #[test]
    fn aperiodic_toggles_off_is_byte_identical() {
        // The off-state contract for BOTH new entries and BOTH flags: the
        // default struct is byte-for-byte the pre-Landing-B render. Includes
        // the mirror path and a supertile view with the M205 split on.
        let flat = square_grid(2);
        let flat_box = BBox::new(pt(-0.5, -0.5), pt(2.5, 2.5));
        let mixed = mixed_level_tiles();
        let mixed_box = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        for (tiles, bbox) in [(&flat, &flat_box), (&mixed, &mixed_box)] {
            for mirror in [false, true] {
                for hl in [false, true] {
                    let base =
                        render_svg_with_options(tiles, bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: hl, mirror: mirror, overlay: None, orbits: None, ..Default::default() });
                    let off = render_svg_with_options(tiles, bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: hl, mirror: mirror, overlay: None, orbits: None, toggles: AperiodicToggles::default(), ..Default::default() });
                    assert_eq!(base, off, "default toggles must be byte-identical (mirror {mirror}, m205 {hl})");
                }
            }
        }
        // The dual entry too.
        let dual = square_grid(1);
        let off = render_svg_with_options(&flat, &flat_box, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, dual: Some(&dual), ..Default::default() });
        let on = render_svg_with_options(&flat, &flat_box, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, toggles: AperiodicToggles::default(), dual: Some(&dual), ..Default::default() });
        assert_eq!(off, on, "default toggles must not move the dual entry");
    }

    #[test]
    fn aperiodic_toggles_on_are_inert_without_the_facts() {
        // Both flags ON for an untagged, unreflected view is still byte
        // identity: no family matches the outline pass, no tile is reflected.
        let tiles = square_grid(2);
        let bbox = BBox::new(pt(-0.5, -0.5), pt(2.5, 2.5));
        let base = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles { highlight_reflected: true, large_tile_outline: true }, ..Default::default() });
        assert_eq!(base, on);
        // The dual entry: centroid cells are untagged/unreflected too.
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, dual: Some(&tiles), ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, toggles: AperiodicToggles { highlight_reflected: true, large_tile_outline: true }, dual: Some(&tiles), ..Default::default() });
        assert_eq!(off, on, "the toggles must be inert on an untagged dual");
    }

    #[test]
    fn highlight_reflected_lightens_only_reflected_fills() {
        use crate::paint::{reflected_accent, rgb, tile_rgb};
        let mode = ColorMode::Pattern;
        let mut a = fam_tile(crate::tiling::FamilyTag::Hat, 0, 1, 0.0);
        a.reflected = true; // the H1 cluster hat
        let b = fam_tile(crate::tiling::FamilyTag::Hat, 0, 2, 1.0);
        let tiles = vec![a.clone(), b.clone()];
        let bbox = BBox::new(pt(-0.5, -0.5), pt(2.5, 1.5));
        let off = render_svg_with_options(&tiles, &bbox, mode, RenderOptions::default());
        let on = render_svg_with_options(&tiles, &bbox, mode, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles { highlight_reflected: true, large_tile_outline: false }, ..Default::default() });
        let want_base = rgb(tile_rgb(mode, &b));
        let want_acc = rgb(reflected_accent(tile_rgb(mode, &a)));
        assert_eq!(
            fills(&on),
            vec![
                format!("rgb({},{},{})", want_acc.0, want_acc.1, want_acc.2),
                format!("rgb({},{},{})", want_base.0, want_base.1, want_base.2),
            ],
            "the reflected tile reads the accent, its neighbour its base color"
        );
        // Nothing else moves: same geometry, same outline groups, same tail.
        assert_eq!(without_fills(&off), without_fills(&on));
        assert_ne!(fills(&off), fills(&on), "the highlight must be visible");
    }

    #[test]
    fn highlight_reflected_follows_the_mirror_involution() {
        use crate::paint::{reflected_accent, rgb, tile_rgb};
        let mode = ColorMode::Pattern;
        let mut a = fam_tile(crate::tiling::FamilyTag::Hat, 0, 1, 0.0);
        a.reflected = true;
        let b = fam_tile(crate::tiling::FamilyTag::Hat, 0, 2, 1.0);
        let tiles = vec![a.clone(), b.clone()];
        let bbox = BBox::new(pt(0.0, 0.0), pt(2.0, 1.0));
        let c = |t: &Tile| {
            let (r, g, b) = rgb(tile_rgb(mode, t));
            format!("rgb({r},{g},{b})")
        };
        let acc = |t: &Tile| {
            let (r, g, b) = rgb(reflected_accent(tile_rgb(mode, t)));
            format!("rgb({r},{g},{b})")
        };
        let hl = AperiodicToggles { highlight_reflected: true, large_tile_outline: false };
        let plain = render_svg_with_options(&tiles, &bbox, mode, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: hl, ..Default::default() });
        let mirrored = render_svg_with_options(&tiles, &bbox, mode, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, overlay: None, orbits: None, toggles: hl, ..Default::default() });
        // Tile order is preserved by the mirror; only WHICH tile is
        // reflected flips. So the plain export accents a (canonical b),
        // the mirrored one accents b (now a canonical copy of a).
        assert_eq!(fills(&plain), vec![acc(&a), c(&b)], "plain: the reflected hat is accented");
        assert_eq!(fills(&mirrored), vec![c(&a), acc(&b)], "mirrored: exactly the other tile is accented");
        // The complement is exact: the highlighted SET flips, and every
        // accent is the lightened form of that same tile's own color.
        assert_ne!(fills(&plain)[0], fills(&mirrored)[0]);
    }

    #[test]
    fn large_tile_outline_group_is_family_keyed() {
        // Hat/Spectre: every tile (monohedral cards). Turtle: the turtle
        // cells only — the companion hat (`proto == 1`) is excluded.
        // Untagged and Isohedral (no large-tile notion): no group at all.
        use crate::tiling::FamilyTag;
        let bbox = BBox::new(pt(-0.5, -0.5), pt(2.5, 1.5));
        for (family, want) in [
            (FamilyTag::Hat, 3),
            (FamilyTag::Spectre, 3),
            (FamilyTag::Turtle, 2),
            (FamilyTag::None, 0),
            (FamilyTag::Isohedral, 0),
            (FamilyTag::Penrose, 0),
            (FamilyTag::Uniform, 0),
            (FamilyTag::TwoUniform, 0),
            (FamilyTag::Andritz, 0),
        ] {
            let tiles = vec![
                fam_tile(family, 0, 1, 0.0),
                fam_tile(family, 0, 5, 1.0),
                fam_tile(family, 1, 3, 2.0),
            ];
            let on = render_svg_with_options(&tiles, &bbox, ColorMode::Metatile, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles { highlight_reflected: false, large_tile_outline: true }, ..Default::default() });
            let off = render_svg_with_options(&tiles, &bbox, ColorMode::Metatile, RenderOptions::default());
            let group = outline_group(&on);
            if want == 0 {
                assert!(group.is_empty(), "{family:?}: must emit no outline group");
                assert_eq!(on, off, "{family:?}: flag must be a byte no-op");
            } else {
                assert_eq!(
                    group.matches("<path ").count(),
                    want,
                    "{family:?}: marked tiles"
                );
                // Only the appended group differs: fills and the grout
                // group(s) are the off-state bytes.
                let pre = off.strip_suffix("</g></svg>").unwrap();
                assert!(on.starts_with(pre), "{family:?}: the body must be untouched");
            }
        }
    }

    #[test]
    fn large_tile_outline_group_bytes_are_pinned() {
        // Exact opening tag: gold-orange accent at 2× the base stroke.
        // bbox min side 1.0 → base stroke 0.004 → accent stroke 0.008.
        let tiles = vec![fam_tile(crate::tiling::FamilyTag::Hat, 0, 1, 0.0)];
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 1.0));
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles { highlight_reflected: false, large_tile_outline: true }, ..Default::default() });
        assert!(
            on.contains(
                r#"<g data-large-tile-outline="true" fill="none" stroke="rgb(255,122,26)" stroke-width="0.0080" stroke-linejoin="round">"#
            ),
            "{on}"
        );
        assert!(on.ends_with("</g></g></svg>"), "{on}");
    }

    #[test]
    fn large_tile_outline_appends_after_the_m205_split_and_before_the_overlays() {
        // M205 interaction: with `highlight_supertiles` on, the level-split
        // groups keep their exact bytes and order; the accent group is
        // APPENDED after them (never a re-split of pass 2).
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0));
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles { highlight_reflected: false, large_tile_outline: true }, ..Default::default() });
        // Family None here → no marked tile, so a byte no-op even with the
        // M205 split on (the strongest form of the interaction pin).
        assert_eq!(off, on, "an untagged mixed-level view must not change at all");

        // With a family present: the on-state is exactly the off-state with
        // one group inserted — nothing else moves. Without walls the
        // insertion point is the very end of the body (after the M205 split);
        // with walls it is between the grout groups and the wall pass.
        let hat: Vec<Tile> = tiles
            .iter()
            .map(|t| Tile { family: crate::tiling::FamilyTag::Hat, ..t.clone() })
            .collect();
        let on_t = AperiodicToggles { highlight_reflected: false, large_tile_outline: true };
        let off_nowalls =
            render_svg_with_options(&hat, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let on_nowalls = render_svg_with_options(&hat, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: true, mirror: false, overlay: None, orbits: None, toggles: on_t, ..Default::default() });
        assert_eq!(without_outline_group(&on_nowalls), off_nowalls);
        let pre = off_nowalls.strip_suffix("</g></svg>").unwrap();
        assert!(on_nowalls.starts_with(pre), "the M205 level-split bytes are untouched");
        let tail = &on_nowalls[pre.len()..];
        assert!(tail.starts_with(r#"<g data-large-tile-outline="true"#), "{tail}");
        assert_eq!(tail.matches("<path ").count(), hat.len(), "every hat is outlined");
        assert!(tail.ends_with("</g></g></svg>"), "{tail}");

        // With walls: the accent group is inside the body, i.e. painted
        // BEFORE the wall ribbons; the wall bytes themselves are unchanged.
        let ws = walls(&hat, 45.0);
        let off = render_svg_with_options(&hat, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: None, orbits: None, ..Default::default() });
        let on =
            render_svg_with_options(&hat, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: None, orbits: None, toggles: on_t, ..Default::default() });
        assert_eq!(without_outline_group(&on), off);
        let idx_outline = on.find(r#"<g data-large-tile-outline="true""#).unwrap();
        let idx_walls = on.find(r#"stroke-linecap="round""#).unwrap();
        assert!(idx_outline < idx_walls, "the wall pass paints over the accent");

        // With the symmetry overlay: still before the overlay group (the
        // certified annotations stay on top).
        let ov = synth_overlay();
        let on_ov = render_svg_with_options(&hat, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: None, toggles: on_t, ..Default::default() });
        let idx_overlay = on_ov.find(r#"<g data-symmetry-overlay="true""#).unwrap();
        let idx_outline_ov = on_ov.find(r#"<g data-large-tile-outline="true""#).unwrap();
        assert!(idx_outline_ov < idx_overlay, "the annotation overlays stay on top");
    }

    // ---- tile identity marks (C4) ---------------------------------------

    /// Three hand-built marks: one glyph (aspect 0) and two pair arrows
    /// (aspect 1, edges 0 and 3, one reversal each way), with known
    /// coordinates, plus one degenerate mark the renderer must drop.
    fn sample_marks() -> Vec<TileMark> {
        vec![
            TileMark {
                aspect: 0,
                kind: TileMarkKind::Glyph,
                edge: u8::MAX,
                paired: u8::MAX,
                reversed: false,
                color: 0x7C3AED,
                pts: vec![pt(1.0, 1.0), pt(1.5, 1.0), pt(1.0, 1.0), pt(1.0, 1.5)],
            },
            TileMark {
                aspect: 1,
                kind: TileMarkKind::Pair,
                edge: 0,
                paired: 2,
                reversed: false,
                color: 0x111827,
                pts: vec![pt(2.0, 0.5), pt(2.25, 0.75), pt(2.1, 0.9)],
            },
            TileMark {
                aspect: 1,
                kind: TileMarkKind::Pair,
                edge: 3,
                paired: 1,
                reversed: true,
                color: 0x9D174D,
                pts: vec![pt(0.5, 2.0), pt(0.5, 2.5), pt(0.3, 2.4)],
            },
            TileMark {
                aspect: 2,
                kind: TileMarkKind::Pair,
                edge: 4,
                paired: 4,
                reversed: false,
                color: 0x155E75,
                pts: vec![pt(2.5, 2.5)], // degenerate: dropped, never a partial path
            },
        ]
    }

    /// The off-state contract, composed with every other layer: with
    /// `marks = None` (and with `Some(&[])`) the render is byte-identical
    /// to the same [`RenderOptions`] with every other layer present —
    /// walls, overlay, orbits and non-default toggles — and carries no
    /// `data-tile-marks` markup.
    #[test]
    fn marks_off_output_is_byte_identical_through_every_layer() {
        let tiles = two_class_tiles();
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let ov = synth_overlay();
        let orbits = vertex_orbits(&tiles);
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let toggles = AperiodicToggles {
            highlight_reflected: true,
            large_tile_outline: true,
        };
        let legacy = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, ..Default::default() });
        let none = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: None, ..Default::default() });
        let empty = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&[]), ..Default::default() });
        assert_eq!(none, legacy, "None marks must be the Landing B bytes");
        assert_eq!(empty, none, "Some(&[]) must be byte-identical to None");
        assert!(
            !none.contains("data-tile-marks"),
            "no mark markup when off"
        );
        // Mirror composes too: both entries mirror identically with no marks.
        let legacy_m = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: true, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, ..Default::default() });
        let none_m = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: true, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: None, ..Default::default() });
        assert_eq!(none_m, legacy_m, "mirrored off-state must be byte-identical too");
    }

    /// On-state structure: exactly one group, placed after the wall group
    /// and before the symmetry overlay and the vertex-orbit dots; with the
    /// group stripped the document is byte-identical to the off render.
    #[test]
    fn marks_on_group_structure_and_zorder() {
        let tiles = two_class_tiles();
        let ws = walls(&tiles, 45.0);
        let ov = synth_overlay();
        let orbits = vertex_orbits(&tiles);
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let marks = sample_marks();
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: AperiodicToggles::default(), marks: None, ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: AperiodicToggles::default(), marks: Some(&marks), ..Default::default() });

        let opener = r#"<g data-tile-marks="true""#;
        assert_eq!(on.matches(opener).count(), 1, "exactly one marks group");
        let idx = on.find(opener).unwrap();
        // The group holds only self-closing paths, so the first `</g>`
        // after the opener is its own close.
        let close = on[idx..].find("</g>").unwrap() + idx + "</g>".len();
        assert_eq!(
            on[..idx].to_string() + &on[close..],
            off,
            "on minus the marks group must be the off bytes"
        );

        // Z-order: walls (3 × min side thicker than the base stroke: its
        // width here is 0.0360) < marks < overlay < vertex orbits.
        let idx_walls = on.find(r#"stroke-width="0.0360""#).expect("wall group");
        let idx_overlay = on.find(r#"<g data-symmetry-overlay="true""#).unwrap();
        let idx_orbits = on.find(r#"<g data-vertex-orbits="true">"#).unwrap();
        assert!(idx_walls < idx, "marks paint over the walls");
        assert!(idx < idx_overlay, "the symmetry overlay stays on top of the marks");
        assert!(idx_overlay < idx_orbits, "the documented group order holds");
    }

    /// Mark-level attributes, colors, stroke weight, path data, and mirror:
    /// one `<path>` per non-degenerate mark with `data-mark` / `data-aspect`
    /// (plus `data-edge` / `data-pair` / `data-reversed` on pairs), the
    /// builder's color verbatim, stroke `0.75 × 0.004 × min(w, h)`, exact
    /// `M..L..` data — and with `mirror`, every x reflected about the frame
    /// center.
    #[test]
    fn marks_group_census_attributes_and_mirror() {
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0)); // min side 3
        let marks = sample_marks();
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: Some(&marks), ..Default::default() });
        // The degenerate mark is dropped: three paths, not four.
        assert_eq!(svg.matches(r#"<path data-mark="#).count(), 3, "degenerate mark dropped");
        assert_eq!(svg.matches(r#"data-mark="glyph""#).count(), 1, "one glyph");
        assert_eq!(svg.matches(r#"data-mark="pair""#).count(), 2, "two pair arrows");
        // A glyph carries no edge slot; pairs carry the full quad.
        let g_idx = svg.find(r#"data-mark="glyph""#).unwrap();
        let g_end = svg[g_idx..].find("/>").unwrap() + g_idx;
        let g_path = &svg[g_idx..g_end];
        assert!(!g_path.contains("data-edge"), "glyph carries no edge attribute");
        assert!(g_path.contains(r#"data-aspect="0""#), "glyph names its aspect");
        let p_idx = svg.find(r#"data-mark="pair""#).unwrap();
        let p_end = svg[p_idx..].find("/>").unwrap() + p_idx;
        let p_path = &svg[p_idx..p_end];
        assert!(p_path.contains(r#"data-aspect="1""#), "pair names its aspect");
        assert!(p_path.contains(r#"data-edge="0""#), "pair names its edge");
        assert!(p_path.contains(r#"data-pair="2""#), "pair names the matched edge");
        assert!(p_path.contains(r#"data-reversed="false""#), "reversal attribute present");
        assert!(svg.contains(r#"data-reversed="true""#), "reversal flips");

        // Stroke weight: 0.75 × 0.004 × 3 = 0.0090 on every mark.
        assert_eq!(svg.matches(r#"stroke-width="0.0090""#).count(), 3, "mark stroke weight");

        // Colors verbatim.
        let (r1, g1, b1) = rgb(0x7C3AED);
        let (r2, g2, b2) = rgb(0x111827);
        let (r3, g3, b3) = rgb(0x9D174D);
        assert!(svg.contains(&format!(r#"stroke="rgb({r1},{g1},{b1})""#)), "glyph color");
        assert!(svg.contains(&format!(r#"stroke="rgb({r2},{g2},{b2})""#)), "pair 0 color");
        assert!(svg.contains(&format!(r#"stroke="rgb({r3},{g3},{b3})""#)), "pair 3 color");

        // Exact path data of the glyph (center → tip → center → tip).
        assert!(
            svg.contains(r#"d="M1.0000 1.0000L1.5000 1.0000L1.0000 1.0000L1.0000 1.5000""#),
            "glyph path data: {svg}"
        );

        // Mirror: the glyph reflects about cx = 1.0 (x → 2 − x), y untouched.
        let mir = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: Some(&marks), ..Default::default() });
        assert!(
            mir.contains(r#"d="M1.0000 1.0000L0.5000 1.0000L1.0000 1.0000L1.0000 1.5000""#),
            "mirrored glyph path data: {mir}"
        );
        assert_eq!(
            mir.matches(r#"<path data-mark="#).count(),
            3,
            "mirroring drops nothing extra"
        );
    }

    /// Sample D4 insets: two parents, three specs — the last degenerate
    /// (two points) to pin the drop rule.
    fn sample_insets() -> Vec<InsetSpec> {
        let poly = |pts: &[(f64, f64)]| {
            Polygon::from_slice(&pts.iter().map(|&(x, y)| pt(x, y)).collect::<Vec<_>>())
        };
        vec![
            InsetSpec {
                parent: 0,
                proto: 0,
                poly: poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
            },
            InsetSpec {
                parent: 0,
                proto: 1,
                poly: poly(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]),
            },
            InsetSpec {
                parent: 1,
                proto: 0,
                poly: poly(&[(2.0, 1.0), (2.5, 1.0)]), // degenerate: dropped
            },
        ]
    }

    /// The off-state contract, composed with every other layer: with
    /// `insets = None` (and with `Some(&[])`) the render is
    /// byte-identical to the same [`RenderOptions`] with every other layer
    /// present — walls, overlay, orbits, marks and non-default toggles —
    /// and carries no `data-prototile-insets` markup.
    #[test]
    fn insets_off_output_is_byte_identical_through_every_layer() {
        let tiles = two_class_tiles();
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let ov = synth_overlay();
        let orbits = vertex_orbits(&tiles);
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let toggles = AperiodicToggles {
            highlight_reflected: true,
            large_tile_outline: true,
        };
        let marks = sample_marks();
        let legacy = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&marks), ..Default::default() });
        let none = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&marks), insets: None, ..Default::default() });
        let empty = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&marks), insets: Some(&[]), ..Default::default() });
        assert_eq!(none, legacy, "None insets must be the C4 bytes");
        assert_eq!(empty, none, "Some(&[]) must be byte-identical to None");
        assert!(
            !none.contains("data-prototile-insets"),
            "no inset markup when off"
        );
        // Mirror composes too: both entries mirror identically with no
        // insets.
        let legacy_m = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: true, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&marks), ..Default::default() });
        let none_m = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: true, mirror: true, overlay: Some(&ov), orbits: Some(&orbits), toggles: toggles, marks: Some(&marks), insets: None, ..Default::default() });
        assert_eq!(none_m, legacy_m, "mirrored off-state must be byte-identical too");
    }

    /// On-state structure: exactly one group, placed after the tile-marks
    /// group (and the walls) and before the symmetry overlay and the
    /// vertex-orbit dots; with the group stripped the document is
    /// byte-identical to the off render.
    #[test]
    fn insets_on_group_structure_and_zorder() {
        let tiles = two_class_tiles();
        let ws = walls(&tiles, 45.0);
        let ov = synth_overlay();
        let orbits = vertex_orbits(&tiles);
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let marks = sample_marks();
        let insets = sample_insets();
        let off = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: AperiodicToggles::default(), marks: Some(&marks), ..Default::default() });
        let on = render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &ws, highlight_supertiles: false, mirror: false, overlay: Some(&ov), orbits: Some(&orbits), toggles: AperiodicToggles::default(), marks: Some(&marks), insets: Some(&insets), ..Default::default() });

        let opener = r#"<g data-prototile-insets="true""#;
        assert_eq!(on.matches(opener).count(), 1, "exactly one insets group");
        let idx = on.find(opener).unwrap();
        // The group holds only self-closing paths, so the first `</g>`
        // after the opener is its own close.
        let close = on[idx..].find("</g>").unwrap() + idx + "</g>".len();
        assert_eq!(
            on[..idx].to_string() + &on[close..],
            off,
            "on minus the insets group must be the off bytes"
        );

        // Z-order: walls (3 × min side thicker than the base stroke: its
        // width here is 0.0360) < marks < insets < overlay < vertex orbits.
        let idx_walls = on.find(r#"stroke-width="0.0360""#).expect("wall group");
        let idx_marks = on.find(r#"<g data-tile-marks="true""#).unwrap();
        let idx_overlay = on.find(r#"<g data-symmetry-overlay="true""#).unwrap();
        let idx_orbits = on.find(r#"<g data-vertex-orbits="true">"#).unwrap();
        assert!(idx_walls < idx_marks, "marks paint over the walls");
        assert!(idx_marks < idx, "insets paint over the marks");
        assert!(idx < idx_overlay, "the symmetry overlay stays on top of the insets");
        assert!(idx_overlay < idx_orbits, "the documented group order holds");
    }

    /// Inset-level attributes, color, stroke weight, path data, and
    /// mirror: one `<path>` per non-degenerate inset with `data-parent`
    /// and `data-proto`, the violet accent, stroke
    /// `0.6 × 0.004 × min(w, h)`, exact `M..L..Z` data — and with
    /// `mirror`, every x reflected about the frame center.
    #[test]
    fn insets_group_census_attributes_and_mirror() {
        let tiles = mixed_level_tiles();
        let bbox = BBox::new(pt(-1.0, -1.0), pt(3.0, 2.0)); // min side 3
        let insets = sample_insets();
        let (r, g, b) = rgb(PROTOTILE_INSET_ACCENT);
        let svg = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: Some(&insets), ..Default::default() });
        // The degenerate inset is dropped: two paths, not three.
        assert_eq!(
            svg.matches(r#"<path data-parent="#).count(),
            2,
            "degenerate inset dropped"
        );
        assert_eq!(svg.matches(r#"data-parent="0""#).count(), 2, "parent 0 has two children");
        assert_eq!(
            svg.matches(r#"data-proto="0""#).count(),
            1,
            "parent 1's only child (proto 0) is degenerate"
        );
        assert_eq!(svg.matches(r#"data-proto="1""#).count(), 1, "one proto-1 child");

        // Stroke weight: 0.6 × 0.004 × 3 = 0.0072 on every inset.
        assert_eq!(
            svg.matches(r#"stroke-width="0.0072""#).count(),
            2,
            "inset stroke weight"
        );
        assert!(
            svg.contains(&format!(r#"stroke="rgb({r},{g},{b})""#)),
            "violet accent"
        );

        // Exact path data (the two surviving rings, closed with Z).
        assert!(
            svg.contains(r#"d="M0.0000 0.0000L1.0000 0.0000L1.0000 1.0000L0.0000 1.0000Z""#),
            "inset 0 path data: {svg}"
        );
        assert!(
            svg.contains(r#"d="M1.0000 0.0000L2.0000 0.0000L2.0000 1.0000L1.0000 1.0000Z""#),
            "inset 1 path data: {svg}"
        );

        // Mirror about cx = 1.0 (x → 2 − x): the two unit squares swap
        // images.
        let mir = render_svg_with_options(&tiles, &bbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: true, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: Some(&insets), ..Default::default() });
        assert!(
            mir.contains(r#"d="M2.0000 0.0000L1.0000 0.0000L1.0000 1.0000L2.0000 1.0000Z""#),
            "mirrored inset 0: {mir}"
        );
        assert!(
            mir.contains(r#"d="M1.0000 0.0000L0.0000 0.0000L0.0000 1.0000L1.0000 1.0000Z""#),
            "mirrored inset 1: {mir}"
        );
        assert_eq!(
            mir.matches(r#"<path data-parent="#).count(),
            2,
            "mirroring drops nothing extra"
        );
    }

    // ── --palette taxonomy selector (strapwork-bands role→color modes) ──

    /// One triangular ring translated apart so the three faces are distinct.
    fn tri(x: f64) -> Vec<Vec2> {
        vec![pt(x, 0.0), pt(x + 4.0, 0.0), pt(x, 4.0)]
    }

    /// A synthetic fill plan with one face per class — 0 (star), 1 (petal)
    /// and a defensive 2. In-scope the engine never emits class 2 (both
    /// face classes are non-empty in every band capture, so the else arm
    /// never fires there — the M245 finding exp-palette re-measured); this
    /// plan drives that arm directly at the selector level instead.
    fn role_plan() -> DecorationPlan {
        DecorationPlan {
            faces: vec![(tri(0.0), 0), (tri(5.0), 1), (tri(10.0), 2)],
            ..DecorationPlan::default()
        }
    }

    /// The per-class face fills (class, rgb triple) in document order.
    fn face_paints(svg: &str) -> Vec<(u8, String)> {
        let mut out = Vec::new();
        for chunk in svg.split(r#"data-deco="face"#).skip(1) {
            let cls: u8 = chunk
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse()
                .unwrap();
            let fill = chunk
                .split(r#"fill="rgb("#)
                .nth(1)
                .expect("face path carries a fill")
                .split(')')
                .next()
                .unwrap()
                .to_string();
            out.push((cls, fill));
        }
        out
    }

    /// Count distinct `fill="rgb(...)"` values in a render (the
    /// exp-palette distinct-fill census, unit level).
    fn distinct_fills(svg: &str) -> usize {
        const NEEDLE: &str = r#"fill="rgb("#;
        let mut fills: Vec<&str> = Vec::new();
        let mut rest = svg;
        while let Some(i) = rest.find(NEEDLE) {
            let after = &rest[i + NEEDLE.len()..];
            let end = after.find(')').expect("rgb close");
            fills.push(&after[..end]);
            rest = &after[end..];
        }
        fills.sort_unstable();
        fills.dedup();
        fills.len()
    }

    const SEL_LAPIS: &str = "42,82,132";
    const SEL_OCHRE: &str = "198,138,61";
    const SEL_CHARCOAL: &str = "40,42,58";
    const SEL_BONE: &str = "226,213,186";

    #[test]
    fn palette_selector_arms_parse_name_and_map() {
        // classic | invert | mono-ochre: every landed mode parses, name()
        // round-trips the parse surface, and maps to its scheme arm.
        for mode in PALETTE_MODES {
            let p =
                Palette::parse(mode).unwrap_or_else(|| panic!("--palette {mode} must parse"));
            assert_eq!(p.name(), *mode, "name() round-trips the parse surface");
        }
        assert_eq!(Palette::Classic.face_paint(), FacePaint::ThreeTone);
        assert_eq!(Palette::Invert.face_paint(), FacePaint::ThreeToneInvert);
        assert_eq!(
            Palette::MonoOchre.face_paint(),
            FacePaint::ThreeToneMonoOchre
        );
        assert_eq!(Palette::default(), Palette::Classic, "flag absent == classic");
        // The unknown arm: every other name is refused — including the
        // banked (night) and rejected (mono-lapis, bone-bg) taxonomy rows
        // and a case-mismatch, none of which is a landed mode.
        for bad in ["bogus", "night", "mono-lapis", "bone-bg", "Classic", ""] {
            assert!(Palette::parse(bad).is_none(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn palette_role_tables_paint_per_mode() {
        // The landed role tables exactly (star / petal / background):
        //   classic     lapis   ochre   charcoal   (shipped M245 rule)
        //   invert      ochre   lapis   charcoal   (arm-pair swap)
        //   mono-ochre  ochre   ochre   charcoal   (flat strap, 3 → 2)
        // The background role stays charcoal in every mode (no bg-role
        // mode was landed), and the TwoTone arms are untouched by the
        // taxonomy — bone is their class-1 voice, never a mode color.
        let bbox = BBox::new(pt(-1.0, -1.0), pt(15.0, 5.0));
        let plan = role_plan();
        let renders = |paint| render_svg_decorated(&bbox, &plan, paint);
        assert_eq!(
            face_paints(&renders(FacePaint::ThreeTone)),
            vec![
                (0, SEL_LAPIS.to_string()),
                (1, SEL_OCHRE.to_string()),
                (2, SEL_CHARCOAL.to_string()),
            ],
            "classic = the shipped M245 rule"
        );
        assert_eq!(
            face_paints(&renders(FacePaint::ThreeToneInvert)),
            vec![
                (0, SEL_OCHRE.to_string()),
                (1, SEL_LAPIS.to_string()),
                (2, SEL_CHARCOAL.to_string()),
            ],
            "invert = the star/petal arm-pair swap"
        );
        assert_eq!(
            face_paints(&renders(FacePaint::ThreeToneMonoOchre)),
            vec![
                (0, SEL_OCHRE.to_string()),
                (1, SEL_OCHRE.to_string()),
                (2, SEL_CHARCOAL.to_string()),
            ],
            "mono-ochre = both face roles ochre"
        );
        assert_eq!(
            face_paints(&renders(FacePaint::TwoTone)),
            vec![
                (0, SEL_LAPIS.to_string()),
                (1, SEL_BONE.to_string()),
                (2, SEL_BONE.to_string()),
            ],
            "the TwoTone scheme is untouched by the taxonomy"
        );
        // The 3 → 2 distinct-fill collapse of the flat-strap reading
        // (paper charcoal + one face tone; classic has paper + two tones).
        assert_eq!(distinct_fills(&renders(FacePaint::ThreeTone)), 3);
        assert_eq!(distinct_fills(&renders(FacePaint::ThreeToneMonoOchre)), 2);
    }

    /// The shared colour law itself (the GUI canvas twin consumes the
    /// fn, not the SVG bytes): every arm pinned, including the
    /// defensive background parameter the two renderers pass
    /// differently (the SVG passes its paper tone, the canvas its
    /// charcoal).
    #[test]
    fn face_paint_rgb_law_arms() {
        let paper = (10u8, 20, 30);
        let charcoal = rgb(DECOR_FACE_BG);
        let lapis = rgb(DECOR_FACE_A);
        let bone = rgb(DECOR_FACE_B);
        let ochre = rgb(DECOR_BAND);
        assert_eq!(face_paint_rgb(FacePaint::TwoTone, 0, paper), lapis);
        assert_eq!(face_paint_rgb(FacePaint::TwoTone, 1, paper), bone);
        assert_eq!(
            face_paint_rgb(FacePaint::TwoTone, 2, paper),
            bone,
            "TwoTone has no defensive background arm"
        );
        assert_eq!(face_paint_rgb(FacePaint::ThreeTone, 0, paper), lapis);
        assert_eq!(face_paint_rgb(FacePaint::ThreeTone, 1, paper), ochre);
        assert_eq!(face_paint_rgb(FacePaint::ThreeTone, 2, paper), paper);
        assert_eq!(face_paint_rgb(FacePaint::ThreeToneInvert, 0, charcoal), ochre);
        assert_eq!(face_paint_rgb(FacePaint::ThreeToneInvert, 1, charcoal), lapis);
        assert_eq!(
            face_paint_rgb(FacePaint::ThreeToneInvert, 2, charcoal),
            charcoal
        );
        assert_eq!(face_paint_rgb(FacePaint::ThreeToneMonoOchre, 0, paper), ochre);
        assert_eq!(face_paint_rgb(FacePaint::ThreeToneMonoOchre, 1, paper), ochre);
        assert_eq!(face_paint_rgb(FacePaint::ThreeToneMonoOchre, 2, paper), paper);
        // Palette → FacePaint → law: the GUI's palette parameterization
        // rides the same mapping the export's --palette uses.
        assert_eq!(face_paint_rgb(Palette::Classic.face_paint(), 0, paper), lapis);
        assert_eq!(face_paint_rgb(Palette::Invert.face_paint(), 0, paper), ochre);
        assert_eq!(face_paint_rgb(Palette::MonoOchre.face_paint(), 1, paper), ochre);
    }

    /// The BANDS colour law (D3 — the GUI canvas twin consumes the fn,
    /// not the SVG bytes): every arm of `band_paint_rgb` pinned. The
    /// class is the direction arm (round-7 defect 5): maps whose straps
    /// run in several direction families weave the arms; a
    /// single-direction map is one class — the classic first arm, the
    /// uniform ochre W85 strap; invert swaps the two class arms (the one
    /// live arm then reads lapis); mono-ochre collapses every class to
    /// ochre; the defensive higher-class arm is bone — a named decorative
    /// tone, never paper (the bands law has no paper arm: the background
    /// parameter is signature parity only).
    #[test]
    fn band_paint_rgb_law_arms() {
        let paper = (10u8, 20, 30); // ignored: the bands law has no paper arm
        let lapis = rgb(DECOR_FACE_A);
        let bone = rgb(DECOR_FACE_B);
        let ochre = rgb(DECOR_BAND);
        // Classic arms (TwoTone and ThreeTone share the classic band arms).
        assert_eq!(band_paint_rgb(FacePaint::TwoTone, 0, paper), ochre);
        assert_eq!(band_paint_rgb(FacePaint::ThreeTone, 0, paper), ochre);
        assert_eq!(band_paint_rgb(FacePaint::ThreeTone, 1, paper), lapis);
        assert_eq!(band_paint_rgb(FacePaint::ThreeTone, 2, paper), bone);
        // invert swaps the two class arms; the defensive arm stays bone.
        assert_eq!(band_paint_rgb(FacePaint::ThreeToneInvert, 0, paper), lapis);
        assert_eq!(band_paint_rgb(FacePaint::ThreeToneInvert, 1, paper), ochre);
        assert_eq!(band_paint_rgb(FacePaint::ThreeToneInvert, 2, paper), bone);
        // mono-ochre collapses every class to ochre.
        for cls in 0..=3u8 {
            assert_eq!(band_paint_rgb(FacePaint::ThreeToneMonoOchre, cls, paper), ochre);
        }
        // Palette → FacePaint → law: the --palette parameterization rides
        // the same mapping the export uses.
        assert_eq!(band_paint_rgb(Palette::Classic.face_paint(), 0, paper), ochre);
        assert_eq!(band_paint_rgb(Palette::Invert.face_paint(), 0, paper), lapis);
        assert_eq!(band_paint_rgb(Palette::MonoOchre.face_paint(), 1, paper), ochre);
    }

    /// `gray_tone` — the Rec.709 luma desaturation (the
    /// `PATTERN_GRAY_PALETTE` certificate's formula): the named strap
    /// tones read by their luma, neutrals fixed, the map idempotent,
    /// and the luma ORDER of the named tones surviving (the class
    /// structure reads without hue).
    #[test]
    fn gray_tone_rec709_luma_pins() {
        // The four named decoration tones → their luma grays:
        // ochre 0xC68A3D (198,138,61) → 145; lapis 0x2A5284 (42,82,132)
        // → 77; bone 0xE2D5BA (226,213,186) → 214; charcoal 0x282A3A
        // (40,42,58) → 43.
        assert_eq!(gray_tone(rgb(DECOR_BAND)), (145, 145, 145));
        assert_eq!(gray_tone(rgb(DECOR_FACE_A)), (77, 77, 77));
        assert_eq!(gray_tone(rgb(DECOR_FACE_B)), (214, 214, 214));
        assert_eq!(gray_tone(rgb(DECOR_FACE_BG)), (43, 43, 43));
        // Neutrals are fixed points; the map is idempotent on every
        // named tone and the extremes, and every output is neutral.
        assert_eq!(gray_tone((100, 100, 100)), (100, 100, 100));
        for c in [DECOR_BAND, DECOR_FACE_A, DECOR_FACE_B, DECOR_FACE_BG, 0x000000, 0xFFFFFF] {
            let g = gray_tone(rgb(c));
            assert_eq!(g.0, g.1, "{c:#08x}: output must be neutral");
            assert_eq!(g.1, g.2, "{c:#08x}: output must be neutral");
            assert_eq!(gray_tone(g), g, "{c:#08x}: gray_tone must be idempotent");
        }
        // The luma order of the named tones survives the desaturation
        // (bone > ochre > lapis > charcoal): the strand-class /
        // face-class structure reads without hue.
        assert!(gray_tone(rgb(DECOR_FACE_B)).0 > gray_tone(rgb(DECOR_BAND)).0);
        assert!(gray_tone(rgb(DECOR_BAND)).0 > gray_tone(rgb(DECOR_FACE_A)).0);
        assert!(gray_tone(rgb(DECOR_FACE_A)).0 > gray_tone(rgb(DECOR_FACE_BG)).0);
    }

    /// The mode-aware laws obey the color selector: the two gray modes
    /// read EVERY law output through [`gray_tone`] (neutral, luma-
    /// preserving), every other mode delegates to the bare law
    /// byte-identically. Swept over all paints × face classes × the
    /// full 11-mode cycle — the selector cannot be half-obeyed.
    #[test]
    fn mode_aware_laws_obey_the_color_selector() {
        let paper = rgb(BACKGROUND);
        let paints = [
            FacePaint::TwoTone,
            FacePaint::ThreeTone,
            FacePaint::ThreeToneInvert,
            FacePaint::ThreeToneMonoOchre,
        ];
        for paint in paints {
            for cls in [0u8, 1, 2] {
                let face = face_paint_rgb(paint, cls, paper);
                let band = band_paint_rgb(paint, cls, paper);
                for mode in ColorMode::ALL {
                    let gray = matches!(mode, ColorMode::Gray | ColorMode::PatternGray);
                    let fm = face_paint_rgb_mode(paint, cls, paper, mode);
                    let bm = band_paint_rgb_mode(paint, cls, paper, mode);
                    if gray {
                        // Neutral output, exactly the luma reading.
                        assert_eq!(fm, gray_tone(face), "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(bm, gray_tone(band), "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(fm.0, fm.1, "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(fm.1, fm.2, "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(bm.0, bm.1, "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(bm.1, bm.2, "{paint:?} cls {cls} {mode:?}");
                    } else {
                        // Byte-identical delegation to the bare laws.
                        assert_eq!(fm, face, "{paint:?} cls {cls} {mode:?}");
                        assert_eq!(bm, band, "{paint:?} cls {cls} {mode:?}");
                    }
                }
            }
        }
    }

    /// The mode-aware decorated render (the bugfix surface): the
    /// neutral entry [`render_svg_decorated`] is byte-identical to
    /// [`render_svg_decorated_in_mode`] under every non-gray mode (the
    /// delegation contract — every existing caller is unchanged); under
    /// the gray modes every band / patch / trim fill is a NEUTRAL luma
    /// tone of the plan's own class census, while the fixed render
    /// surfaces (paper rect, break cuts, side/over lines) keep their
    /// tones — the same surfaces the tile grout keeps under gray modes.
    /// A strict plan routed here keeps its documented fixed band
    /// reading (production routes only the bands carrier through this
    /// entry).
    #[test]
    fn decorated_render_gray_modes_desaturate_the_strap_tones() {
        let ws = walls(&square_grid(4), 45.0);
        let region = BBox::new(pt(1.0, 1.0), pt(3.0, 3.0)); // margin-1 core
        let bbox = BBox::new(pt(-0.5, -0.5), pt(4.5, 4.5));
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("bands on square@45");

        // The delegation contract: the neutral entry == the mode entry
        // under every non-gray mode (the desaturation arms never fire).
        for mode in ColorMode::ALL {
            if matches!(mode, ColorMode::Gray | ColorMode::PatternGray) {
                continue;
            }
            assert_eq!(
                render_svg_decorated(&bbox, &plan, FacePaint::ThreeTone),
                render_svg_decorated_in_mode(&bbox, &plan, FacePaint::ThreeTone, mode),
                "{mode:?}: the mode entry must equal the neutral entry"
            );
        }

        // The expected neutral luma grays of the classic arms' named
        // tones (the classes 0/1/2 arms the bands law emits).
        let g_ochre = gray_tone(rgb(DECOR_BAND));
        let g_lapis = gray_tone(rgb(DECOR_FACE_A));
        let g_bone = gray_tone(rgb(DECOR_FACE_B));
        for mode in [ColorMode::Gray, ColorMode::PatternGray] {
            let svg = render_svg_decorated_in_mode(&bbox, &plan, FacePaint::ThreeTone, mode);
            let mut n_fills = 0usize;
            for chunk in svg.split("<path ").filter(|c| {
                c.starts_with(r#"data-deco="band"#)
                    || c.starts_with(r#"data-deco="patch"#)
                    || c.starts_with(r#"data-deco="trimpatch"#)
            }) {
                let fill = chunk
                    .split(r#"fill="rgb("#)
                    .nth(1)
                    .expect("strap fill carries a fill")
                    .split(')')
                    .next()
                    .unwrap()
                    .to_string();
                assert!(
                    fill == format!("{},{},{}", g_ochre.0, g_ochre.1, g_ochre.2)
                        || fill == format!("{},{},{}", g_lapis.0, g_lapis.1, g_lapis.2)
                        || fill == format!("{},{},{}", g_bone.0, g_bone.1, g_bone.2),
                    "{mode:?}: strap fill {fill:?} is not a neutral luma tone"
                );
                n_fills += 1;
            }
            assert_eq!(
                n_fills,
                plan.band_fills.len() + plan.break_patch.len() + plan.trim_patches.len(),
                "{mode:?}: one neutral fill per band / patch / trim element"
            );
            // The fixed render surfaces keep their tones under the gray
            // modes too: the paper rect and the break cuts the paper
            // background, the side/over lines the border tone.
            let (pr, pg, pb) = rgb(BACKGROUND);
            assert!(
                svg.contains(&format!(r#"fill="rgb({pr},{pg},{pb})""#)),
                "{mode:?}: the paper surface stays the paper"
            );
            let (br, bg_, bb) = rgb(BORDER);
            assert!(
                svg.contains(&format!(r#"stroke="rgb({br},{bg_},{bb})""#)),
                "{mode:?}: the side lines stay the border tone"
            );
        }

        // The strict-plan contract survives the mode entry: a strict
        // plan's bands never consult the band law, so under a gray mode
        // they stay the fixed DECOR_BAND ochre (the documented fixed
        // reading — production routes only the bands carrier here).
        let strict = plan_decoration(&ws, 0.12, Decoration::Interlace, &region)
            .expect("strict decoration on square");
        assert!(strict.bands.is_none(), "the strict plan is not a bands plan");
        let svg_strict =
            render_svg_decorated_in_mode(&bbox, &strict, FacePaint::TwoTone, ColorMode::Gray);
        let (wr, wg, wb) = rgb(DECOR_BAND);
        let ochre_fill = format!(r#"fill="rgb({wr},{wg},{wb})""#);
        assert!(
            svg_strict.contains(&ochre_fill),
            "the strict bands keep the fixed ochre under a gray mode"
        );
        assert!(
            !svg_strict.contains(&format!(r#"fill="rgb({},{},{})""#, g_ochre.0, g_ochre.1, g_ochre.2)),
            "the strict bands never consult the desaturating law"
        );
    }

    /// The bands verdict rides the SVG only when the plan IS a bands
    /// plan (D2/D4 at the render level): a bands plan carries the
    /// `<!-- … -->` verdict comment right after the `<svg>` tag and its
    /// band/patch fills are class-coloured; a STRICT plan carries no
    /// comment at all and its band/patch fills stay the fixed DECOR_BAND
    /// ochre under every palette mode — the renderer gates on
    /// `plan.bands`, so the strict bytes are palette-invariant by
    /// construction (the byte-identity contract).
    #[test]
    fn decorated_bands_verdict_comment_and_strict_gate() {
        let ws = walls(&square_grid(4), 45.0);
        let region = BBox::new(pt(1.0, 1.0), pt(3.0, 3.0)); // margin-1 core
        let bbox = BBox::new(pt(-0.5, -0.5), pt(4.5, 4.5));

        // Bands plan: the verdict comment + class fills.
        let plan = plan_decoration_bands(&ws, 0.12, &region).expect("bands on square@45");
        assert_eq!(plan.bands, Some(BandsMode::Interlace));
        let svg = render_svg_decorated(&bbox, &plan, FacePaint::ThreeTone);
        let note = bands_annotation(&plan).expect("the bands plan carries a verdict");
        assert!(
            svg.contains(&format!("<!-- {note} -->")),
            "the verdict comment rides the SVG: {svg:.120}"
        );
        let comment_at = svg.find("<!--").expect("verdict comment");
        let g_at = svg.find("<g ").expect("render group");
        assert!(comment_at < g_at, "the verdict comment rides before the render group");
        // The class law (round-7 defect 5) assigns each strand an arm;
        // every band/patch fill carries ITS OWN strand's class colour
        // (band fills: band_classes[bi]; over patches: patch_classes[pi],
        // the OVER strand's class). Re-derived at the direction-arm law
        // on the rebased tip: square@45 is no longer a single-class
        // weave — the census is bands [2, 0, 2, 0, 2, 0, 2, 0], the
        // weave's ±45° strands alternating bone/ochre (45° → bin 2,
        // 135° mod π → bin 6; arm = bin mod 3 on the fixed 22.5° grid),
        // plus the over patches carrying their over-strand's class. The
        // expected fill sequence below is derived from the plan through
        // the same band_paint_rgb law the renderer uses, so the pin
        // covers both the class census and the class→colour mapping.
        assert_eq!(
            plan.band_classes,
            vec![2, 0, 2, 0, 2, 0, 2, 0],
            "the square@45 class census under the direction-arm law"
        );
        let (wr, wg, wb) = rgb(DECOR_BAND);
        let ochre_fill = format!(r#"fill="rgb({wr},{wg},{wb})""#);
        let mut expected_fills: Vec<String> = Vec::new();
        for cls in plan.band_classes.iter().chain(plan.patch_classes.iter()) {
            let (r, g, b) = band_paint_rgb(FacePaint::ThreeTone, *cls, (wr, wg, wb));
            expected_fills.push(format!(r#"fill="rgb({r},{g},{b})""#));
        }
        let fill_chunks: Vec<&str> = svg
            .split("<path ")
            .filter(|c| {
                c.starts_with(r#"data-deco="band"#) || c.starts_with(r#"data-deco="patch"#)
            })
            .collect();
        assert_eq!(
            fill_chunks.len(),
            plan.band_fills.len() + plan.break_patch.len(),
            "one path per band fill and per over patch"
        );
        assert_eq!(
            fill_chunks.len(),
            expected_fills.len(),
            "bands-then-patches emission order, one expected colour each"
        );
        for (chunk, expected) in fill_chunks.iter().zip(&expected_fills) {
            assert!(
                chunk.contains(expected.as_str()),
                "a bands fill carries its class colour, expected {expected}: {chunk:.120}"
            );
        }
        // The ochre arm is still painted (the census's class-0 bands and
        // patches) — the fixed-ochre constant stays live.
        assert!(svg.contains(&ochre_fill));

        // Strict plan: no verdict comment; band/patch fills keep the
        // fixed ochre under EVERY palette mode (the gate).
        let strict = plan_decoration(&ws, 0.12, Decoration::Interlace, &region)
            .expect("strict interlace on square@45");
        assert_eq!(strict.bands, None);
        assert!(!strict.band_fills.is_empty() && !strict.break_patch.is_empty());
        for paint in [
            FacePaint::TwoTone,
            FacePaint::ThreeTone,
            FacePaint::ThreeToneInvert,
            FacePaint::ThreeToneMonoOchre,
        ] {
            let svg = render_svg_decorated(&bbox, &strict, paint);
            assert!(
                !svg.contains("<!--"),
                "a strict plan carries no verdict comment under {paint:?}"
            );
            for chunk in svg
                .split("<path ")
                .filter(|c| {
                    c.starts_with(r#"data-deco="band"#) || c.starts_with(r#"data-deco="patch"#)
                })
            {
                assert!(
                    chunk.contains(&ochre_fill),
                    "a strict band/patch fill keeps the fixed ochre under {paint:?}"
                );
            }
        }
    }

    // ── Strap-line render style (user ruling 2026-12-04) ────────────────

    /// The first `stroke-width="..."` value in the SVG — the boundary
    /// pass group (the fixtures below carry no other stroked group:
    /// empty walls, marks, insets, overlay and orbits).
    fn first_stroke_width(svg: &str) -> String {
        let marker = r#"stroke-width=""#;
        let i = svg.find(marker).expect("svg carries no stroke-width group");
        let rest = &svg[i + marker.len()..];
        let end = rest.find('"').expect("stroke-width value truncated");
        rest[..end].to_string()
    }

    /// The fill-pass colors in output order (`fill="rgb(...)"` on the
    /// fill paths — the outline group carries `fill="none"` at the
    /// group level, and the scaffold's background rect is not a path,
    /// so only pass 1 matches).
    fn fill_pass(svg: &str) -> Vec<String> {
        let needle = r#"fill="rgb("#;
        let mut out = Vec::new();
        let mut rest = svg;
        while let Some(i) = rest.find(needle) {
            let after = &rest[i + needle.len()..];
            let end = after.find(')').expect("fill value truncated");
            // Only `<path>` elements: the scaffold's background `<rect>`
            // also carries a fill, and must not enter the census.
            let tag_start = rest[..i].rfind('<').expect("fill outside a tag");
            if rest[tag_start..].starts_with("<path") {
                out.push(after[..end].to_string());
            }
            rest = &after[end..];
        }
        out
    }

    #[test]
    fn strap_lines_outline_stroke_follows_the_factor_law() {
        let tiles = square_grid(3);
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0)); // min side 3
        let render = |strap: bool| {
            render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: None, strap_lines: strap, ..Default::default() })
        };
        let off = render(false);
        let on = render(true);
        // Base law: 0.004·min(w,h) = 0.0120; strap: × 0.3 = 0.0036.
        assert_eq!(first_stroke_width(&off), "0.0120");
        assert_eq!(first_stroke_width(&on), "0.0036");
        // The off-state is byte-identical to the D4 entry (the wall the
        // landed pins stand on).
        assert_eq!(
            off,
            render_svg_with_options(&tiles, &bbox, ColorMode::Pattern, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: None, ..Default::default() }),
            "strap_lines = false must be byte-identical to the D4 entry"
        );
        // Floor regime: min side 0.1 → the base floors at 0.0010, and
        // the factor applies to the FLOORED base law: 0.3 × 0.0010 =
        // 0.0003 (never below the ink's own floor).
        let tiny = vec![tile(&[(0.0, 0.0), (0.1, 0.0), (0.1, 0.1), (0.0, 0.1)])];
        let tbbox = BBox::new(pt(0.0, 0.0), pt(0.1, 0.1));
        let tiny_off = render_svg_with_options(&tiny, &tbbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: None, ..Default::default() });
        let tiny_on = render_svg_with_options(&tiny, &tbbox, ColorMode::Single, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: None, strap_lines: true, ..Default::default() });
        assert_eq!(first_stroke_width(&tiny_off), "0.0010");
        assert_eq!(first_stroke_width(&tiny_on), "0.0003");
        // The style leaves the fills alone: only the stroke thins.
        assert_eq!(fill_pass(&off), fill_pass(&on));
    }

    #[test]
    fn strap_lines_composes_with_every_color_mode() {
        // Varied seeds/protos so every mode's fill law actually fires
        // (all-zero seed/proto would collapse Single onto Pattern).
        let tiles: Vec<Tile> = (0..8u32)
            .map(|i| {
                let x = i as f64;
                let mut t = tile(&[(x, 0.0), (x + 1.0, 0.0), (x + 1.0, 1.0), (x, 1.0)]);
                t.seed = i;
                t.proto = (i % 4) as u8;
                t
            })
            .collect();
        let bbox = BBox::new(pt(0.0, 0.0), pt(8.0, 1.0)); // min side 1
        let render = |mode: ColorMode, strap: bool| {
            render_svg_with_options(&tiles, &bbox, mode, RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: AperiodicToggles::default(), marks: None, insets: None, strap_lines: strap, ..Default::default() })
        };
        let modes = [
            ColorMode::Single,
            ColorMode::Pattern,
            ColorMode::Gray,
            ColorMode::PatternGray,
        ];
        let mut fills: Vec<(ColorMode, Vec<String>)> = Vec::new();
        for mode in modes {
            let off = render(mode, false);
            let on = render(mode, true);
            // Stroke identical across modes and off/on pairs: the style
            // keys on geometry only, never on the mode's classification.
            let ow = first_stroke_width(&off);
            let nw = first_stroke_width(&on);
            assert_eq!(ow, "0.0040", "{mode:?}: the base stroke law drifted");
            assert_eq!(nw, "0.0012", "{mode:?}: the strap stroke law drifted");
            // Fills exactly as the mode picked them, style-invariant.
            assert_eq!(
                fill_pass(&off),
                fill_pass(&on),
                "{mode:?}: the style must not touch the fills"
            );
            fills.push((mode, fill_pass(&on)));
        }
        // Strokes identical across modes (both regimes) — re-checked
        // here against every earlier mode's value.
        let off_strokes: Vec<String> = modes
            .iter()
            .map(|m| first_stroke_width(&render(*m, false)))
            .collect();
        let on_strokes: Vec<String> = modes
            .iter()
            .map(|m| first_stroke_width(&render(*m, true)))
            .collect();
        assert!(
            off_strokes.windows(2).all(|w| w[0] == w[1]),
            "the off-state stroke must be identical across modes: {off_strokes:?}"
        );
        assert!(
            on_strokes.windows(2).all(|w| w[0] == w[1]),
            "the strap stroke must be identical across modes: {on_strokes:?}"
        );
        assert_ne!(off_strokes[0], on_strokes[0], "the style must thin the stroke");
        // The per-mode fill laws differ (the composition is real, not a
        // shared palette): Single is flat PALETTE[0], Pattern is the
        // 8-hue seed ramp, Gray the 4-slot gray ramp, PatternGray the
        // 8-slot pattern-gray ramp.
        assert_eq!(fills.len(), modes.len());
        assert_eq!(fills[0].1.len(), 8);
        assert_ne!(fills[0].1, fills[1].1, "Single vs Pattern fills");
        assert_ne!(fills[0].1, fills[2].1, "Single vs Gray fills");
        assert_ne!(fills[1].1, fills[2].1, "Pattern vs Gray fills");
        assert_ne!(fills[2].1, fills[3].1, "Gray vs PatternGray fills");
        // The gray modes are genuinely gray; the pattern mode is not.
        for f in &fills[2].1 {
            let parts: Vec<u32> = f.split(',').map(|p| p.trim().parse().unwrap()).collect();
            assert_eq!(parts[0], parts[1], "Gray fill {f} must be gray");
            assert_eq!(parts[1], parts[2], "Gray fill {f} must be gray");
        }
    }
    // ──────────────────────────────────────────────────────────────────
    // E2 parity oracle — the retired ladder, frozen at d768ed2.
    //
    // Verbatim copies of the twelve retired public entries (ten
    // single-shape rungs + the dual pair) and the retired private
    // `svg_body` wrapper, exactly as they stood at the base commit,
    // modulo (a) cargo-fmt indentation and (b) the dropped `pub`
    // keyword (these are test-internal oracles now). They depend only
    // on the surviving shared helpers (`svg_scaffold`, `svg_close`,
    // `svg_body_aperiodic`, `svg_walls`, the `append_*` emitters) plus
    // the `svg_body` wrapper reproduced here. DO NOT "improve" them:
    // their whole purpose is to be the pre-refactor reference the
    // consolidated `render_svg_with_options` is pinned against below.
    // ──────────────────────────────────────────────────────────────────
    mod legacy_ladder {
        use super::*;

        /// Render tiles as an SVG string. The y-axis is flipped so that the SVG
        /// matches the math orientation (y up).
        pub(super) fn render_svg(tiles: &[Tile], bbox: &BBox, mode: ColorMode) -> String {
            render_svg_with_walls(tiles, bbox, mode, &[])
        }

        /// Render tiles plus an optional strapwork wall overlay
        /// ([`crate::strapwork::walls`]). With an empty `walls` slice the output
        /// is byte-identical to [`render_svg`]. Non-highlighting entry point:
        /// exactly [`render_svg_with_walls_highlight`] with
        /// `highlight_supertiles = false`.
        pub(super) fn render_svg_with_walls(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
        ) -> String {
            render_svg_with_walls_highlight(tiles, bbox, mode, walls, false)
        }

        /// Render tiles plus an optional strapwork wall overlay, with an
        /// optional supertile highlight.
        ///
        /// [mirror = false]: the pre-C6 export byte-for-byte. Supertile
        /// highlight (`highlight_supertiles = true`): the outline pass splits
        /// into up to two groups by substitution depth — level-0 cells at the
        /// base stroke, supertile members (`tile.level > 0`) at the heavy
        /// stroke — so the heavier grout paints over shared edges. Empty
        /// groups are skipped: a flat tiling emits exactly the legacy single
        /// group. Walls are stroked last, on top of the grout.
        ///
        /// Exactly [`render_svg_with_walls_overlay`] with `mirror = false`
        /// and `overlay = None`: byte-identical output at this entry point
        /// (M205 contract).
        pub(super) fn render_svg_with_walls_highlight(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
        ) -> String {
            render_svg_with_walls_overlay(
                tiles,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                false,
                None,
            )
        }

        /// Mirror-image export (C6): identical to
        /// [`render_svg_with_walls_highlight`] except every emitted geometry —
        /// tile polygon vertices and strapwork wall endpoints — is reflected
        /// about the frame center (`x → 2·cx − x`, y unchanged) BEFORE path
        /// stringification. The y-axis flip transform and all stroke/fill
        /// rules are untouched: the on-state is a congruent copy of the
        /// off-state with the pattern mirrored, never an SVG-level `transform`
        /// attribute on the `<g>`.
        ///
        /// Registry-wide: the flag works for every tiling. The meaningful use
        /// is chiral tilings (e.g. `snub-trihexagonal`, p6), whose reflected
        /// pattern is the enantiomorph; achiral tilings render a visibly
        /// different but geometrically congruent copy. The decoration render
        /// ([`render_svg_decorated`]) is not covered — it replaces the tiling
        /// render entirely (CLI: named conflict).
        pub(super) fn render_svg_with_walls_highlight_mirrored(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
        ) -> String {
            render_svg_with_walls_overlay(
                tiles,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                true,
                None,
            )
        }

        /// Full single-tiling render entry (C5): tiles + strapwork walls +
        /// optional supertile highlight + optional mirror (enantiomorph) +
        /// optional certified-symmetry overlay. The two-pass body, the wall pass
        /// and the scaffolding are the shared helpers ([`svg_body`], [`svg_walls`],
        /// [`svg_scaffold`], [`svg_close`]) exactly as the C2 dual entry threads
        /// them; the legacy entries above are precisely this with
        /// `mirror = false` / `overlay = None`.
        ///
        /// [mirror = true]: every emitted coordinate is reflected about the frame
        /// center first (see [`render_svg_with_walls_highlight_mirrored`]); the
        /// overlay (when present) is appended after the mirrored walls.
        ///
        /// Symmetry overlay (`Some(overlay)`, C5): after the walls group, a
        /// `<g data-symmetry-overlay="true">` block is appended — the unit-cell
        /// parallelogram (closed gold path), the certified rotation centers (rose
        /// circle + `fold` spokes, one group per site), the certified mirror
        /// lines (solid green) and the certified glide axes (dashed cyan) — all
        /// in world coordinates inside the y-flipped group, line glyphs clipped
        /// to `bbox`. With `overlay = None` the output is byte-identical to the
        /// M205 entries for every input.
        pub(super) fn render_svg_with_walls_overlay(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
        ) -> String {
            let mut s = svg_scaffold(bbox);
            s.push_str(&svg_body(tiles, bbox, mode, highlight_supertiles, mirror));
            s.push_str(&svg_walls(walls, bbox, mirror));
            if let Some(ov) = overlay {
                append_symmetry_overlay(&mut s, ov, bbox);
            }
            s.push_str(svg_close());
            s
        }

        /// Full single-tiling render entry (C1, extending the C5 entry): tiles +
        /// strapwork walls + optional supertile highlight + optional mirror +
        /// optional certified-symmetry overlay + optional vertex-figure orbit
        /// dots. Same shared-helper composition as
        /// [`render_svg_with_walls_overlay`], plus the vertex-orbit group
        /// appended after the symmetry overlay (or after the walls when the
        /// overlay is absent) and before [`svg_close`].
        ///
        /// With `orbits = None` the output is byte-identical to
        /// [`render_svg_with_walls_overlay`] for every input (the C5/M205
        /// byte-identity contract); `Some(&[])` is the same no-op (an empty orbit
        /// list emits no group).
        pub(super) fn render_svg_with_walls_orbits(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
            orbits: Option<&[VertexOrbit]>,
        ) -> String {
            let mut s = svg_scaffold(bbox);
            s.push_str(&svg_body(tiles, bbox, mode, highlight_supertiles, mirror));
            s.push_str(&svg_walls(walls, bbox, mirror));
            if let Some(ov) = overlay {
                append_symmetry_overlay(&mut s, ov, bbox);
            }
            if let Some(os) = orbits {
                append_vertex_orbits(&mut s, os, bbox, mirror);
            }
            s.push_str(svg_close());
            s
        }

        /// Full single-tiling render entry (Landing B, extending the C1 entry):
        /// everything [`render_svg_with_walls_orbits`] takes, plus
        /// [`AperiodicToggles`]. Same helper composition, with the toggles threaded
        /// into the body; the outline group lands inside the body (after the outline
        /// passes), the wall/overlay/orbit groups after it in the same order as
        /// before.
        ///
        /// `toggles == AperiodicToggles::default()` is byte-identical to
        /// [`render_svg_with_walls_orbits`] for every input — the same off-state
        /// contract the M205/C5/C1 entries hold, so every existing golden holds.
        pub(super) fn render_svg_with_walls_orbits_aperiodic(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
            orbits: Option<&[VertexOrbit]>,
            toggles: AperiodicToggles,
        ) -> String {
            render_svg_with_walls_orbits_aperiodic_marks(
                tiles,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                mirror,
                overlay,
                orbits,
                toggles,
                None,
            )
        }

        /// Full single-tiling render entry (C4, extending the Landing B entry):
        /// everything [`render_svg_with_walls_orbits_aperiodic`] takes, plus the
        /// optional per-tile identity-marks group ([`TileMark`]). The group is
        /// appended after the walls and **before** the symmetry overlay and the
        /// vertex-orbit dots, so the identity marks read as part of the tiling and
        /// the geometric annotation layers stay on top of them.
        ///
        /// `marks == None` is byte-identical to [`render_svg_with_walls_orbits_aperiodic`]
        /// for every input, and `Some(&[])` is the same no-op (an empty mark list
        /// emits no group) — the off-state contract every entry in this file holds.
        /// Delegates to the D4 entry with `insets = None`.
        pub(super) fn render_svg_with_walls_orbits_aperiodic_marks(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
            orbits: Option<&[VertexOrbit]>,
            toggles: AperiodicToggles,
            marks: Option<&[TileMark]>,
        ) -> String {
            render_svg_with_walls_orbits_aperiodic_marks_insets(
                tiles,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                mirror,
                overlay,
                orbits,
                toggles,
                marks,
                None,
            )
        }

        /// Full single-tiling render entry (D4, extending the C4 entry):
        /// everything [`render_svg_with_walls_orbits_aperiodic_marks`] takes,
        /// plus the optional prototile-inset group ([`InsetSpec`]) — the
        /// substitution dissection of each shaped prototile, drawn inside its
        /// parent cell. The group is appended after the tile-marks group and
        /// **before** the symmetry overlay and the vertex-orbit dots, so the
        /// insets read as part of the tiling and the geometric annotation layers
        /// stay on top of them.
        ///
        /// `insets == None` is byte-identical to
        /// [`render_svg_with_walls_orbits_aperiodic_marks`] for every input, and
        /// `Some(&[])` is the same no-op (an empty inset list emits no group) —
        /// the off-state contract every entry in this file holds.
        ///
        /// Delegates to [`render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines`]
        /// with the strap-line style off — byte-identical by construction.
        pub(super) fn render_svg_with_walls_orbits_aperiodic_marks_insets(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
            orbits: Option<&[VertexOrbit]>,
            toggles: AperiodicToggles,
            marks: Option<&[TileMark]>,
            insets: Option<&[InsetSpec]>,
        ) -> String {
            render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines(
                tiles,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                mirror,
                overlay,
                orbits,
                toggles,
                marks,
                insets,
                false,
            )
        }

        /// Full single-tiling render entry (D4 + strap-line style), extending
        /// [`render_svg_with_walls_orbits_aperiodic_marks_insets`]: everything
        /// that entry takes, plus the `strap_lines` style switch (user ruling
        /// 2026-12-04).
        ///
        /// `strap_lines = true` draws the face boundaries as THIN pen lines —
        /// the base border stroke scaled by
        /// [`crate::paint::STRAP_LINE_STROKE_FACTOR`], ink unchanged (`BORDER`) —
        /// instead of the heavy grout border, with the fills exactly as in the
        /// base render (the active color mode's own law, untouched). The
        /// supertile-heavy and large-tile-outline accents derive from the base
        /// stroke, so they thin proportionally with it.
        ///
        /// `strap_lines = false` is byte-identical to
        /// [`render_svg_with_walls_orbits_aperiodic_marks_insets`] for every
        /// input — the same off-state contract every entry in this file holds,
        /// so every existing golden stays green.
        #[allow(clippy::too_many_arguments)]
        pub(super) fn render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            overlay: Option<&SymmetryOverlay>,
            orbits: Option<&[VertexOrbit]>,
            toggles: AperiodicToggles,
            marks: Option<&[TileMark]>,
            insets: Option<&[InsetSpec]>,
            strap_lines: bool,
        ) -> String {
            let mut s = svg_scaffold(bbox);
            s.push_str(&svg_body_aperiodic(
                tiles,
                bbox,
                mode,
                highlight_supertiles,
                mirror,
                toggles,
                strap_lines,
            ));
            s.push_str(&svg_walls(walls, bbox, mirror));
            if let Some(ms) = marks {
                append_tile_marks(&mut s, ms, bbox, mirror);
            }
            if let Some(is) = insets {
                append_prototile_insets(&mut s, is, bbox, mirror);
            }
            if let Some(ov) = overlay {
                append_symmetry_overlay(&mut s, ov, bbox);
            }
            if let Some(os) = orbits {
                append_vertex_orbits(&mut s, os, bbox, mirror);
            }
            s.push_str(svg_close());
            s
        }

        /// Primal + dual in one frame (C2): two groups inside one `<svg>` —
        /// `<g id="primal">` over the primal tiles, then `<g id="dual">` over the
        /// dual tiles, so the dual (the card's subject) paints on top — sharing
        /// the scaffolding (paper, y-flip transform, background rect). The
        /// strapwork `walls` are the primal's walls and are emitted once, on top of
        /// both groups: the dual group is a plain fill/outline group, never walls.
        /// `highlight_supertiles` applies to both groups identically (both emitted
        /// by [`svg_body`]); `mirror` reflects both groups about the frame center
        /// identically. Both groups must be generated from the same params and
        /// region (the caller's job) — the geometry is frame-aligned because the
        /// dual shares the primal lattice and the similarity map.
        pub(super) fn render_svg_dual_overlay(
            primal: &[Tile],
            dual: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
        ) -> String {
            render_svg_dual_overlay_aperiodic(
                primal,
                dual,
                bbox,
                mode,
                walls,
                highlight_supertiles,
                mirror,
                AperiodicToggles::default(),
            )
        }

        /// [`render_svg_dual_overlay`] with the Landing B toggles
        /// (`--highlight-reflected` / `--large-tile-outline` compose with
        /// `--dual-overlay`). Both groups receive the toggles, exactly as
        /// `highlight_supertiles` and `mirror` do; the toggles key on per-tile facts
        /// the centroid dual does not carry, so on the dual group they are inert by
        /// construction — dual cells are generated untagged (`FamilyTag::None`, so
        /// the outline pass marks none) and unreflected (`reflected: false`, so no
        /// fill is lightened). Default toggles are byte-identical to
        /// [`render_svg_dual_overlay`].
        pub(super) fn render_svg_dual_overlay_aperiodic(
            primal: &[Tile],
            dual: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            walls: &[Wall],
            highlight_supertiles: bool,
            mirror: bool,
            toggles: AperiodicToggles,
        ) -> String {
            let mut s = svg_scaffold(bbox);
            s.push_str(r#"<g id="primal">"#);
            s.push_str(&svg_body_aperiodic(
                primal,
                bbox,
                mode,
                highlight_supertiles,
                mirror,
                toggles,
                false,
            ));
            s.push_str("</g>");
            s.push_str(r#"<g id="dual">"#);
            s.push_str(&svg_body_aperiodic(
                dual,
                bbox,
                mode,
                highlight_supertiles,
                mirror,
                toggles,
                false,
            ));
            s.push_str("</g>");
            s.push_str(&svg_walls(walls, bbox, mirror));
            s.push_str(svg_close());
            s
        }

        /// The two-pass body of one tiling render: every tile fill first, then
        /// every tile outline (SVG paints each element's fill and stroke in
        /// document order, so a single interleaved pass lets a later tile's fill
        /// cover the earlier tile's stroke half — the discipline below).
        ///
        /// Drawing is two-pass: every tile fill is emitted first, then every tile
        /// outline. SVG paints each element's fill and stroke in document order,
        /// so a single interleaved pass lets a later tile's fill cover the
        /// earlier tile's stroke half, making the visible border depend on draw
        /// order (thin decorated bands — e.g. taylor-socolar's chord strips —
        /// get eaten by later-drawn neighbours at shared corners). Emitting all
        /// outlines after all fills makes the border symmetric and
        /// order-independent.
        ///
        /// Supertile highlight (`highlight_supertiles = true`): the outline pass
        /// splits into up to two groups in stroke-weight order — level-0 cells at
        /// the base stroke, then supertile members (`tile.level > 0`) at
        /// [`SUPERTILE_STROKE_FACTOR`]× base — so the heavier grout paints over
        /// shared edges. Empty groups are skipped: a flat tiling (every tile
        /// level 0) emits exactly the legacy single group, making the flag a
        /// byte-for-byte no-op there, and with `highlight_supertiles = false`
        /// the output is byte-identical to [`render_svg_with_walls`] for every
        /// tiling.
        ///
        /// [mirror = true]: every emitted coordinate is reflected about the frame
        /// center first (see [`render_svg_with_walls_highlight_mirrored`]).
        pub(super) fn svg_body(
            tiles: &[Tile],
            bbox: &BBox,
            mode: ColorMode,
            highlight_supertiles: bool,
            mirror: bool,
        ) -> String {
            svg_body_aperiodic(
                tiles,
                bbox,
                mode,
                highlight_supertiles,
                mirror,
                AperiodicToggles::default(),
                false,
            )
        }
    }

    // ──────────────────────────────────────────────────────────────────
    // E2 parity: the consolidated entry reproduces every retired rung
    // byte-for-byte, on-state and off-state, over the fixture matrix
    // (flat grid, mixed substitution levels, two-class orbits, the
    // synthetic P4m overlay, sample marks/insets, shifted-grid dual).
    // ──────────────────────────────────────────────────────────────────

    #[test]
    fn e2_parity_rungs_plain_through_overlay() {
        use legacy_ladder::*;
        let tiles = square_grid(4);
        let bbox = BBox::new(pt(-2.0, -2.0), pt(6.0, 6.0));
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let mode = ColorMode::Pattern;

        // Rung 1: `render_svg` == consolidated default.
        assert_eq!(
            render_svg(&tiles, &bbox, mode),
            render_svg_with_options(&tiles, &bbox, mode, RenderOptions::default())
        );
        // Rung 2: `render_svg_with_walls`.
        assert_eq!(
            render_svg_with_walls(&tiles, &bbox, mode, &ws),
            render_svg_with_options(
                &tiles,
                &bbox,
                mode,
                RenderOptions {
                    walls: &ws,
                    ..Default::default()
                }
            )
        );
        // Rungs 3-4: highlight × {off, on} × {off, mirror}.
        for hl in [false, true] {
            assert_eq!(
                render_svg_with_walls_highlight(&tiles, &bbox, mode, &ws, hl),
                render_svg_with_options(
                    &tiles,
                    &bbox,
                    mode,
                    RenderOptions {
                        walls: &ws,
                        highlight_supertiles: hl,
                        ..Default::default()
                    }
                )
            );
            assert_eq!(
                render_svg_with_walls_highlight_mirrored(&tiles, &bbox, mode, &ws, hl),
                render_svg_with_options(
                    &tiles,
                    &bbox,
                    mode,
                    RenderOptions {
                        walls: &ws,
                        highlight_supertiles: hl,
                        mirror: true,
                        ..Default::default()
                    }
                )
            );
        }
        // Rung 5: overlay {None, Some} × mirror {off, on}.
        let ov = synth_overlay();
        for mirror in [false, true] {
            assert_eq!(
                render_svg_with_walls_overlay(&tiles, &bbox, mode, &ws, true, mirror, None),
                render_svg_with_options(
                    &tiles,
                    &bbox,
                    mode,
                    RenderOptions {
                        walls: &ws,
                        highlight_supertiles: true,
                        mirror,
                        ..Default::default()
                    }
                )
            );
            assert_eq!(
                render_svg_with_walls_overlay(&tiles, &bbox, mode, &ws, true, mirror, Some(&ov)),
                render_svg_with_options(
                    &tiles,
                    &bbox,
                    mode,
                    RenderOptions {
                        walls: &ws,
                        highlight_supertiles: true,
                        mirror,
                        overlay: Some(&ov),
                        ..Default::default()
                    }
                )
            );
        }
    }

    #[test]
    fn e2_parity_rungs_orbits_through_strap_lines() {
        use legacy_ladder::*;
        // Two-class tiling: `vertex_orbits` yields two non-empty classes,
        // so the orbit layer is exercised on-state.
        let tiles = two_class_tiles();
        let bbox = BBox::new(pt(0.0, 0.0), pt(3.0, 3.0));
        let ws = walls(&tiles, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let orbits = vertex_orbits(&tiles);
        assert_eq!(orbits.len(), 2, "the synthetic tiling has two classes");
        let ov = synth_overlay();
        let toggles = AperiodicToggles {
            highlight_reflected: true,
            large_tile_outline: true,
        };
        let marks = sample_marks();
        let insets = sample_insets();
        let mode = ColorMode::Pattern;

        for mirror in [false, true] {
            // Rung 6: orbits (overlay None).
            let o = RenderOptions {
                walls: &ws,
                highlight_supertiles: true,
                mirror,
                ..Default::default()
            };
            assert_eq!(
                render_svg_with_walls_orbits(&tiles, &bbox, mode, &ws, true, mirror, None, None),
                render_svg_with_options(&tiles, &bbox, mode, o)
            );
            let o = RenderOptions {
                orbits: Some(&orbits),
                ..o
            };
            assert_eq!(
                render_svg_with_walls_orbits(
                    &tiles,
                    &bbox,
                    mode,
                    &ws,
                    true,
                    mirror,
                    None,
                    Some(&orbits)
                ),
                render_svg_with_options(&tiles, &bbox, mode, o)
            );
            // Rung 7: Landing B toggles.
            let o = RenderOptions { toggles, ..o };
            assert_eq!(
                render_svg_with_walls_orbits_aperiodic(
                    &tiles,
                    &bbox,
                    mode,
                    &ws,
                    true,
                    mirror,
                    None,
                    Some(&orbits),
                    toggles
                ),
                render_svg_with_options(&tiles, &bbox, mode, o)
            );
            // Rung 8: marks.
            let o = RenderOptions {
                marks: Some(&marks),
                ..o
            };
            assert_eq!(
                render_svg_with_walls_orbits_aperiodic_marks(
                    &tiles,
                    &bbox,
                    mode,
                    &ws,
                    true,
                    mirror,
                    None,
                    Some(&orbits),
                    toggles,
                    Some(&marks)
                ),
                render_svg_with_options(&tiles, &bbox, mode, o)
            );
            // Rung 9: insets.
            let o = RenderOptions {
                insets: Some(&insets),
                ..o
            };
            assert_eq!(
                render_svg_with_walls_orbits_aperiodic_marks_insets(
                    &tiles,
                    &bbox,
                    mode,
                    &ws,
                    true,
                    mirror,
                    None,
                    Some(&orbits),
                    toggles,
                    Some(&marks),
                    Some(&insets)
                ),
                render_svg_with_options(&tiles, &bbox, mode, o)
            );
            // Rung 10: strap lines, with the full annotation stack on.
            assert_eq!(
                render_svg_with_walls_orbits_aperiodic_marks_insets_strap_lines(
                    &tiles,
                    &bbox,
                    mode,
                    &ws,
                    true,
                    mirror,
                    Some(&ov),
                    Some(&orbits),
                    toggles,
                    Some(&marks),
                    Some(&insets),
                    true
                ),
                render_svg_with_options(
                    &tiles,
                    &bbox,
                    mode,
                    RenderOptions {
                        walls: &ws,
                        highlight_supertiles: true,
                        mirror,
                        overlay: Some(&ov),
                        orbits: Some(&orbits),
                        toggles,
                        marks: Some(&marks),
                        insets: Some(&insets),
                        strap_lines: true,
                        ..Default::default()
                    }
                )
            );
        }
    }

    #[test]
    fn e2_parity_dual_rungs_and_inert_annotations() {
        use legacy_ladder::*;
        let primal = square_grid(2);
        let dual = vec![
            tile(&[(0.5, 0.5), (2.0, 0.5), (2.0, 2.0), (0.5, 2.0)]),
            tile(&[(2.0, 2.0), (3.5, 2.0), (3.5, 3.5), (2.0, 3.5)]),
        ];
        let ws = walls(&primal, 45.0);
        assert!(!ws.is_empty(), "need a non-empty wall set");
        let bbox = BBox::new(pt(-0.5, -0.5), pt(3.5, 3.5));
        let mode = ColorMode::Pattern;
        let toggles = AperiodicToggles {
            highlight_reflected: true,
            large_tile_outline: true,
        };

        // Rung 11: dual overlay (no toggles).
        assert_eq!(
            render_svg_dual_overlay(&primal, &dual, &bbox, mode, &ws, false, false),
            render_svg_with_options(
                &primal,
                &bbox,
                mode,
                RenderOptions {
                    walls: &ws,
                    dual: Some(&dual),
                    ..Default::default()
                }
            )
        );
        // Rung 12: dual overlay aperiodic (toggles + highlight + mirror).
        assert_eq!(
            render_svg_dual_overlay_aperiodic(
                &primal, &dual, &bbox, mode, &ws, true, true, toggles
            ),
            render_svg_with_options(
                &primal,
                &bbox,
                mode,
                RenderOptions {
                    walls: &ws,
                    highlight_supertiles: true,
                    mirror: true,
                    toggles,
                    dual: Some(&dual),
                    ..Default::default()
                }
            )
        );
        // The annotation fields are inert in the dual shape — the retired
        // dual entries took no such parameters, and the consolidated shape
        // must emit exactly what they emitted.
        let ov = synth_overlay();
        let orbits = vertex_orbits(&primal);
        let marks = sample_marks();
        let insets = sample_insets();
        let annotated = render_svg_with_options(
            &primal,
            &bbox,
            mode,
            RenderOptions {
                walls: &ws,
                overlay: Some(&ov),
                orbits: Some(&orbits),
                marks: Some(&marks),
                insets: Some(&insets),
                strap_lines: true,
                dual: Some(&dual),
                ..Default::default()
            },
        );
        let plain_dual = render_svg_with_options(
            &primal,
            &bbox,
            mode,
            RenderOptions {
                walls: &ws,
                dual: Some(&dual),
                ..Default::default()
            },
        );
        assert_eq!(
            annotated, plain_dual,
            "dual shape ignores annotation fields"
        );
    }

    /// Verbatim copy of the tess-gui canvas's private
    /// `line_bbox_endpoints` (`ui/mod.rs`), retained here ONLY as the
    /// retirement evidence for the REVIEW-current sweep: the GUI copy
    /// was byte-identical to this module's law (verified by extraction
    /// + normalization before deletion) and is now gone — the GUI calls
    /// [`line_bbox_endpoints`] directly. This battery pins that the
    /// promoted function still agrees with the retired GUI law on a
    /// sampled set spanning degenerate/tangent cases, so any future
    /// edit to either side breaks a test instead of silently
    /// desynchronizing canvas from export.
    #[allow(dead_code, clippy::too_many_arguments)]
    fn retired_gui_line_bbox_endpoints(
        p: Vec2,
        u: Vec2,
        bbox: &BBox,
    ) -> Option<(Vec2, Vec2)> {
        let mut tlo = f64::NEG_INFINITY;
        let mut thi = f64::INFINITY;
        for (lo, hi, cu, c0) in [
            (bbox.min.x, bbox.max.x, u.x, p.x),
            (bbox.min.y, bbox.max.y, u.y, p.y),
        ] {
            if cu.abs() < 1e-12 {
                if !(lo - 1e-9 <= c0 && c0 <= hi + 1e-9) {
                    return None;
                }
            } else {
                let a = (lo - c0) / cu;
                let b = (hi - c0) / cu;
                tlo = tlo.max(a.min(b));
                thi = thi.min(a.max(b));
            }
        }
        if thi - tlo < 1e-9 {
            return None;
        }
        Some((p + u * tlo, p + u * thi))
    }

    #[test]
    fn line_bbox_endpoints_matches_retired_gui_copy() {
        let bbox = BBox::new(Vec2::new(-2.5, -1.25), Vec2::new(3.75, 4.0));

        // Explicit edge cases: axis-parallel inside/outside/boundary,
        // diagonals through the interior, corner-tangent (zero-length
        // intersection -> None), sub-epsilon direction (the
        // `cu.abs() < 1e-12` branch), point-outside-slab, and a line
        // whose segment covers the whole bbox.
        let explicit = [
            (Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)), // horizontal inside
            (Vec2::new(0.0, 5.0), Vec2::new(1.0, 0.0)), // horizontal above slab -> None
            (Vec2::new(0.0, -1.25), Vec2::new(1.0, 0.0)), // horizontal on bottom edge
            (Vec2::new(-2.5, -1.25), Vec2::new(0.7071067811865476, 0.7071067811865476)), // corner-tangent diagonal
            (Vec2::new(1.0, 2.0), Vec2::new(1.0, 1.0)), // diagonal crossing both slabs
            (Vec2::new(10.0, 10.0), Vec2::new(-0.6, 0.8)), // outside, pointing in
            (Vec2::new(0.3, 0.7), Vec2::new(1.0, 1e-13)), // near-zero u.y branch
            (Vec2::new(-9.0, 2.0), Vec2::new(1e-14, 1.0)), // near-zero u.x branch
            (Vec2::new(0.6, 1.4), Vec2::new(0.0, 1.0)), // vertical through middle
            (Vec2::new(-2.5, 0.0), Vec2::new(1.0, 0.0)), // starting exactly on left edge
        ];
        for (p, u) in explicit {
            assert_eq!(
                line_bbox_endpoints(p, u, &bbox),
                retired_gui_line_bbox_endpoints(p, u, &bbox),
                "explicit case diverged: p={p:?} u={u:?}"
            );
        }

        // Deterministic sampled sweep (LCG, no external RNG): finite
        // points in a wide range, directions normalized to unit length,
        // several bbox shapes including a degenerate zero-size one.
        let mut state: u64 = 0x9E3779B97F4A7C15;
        let mut next = move || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64) - 1.0 // [-1, 1)
        };
        let bboxes = [
            bbox,
            BBox::new(Vec2::new(0.0, 0.0), Vec2::new(1.0, 1.0)),
            BBox::new(Vec2::new(-0.5, -0.5), Vec2::new(-0.5, -0.5)), // degenerate point
            BBox::new(Vec2::new(2.0, -3.0), Vec2::new(2.0, 5.0)),    // zero-width
        ];
        let mut checked = 0usize;
        let mut some = 0usize;
        for _ in 0..2000 {
            let p = Vec2::new(next() * 8.0, next() * 8.0);
            let theta = next() * std::f64::consts::PI;
            let u = Vec2::new(theta.cos(), theta.sin());
            for bbox in &bboxes {
                let now = line_bbox_endpoints(p, u, bbox);
                let then = retired_gui_line_bbox_endpoints(p, u, bbox);
                assert_eq!(now, then, "sampled case diverged: p={p:?} u={u:?} bbox={bbox:?}");
                if now.is_some() {
                    some += 1;
                }
                checked += 1;
            }
        }
        assert!(checked > 0 && some > 0, "battery must exercise both arms");
    }
}
