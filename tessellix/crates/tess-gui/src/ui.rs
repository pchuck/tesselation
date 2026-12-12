//! GUI application (egui) — a single-pane, two-mode browser mirroring
//! the TUI (UI-3; the owner prefers the TUI layout):
//!
//! * **Browse** — the whole window is the card grid: a tab band (the
//!   twelve category tabs + a search field, one wrapping row) over
//!   section headers (crystal systems on the Wallpaper tab, rank bands
//!   on the Laves tab) and cards with lazily generated previews
//!   (shared `tess_core::raster`). The Wallpaper tab opens
//!   with a catalog note (since M85 all 17 groups are represented, the
//!   note reports the completed catalog).
//!   Clicking a card opens Render mode. The keyboard mirrors the
//!   TUI's Browse model (G4/G5): arrows + `j`/`k`/`l` walk the
//!   filtered grid (the cursor IS the selection, so per-tab memory
//!   follows), `Enter`/`Space` open the cursor's card, `1`–`9`/`0`
//!   jump tabs, and `/` focuses the search field. All of it sits
//!   behind the `!ctx.wants_keyboard_input()` guard (the `+`/`−`
//!   pattern): while a text field owns the keyboard nothing moves
//!   and every character types through.
//! * **Render** — the whole window is the canvas (drag-pan,
//!   wheel-zoom) with a top strip (`← back`, `◀`/`▶` prev/next in the
//!   tab order, a params toggle, the G2a `center X,Y` field + `⌖ set`
//!   (the GUI twin of the export's `--center`: a user-SPECIFIED
//!   viewport center written straight to `viewport.center`, never a
//!   `reset_view`/hook re-seed), a zoom cluster `− [nnn%] +` whose
//!   percentage label doubles as zoom-reset, reset) and a collapsible
//!   bottom panel holding the params, color mode, and symmetry
//!   readout. The `+`/`−` keys zoom around the canvas center (wheel
//!   anchors at the cursor). Escape or `← back` returns to Browse
//!   exactly as left (same tab + selection); the Escape/arrow walk
//!   keys share the same text-field guard as Browse (mid-edit
//!   arrows move the field's cursor, not the tiling).
//! * **Physical zoom controls** — the wheel/pinch gestures don't
//!   arrive on every desktop (virtual/X11 sessions can strip them), so
//!   both modes carry clickable `−`/`+` buttons: the Render strip
//!   zooms the canvas, the Browse tab row steps the card grid by ONE
//!   column per press (the grid fills the window, so raw width steps
//!   are invisible until they cross a column threshold — column steps
//!   always reflow visibly). Each cluster's middle label resets to the
//!   default; the Browse keys (+/−) step columns the same way.
//!
//! No fixed-width side panel in either mode: grid and canvas each own
//! the full window, so the layout mirrors the TUI by construction.

use std::collections::HashMap;

use tess_core::paint;
use tess_core::params::{ParamKind, ParamSet, ParamSpec, ParamValue};
use tess_core::tiling::Tiling;
use tess_core::view::ColorMode;

/// Card preview image size in pixels (the TUI thumbnail is 20×16
/// half-block cells = 40×32 px; the GUI uses a larger, crisper card).
const CARD_IMG_W: u32 = 120;
const CARD_IMG_H: u32 = 90;
/// Target card width for the responsive browse grid: the column count
/// is the number of these that fit in the window width — fully
/// dynamic, no upper bound ([`columns_for_width`]), with this width
/// as the squash floor that keeps the preview and title text
/// comfortable; the cards then stretch to fill their columns,
/// landing around 220–260 px wide on typical windows.
const CARD_TARGET_W: f32 = 240.0;
/// Horizontal grid spacing between card columns, in pixels.
const GRID_SPX: f32 = 10.0;
/// Character cap applied to descriptions before they reach the
/// card's label: a backstop that keeps the text-layout job short
/// (it matters on very wide single-column windows). Width overflow
/// at normal column widths is handled by the label's own
/// `truncate()` (ellipsis at the card's width), which kicks in
/// first.
const DESC_CHARS: usize = 40;
/// Character budget per card-title line: a name longer than this
/// wraps to the card's second title line (still ellipsized at the
/// card's width by the label's own `truncate()`).
const NAME_CHARS_PER_LINE: usize = 24;
/// Card inner margin (inset on all four sides), in pixels. The card's
/// content child is bounded by [`card_inner_w`] × [`card_inner_h`],
/// inset by this margin from the card's allocated rect — which IS the
/// grid cell, exactly the column width, so the grid fills the window
/// width without overflowing.
const CARD_INNER_MARGIN: f32 = 5.0;
/// Vertical spacing between card rows (image → name line 1 → name
/// line 2 → description → symmetry line), in pixels.
const CARD_ROW_SPX: f32 = 3.0;
/// Fixed heights of the card's text rows, in pixels: name (two lines,
/// 16 px strong each), description (13 px), symmetry line (12 px).
/// Each is the galley row height of egui's default proportional font
/// at that size, plus headroom, so the text content always fits the
/// card height ([`card_inner_h`]) (pinned by a unit test against the
/// real galley row heights).
const CARD_NAME_LINE_H: f32 = 18.5;
const CARD_DESC_LINE_H: f32 = 15.0;
const CARD_SYM_LINE_H: f32 = 14.0;
/// Inner content height of a card at an image height of `img_h`:
/// image + the two-line title + description + symmetry line + the row
/// spacings between them. Every card is at least this tall, so all
/// card boxes are the same size and the grid is orthogonal — every
/// card in every row aligns (pinned by a unit test). The default
/// size's value is the historical `CARD_INNER_H` constant (168 px).
fn card_inner_h(img_h: u32) -> f32 {
    img_h as f32
        + 2.0 * CARD_NAME_LINE_H
        + CARD_DESC_LINE_H
        + CARD_SYM_LINE_H
        + 4.0 * CARD_ROW_SPX
}
/// Total card height at an image height of `img_h` — the inner
/// content plus the two vertical margins. `draw_card` allocates
/// exactly `col_w` × [`card_total_h`] per cell, so every card is
/// identical and the grid's cell sizes never depend on how the
/// content lays out inside (the LTR-inheritance bug grew cells
/// sideways).
fn card_total_h(img_h: u32) -> f32 {
    card_inner_h(img_h) + 2.0 * CARD_INNER_MARGIN
}
/// Card-size zoom bounds: the smallest and largest card target
/// widths reachable through ctrl+wheel / pinch / the +/- keys. The
/// default ([`CARD_TARGET_W`]) sits comfortably inside the window.
const CARD_W_MIN: f32 = 150.0;
const CARD_W_MAX: f32 = 480.0;
/// Multiplicative zoom factor per physical +/− step on the Render
/// canvas (the TUI's convention), for both the top-strip buttons and
/// the keyboard keys.
const RENDER_ZOOM_STEP: f64 = 1.3;
/// The card's preview-image pixel size at a card target width of
/// `target_w`: the default [`CARD_TARGET_W`] renders the historical
/// [`CARD_IMG_W`]×[`CARD_IMG_H`] preview; the size scales linearly
/// with the zoom (keeping the 4:3 preview aspect), so bigger cards
/// get bigger previews. Quantized to whole pixels (the texture cache
/// is keyed by the exact pixel size).
fn card_img_size(target_w: f32) -> (u32, u32) {
    let w = ((CARD_IMG_W as f32 * (target_w / CARD_TARGET_W)).round() as u32).max(32);
    (w, w * CARD_IMG_H / CARD_IMG_W)
}

// Card frame colors (dark theme): neutral outline, hover outline, and
// the selected card's fill + cyan stroke (the TUI's cyan-border
// highlight); section headers in bold gray.
const CARD_STROKE: egui::Color32 = egui::Color32::from_rgb(72, 76, 94);
const HOVER_STROKE: egui::Color32 = egui::Color32::from_rgb(122, 130, 154);
const SELECTED_STROKE: egui::Color32 = egui::Color32::from_rgb(94, 186, 255);
const SELECTED_FILL: egui::Color32 = egui::Color32::from_rgb(38, 54, 76);
const SECTION_COLOR: egui::Color32 = egui::Color32::from_rgb(148, 154, 176);
const SYM_COLOR: egui::Color32 = egui::Color32::from_rgb(128, 134, 156);
const DESC_COLOR: egui::Color32 = egui::Color32::from_rgb(110, 116, 138);

/// The fixed canonical strapwork contact angle (degrees) the islamic
/// strapwork-bands canvas toggle builds its wall map at on the
/// toggle-only path (registry renders, no entry flags). The GUI has no
/// δ input (the canvas is a pure mesh with additive-overlay toggles), so
/// the toggle pins the angle at the girih classic 60° — the ever-clean
/// angle for the two key islamic cards (girih-star-cross, girih-w85) and
/// the standard girih contact angle. This is the canvas twin of the TUI's
/// `--strapwork-bands` mode (which takes δ from `--strapwork DEG`). A
/// pane-opened entry overrides the pin with its own `--strapwork` value
/// ([`GuiApp::strapwork_delta_deg`] — the pane render fix); this const
/// remains the default and the clear-on-exit reset value.
const STRAPWORK_BANDS_GUI_DELTA_DEG: f64 = 60.0;

/// The two modes of the single-pane browser (mirrors the TUI):
/// Browse is the full-window card grid; Render is the full-window
/// canvas of the selected tiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GuiMode {
    Browse,
    Render,
}

pub struct GuiApp {
    pub app: tess_core::App,
    /// Current mode: Browse (full-window grid) or Render (full-window
    /// canvas of the selected tiling).
    mode: GuiMode,
    /// Render mode: the collapsible params/color-mode/symmetry panel
    /// is shown. Expanded by default on every entry to Render (the
    /// user can collapse it; the next entry re-expands it).
    params_open: bool,
    /// Cached render-panel metadata: (tiling id, params fingerprint,
    /// symmetry, periodic basis). Regenerated only when the tiling or its
    /// parameter values change — never per frame — so panel rendering
    /// cannot trigger view-sized tile generation (e.g. Hirschhorn growth).
    meta: Option<Meta>,
    /// The cached canvas result: everything `draw_canvas` paints is
    /// derived from this, so the tiling is only regenerated when the key
    /// changes (tiling, params, viewport, canvas size). Color mode is
    /// read live at paint time and never enters the key.
    render_cache: Option<RenderCache>,
    /// Diagnostics: the number of canvas regenerations (one per cache
    /// miss). Counted so tests can pin the cache behavior — production
    /// only ever increments it.
    render_cache_misses: usize,
    /// The shared browser model (`tess_core::browse`), built once at
    /// startup: one bounded ±10-world-unit probe per tiling, the same
    /// cost the TUI pays for its tab bar.
    tabs: Vec<tess_core::Tab>,
    /// Active tab: position in `TilingCategory::ALL` order.
    active_tab: usize,
    /// Per-tab selection memory: the last-selected tiling id per tab,
    /// so switching back to a tab restores that tab's card (and,
    /// WYSIWYG, the canvas shows it immediately).
    tab_selected: Vec<Option<String>>,
    /// EXPERIMENTAL pane (`tess_core::experimental`): Browse mode shows
    /// the curated entry pane instead of the registry card grid. The
    /// pane is NOT a registry tab: `active_tab` keeps the last registry
    /// tab and the pane never enters `tab_selected`'s indexing domain
    /// (coexistence by construction). Tab/BackTab wrap treats it as the
    /// position trailing all registry pills (the TUI's `switch_tab`);
    /// band clicks set and clear the flag.
    exp_tab: bool,
    /// The pane's cursor: position in `tess_core::experimental::entries()`.
    /// Clamped at paint time; never per-tab memory.
    exp_cursor: usize,
    /// A Render mode opened from the pane: the index of the rendered
    /// entry in `entries()`. `None` = registry-opened (or not rendering).
    /// While Some, `walk_render` walks the ENTRY list (never a registry
    /// tab), the render bar shows a yellow `[EXPERIMENTAL <id>]` marker
    /// beside the tiling name, and leaving keeps `exp_tab` — a
    /// pane-opened render returns to the pane, a registry-opened one
    /// was never in the pane (the TUI's `exp_render` pairing).
    exp_render: Option<usize>,
    /// The last pane open/walk's `--param` failure (the named error
    /// from `tess_core::experimental::apply_pane_params`): `None`
    /// while every override resolved. Set on open/walk (select →
    /// flags → params order), cleared on pane exit and on cursor
    /// moves (a stale error must never caption a different entry),
    /// and rendered in the pane's detail card — the pane captions the
    /// failure, never renders a silent subset.
    exp_param_err: Option<String>,
    /// The search text the active tab was last auto-jumped for. A
    /// different text re-jumps the active tab to the first tab with a
    /// match (the TUI's search behavior); clearing does not jump.
    search_at_jump: String,
    /// (active tab, selected id) at the last scroll-to-visible, so the
    /// scroll happens only when the selection actually changes
    /// (the TUI's `last_highlighted` guard; without it, manual
    /// scrolling would be snapped back on every render).
    last_highlighted: (usize, String),
    /// Lazily built card preview textures, keyed by (id, params-string,
    /// effective preview mode, size). Textures are generated in the draw
    /// pass for visible cards only — generating all 63 up front would
    /// stall the first frame.
    card_textures: HashMap<String, egui::TextureHandle>,
    /// The async tab-load channel (the production [`GuiApp::new_lazy`]
    /// only): `Some(rx)` while the ≈36 s `browse_tabs_with` is still
    /// running on its worker thread, `None` in the synchronous
    /// [`GuiApp::new`] / test path and once the tab list has landed
    /// (consumed by [`GuiApp::poll_async_work`]).
    tabs_rx: Option<std::sync::mpsc::Receiver<(tess_core::Registry, Vec<tess_core::Tab>)>>,
    /// Preview jobs the worker pool is currently rasterizing, keyed
    /// exactly like [`card_textures`]. A key enters on enqueue and
    /// leaves on upload (or when a real preview-mode or card-size
    /// change invalidates it: [`GuiApp::set_preview_mode`] /
    /// [`GuiApp::set_card_target_w_impl`]). A result arriving for a
    /// key NOT in this set is stale (invalidated after send) — it is
    /// dropped, never uploaded, and re-enqueued under the new key on
    /// the card's next visible pass, so nothing is double-generated
    /// and nothing stale reaches the cache.
    in_flight: std::collections::HashSet<String>,
    /// The preview worker pool's per-worker job channels (F1): empty in
    /// tests (card textures stay synchronous there — the headless grid
    /// tests assert on the rasterized image) and until the first
    /// production grid pass; non-empty once the pool is up. The UI
    /// thread holds the N senders and round-robins enqueues across them
    /// ([`GuiApp::preview_rr`]); dropping the app drops every sender,
    /// which disconnects every worker's receiver and the threads exit.
    /// The matching finished-job receiver is [`GuiApp::preview_rx`].
    preview_txs: Vec<std::sync::mpsc::Sender<PreviewJob>>,
    /// Round-robin index for fanning out new jobs across the pool.
    preview_rr: usize,
    preview_rx: Option<std::sync::mpsc::Receiver<(String, egui::ColorImage)>>,
    /// The L2 disk preview store (F2 phase 2): resolved at construction
    /// (`TESS_PREVIEWS_DIR` → a `previews/` at or above the cwd → the
    /// XDG cache fallback; `None` when nothing resolves). Card previews
    /// consult it before live generation ([`GuiApp::preview_texture`]
    /// and the pool workers via [`run_preview_job`]); a canonical hit
    /// downscales to the card size in milliseconds. A default-mode pool
    /// miss self-heals the store in the background. `None` in test
    /// builds, so the headless grid tests keep asserting on the exact
    /// synchronous live-raster bytes (the L2 downscale carries a
    /// documented sub-pixel residual that would drift them).
    preview_store: Option<tess_core::previews::PreviewStore>,
    /// Current card target width for the browse grid (1.0× =
    /// [`CARD_TARGET_W`]). Ctrl+wheel / trackpad pinch (egui's
    /// `zoom_delta` — egui diverts ctrl-scroll away from scrolling, so
    /// the grid never jumps) and the +/- keys scale it, clamped to
    /// [`CARD_W_MIN`, `CARD_W_MAX`]. The preview image scales with it
    /// ([`card_img_size`]); changing it prunes stale texture sizes
    /// ([`GuiApp::prune_card_textures`]).
    card_target_w: f32,
    /// The browser's search text (name/id/description, all tabs).
    /// Kept in GuiApp rather than `app.search` because the TUI and the
    /// tess-core App.search filter on different fields.
    search: String,
    /// Diagnostics for the headless geometry test: the card rects
    /// allocated by the last `draw_card_grid` pass (cleared at its top,
    /// pushed per card), plus the column width `col_w` that pass used.
    /// Production code never reads these — the `allow(dead_code)` keeps
    /// the 0-warning bar outside `cfg(test)` (the UI-1 precedent).
    #[cfg_attr(not(test), allow(dead_code))]
    card_rects: Vec<egui::Rect>,
    #[cfg_attr(not(test), allow(dead_code))]
    card_grid_col_w: f32,
    /// The column count and available width recorded by the last
    /// `draw_card_grid` pass — the count feeds the tab-band card-size
    /// label, the width is the baseline the `−`/`+` card-size controls
    /// step from (one column per press, always a visible reflow).
    /// Zero avail = no grid drawn yet (the controls no-op). Both are
    /// read live from the recorded pass, so a window resize between
    /// passes makes the first post-resize step land on the old
    /// geometry once; the next press self-corrects.
    card_grid_cols: usize,
    card_grid_avail: f32,
    /// The canvas rect of the last Render pass — the zoom buttons'
    /// anchor (its center), so button zoom keeps the view centered the
    /// way keyboard zoom does. `None` before the first canvas pass
    /// (zoom then anchors at the viewport center).
    canvas_rect: Option<egui::Rect>,
    /// The viewport zoom the app was constructed with — the 100%
    /// baseline for the zoom label and its click-to-reset.
    zoom_default: f64,
    /// The About panel is open: app name + version, the data
    /// attributions rendered content draws on, and the pointer at the
    /// per-tiling source docs. Toggled by the Shift+H key and the
    /// title-bar About button; closed by Shift+H again or the panel's
    /// × button (lowercase `h` belongs to the Browse cursor — the
    /// G4 walk, see [`GuiApp::browse_keys`]). Purely an overlay — it
    /// enters no RenderKey/cache key.
    about_open: bool,
    /// The Browse preview color mode override (the preview band's mode
    /// selector): `None` = each card previews in its tiling's own
    /// default preview mode (the historical behavior); `Some(m)` =
    /// every preview renders in `m`. One shared state with the Render
    /// detail selector — both selectors write through
    /// [`GuiApp::set_preview_mode`], which also drives `app.color_mode`
    /// (the canvas's live mode), so Browse→Render and Render→Browse
    /// stay in sync. `select_id` resets `app.color_mode` to the
    /// selected tiling's default (the tess-core App behavior the TUI
    /// shares); while an override is set, the GUI re-applies it at
    /// every selection so an explicit choice sticks across card clicks
    /// until the band's `default` clears it.
    preview_mode: Option<ColorMode>,
    /// Render-canvas toggle: highlight reflected (mirror-image) tiles in a
    /// lightened accent of their own mode color — the canvas twin of the
    /// TUI's `f` key and the export's `--highlight-reflected` (Landing B).
    /// Off paints byte-identically to the pre-Landing-B canvas.
    highlight_reflected: bool,
    /// Render-canvas toggle: outline the aperiodic family cards' large
    /// tiles (all hats / all spectres / turtle prototile cells) in the
    /// orange accent — the canvas twin of the TUI's `o` key and the
    /// export's `--large-tile-outline`. Off adds no shape at all.
    large_tile_outline: bool,
    /// Render-canvas toggle: per-tile identity marks on the isohedral
    /// cards (aspect-class glyphs + edge-pair arrows) — the canvas twin of
    /// the TUI's `m` key and the export's `--tile-marks`. Built through the
    /// same [`Tiling::tile_marks`](tess_core::tiling::Tiling::tile_marks)
    /// hook the SVG renderer consumes — one identity model, two renderers —
    /// and painted as open polylines trailing every grout line. Off adds no
    /// shape at all; non-isohedral cards emit an empty list.
    tile_marks: bool,
    /// Render-canvas toggle: prototile-inset overlay for the 14 shaped
    /// Nonperiodic cards (D4's `--prototile-insets` in the canvas
    /// vocabulary) — inside each parent tile, the substitution children's
    /// outlines at child scale. Built through the same
    /// [`Tiling::prototile_insets`](tess_core::tiling::Tiling::prototile_insets)
    /// hook the SVG renderer consumes — one dissection model, two
    /// renderers — and painted as violet closed polylines inside every
    /// grout line. Off adds no shape at all; degenerate / non-shape cards
    /// emit an empty list.
    prototile_insets: bool,
    /// Render-canvas toggle: the Kaplan §3.7 decoration styles
    /// (`--decoration STYLE`) — the two-tone decoration render built
    /// from the wall map (papers faces/bands/side-lines/breaks/patches/
    /// over-lines via the same [`tess_core::strapwork::plan_decoration`]
    /// — or `plan_decoration_medallion` when the fused weave layer rides —
    /// the same [`tess_core::svg::face_paint_rgb`] TwoTone law the SVG
    /// export consumes). Replaces the bands Fill twin (never stacked
    /// with it — the two are mutually exclusive per the export's own
    /// law). Off adds no shape at all.
    decoration: Option<tess_core::strapwork::Decoration>,
    /// Render-canvas toggle: the `--medallion-weave` fused third layer —
    /// the suppressed medallion footprint + record chord segments fused
    /// into the wall map (`tess_tilings::medallion::weave::fused_weave`).
    medallion_weave: bool,
    /// Render-canvas toggle: the declared interstitial secondary
    /// (`--interstitial-weave plain:<deg>|star:<deg>`) — the raw token,
    /// parsed at the canvas into the engine's InterstitialSel.
    interstitial_weave: Option<String>,
    /// Render-canvas toggle: the §22e motif layer (`--motif NAME`) —
    /// raw `22e` | `aa`, the render-time carrier check happens in the
    /// wall-map dispatch.
    motif: Option<String>,
    /// Render-canvas toggle: the δ-free construction render
    /// (`--construction-lines`) — the medallion chord layer as full
    /// supporting lines, class-filtered, δ-free by design.
    construction_lines: bool,
    /// The construction-lines orientation-class set
    /// (`--construction-classes`) — `None` when the flag is absent (the
    /// export uses [`tess_core::construction::DEFAULT_CLASSES`]).
    construction_classes: Option<Vec<u8>>,
    /// Render-canvas toggle: the C5 certified-symmetry overlay
    /// (`--symmetry-overlay`) — derived from the rendered patch at the
    /// fused wall map's share of the geometry (periodic tilings only;
    /// an aperiodic tiling yields a silent no-op per the export's law).
    symmetry_overlay: bool,
    /// Render-canvas toggle: the C1 vertex-figure-class orbit dots
    /// (`--vertex-orbits`) — one filled dot per vertex per orbit.
    vertex_orbits: bool,
    /// Render-canvas toggle: the centered dual pair (`--dual-overlay`) —
    /// the primal tiles plus the centroid dual, painted as a second mesh
    /// pass with the walls painted once on top.
    dual_overlay: bool,
    /// Render-canvas toggle: the fused wall map's contact angle as a
    /// pane-carried `Option<f64>` (the export's `--strapwork` value).
    /// Distinct from [`Self::strapwork_delta_deg`] — the latter is the
    /// bands twin's *default-or-override* pin, always `Some`; this is
    /// `None` in the toggle-only path (no pane flags). The wall-map
    /// dispatch reads this to decide whether a wall map is built at all.
    strapwork: Option<f64>,
    /// Render-canvas toggle: the islamic-scoped strapwork mode's face
    /// paint (M245's `--strapwork-bands` in the canvas vocabulary) — the
    /// wall map's face classes as closed polygons under the pane-set
    /// palette ([`Self::strapwork_palette`]; classic = the restrained
    /// islamic 3-tone: class 0 = star lapis, class 1 = petal ochre,
    /// else = background). The wall map is built at the pane-set
    /// contact angle [`Self::strapwork_delta_deg`] (toggle-only path:
    /// the canonical [`STRAPWORK_BANDS_GUI_DELTA_DEG`]; a pane-opened
    /// entry: the entry's own `--strapwork` value). Scoped to
    /// islamic-family cards
    /// via `tess_tilings::families::classify_into`; on any other card the
    /// toggle refuses honestly through the canvas `result.message`
    /// channel instead of painting. `plan_decoration`'s own gates
    /// (odd-degree vertices → `DecorationError`) surface the same honest
    /// canvas error on the 33 never-clean cards — never a silent
    /// 2-tone render. Off adds no shape at all (byte-identical canvas).
    strapwork_bands: bool,
    /// The strapwork wall-map contact angle the canvas bands twin
    /// builds at. The toggle-only path (registry renders, no entry
    /// flags) pins the canonical [`STRAPWORK_BANDS_GUI_DELTA_DEG`] —
    /// the pre-fix behavior, kept for back-compat. A pane-opened entry
    /// overrides it with the entry's own `--strapwork` value (the pane
    /// render fix: the entry's angle reaches the canvas bands twin).
    /// Pane-set only — the canvas has no δ input of its own.
    strapwork_delta_deg: f64,
    /// The bands face-paint taxonomy: `classic` is the shipped M245
    /// rule (the toggle-only path, kept for back-compat); a pane-opened
    /// entry carries its own `--palette` mode here (the pane render
    /// fix: `--palette invert` is no longer silently lost). Pane-set
    /// only — the canvas has no palette input of its own.
    strapwork_palette: tess_core::svg::Palette,
    /// Diagnostics for the headless selector test: each preview-band
    /// mode label's `(mode, rect)` recorded by the last
    /// `draw_preview_mode_row` pass (`None` = the `default` label).
    /// Production code never reads these — the `allow(dead_code)`
    /// keeps the 0-warning bar outside `cfg(test)` (the card_rects
    /// precedent).
    #[cfg_attr(not(test), allow(dead_code))]
    preview_mode_rects: Vec<(Option<ColorMode>, egui::Rect)>,
    /// G2a — the GUI twin of the export's `--center`: the raw `X,Y`
    /// text of the render bar's center field, sitting next to the
    /// canvas. Applied only through [`GuiApp::apply_center_input`],
    /// which writes `app.viewport.center` directly (pan semantics) —
    /// never `select_id` / `reset_view` / the `default_view_center`
    /// hook (the M220 invariant: only `App::new` and `⟲ reset`
    /// re-seed the camera). Enter while the field is focused, or the
    /// adjacent `set` button, are the two commit paths.
    center_input: String,
    /// Diagnostics for the headless center-control test: the `set`
    /// button's rect recorded by the last render-bar pass (the
    /// `card_rects` precedent — production never reads it).
    #[cfg_attr(not(test), allow(dead_code))]
    center_set_rect: Option<egui::Rect>,
}

/// What determines the canvas `TilingResult`: the tiling id, the
/// parameter fingerprint (every current parameter value, `|id=value`),
/// the viewport (center + zoom), the canvas size, and the strapwork-bands
/// toggle plus the experimental wall-map / overlay flags. Two frames with
/// equal keys draw identical geometry, so `draw_canvas` only regenerates
/// on a real change. Color mode is deliberately excluded: painting reads
/// it live every frame and it never affects the generated geometry. The
/// strapwork-bands toggle IS included (unlike the other paint-time
/// toggles) because the decoration plan it drives is expensive (wall map
/// + `plan_decoration`) and is therefore computed once per cache
/// regeneration and stored on the [`RenderCache`] — the toggle must be a
/// distinct key so a flip recomputes the plan rather than reusing a
/// stale one. The same reasoning applies to the experimental flags: the
/// fused wall map / decoration plan / dual generation they drive are
/// computed once per regeneration and stored on the [`RenderCache`].
/// (The class-(a) paint-time toggles — highlight_reflected,
/// large_tile_outline, tile_marks, prototile_insets — stay out: they are
/// cheap and read fresh every frame.)
#[derive(Clone, Debug, PartialEq)]
struct RenderKey {
    id: String,
    params: String,
    center_x: f64,
    center_y: f64,
    zoom: f64,
    w: u32,
    h: u32,
    strapwork_bands: bool,
    /// The bands twin's contact angle (geometry — a δ change re-plans).
    strapwork_delta_deg: f64,
    /// The fused wall-map contact angle (`--strapwork`; geometry —
    /// a δ change re-plans the wall map). Distinct from
    /// `strapwork_delta_deg`, which is the bands twin's default-or-override
    /// pin.
    strapwork: Option<f64>,
    /// The decoration style (`--decoration`; geometry via the walls + plan).
    decoration: Option<tess_core::strapwork::Decoration>,
    /// The `--medallion-weave` fused third layer toggle.
    medallion_weave: bool,
    /// The declared interstitial secondary token (`--interstitial-weave`).
    interstitial_weave: Option<String>,
    /// The §22e motif layer token (`--motif`).
    motif: Option<String>,
    /// The δ-free construction render toggle (`--construction-lines`).
    construction_lines: bool,
    /// The construction-lines orientation-class set
    /// (`--construction-classes`).
    construction_classes: Option<Vec<u8>>,
    /// The C5 certified-symmetry overlay toggle (`--symmetry-overlay`).
    symmetry_overlay: bool,
    /// The C1 vertex-orbit dots toggle (`--vertex-orbits`).
    vertex_orbits: bool,
    /// The centered-dual-pair toggle (`--dual-overlay`).
    dual_overlay: bool,
}

/// The cached canvas result. Stored so the canvas repaints the same
/// geometry instead of regenerating on every frame; `render_cache_misses`
/// counts the regenerations. `strapwork` is `Some` only when the
/// `strapwork_bands` toggle is on (matching the key) — the islamic
/// decoration plan (or the honest refusal string) computed once per
/// regeneration.
struct RenderCache {
    key: RenderKey,
    result: tess_core::TilingResult,
    strapwork: Option<std::result::Result<tess_core::strapwork::DecorationPlan, String>>,
    /// The experimental wall-map / overlay / decoration / dual state,
    /// computed once per regeneration (the walls + medallion context are
    /// shared by the bands twin and the decoration pass — one wall map,
    /// one decoration model, two renderers, like the CLI). `None` when
    /// no experimental flag is on — the canvas is byte-identical to the
    /// pre-experimental state.
    exp: Option<ExpCache>,
}

/// The per-regeneration experimental render state: the fused wall map
/// (or the named refusal), the two overlay derivations, the decoration
/// plan (or the named refusal), and the dual tiles (or the named
/// refusal). Mirrors the CLI export's dispatch (`crates/tess-tui/src/main.rs`)
/// one-for-one.
struct ExpCache {
    /// The fused wall map (`Ok`) or the named refusal to surface on the
    /// canvas (`Err`) — the canvas twin of the export's exit-1.
    /// `med: None` = no medallion layer declared (the plain two-layer
    /// map). Reconstructed as [`MedallionContext`] at paint time via
    /// [`OwnedMed::ctx`] — no lifetime is stored.
    walls: std::result::Result<tess_tilings::medallion::weave::FusedWeave, String>,
    /// The C5 certified-symmetry overlay (`Some` only when the flag is
    /// on; an aperiodic tiling yields `None` per the export's law).
    overlay: Option<tess_core::symmetry::overlay::SymmetryOverlay>,
    /// The C1 vertex-figure-class orbit dots (`Some` only when the flag
    /// is on — possibly an empty vec on a degenerate tile set).
    orbits: Option<Vec<tess_core::svg::VertexOrbit>>,
    /// The decoration plan (`Some` only when `decoration` is set):
    /// `Ok` = the plan to paint; `Err` = the named refusal string.
    decoration: Option<std::result::Result<tess_core::strapwork::DecorationPlan, String>>,
    /// The dual overlay's generated tiles (`Some` only when
    /// `dual_overlay` is set): `Ok` = the dual's tiles; `Err` = the
    /// named refusal string (card not dualizable / degenerate dual).
    dual: Option<std::result::Result<Vec<tess_core::Tile>, String>>,
}

/// Region-independent metadata shown in the side panel.
struct Meta {
    key: String,
    symmetry: tess_core::SymmetryMeta,
    periodic: Option<[tess_core::Vec2; 2]>,
}

/// Layout fingerprint of a polygon's vertex list: equal exactly when two
/// vertex lists are direct-similar images of each other with the index
/// correspondence i↔i — same polygon up to translation, uniform scale,
/// and rotation, starting at the same structural vertex and traversed
/// the same way. This is the condition under which one triangulation's
/// index triples are valid for the other polygon, so it is what the
/// GUI's per-prototile triangulation cache must key on.
///
/// Computed from the complex ratios `(v_i − v_0) / (v_1 − v_0)` for
/// i ≥ 2 (invariant under translation/rotation/scale; quantized to
/// 1e-6 and FNV-1a-hashed). Cyclic shifts start the ratios at a
/// different vertex and mirrors conjugate them (imaginary part flips),
/// so both get distinct fingerprints — their index triples must not be
/// shared.
fn layout_fingerprint(pts: &[tess_core::Vec2]) -> u64 {
    let quant = |v: f64| -> i64 {
        if v.is_finite() {
            (v * 1.0e6).round() as i64
        } else {
            i64::MAX
        }
    };
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    let fold = |h: &mut u64, q: i64| {
        for b in q.to_le_bytes() {
            *h = (*h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    };
    fold(&mut h, pts.len() as i64);
    if pts.len() < 3 {
        return h;
    }
    let (ax, ay) = (pts[1].x - pts[0].x, pts[1].y - pts[0].y);
    let den = ax * ax + ay * ay;
    if den <= 0.0 || den.is_nan() {
        // Degenerate first edge (the generators never emit one): fall
        // back to raw quantized coordinates — still deterministic.
        for p in pts {
            fold(&mut h, quant(p.x));
            fold(&mut h, quant(p.y));
        }
        return h;
    }
    for p in &pts[2..] {
        let (bx, by) = (p.x - pts[0].x, p.y - pts[0].y);
        // (b + i·b') / (a + i·a'): real and imaginary parts of the
        // complex quotient — a pure rotation cancels, so rotated copies
        // of one layout hash equal while cyclic shifts do not.
        fold(&mut h, quant((bx * ax + by * ay) / den));
        fold(&mut h, quant((by * ax - bx * ay) / den));
    }
    h
}

/// Endpoints of the segment of the infinite line (point `p`, unit
/// direction `u`) that crosses the axis-aligned `bbox` — `None` when the
/// intersection has zero length (the derivation already drops such
/// lines; the guard is belt-and-braces). A private copy of the CLI's
/// `line_bbox_endpoints` (`tess_core::svg`) — the same slab-clamp law,
/// so the canvas's overlay mirrors and glides clip exactly like the
/// export's.
fn line_bbox_endpoints(p: tess_core::Vec2, u: tess_core::Vec2, bbox: &tess_core::BBox) -> Option<(tess_core::Vec2, tess_core::Vec2)> {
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

// ---------------------------------------------------------------------------
// Pure browser logic (the egui-free core of the tab/card browser; the TUI
// has its own copies of the equivalent decisions). These are unit-tested
// below without constructing any egui types.
// ---------------------------------------------------------------------------

/// Case-insensitive card search over name, id, and description — the
/// same three fields the TUI search filters on. An empty (whitespace)
/// query matches everything.
fn search_matches(card: &tess_core::CardMeta, query: &str) -> bool {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    card.name.to_lowercase().contains(&q)
        || card.id.to_lowercase().contains(&q)
        || card.description.to_lowercase().contains(&q)
}

/// Number of cards in `tab` matching `query`.
fn tab_match_count(tab: &tess_core::Tab, query: &str) -> usize {
    tab.cards.iter().filter(|c| search_matches(c, query)).count()
}

/// Index (position in `TilingCategory::ALL` order) of the first tab
/// with at least one match for `query`; `None` for an empty query or
/// when nothing matches anywhere.
fn first_matching_tab(tabs: &[tess_core::Tab], query: &str) -> Option<usize> {
    if query.trim().is_empty() {
        return None;
    }
    tabs.iter().position(|t| t.cards.iter().any(|c| search_matches(c, query)))
}

/// One maximal run of a card list sharing one `section_key`.
/// `header` is `""` for runs without a header: cards in tabs with no
/// sections, and cards without the declared facts behind their tab's
/// sections (e.g. a Wallpaper card with no declared group).
struct CardSection<'a> {
    header: &'static str,
    cards: &'a [tess_core::CardMeta],
}

/// Split a card list into maximal runs of equal
/// [`tess_core::section_key`], in first-appearance order. On the
/// Wallpaper tab this yields the crystal-system sections
/// (oblique/rectangular/centered/square/hexagonal, in that order); on
/// the Laves tab it yields the three rank bands (self-dual regulars &
/// Catalan duals, isohedral variants, 2-uniform duals); every other
/// tab is a single headerless run. `tab_category` is the tab the
/// cards are displayed in — the section key is a property of the
/// (tab, card) pair, since the Wallpaper tab's cards are secondary
/// members whose primary category is their own family.
fn sectionize<'a>(
    tab_category: tess_core::TilingCategory,
    cards: &'a [tess_core::CardMeta],
) -> Vec<CardSection<'a>> {
    let mut out: Vec<CardSection<'a>> = Vec::new();
    let mut i = 0;
    while i < cards.len() {
        let key = tess_core::section_key(tab_category, &cards[i]);
        let mut j = i + 1;
        while j < cards.len() && tess_core::section_key(tab_category, &cards[j]) == key {
            j += 1;
        }
        out.push(CardSection { header: key, cards: &cards[i..j] });
        i = j;
    }
    out
}

/// The card to select when (re-)entering a tab: the remembered
/// selection if it is still in the tab, else the first card, else
/// `None` (empty tab — the caller keeps the current selection).
fn entry_selection(tab: &tess_core::Tab, remembered: Option<&str>) -> Option<&'static str> {
    if let Some(r) = remembered {
        if tab.card_index_of(r).is_some() {
            return Some(tab.cards[tab.card_index_of(r).unwrap()].id);
        }
    }
    tab.cards.first().map(|c| c.id)
}

/// Responsive column count for the browse grid: how many `card_w`-wide
/// columns fit in `width` — fully dynamic, with no upper bound (`card_w`
/// is the squash floor: wider windows get more columns, not ever
/// wider cards); at least one (a very narrow window still shows a
/// single column). Pure, unit-tested.
fn columns_for_width(width: f32, card_w: f32) -> usize {
    let raw = if width.is_finite() && card_w.is_finite() && card_w > 0.0 {
        (width / card_w).floor() as usize
    } else {
        1
    };
    raw.max(1)
}

/// The card target width that lays the grid out as exactly `cols`
/// columns at `avail` — the inverse of [`columns_for_width`] taken at
/// the regime's upper edge (`avail/cols` floors back to `cols`); a
/// relative epsilon guards the f32 division from rounding one ulp
/// below the count. Column-count stepping (the `−`/`+` buttons and
/// keys) lands the target exactly here, so every step reflows the grid
/// visibly — unlike raw width steps, which sit invisible inside a
/// column regime. Pure, unit-tested.
fn card_target_for_cols(avail: f32, cols: usize) -> f32 {
    if cols == 0 {
        return CARD_W_MIN;
    }
    avail / cols as f32 * (1.0 - 1e-5)
}

/// Column width for a browse grid of `cols` columns given `avail`
/// available width: budget the inter-column spacing and split the
/// rest among the columns. Each card's outer rect (the grid cell,
/// [`card_outer_w`]) is exactly this wide, so the grid's total width
/// `cols·col_w + (cols−1)·spacing` equals `avail` — the grid fills
/// the window width exactly instead of overflowing. Pure,
/// unit-tested.
fn card_col_w(avail: f32, cols: usize, spacing: f32) -> f32 {
    if cols == 0 {
        return 0.0;
    }
    ((avail - (cols - 1) as f32 * spacing) / cols as f32).max(0.0)
}

/// The card's inner ui width for a `col_w`-wide column: the column
/// minus the frame's two inner margins. Constraining the inner ui to
/// this width makes the frame's outer rect — which egui computes as
/// inner + 2·margin — exactly `col_w` (the inverse of
/// [`card_col_w`]'s budget), so no card is wider than its column.
/// Pure, unit-tested.
fn card_inner_w(col_w: f32, margin: f32) -> f32 {
    (col_w - 2.0 * margin).max(0.0)
}

/// The card frame's outer (grid-cell) width for an inner ui width:
/// the inner width plus the frame's two inner margins — the inverse
/// of [`card_inner_w`] (for widths not clamped at zero). Used by the
/// width-math unit tests; the production path consumes
/// [`card_inner_w`] directly.
#[allow(dead_code)] // only the unit tests reference this inverse
fn card_outer_w(inner_w: f32, margin: f32) -> f32 {
    inner_w + 2.0 * margin
}

/// Next card index when walking `step` (±1; any integer wraps the
/// same way) from `cur` in a tab of `n` cards — the TUI's render-mode
/// prev/next. `None` for an empty tab; a missing or out-of-range
/// `cur` starts at the first card.
fn walk_index(n: usize, cur: Option<usize>, step: i32) -> Option<usize> {
    if n == 0 {
        return None;
    }
    let cur = cur.unwrap_or(0).min(n - 1) as i32;
    Some(((cur + step).rem_euclid(n as i32)) as usize)
}

/// The `1`–`9`/`0` tab-jump table (G5, the TUI's Browse digits mirrored
/// at `app_ui.rs` `handle_key`: `'1'..='9' → c − '1'`, `'0' → 9`). Tabs
/// past the tenth have no digit — the same ceiling the TUI keeps (since
/// M254 the eleventh and twelfth are click/walk only), and the reason
/// the lookup is a table rather than arithmetic on the key.
const BROWSE_TAB_KEYS: [(egui::Key, usize); 10] = [
    (egui::Key::Num1, 0),
    (egui::Key::Num2, 1),
    (egui::Key::Num3, 2),
    (egui::Key::Num4, 3),
    (egui::Key::Num5, 4),
    (egui::Key::Num6, 5),
    (egui::Key::Num7, 6),
    (egui::Key::Num8, 7),
    (egui::Key::Num9, 8),
    (egui::Key::Num0, 9),
];

/// The explicit id of the Browse search field: the `/` key focuses it
/// through [`egui::Memory::request_focus`] without knowing its rect,
/// and the headless focus test asserts exactly this id.
fn browse_search_id() -> egui::Id {
    egui::Id::new("browse-search")
}

/// The explicit id of the G2a render-bar center field, so the headless
/// Enter-commit test can focus it the same way `/` focuses the search
/// field.
fn center_input_id() -> egui::Id {
    egui::Id::new("center-input")
}

/// The G2a center-field parse — the CLI `--center` shape: split on the
/// first comma, both components finite `f64` (mirrors the `tess-tui`
/// parse: `split_once(',')` + `finite()`). GUI-only refinement: each
/// side is trimmed, because a text box collects stray spaces the
/// argv never sees. `None` = malformed or non-finite — the caller
/// keeps the current center.
fn parse_center_input(s: &str) -> Option<(f64, f64)> {
    let (x, y) = s.split_once(',')?;
    let x: f64 = x.trim().parse().ok()?;
    let y: f64 = y.trim().parse().ok()?;
    (x.is_finite() && y.is_finite()).then_some((x, y))
}

/// The shared color-mode selector row: all eleven modes in
/// [`ColorMode::ALL`] order as selectable labels, `Some(current)`
/// highlighting the active one, optionally led by a `default` label
/// (option `None`) — the Browse band's "follow each tiling's own
/// default" choice. Both mode-selection sites draw through here — the
/// Render detail panel and the Browse preview band — so the option
/// list and click semantics cannot drift; each caller applies the
/// clicked option through [`GuiApp::set_preview_mode`], the single
/// state funnel (canvas `app.color_mode` + preview override together).
/// Returns each option's `(mode, rect, clicked)`; the rects feed the
/// headless click test (the `card_rects` precedent).
fn mode_selector_row(
    ui: &mut egui::Ui,
    current: Option<ColorMode>,
    include_default: bool,
) -> Vec<(Option<ColorMode>, egui::Rect, bool)> {
    let mut out = Vec::with_capacity(ColorMode::ALL.len() + 1);
    ui.horizontal(|ui| {
        if include_default {
            let r = ui.selectable_label(current.is_none(), "default");
            out.push((None, r.rect, r.clicked()));
        }
        for m in ColorMode::ALL {
            let r = ui.selectable_label(current == Some(m), m.label());
            out.push((Some(m), r.rect, r.clicked()));
        }
    });
    out
}

/// Card-preview cache key: (id, params-string, effective preview mode,
/// size). The mode is part of the key so a preview-band mode change
/// regenerates the textures (the old keys simply miss; the stale ones
/// are dropped in [`GuiApp::set_preview_mode`]). The size stays the
/// last segment — [`GuiApp::set_card_target_w_impl`] prunes on its
/// `|WxH` suffix.
fn card_key(id: &str, params: &str, mode: ColorMode, w: u32, h: u32) -> String {
    format!("{id}|{params}|{}|{w}x{h}", mode.label())
}

/// `glb-binary-n7` id — the only tiling whose card preview changes.
const GLB_BINARY_N7_ID: &str = "glb-binary-n7";
/// Preview-only depth pin for `glb-binary-n7` (see `preview_params`).
const GLB_BINARY_N7_PREVIEW_DEPTH: i64 = 3;

/// The params the card preview actually renders with: the tiling
/// defaults, except for `glb-binary-n7`, whose preview is pinned to
/// depth 3 (the same cap the e01fc76 scale override enforced, now via
/// the tiling's own `depth` param). Everything else (probe, window
/// derivation, all other tilings) renders exactly as before.
fn preview_params(default_params: &ParamSet, tiling_id: &str) -> ParamSet {
    if tiling_id != GLB_BINARY_N7_ID {
        return default_params.clone();
    }
    let mut p = default_params.clone();
    p.set(
        tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID,
        ParamValue::Int(GLB_BINARY_N7_PREVIEW_DEPTH),
    );
    p
}

/// The params-string of the values the card preview actually renders
/// with — the cache key's params component. Same declaration-order
/// format as the former `default_params_str`, but carrying the
/// overridden value for `glb-binary-n7`.
fn preview_params_str(specs: &[ParamSpec], params: &ParamSet) -> String {
    specs
        .iter()
        .map(|s| {
            let v = params.get(s.id).unwrap_or_else(|| s.default_value());
            format!("{}={}", s.id.as_str(), v.display())
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The preview worker pool's size (F1): card previews rasterize on
/// these threads in parallel, so the first grid pass never blocks the
/// first paint. 8 fills a visible band of ~11-16 cards in a few
/// waves on a multi-core machine without starving the UI thread
/// (each job is single-threaded tess-core work).
const PREVIEW_WORKERS: usize = 8;

/// One preview job in the worker pool's queue. The key is the exact
/// [`card_key`] — `(id, params, effective preview mode, size)` — so it
/// carries everything the pipeline needs, and the invalidation
/// invariant rides on it: a job whose key is no longer in
/// [`GuiApp::in_flight`] when it arrives (invalidated by a mode or
/// size change after the send) is dropped, never uploaded, and the
/// card re-enqueues under the fresh key on its next visible pass.
struct PreviewJob {
    key: String,
    id: &'static str,
    mode: ColorMode,
    w: u32,
    h: u32,
    /// The effective params string (the L2 store's key component — the
    /// same declaration-order format `tess-tui warm` stores under, via
    /// the M279 `params_segment` law). Carried on the job so the worker
    /// can try the L2 disk store before any live generation (F2 phase 2).
    params_str: String,
}

/// The preview pixel pipeline, shared by the synchronous path
/// ([`GuiApp::preview_texture`]) and the worker pool: ±10-unit probe
/// → preview window → shrink-retry → ramp → raster → `ColorImage`.
/// Pure tess-core work — no egui `Context` — so it runs on any thread:
/// the synchronous path loads the resulting image in-frame, the
/// workers send it over the pool channel and [`GuiApp::poll_async_work`]
/// uploads it in-frame. The `glb-binary-n7` depth pin rides in via
/// [`preview_params`], exactly as in the synchronous path.
fn preview_image(
    registry: &tess_core::Registry,
    id: &str,
    mode: ColorMode,
    w: u32,
    h: u32,
) -> egui::ColorImage {
    preview_image_with_params(registry, id, None, mode, w, h)
}

/// [`preview_image`] with an optional param-set override: the pane's
/// detail thumbnail renders its entry's `--param` overrides (the
/// 2026-12-06 consolidation carriers) instead of the card defaults;
/// `None` keeps the plain-defaults path byte-identical for every
/// card-grid preview and worker job.
fn preview_image_with_params(
    registry: &tess_core::Registry,
    id: &str,
    override_params: Option<&ParamSet>,
    mode: ColorMode,
    w: u32,
    h: u32,
) -> egui::ColorImage {
    let tiling = registry.get(id).expect("card id must be registered");
    let params = match override_params {
        Some(p) => p.clone(),
        None => ParamSet::default_for(tiling.params()),
    };
    let preview_params = preview_params(&params, tiling.id());
    let aspect = f64::from(w) / f64::from(h.max(1));
    let probe = tiling.generate(&params, &tess_core::Query {
        region: tess_core::BBox::new(
            tess_core::Vec2::new(-10.0, -10.0),
            tess_core::Vec2::new(10.0, 10.0),
        ),
    });
    let mut window = tess_core::app::preview_window(
        probe.periodic,
        tess_core::app::mean_tile_side(&probe.tiles),
        aspect,
    );
    let mut result = tiling.generate(&preview_params, &tess_core::Query { region: window });
    let mut shrink = 0.4;
    while result.message.is_some() && shrink > 0.05 {
        let cx = (window.min.x + window.max.x) / 2.0;
        let cy = (window.min.y + window.max.y) / 2.0;
        let hx = (window.max.x - window.min.x) / 2.0 * shrink;
        let hy = (window.max.y - window.min.y) / 2.0 * shrink;
        window = tess_core::BBox::new(
            tess_core::Vec2::new(cx - hx, cy - hy),
            tess_core::Vec2::new(cx + hx, cy + hy),
        );
        result = tiling.generate(&preview_params, &tess_core::Query { region: window });
        shrink *= 0.4;
    }
    // Ramp selection, once per mode (mirroring `paint::tile_rgb`'s
    // match): the fixed 8-entry rainbow-only map was hazard 2 —
    // every non-rainbow mode rendered rainbow. Each mode shades
    // from its own categorical ramp; `Single`(→`Proto` fallback)/
    // `Pattern`/`Proto`/`Shape` fall back to the shared rainbow
    // `PALETTE`.
    let ramp: &[u32] = match mode {
        ColorMode::Gray => &paint::GRAY_PALETTE,
        ColorMode::PatternGray => &paint::PATTERN_GRAY_PALETTE,
        ColorMode::Role => &paint::ROLE_PALETTE,
        ColorMode::Metatile => &paint::METATILE_PALETTE,
        ColorMode::Orientation => &paint::ORIENTATION_PALETTE,
        ColorMode::Level => &paint::LEVEL_PALETTE,
        ColorMode::Orbit => &paint::ORBIT_PALETTE,
        _ => &paint::PALETTE,
    };
    // Identity palette with one entry per slot of the selected
    // ramp: raster outputs a slot index in `0..ramp.len()` and the
    // pixel loop maps it through the ramp.
    let identity: Vec<u8> = (0..ramp.len()).map(|i| i as u8).collect();
    let raster = if result.tiles.is_empty() {
        None
    } else {
        Some(tess_core::raster::raster(
            &result.tiles,
            &window,
            w,
            h,
            mode,
            &identity,
        ))
    };
    let (br, bgr, bb) = paint::rgb(paint::BORDER);
    let (ar, ag, ab) = paint::rgb(paint::BACKGROUND);
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = raster
                .as_ref()
                .map_or(tess_core::raster::GAP, |r| r.at(x, y));
            let (r, g, b) = match idx {
                tess_core::raster::BORDER => (br, bgr, bb),
                tess_core::raster::GAP => (ar, ag, ab),
                i => paint::rgb(ramp[i as usize]),
            };
            let o = ((y * w + x) as usize) * 4;
            pixels[o] = r;
            pixels[o + 1] = g;
            pixels[o + 2] = b;
            pixels[o + 3] = 255;
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels)
}

/// The L2 disk-store read path for card previews (F2 phase 2): load the
/// canonical 480×480 preview for `(id, params_str, mode)` from the
/// store, derive the caller's law window from the stored *unshrunk*
/// `half0` at the caller's aspect (the same law
/// [`tess_core::app::preview_window`] applies — the probe is replaced
/// by the stored law half, which is why a hit needs no generate at all),
/// [`tess_core::previews::downscale`] it to exactly `w`×`h`, and map
/// the class indices through the same per-mode ramp as
/// [`preview_image`] (via `tess_core::previews::ramp_for_mode`, the
/// documented mirror of that match).
///
/// Returns `None` at any step that cannot be served from the store —
/// absent/stale/corrupt file, aspect outside the canonical coverage
/// range, or a shrunken canonical window — so the caller falls back to
/// live generation unchanged. The fill-index map clamps to the ramp's
/// last slot exactly like `raster::palette_slot`: the canonical raster
/// was rasterized with the 9-entry identity palette, so its fill values
/// are `min(class, 8)` and a short ramp (8- or 4-entry modes) must
/// clamp too — the live path is already clamped for the same reason.
fn preview_image_from_store(
    store: &tess_core::previews::PreviewStore,
    id: &str,
    params_str: &str,
    mode: ColorMode,
    w: u32,
    h: u32,
) -> Option<egui::ColorImage> {
    let canon = store.load(id, params_str, mode)?;
    if w == 0 || h == 0 {
        return None;
    }
    let a = f64::from(w) / f64::from(h);
    let h0 = canon.half0;
    let (hx, hy) = if a >= 1.0 {
        (h0 * a, h0)
    } else {
        (h0, h0 / a)
    };
    let law = tess_core::BBox::new(
        tess_core::Vec2::new(-hx, -hy),
        tess_core::Vec2::new(hx, hy),
    );
    let small =
        tess_core::previews::downscale(&canon.raster, &canon.window, &law, w, h)?;
    let ramp = tess_core::previews::ramp_for_mode(mode);
    let (br, bgr, bb) = paint::rgb(paint::BORDER);
    let (ar, ag, ab) = paint::rgb(paint::BACKGROUND);
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let idx = small.at(x, y);
            let (r, g, b) = match idx {
                tess_core::raster::BORDER => (br, bgr, bb),
                tess_core::raster::GAP => (ar, ag, ab),
                i => paint::rgb(ramp[(i as usize).min(ramp.len() - 1)]),
            };
            let o = ((y * w + x) as usize) * 4;
            pixels[o] = r;
            pixels[o + 1] = g;
            pixels[o + 2] = b;
            pixels[o + 3] = 255;
        }
    }
    Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &pixels))
}

/// The worker pool's per-job body (F1 pool + F2 phase 2): L2 disk
/// store first — a canonical hit downscales to the job's size in
/// milliseconds — else the live pipeline ([`preview_image`],
/// byte-identical to the F1 path). On a default-mode miss the worker
/// *self-heals* the store in the background: it renders the canonical
/// preview and stores it, so a cleared or partial store converges on
/// use and later sessions serve from disk. The self-heal is
/// cap-gated exactly like `tess-tui warm` (a render over
/// [`tess_core::previews::WARM_CARD_CAP_SECS`] is never stored — the
/// three known load-capped cards fall back to live generation by
/// design) and writes default-mode rows only: `warm`'s orphan prune
/// expects exactly the default-mode set, so a non-default-mode row
/// written here would be pruned at the next warm run. A failed self-heal
/// write is non-fatal — the card still shows its live image, the store
/// stays missing, and the next miss re-attempts. Never blocks the UI:
/// this runs on a pool thread, and the wake policy is unchanged
/// (request the repaint after the result is sent, never before).
fn run_preview_job(
    store: Option<&tess_core::previews::PreviewStore>,
    registry: &tess_core::Registry,
    job: &PreviewJob,
) -> egui::ColorImage {
    let from_store = store.and_then(|s| {
        preview_image_from_store(s, job.id, &job.params_str, job.mode, job.w, job.h)
    });
    let hit = from_store.is_some();
    let img = if hit {
        from_store.unwrap()
    } else {
        // Miss (or no store): the live pipeline, byte-identical to the
        // F1 path (the displayed image never changes shape).
        preview_image(registry, job.id, job.mode, job.w, job.h)
    };
    // Self-heal, on a MISS ONLY: converge the store on the default-mode
    // cards the live fallback just rendered, so a cleared or partial
    // store heals on use and later sessions serve from disk. A hit
    // never re-renders (the canonical is already on disk). (Non-default
    // modes miss L2 by construction — the store only holds default-mode
    // rows — and the cap gate mirrors `tess-tui warm` so load-capped
    // cards stay live.)
    if !hit {
        if let Some(store) = store {
            if let Some(tiling) = registry.get(job.id) {
                if job.mode == tiling.default_color_mode().preview_mode() {
                    let defaults = ParamSet::default_for(tiling.params());
                    let effective = preview_params(&defaults, job.id);
                    let t0 = std::time::Instant::now();
                    let render = tess_core::previews::render_canonical(
                        tiling,
                        &effective,
                        &defaults,
                        job.mode,
                    );
                    if t0.elapsed().as_secs_f64() <= tess_core::previews::WARM_CARD_CAP_SECS {
                        let _ = store.store_render(job.id, &job.params_str, job.mode, &render);
                    }
                }
            }
        }
    }
    img
}

/// Character-safe truncation with an ellipsis (descriptions contain
/// non-ASCII characters, e.g. the en dash in "Ammann–Beenker", so byte
/// slicing is not allowed).
fn truncate_text(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    let mut out: String = chars[..max - 1].iter().collect();
    out.push('…');
    out
}

/// The card title in exactly two lines of at most
/// `NAME_CHARS_PER_LINE` characters each: the whole name on line 1
/// (line 2 empty) when it fits the budget, otherwise the name broken
/// at the last word boundary inside the first budget (a bare
/// character cut only when no boundary is reachable), so line two
/// never starts mid-word (a name longer than the 2-line budget
/// truncates on its second line). Both lines keep label-level
/// ellipsis truncation as a backstop at the card's width, and both
/// rows are always reserved so every card keeps the same height.
fn title_lines(name: &str, per_line: usize) -> [String; 2] {
    if name.chars().count() <= per_line {
        return [name.to_string(), String::new()];
    }
    let chars: Vec<char> = name.chars().collect();
    // Prefer the last space in the first budget, but not so early
    // that line 1 degenerates into a stub.
    let min_split = (per_line * 2) / 3;
    let split = (min_split..per_line).rev().find(|&i| chars[i] == ' ');
    let (first, rest): (String, String) = match split {
        Some(i) => (
            chars[..i].iter().collect(),
            chars[i + 1..].iter().collect(),
        ),
        None => (
            chars[..per_line].iter().collect(),
            chars[per_line..].iter().collect(),
        ),
    };
    [first, truncate_text(&rest, per_line * 2)]
}

/// The per-tiling doc path shown in the detail view (PART 2) — a
/// single helper on purpose: the E13 follow-up ("move citations to the
/// detail view") relocates the attribution lines with one edit here
/// rather than one edit per call site.
fn tiling_doc_path(id: &str) -> String {
    format!("docs/tilings/{id}.md")
}

/// The Islamic family's library doc — cross-linked by the F3 block,
/// never duplicated inside the per-tiling PART 2 doc line.
const ISLAMIC_FAMILY_DOC: &str = "docs/families/islamic.md";

/// The library section label for an Islamic tiling is *derived*, not
/// tabulated: [`tess_core::browse::islamic_section_key`] maps each
/// `CardMeta` to the five sections of `docs/families/islamic.md` (§1
/// Classic compositions, §2 Girih tiles, §3 Hankin constructions,
/// §4 Najm templates, Andritz σ-frame walks) from the declared
/// classification facts (the construction `method` plus the `[p,q]`
/// substrate `base_tiling`). The F3 block below consumes that single
/// entry point — the same one the browse grid uses to section the
/// Islamic tab — so the label the detail view prints can never drift
/// from the section the card would sort under. The 37 `Islamic`-family
/// cards partition 7 + 8 + 15 + 3 + 4 = 37 (the 7 off-tab family
/// members, primary Quasiperiodic/Nonperiodic, still derive their
/// §-key); held honest by `islamic_section_keys_partition_the_registry`.

/// The depth-kind parameter predicate (PART 4).
const DEPTH_PARAM_ID: &str = "depth";

/// The PART 4 predicate: `Int` ParamSpecs named `"depth"` — the three
/// current declarers (`golden-bee` / `golden-triangle` / `glb-binary-n7`)
/// all use this exact id, kind and type. There is no dedicated
/// `ParamKind::Depth`, so the predicate is id+kind; a future depth-kind
/// param (e.g. the `fractalizing-3-12-12` E16 arm) composes only if it
/// too is named `"depth"` with an `Int` kind — or this predicate is
/// broadened.
fn is_depth_param(spec: &tess_core::params::ParamSpec) -> bool {
    matches!(spec.kind, ParamKind::Int { .. }) && spec.id.as_str() == DEPTH_PARAM_ID
}

/// The per-tiling citation segment `summary_line` composes from the
/// classification record — `{source} {year}` / `{source}` / `{year}`,
/// skipped (like every other segment) when the card name already
/// echoes it. E13: this is the one schema segment the card no longer
/// paints — the citation lives in the detail view's PART 2 source
/// line (and the Islamic F3 block), never on the card. `None` when
/// the card declares no citation at all.
fn citation_segment(card: &tess_core::CardMeta) -> Option<String> {
    let class = &card.class;
    let seg = match (class.source, class.year) {
        (Some(s), Some(y)) => format!("{s} {y}"),
        (Some(s), None) => s.to_string(),
        (None, Some(y)) => y.to_string(),
        (None, None) => return None,
    };
    let seg = seg.trim().to_string();
    if seg.is_empty() || card.name.to_lowercase().contains(&seg.to_lowercase()) {
        return None;
    }
    Some(seg)
}

/// Drop the citation segment from a composed summary line. Segments
/// are " · "-joined and the citation is the only schema segment that
/// can equal the citation string (every other segment is a distinct
/// declared fact — a card whose name echoes the citation already
/// skips it in `summary_line`, so nothing is present to drop), so an
/// exact-match filter is safe. An empty result is the caller's
/// signal to fall back to the description fragment — the same
/// treatment an empty summary already gets.
fn strip_citation(summary: &str, citation: Option<&str>) -> String {
    let Some(cite) = citation else {
        return summary.to_string();
    };
    let kept: Vec<&str> = summary
        .split(" · ")
        .filter(|s| *s != cite)
        .collect();
    kept.join(" · ")
}

impl GuiApp {
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn new() -> Self {
        // The synchronous constructor: builds the full 12-tab browse
        // table inline (≈ 36 CPU-s). This is the test path — the
        // headless grid tests need the complete registry in the very
        // first pass, so the build runs here, before any frame. The
        // production path defers the same work to a worker thread via
        // [`GuiApp::new_lazy`] (F1: first paint in ≪ 2 s).
        let mut this = Self::new_unloaded(tess_tilings::registry());
        this.apply_tabs(
            tess_core::browse_tabs_with(this.app.registry(), tess_tilings::classification),
        );
        this
    }

    /// The production constructor: NO tab work before the first frame
    /// (F1 — the window + UI shell map in well under 2 s; the old
    /// synchronous `new()` burned ≈ 40.5 CPU-s before first paint, of
    /// which ≈ 36.4 was this very table). The worker thread lands the
    /// tab list through [`GuiApp::poll_async_work`], and the Browse
    /// surface draws a placeholder band until it does. `ctx` is a clone
    /// of the eframe context (cheap `Arc`) so the tab-load worker can
    /// `request_repaint` from its own thread when the list arrives —
    /// the eframe loop is event-driven (idle after baseline ≈ 0 CPU),
    /// so without that cross-thread wake-up a landed tab list would sit
    /// unpolled behind the placeholder band.
    pub fn new_lazy(ctx: &egui::Context) -> Self {
        // The seed registry is ONE cheap Archimedean card (the square
        // spec, the full registry's first entry): enough for `App::new`
        // and the first-frame title bar, without paying the registry
        // build. The full registry arrives on the tab-load worker — the
        // same frame as the tabs — and replaces the `App` via
        // [`GuiApp::poll_async_work`].
        let mut this = Self::new_unloaded(Self::seed_registry());
        this.start_tab_load(ctx);
        this
    }

    /// The production placeholder registry: the square (4⁴) spec only.
    /// It is the first full-registry card, so `App::new`'s selected id
    /// and zoom baseline are identical to the loaded registry's.
    fn seed_registry() -> tess_core::Registry {
        tess_core::Registry::new().register(tess_tilings::families::uniform::square::spec())
    }

    /// The shared construction: everything except the tab list. The
    /// caller supplies the registry — `new()` hands the full registry,
    /// `new_lazy()` a one-card seed. The `App` (selected tiling, the
    /// zoom label's 100% baseline) and the full field set are built
    /// here; the tab list is filled by [`GuiApp::apply_tabs`] —
    /// synchronously by [`GuiApp::new`], by the worker thread on
    /// [`GuiApp::new_lazy`]'s poll.
    fn new_unloaded(registry: tess_core::Registry) -> Self {
        let app = tess_core::App::new(registry, 60.0);
        // The zoom label's 100% baseline: the construction zoom (the
        // render bar has no other record of "default zoom").
        let zoom_default = app.viewport.zoom;
        let selected = app.selected_id().to_string();
        Self {
            app,
            mode: GuiMode::Browse,
            params_open: true,
            meta: None,
            render_cache: None,
            render_cache_misses: 0,
            tabs: Vec::new(),
            active_tab: 0,
            tab_selected: Vec::new(),
            exp_tab: false,
            exp_cursor: 0,
            exp_render: None,
            exp_param_err: None,
            search_at_jump: String::new(),
            last_highlighted: (0, selected),
            card_textures: HashMap::new(),
            card_target_w: CARD_TARGET_W,
            search: String::new(),
            card_rects: Vec::new(),
            card_grid_col_w: 0.0,
            card_grid_cols: 0,
            card_grid_avail: 0.0,
            canvas_rect: None,
            zoom_default,
            about_open: false,
            preview_mode: None,
            highlight_reflected: false,
            large_tile_outline: false,
            tile_marks: false,
            prototile_insets: false,
            decoration: None,
            medallion_weave: false,
            interstitial_weave: None,
            motif: None,
            construction_lines: false,
            construction_classes: None,
            symmetry_overlay: false,
            vertex_orbits: false,
            dual_overlay: false,
            strapwork: None,
            strapwork_bands: false,
            strapwork_delta_deg: STRAPWORK_BANDS_GUI_DELTA_DEG,
            strapwork_palette: tess_core::svg::Palette::Classic,
            preview_mode_rects: Vec::new(),
            center_input: String::new(),
            center_set_rect: None,
            tabs_rx: None,
            in_flight: std::collections::HashSet::new(),
            preview_txs: Vec::new(),
            preview_rr: 0,
            preview_rx: None,
            // F2 phase 2: the L2 disk store is resolved in production
            // builds only — test builds pin `None` so the headless grid
            // tests keep asserting on the exact synchronous live-raster
            // bytes (the L2 downscale's documented sub-pixel residual
            // would drift them). Tests that exercise the L2 path inject
            // a store through the field directly.
            preview_store: if cfg!(test) {
                None
            } else {
                tess_core::previews::PreviewStore::resolve()
            },
        }
    }

    /// Fold a fresh tab list into the app: the active tab is the one
    /// holding the selected tiling (the classification table drives the
    /// declared tab sort orders — pentagon types, 2-uniform
    /// configurations, Laves ranks, wallpaper crystal systems — and
    /// supplies each card's schema), the per-tab selection memory starts
    /// with that card, and the scroll-to-visible guard is seeded so the
    /// landing tab does not double-scroll on its first frame. Used by
    /// both the synchronous `new()` and the worker's arrival.
    fn apply_tabs(&mut self, tabs: Vec<tess_core::Tab>) {
        let selected = self.app.selected_id().to_string();
        let active_tab = tabs
            .iter()
            .position(|t| t.cards.iter().any(|c| c.id == selected))
            .unwrap_or(0);
        let mut tab_selected = vec![None; tabs.len()];
        tab_selected[active_tab] = Some(selected.clone());
        self.last_highlighted = (active_tab, selected);
        self.active_tab = active_tab;
        self.tab_selected = tab_selected;
        self.tabs = tabs;
    }

    /// Start the production tab load (F1): a worker thread builds the
    /// full registry AND computes the full 12-tab browse table, then
    /// sends both to the UI. The registry build is NOT cheap anymore:
    /// the Hankin/θ-field family constructors run their cell engines at
    /// registration, so the eager build costs tens of CPU-seconds (the
    /// M275 estimate of ≈ 0.02 s predates the AH/decagon register
    /// expansion). Building it on the UI thread was the pre-window
    /// stall; here it is deferred alongside the ≈ 36.4 CPU-s browse
    /// table. The result lands on `tabs_rx`; [`GuiApp::poll_async_work`]
    /// consumes it on arrival. Tests never call this (they build the
    /// tabs synchronously via `new()`).
    fn start_tab_load(&mut self, wake: &egui::Context) {
        let (tx, rx) = std::sync::mpsc::channel();
        let wake = wake.clone();
        std::thread::Builder::new()
            .name("tess-tab-load".into())
            .spawn(move || {
                let registry = tess_tilings::registry();
                let tabs = tess_core::browse_tabs_with_parallel(
                    &registry,
                    tess_tilings::classification,
                    8,
                );
                if tx.send((registry, tabs)).is_ok() {
                    // Cross-thread wake-up: the UI may be idle when the
                    // registry + tab build finishes; without this repaint
                    // request the frame that polls `tabs_rx` never comes.
                    wake.request_repaint();
                }
            })
            .expect("tab-load worker spawn");
        self.tabs_rx = Some(rx);
    }

    /// The async work poll, run at the top of every frame (F1):
    ///
    /// * **Tab list** — the tab-load worker's `Vec<Tab>` lands here the
    ///   frame after its ≈ 36 CPU-s build; the Browse surface switches
    ///   from the placeholder band to the real tab row + grid in that
    ///   very frame.
    /// * **Preview jobs** — the worker pool's finished rasters are
    ///   uploaded in-frame (`egui::TextureHandle`s must be created on
    ///   the UI thread) and keyed into `card_textures`. A result whose
    ///   key is no longer in `in_flight` was invalidated after its job
    ///   was sent (a preview-mode or card-size change) — it is dropped,
    ///   never uploaded, so stale keys can't enter the cache and the
    ///   card re-enqueues under the fresh key on its next visible pass.
    ///   No double generation: a key re-enters `in_flight` only after
    ///   its texture is gone from the cache.
    fn poll_async_work(&mut self, ctx: &egui::Context) {
        if let Some(rx) = self.tabs_rx.take() {
            match rx.try_recv() {
                Ok((registry, tabs)) => {
                    // Swap the one-card seed `App` for the full registry
                    // (cheap `App::new` itself; the expensive build was
                    // the worker's). The first full-registry card is the
                    // same square spec the seed held, so the selected id
                    // survives; the placeholder frame may already carry
                    // user state (search text, browse zoom/pan, palette),
                    // so carry the public `App` fields across explicitly
                    // rather than resetting them with `App::new`'s
                    // defaults. The metadata cache is keyed by (id,
                    // params): clear it so the next frame derives it from
                    // the full registry.
                    let mut fresh = tess_core::App::new(registry, self.zoom_default);
                    let selected = self.app.selected_id().to_string();
                    fresh.select_id(&selected);
                    fresh.viewport = self.app.viewport;
                    fresh.color_mode = self.app.color_mode;
                    fresh.search = self.app.search.clone();
                    fresh.param_cursor = self.app.param_cursor;
                    self.app = fresh;
                    self.meta = None;
                    self.apply_tabs(tabs);
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.tabs_rx = Some(rx);
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {}
            }
        }
        if let Some(rx) = self.preview_rx.as_ref() {
            while let Ok((key, img)) = rx.try_recv() {
                if self.in_flight.remove(&key) {
                    let handle = ctx.load_texture(
                        key.as_str(),
                        img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.card_textures.insert(key, handle);
                }
            }
        }
        // Wake policy (F1): the UI thread requests NO repaints of its
        // own here. Every worker — the tab loader and each preview
        // pool thread — calls `request_repaint` the moment it sends a
        // result, and that cross-thread wake-up is what drives the
        // frame that polls it. A poll-side "repaint while anything is
        // in flight" would spin the event loop at full rate for as long
        // as the slowest job runs (the pinned `glb-binary-n7` card is
        // ≈ 30 CPU-s in debug) and would burn idle UI-thread layout
        // with nothing on screen to show for it.
    }

    /// The shared params fingerprint: every current parameter value as
    /// `|id={:?}` fragments, in spec order. The tiling id is added by
    /// each caller — the metadata cache prepends it inline, the canvas
    /// cache stores it as its own key field.
    fn params_fingerprint(&self) -> String {
        let mut key = String::new();
        for spec in self.app.tiling().params() {
            let v = self
                .app
                .param_value(spec.id)
                .unwrap_or_else(|| spec.default_value());
            key.push_str(&format!("|{}={:?}", spec.id, v));
        }
        key
    }

    /// The cached metadata for the current tiling + parameters, refreshing
    /// it on a miss. The cache key is the tiling id plus every current
    /// parameter value. The probe region is a tiny box at the origin,
    /// which every generator covers instantly (aperiodic patches grow
    /// from the origin) — so a refresh can never kick off expensive
    /// generation, and panning the view never touches this path.
    fn metadata(&mut self) -> &Meta {
        let key = format!("{}{}", self.app.selected_id(), self.params_fingerprint());
        if self.meta.as_ref().is_none_or(|m| m.key != key) {
            let r = self.app.result_region(tess_core::BBox::new(
                tess_core::Vec2::new(-0.5, -0.5),
                tess_core::Vec2::new(0.5, 0.5),
            ));
            self.meta = Some(Meta {
                key,
                symmetry: r.symmetry,
                periodic: r.periodic,
            });
        }
        self.meta.as_ref().unwrap()
    }

}

impl eframe::App for GuiApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // The async work poll: tab-list arrival (the F1 deferral) and
        // preview-job uploads (progressive card fill). Runs every frame
        // before any surface draw; a no-op for the synchronous test
        // path (both channels are `None`).
        self.poll_async_work(ctx);
        egui::TopBottomPanel::top("titlebar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("tessellix");
                ui.separator();
                ui.label(self.app.tiling().name());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Non-focusable, deliberately: the title bar paints
                    // BEFORE `draw_browse`'s keyboard guard, so a
                    // focusable widget here would enter egui's focus
                    // chain on every Tab frame and wedge the ODM-1 band
                    // walk (the live-only Tab kill). Mouse-only button.
                    if ui.add(egui::Button::new("About").sense(egui::Sense {
                        click: true,
                        drag: false,
                        focusable: false,
                    }))
                    .clicked()
                    {
                        self.about_open = !self.about_open;
                    }
                });
            });
        });

        match self.mode {
            GuiMode::Browse => self.draw_browse(ctx),
            GuiMode::Render => self.draw_render(ctx),
        }

        // The Shift+H key toggles the About panel. Guarded against
        // text-field focus (Browse's search field) exactly like the
        // +/- zoom keys — typing H there keeps its character. Uppercase
        // only: egui keys carry no letter case, so the Browse cursor
        // claims lowercase `h` (the TUI's vim-left) while Shift+H keeps
        // the About toggle (the TUI owns no About panel; the panel's
        // hint line says so).
        let shift_h = ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::H, pressed: true, modifiers, .. } if modifiers.shift)
            })
        });
        if !ctx.wants_keyboard_input() && shift_h {
            self.about_open = !self.about_open;
        }
        self.draw_about(ctx);
    }
}

impl GuiApp {
    /// The About panel: app name + version, the data attributions
    /// rendered content actually draws on, and a one-line pointer at
    /// the per-tiling source docs (`docs/tilings/*.md`). A centered,
    /// non-modal, non-resizable egui window toggled by the Shift+H key
    /// and the title-bar About button — purely an overlay, so it enters
    /// no cache key or RenderKey. Closed by H again, the panel's ×
    /// button, or the About button (which flips the state).
    fn draw_about(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }
        egui::Window::new("About")
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .movable(false)
            .collapsible(false)
            .resizable(false)
            .fade_in(false)
            .default_width(400.0)
            .open(&mut self.about_open)
            .show(ctx, |ui| {
                ui.heading("tessellix");
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
                ui.separator();
                ui.label(egui::RichText::new("Data attributions").strong());
                // Kaplan/Tactile: the 81 shipped isohedral instances
                // are transcribed Tactile incidence-symbol data (the
                // credit lives here; the cards carry none). The 81
                // IH tiles each carry their own docs/tilings/*.md.
                ui.label(
                    "Kaplan/Tactile incidence-symbol data — the 81 shipped isohedral (IH) instances \
                     (docs/families/isohedral.md)",
                );
                ui.label(
                    "Jeandel–Rao 11-tile Wang tiles, arXiv:1506.06492 — the author's canonical \
                     100×100 patch (docs/tilings/jeandel-rao.md)",
                );
                ui.separator();
                ui.label("Per-tiling sources: docs/tilings/*.md");
                ui.label("Shift+H toggles this panel · × closes");
            });
    }
}

/// The EXPERIMENTAL pane's preview raster size (px). Deliberately
/// distinct from every card-grid size: the preview's cache key embeds
/// the exact pixel size ([`card_key`]), so the pane never re-uses a
/// card-grid texture — and the pane rasterizes exactly ONE preview
/// while its panel is visible (the heavy decorated configs stay
/// export-only, never grid-rendered).
const EXP_PREVIEW_W: u32 = 480;
const EXP_PREVIEW_H: u32 = 360;

impl GuiApp {
    // ---- EXPERIMENTAL pane (`tess_core::experimental`) ----

    /// ODM-1 companion: the Browse/pane keyboard model OWNS Tab
    /// (band walking), but egui's focus chain sees the same press in
    /// `begin_pass` and claims focus for a focusable widget during the
    /// frame (the first one drawn auto-focuses on a clean press; a
    /// held focus native-cycles) — and `wants_keyboard_input()` is
    /// true for ANY focused widget, so a Tab frame that starts
    /// focused would cycle egui focus instead of walking pills.
    /// Release focus on every Tab frame, called at the TOP of
    /// [`GuiApp::draw_browse`] (before either branch's key handling)
    /// so the walk's keyboard guard always passes on Tab frames. A
    /// Tab inside the focused search field leaves the field AND
    /// walks — the TUI's `switch_tab` parity (the TUI walks in its
    /// Search mode too); `/`'s `request_focus` path never involves
    /// Tab and is untouched.
    fn release_tab_focus(ctx: &egui::Context) {
        let tab_pressed = ctx.input(|i| {
            i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::Tab, pressed: true, .. })
            })
        });
        if tab_pressed {
            if let Some(f) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(f));
            }
        }
    }

    /// Move the pane's cursor by `step`, wrapping within the entry
    /// list — the TUI's `move_exp_cursor`, 0-safe (an empty const table
    /// has no cursor to move).
    fn move_exp_cursor(&mut self, step: i32) {
        let n = tess_core::experimental::entries().len() as i32;
        if n == 0 {
            return;
        }
        self.exp_cursor = ((self.exp_cursor as i32 + step).rem_euclid(n)) as usize;
        // A cursor move retires the previous open/walk's param caption
        // with it — a stale `--param` error must never caption the
        // entry the detail card now shows (the next open recomputes).
        self.exp_param_err = None;
    }

    /// Tab/BackTab wrap over the band's domain: the registry tabs
    /// `0..tabs.len()` plus the trailing EXPERIMENTAL pane at position
    /// `tabs.len()` — the TUI's `switch_tab`. Entering the pane keeps
    /// `active_tab`; leaving always restores that tab's per-tab memory
    /// through [`GuiApp::restore_tab`] (the index can be unchanged while
    /// the pane's Enter path moved the selection elsewhere).
    fn walk_tab_band(&mut self, delta: i32) {
        let n = self.tabs.len() + 1;
        let cur = if self.exp_tab {
            self.tabs.len()
        } else {
            self.active_tab
        };
        let next = ((cur as i32 + delta).rem_euclid(n as i32)) as usize;
        if next == self.tabs.len() {
            self.exp_tab = true;
        } else {
            self.exp_tab = false;
            self.restore_tab(next);
        }
    }

    /// Open the pane's cursor entry: select its BASE tiling, apply the
    /// entry's canvas-carried flags on top (the pane render fix —
    /// `apply_exp_flags`), mark the render as pane-owned and enter
    /// Render mode — the SAME full-resolution evaluation surface the
    /// registry uses (no new zoom machinery). 0-safe exactly like the
    /// TUI's `open_exp_entry`.
    fn open_exp_entry(&mut self) {
        let Some(e) = tess_core::experimental::entries().get(self.exp_cursor) else {
            return;
        };
        self.select_id_synced(e.tiling);
        // The pane render fix: the entry's flags override the bare
        // `select_id_synced` defaults — the canvas-carried flags set
        // their toggles (and the bands twin's δ/palette); the rest is
        // named by the detail card's per-entry captions.
        self.apply_exp_flags(e);
        // The `--param` overrides (the 2026-12-06 consolidation): the
        // THIRD step of the open order (select → flags → params) —
        // `select_id_synced` resets the App params to `default_for`,
        // the flags set the toggles, and only now do the entry's
        // parametric overrides land on the live App (the canvas
        // renders through them). A named failure (unknown id / bad
        // value) is captured for the detail card — never a silent
        // subset.
        self.exp_param_err =
            tess_core::experimental::apply_pane_params(&mut self.app, e.flags)
                .err();
        self.exp_render = Some(self.exp_cursor);
        self.mode = GuiMode::Render;
        self.params_open = true;
    }

    /// Apply the entry's flags to the live render state (the pane
    /// render fix — pane-open overrides the bare `select_id_synced`
    /// defaults, which reset params to `default_for`): the
    /// canvas-carried flags set their toggles, and the bands twin's
    /// contact angle + palette come from the entry's `--strapwork` /
    /// `--palette`. A parse failure applies nothing (the toggles reset
    /// to off — the base tiling renders) and the detail card captions
    /// the whole entry — never a silent subset.
    fn apply_exp_flags(&mut self, e: &tess_core::experimental::ExpEntry) {
        match tess_core::experimental::parse_pane_flags(e.flags) {
            Ok(pf) => {
                self.highlight_reflected = pf.highlight_reflected;
                self.large_tile_outline = pf.large_tile_outline;
                self.tile_marks = pf.tile_marks;
                self.prototile_insets = pf.prototile_insets;
                self.strapwork_bands = pf.strapwork_bands;
                // The bands twin's contact angle comes from --strapwork,
                // defaulting to the pane constant when the flag is absent.
                self.strapwork_delta_deg = pf
                    .strapwork
                    .unwrap_or(STRAPWORK_BANDS_GUI_DELTA_DEG);
                self.strapwork_palette = pf.palette;
                // The experimental flags: applied only when the canvas
                // honors them (the `canvas_applied` law — for the GUI
                // every flag is honor-able). The plain `--strapwork` angle
                // is applied as canvas state too when a delta-driven wall
                // map is in play — the fused weave / interstitial / motif
                // arms need it. The bands twin keeps its own angle via
                // `strapwork_delta_deg` above (the two are distinct
                // fields; the CLI never reuses one slot for both).
                self.decoration = pf.decoration;
                self.medallion_weave = pf.medallion_weave;
                self.interstitial_weave = pf.interstitial_weave;
                self.motif = pf.motif;
                self.construction_lines = pf.construction_lines;
                self.construction_classes = pf.construction_classes;
                self.symmetry_overlay = pf.symmetry_overlay;
                self.vertex_orbits = pf.vertex_orbits;
                self.dual_overlay = pf.dual_overlay;
                // The wall-map contact angle: applied as canvas state
                // whenever a wall map is painted (the delta-driven wall
                // map arms and the plain walls feeding the decoration
                // render). The bands twin has its own angle
                // (`strapwork_delta_deg`); the construction render is
                // δ-free by design (its geometry ignores the angle).
                // This is the caption law in `experimental.rs`
                // (`delta_driven_walls`), mirroring `apply_exp_flags`.
                self.strapwork = pf
                    .strapwork
                    .filter(|_| !pf.strapwork_bands && !pf.construction_lines);
            }
            Err(_) => self.clear_exp_flags(),
        }
    }

    /// Reset every flag-derived render state to the off/default the
    /// toggle-only path pins — used on pane exit (the derived state
    /// never leaks into a registry render) and on parse failure. The
    /// param failure caption resets with it: a stale `--param` error
    /// must never outlive the open/walk that produced it.
    fn clear_exp_flags(&mut self) {
        self.exp_param_err = None;
        self.highlight_reflected = false;
        self.large_tile_outline = false;
        self.tile_marks = false;
        self.prototile_insets = false;
        self.strapwork_bands = false;
        self.strapwork_delta_deg = STRAPWORK_BANDS_GUI_DELTA_DEG;
        self.strapwork_palette = tess_core::svg::Palette::Classic;
        self.decoration = None;
        self.medallion_weave = false;
        self.interstitial_weave = None;
        self.motif = None;
        self.construction_lines = false;
        self.construction_classes = None;
        self.symmetry_overlay = false;
        self.vertex_orbits = false;
        self.dual_overlay = false;
        self.strapwork = None;
    }

    /// The pane's keyboard model, reached from
    /// [`GuiApp::draw_experimental_pane`] behind the same
    /// `!ctx.wants_keyboard_input()` guard as browse/render:
    ///
    /// * arrows + `h`/`j`/`k`/`l` — move the entry cursor (the list is
    ///   single-column, so both axis pairs step ±1; wrapping, 0-safe);
    /// * `Enter` / `Space` — open the cursor's entry (0-safe no-op);
    /// * `/` — leave the pane and focus the search field (the TUI's
    ///   pane→browse bridge);
    /// * `Tab` / `Shift+Tab` — wrap back into the registry (ODM-1);
    /// * digits — IGNORED (registry-only jumps, like the TUI);
    /// * PageUp/PageDown — left to the list's `ScrollArea`.
    fn pane_keys(&mut self, ctx: &egui::Context) {
        let (up, down, left, right, open, slash, tab_fwd, tab_back) = ctx.input(|i| {
            // The same lowercase-`h` split as `browse_keys`: Shift+H
            // stays the About-panel toggle in [`eframe::App::update`].
            let h_left = i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::H, pressed: true, modifiers, .. } if !modifiers.shift)
            });
            let mut tab_fwd = false;
            let mut tab_back = false;
            for e in &i.events {
                if let egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. } = e {
                    if modifiers.shift {
                        tab_back = true;
                    } else {
                        tab_fwd = true;
                    }
                }
            }
            (
                i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::K),
                i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::J),
                i.key_pressed(egui::Key::ArrowLeft) || h_left,
                i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::L),
                i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::Slash),
                tab_fwd,
                tab_back,
            )
        });
        if tab_fwd {
            self.walk_tab_band(1);
            return;
        }
        if tab_back {
            self.walk_tab_band(-1);
            return;
        }
        if up || left {
            self.move_exp_cursor(-1);
        }
        if down || right {
            self.move_exp_cursor(1);
        }
        if open {
            self.open_exp_entry();
        }
        if slash {
            self.exp_tab = false;
            ctx.memory_mut(|m| m.request_focus(browse_search_id()));
            // Drop the paired "/" Text exactly as `browse_keys` does: a
            // TextEdit processes text the frame it gains focus, so the
            // pane exit must not pre-type the filter.
            ctx.input_mut(|i| {
                if let Some(pos) = i
                    .events
                    .iter()
                    .rposition(|e| matches!(e, egui::Event::Text(t) if t == "/"))
                {
                    i.events.remove(pos);
                }
            });
        }
    }

    /// The EXPERIMENTAL pane: the Browse-mode surface that replaces the
    /// registry card grid — a single-column entry list (left, its own
    /// `ScrollArea`, wheel scrolls natively) and a detail card (right)
    /// with the lazy base-tiling preview, the exact export command line
    /// and the honest provenance/origin/note. The tab band stays live:
    /// a registry pill click, `/` or Tab leaves the pane. The empty
    /// state is honest (`empty_state_line()`, detail suppressed).
    fn draw_experimental_pane(&mut self, ctx: &egui::Context) {
        if !ctx.wants_keyboard_input() {
            self.pane_keys(ctx);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            self.draw_tab_row(ui);
            ui.separator();
            let entries = tess_core::experimental::entries();
            if entries.is_empty() {
                // Honest empty state — the SAME line the TUI pane draws:
                // what the bar is, and that nothing is posted yet. No
                // detail card to draw.
                egui::ScrollArea::vertical()
                    .id_salt("exp-list")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(tess_core::experimental::empty_state_line())
                                .weak(),
                        );
                    });
                return;
            }
            let cursor = self.exp_cursor.min(entries.len() - 1);
            let sel = entries[cursor];
            ui.columns(2, |cols| {
                let (list, rest) = cols.split_at_mut(1);
                let (list, detail) = (&mut list[0], &mut rest[0]);
                egui::ScrollArea::vertical()
                    .id_salt("exp-list")
                    .auto_shrink([false, false])
                    .show(list, |ui| {
                        for (i, e) in entries.iter().enumerate() {
                            let mark = if i == cursor { "▶" } else { " " };
                            if ui
                                .selectable_label(
                                    i == cursor,
                                    format!("{mark} [EXP] {} — {}", e.id, e.title),
                                )
                                .clicked()
                            {
                                self.exp_cursor = i;
                                // Same retirement as `move_exp_cursor`:
                                // clicking a different entry drops the
                                // previous open/walk's param caption.
                                self.exp_param_err = None;
                            }
                        }
                    });
                egui::ScrollArea::vertical()
                    .id_salt("exp-detail")
                    .auto_shrink([false, false])
                    .show(detail, |ui| {
                        // Lazy preview through the SHARED raster path at
                        // the pane's OWN size — the size is in the cache
                        // key, so this never re-keys a card-grid texture
                        // (and the grid never rasterizes a pane entry).
                        // The entry's `--param` overrides ride along
                        // (the 2026-12-06 consolidation): the thumbnail
                        // renders the entry's ACTUAL configuration; a
                        // named param error falls back to the card
                        // defaults HERE (the open/walk path captions the
                        // error — the thumbnail never blocks on it).
                        let pane_pp = {
                            let carrier = self
                                .app
                                .registry()
                                .get(sel.tiling)
                                .expect("pane carrier must be registered");
                            tess_core::experimental::pane_params(carrier, sel.flags)
                                .unwrap_or_else(|_| ParamSet::default_for(carrier.params()))
                        };
                        let tex = self.preview_texture_with_params(
                            ctx,
                            sel.tiling,
                            Some(pane_pp),
                            EXP_PREVIEW_W,
                            EXP_PREVIEW_H,
                        );
                        ui.add(
                            egui::Image::from_texture(&tex).fit_to_exact_size(egui::vec2(
                                EXP_PREVIEW_W as f32,
                                EXP_PREVIEW_H as f32,
                            )),
                        );
                        ui.label(egui::RichText::new(sel.title).strong().size(15.0));
                        ui.label(format!("id: {}", sel.id));
                        ui.label(format!("status: {}", sel.status));
                        ui.label(format!("base tiling: {}", sel.tiling));
                        ui.label(
                            egui::RichText::new(tess_core::experimental::command_line(&sel))
                                .monospace(),
                        );
                        ui.label(format!("provenance: {}", sel.provenance));
                        ui.label(egui::RichText::new(format!("origin: {}", sel.origin)).weak());
                        ui.label(sel.note);
                        // The pane render fix — the per-entry caption
                        // split (shared with the TUI, one source): the
                        // flags this canvas carries on top of the base
                        // tiling, and the honest export-only remainder.
                        // Never the old blanket "SVG-export-only" line,
                        // which read identically for every entry.
                        let (applied, omitted) = tess_core::experimental::pane_caption_lines(
                            sel.flags,
                            tess_core::experimental::PaneSurface::Gui,
                        );
                        ui.label(
                            egui::RichText::new(applied).italics(),
                        );
                        if let Some(omitted) = omitted {
                            ui.label(egui::RichText::new(omitted).italics().weak());
                        }
                        // The `--param` failure caption: the last
                        // open/walk's named error (unknown id / bad
                        // value). The pane captions it, never renders a
                        // silent subset; cleared on pane exit and on
                        // cursor moves (see `exp_param_err`).
                        if let Some(err) = &self.exp_param_err {
                            ui.label(
                                egui::RichText::new(format!("param error: {err}"))
                                    .color(egui::Color32::from_rgb(230, 80, 80))
                                    .strong(),
                            );
                        }
                    });
            });
        });
    }
}

impl GuiApp {
    /// Browse mode: the tab band (tabs + search, one wrapping row) over
    /// the card grid filling the window.
    fn draw_browse(&mut self, ctx: &egui::Context) {
        // ODM-1 (live): Tab frames must start focus-free. egui's own
        // focus chain claims a focusable widget on the SAME Tab press
        // (`begin_pass` sets the focus direction; the first focusable
        // widget drawn that frame then auto-focuses), and
        // `wants_keyboard_input()` is true for ANY focused widget —
        // which would block the `browse_keys` / `pane_keys` guards
        // below and silently kill the band walk. The headless tests
        // never caught it because they draw no title bar; the live
        // app's focusable title-bar button wedged every Tab press.
        // Releasing here — at the top, before EITHER branch's key
        // handling — keeps Tab as band navigation. A Tab pressed in
        // the focused search field leaves the field AND walks, the
        // TUI's `switch_tab` parity (the TUI walks in its Search
        // mode too).
        Self::release_tab_focus(ctx);
        // The EXPERIMENTAL pane replaces the registry grid while it is
        // open (the tab band stays live inside — a registry pill click
        // leaves the pane). Every pane interaction, keys included,
        // lives in [`GuiApp::draw_experimental_pane`].
        if self.exp_tab {
            self.draw_experimental_pane(ctx);
            return;
        }
        // The async constructor (F1): the tab table is still building
        // on its worker thread (≈ 36 CPU-s). Show a placeholder band
        // instead of the grid — every tab-indexing helper below
        // (`browse_keys`, `search_jump`, `draw_tab_row`,
        // `draw_card_grid`) is unreachable while `self.tabs` is empty,
        // so this single guard covers the whole pending state. The
        // window + shell are already painted — that is the first-paint
        // win; the grid fills the moment the list lands.
        if self.tabs.is_empty() {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(24.0);
                ui.label(
                    egui::RichText::new("loading tiling index…").weak(),
                );
            });
            return;
        }
        // Card-size controls, consumed BEFORE the scroll area is
        // created. Ctrl+wheel and trackpad pinch arrive through egui's
        // `zoom_delta()` (egui 0.29 diverts ctrl/cmd-scroll away from
        // `raw_scroll_delta`, so the grid never scroll-jumps); the +/-
        // keys step the same target. Typing + or - in the search field
        // keeps its characters (the keyboard guard skips the keys
        // while any text field owns the keyboard).
        let zd = ctx.input(|i| i.zoom_delta());
        if zd != 1.0 {
            self.set_card_target_w(self.card_target_w * zd);
        }
        if !ctx.wants_keyboard_input() {
            let (plus, minus) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                )
            });
            // One COLUMN per press — a raw width step is invisible until
            // it crosses a column threshold (the grid fills the window),
            // which read as dead keys. "+" = bigger cards (fewer
            // columns), "−" = smaller cards (more columns).
            if plus {
                self.step_card_columns(-1);
            }
            if minus {
                self.step_card_columns(1);
            }
            // G4+G5 — the Browse keyboard model (the TUI's `handle_key`
            // Browse arm mirrored): arrows + `j`/`k`/`l` walk the
            // filtered card grid, `Enter`/`Space` open the cursor's
            // card, `1`–`9`/`0` jump tabs, `/` focuses the search
            // field. Inside the SAME keyboard guard as +/−: every
            // character typed into the search field keeps its
            // character and moves nothing. (`h` rides the split case
            // of egui keys: lowercase `h` steps the cursor left here,
            // Shift+H stays the About-panel toggle in
            // [`eframe::App::update`], see [`GuiApp::browse_keys`].)
            self.browse_keys(ctx);
        }
        egui::CentralPanel::default().show(ctx, |ui| {
            self.search_jump();
            self.draw_tab_row(ui);
            self.draw_preview_mode_row(ui);
            ui.separator();
            egui::ScrollArea::vertical().id_salt("browser").show(ui, |ui| {
                self.draw_card_grid(ctx, ui);
            });
        });
        Self::release_tab_focus(ctx);
    }

    /// Set a new card target width (clamped to
    /// [`CARD_W_MIN, CARD_W_MAX`]) and, when it actually changed,
    /// prune the preview textures of other sizes — every card renders
    /// at one shared size, so old-size textures are dead weight (the
    /// cache is keyed by exact pixel size, and continuous wheel zoom
    /// would otherwise accumulate one generation per step).
    fn set_card_target_w(&mut self, w: f32) {
        self.set_card_target_w_impl(w.clamp(CARD_W_MIN, CARD_W_MAX));
    }

    /// Column-stepping path: the target IS the column geometry
    /// (`avail/cols`, [`card_target_for_cols`]), which legitimately
    /// leaves `[CARD_W_MIN, CARD_W_MAX]` on either side — few huge
    /// cards or many small ones are the point of a column step. The
    /// wheel path keeps the clamp; this one only prunes.
    fn set_card_target_w_exact(&mut self, w: f32) {
        self.set_card_target_w_impl(w);
    }

    fn set_card_target_w_impl(&mut self, w: f32) {
        if w != self.card_target_w {
            self.card_target_w = w;
            let (iw, ih) = card_img_size(w);
            let suffix = format!("|{iw}x{ih}");
            self.card_textures
                .retain(|k, _| k.ends_with(&suffix));
            // Same prune for jobs already handed to the workers:
            // old-size results are dropped on arrival (their key is
            // no longer in `in_flight`), and the card re-enqueues
            // under the fresh size on its next visible pass.
            self.in_flight
                .retain(|k| k.ends_with(&suffix));
        }
    }

    /// Step the card grid by `delta` columns (+ = more columns,
    /// smaller cards; − = fewer, bigger), landing the target exactly on
    /// the new regime's edge ([`card_target_for_cols`]) so every press
    /// reflows the grid visibly. The current count is derived from the
    /// target itself (not the last pass's recorded count), so repeated
    /// presses within one frame step correctly. Clamped to `[1, the
    /// column count at [`CARD_W_MIN`]]`; a no-op before the first grid
    /// pass records the geometry.
    fn step_card_columns(&mut self, delta: i32) {
        let avail = self.card_grid_avail;
        if !(avail > 0.0) {
            return;
        }
        let cur = columns_for_width(avail, self.card_target_w);
        let max_cols = columns_for_width(avail, CARD_W_MIN).max(1);
        let next = (cur as i32 + delta).clamp(1, max_cols as i32) as usize;
        if next != cur {
            self.set_card_target_w_exact(card_target_for_cols(avail, next));
        }
    }

    /// The single funnel for both color-mode selector sites (the
    /// Render detail panel, the Browse preview band). Sets the preview
    /// override (`None` = each tiling's own default preview mode) and
    /// drives `app.color_mode` — the mode the canvas paints with — in
    /// lockstep, so the two views share one state:
    ///
    /// * `Some(m)`: previews and canvas show `m` (previews additionally
    ///   pass through [`ColorMode::preview_mode`], keeping the
    ///   Single→Proto thumbnail fallback);
    /// * `None`: previews revert to each tiling's `default_color_mode`
    ///   and the canvas to the mode the current selection opened with.
    ///
    /// A real override change clears the card-texture cache (keys embed
    /// the effective mode), so previews regenerate lazily in the new
    /// colors; the canvas needs no invalidation — painting reads
    /// `color_mode` live every frame (the RenderKey invariant).
    fn set_preview_mode(&mut self, m: Option<ColorMode>) {
        if self.preview_mode != m {
            self.preview_mode = m;
            self.card_textures.clear();
            // Discard in-flight preview jobs for the old mode too: their
            // keys embed the old effective mode, so they are no longer in
            // `in_flight` when they arrive — `poll_async_work` drops them
            // (never uploaded), and the cards re-enqueue under the new
            // mode on their next visible pass (once per (card, mode) per
            // session; no double generation).
            self.in_flight.clear();
        }
        self.app.color_mode = m.unwrap_or_else(|| self.app.tiling().default_color_mode());
    }

    /// The effective preview color mode for `tiling`: the explicit
    /// override while one is set, else the tiling's own default.
    /// [`GuiApp::card_texture`] renders in this mode's
    /// [`ColorMode::preview_mode`].
    fn card_preview_mode(&self, tiling: &dyn tess_core::tiling::Tiling) -> ColorMode {
        self.preview_mode.unwrap_or_else(|| tiling.default_color_mode())
    }

    /// `App::select_id` plus the preview-override re-application:
    /// `select_id` resets `app.color_mode` to the newly selected
    /// tiling's default (the shared tess-core behavior), but an
    /// explicit mode choice made in either selector is meant to
    /// survive card navigation, so while an override is set the canvas
    /// returns to it. With no override the historical per-tiling
    /// default behavior is untouched.
    fn select_id_synced(&mut self, id: &str) {
        self.app.select_id(id);
        if let Some(m) = self.preview_mode {
            self.app.color_mode = m;
        }
    }

    /// The classification record for the currently selected tiling —
    /// the detail view reads it from the selected card (the registry
    /// snapshot Browse renders and the detail panel both carry the
    /// same record, never a placeholder).
    fn selected_class(&self) -> tess_core::TilingClass {
        self.selected_card().map(|c| c.class).unwrap_or(tess_core::TilingClass::EMPTY)
    }

    /// The full browse card for the currently selected tiling, or
    /// `None` when nothing is selected (empty tab). `CardMeta` is
    /// `Copy`, so the caller owns a value and no borrow of `self.tabs`
    /// survives the call.
    fn selected_card(&self) -> Option<tess_core::CardMeta> {
        self.tabs
            .iter()
            .flat_map(|t| t.cards.iter())
            .find(|c| c.id == self.app.selected_id())
            .copied()
    }

    /// Advance the substitution depth by `dir` (−1 / +1) through the
    /// SAME param-set funnel `draw_params` uses (`step_by` +
    /// `set_param_value`) — the stepper is not a parallel control.
    /// Returns true when a depth-kind spec was found and the value
    /// moved (false when the spec is absent, or the value is pinned
    /// at the range edge in this direction).
    fn step_depth(&mut self, dir: i32) -> bool {
        let Some(spec) = self
            .app
            .tiling()
            .params()
            .iter()
            .find(|s| is_depth_param(s))
        else {
            return false;
        };
        let cur = self.app.param_value(spec.id).unwrap_or_else(|| spec.default_value());
        let next = spec.step_by(cur, dir);
        if next == cur {
            return false;
        }
        self.app.set_param_value(spec.id, next);
        true
    }

    /// The Render detail view — the bottom panel's state-derived
    /// section (no new `RenderKey`, no new toggle: the params panel
    /// is the one collapsible section). Four parts:
    ///
    /// * PART 1 — prototile count + tile-set summary from the
    ///   selected tiling's classification record (vertex config included;
    ///   `"not declared"` for a missing field).
    /// * PART 2 — the source/year line (only when declared) and the
    ///   per-tiling doc path (always; the E13 follow-up relocates the
    ///   citations with one edit of [`tiling_doc_path`]).
    /// * PART 3 — a reference to the existing param sliders (no
    ///   rebuild).
    /// * PART 4 — a substitution depth stepper, only for tilings that
    ///   declare a depth-kind param ([`DEPTH_PARAM_ID`]).
    ///
    /// plus the F3 block (Islamic family cards only): the θK/δ contact
    /// angle (only when declared), the library section key derived by
    /// [`tess_core::browse::islamic_section_key`], and a cross-link to
    /// the family doc (never a per-tiling duplication of PART 2's doc
    /// line).
    fn draw_detail_view(&mut self, ui: &mut egui::Ui) {
        let class = self.selected_class();
        let id = self.app.selected_id().to_string();

        // === PART 1 — prototiles + tile-set summary. ===
        ui.label(egui::RichText::new("Detail").strong());
        ui.label(format!(
            "prototiles: {}",
            class
                .prototiles
                .map(|n| n.to_string())
                .unwrap_or_else(|| "not declared".to_string())
        ));
        ui.label(format!(
            "tile set: {}",
            class.tile_set.unwrap_or("not declared")
        ));
        ui.label(format!(
            "vertex config: {}",
            class.vertex_config.unwrap_or("not declared")
        ));

        // === PART 2 — source/year + per-tiling doc path. ===
        if let Some(source) = class.source {
            let year = class.year.map(|y| format!(" ({y})")).unwrap_or_default();
            ui.label(format!("source: {source}{year}"));
        }
        ui.label(format!("doc: {}", tiling_doc_path(&id)));

        // === PART 3 — reference to the existing sliders. ===
        let n_params = self.app.tiling().params().len();
        if n_params > 0 {
            ui.label(format!("parameters: {n_params} declared — edit in the sliders above"));
        }

        // === PART 4 — substitution depth stepper (same funnel as draw_params). ===
        // `params()` returns a `&'static [ParamSpec]`, so the borrow
        // is a plain static slice — no borrow of `self` survives.
        let depth_spec = self
            .app
            .tiling()
            .params()
            .iter()
            .find(|s| is_depth_param(s));
        if let Some(spec) = depth_spec {
            let cur = self.app.param_value(spec.id).unwrap_or_else(|| spec.default_value());
            let cur_display = cur.display();
            ui.horizontal(|ui| {
                ui.label("substitution depth");
                if ui.button("−").clicked() {
                    self.step_depth(-1);
                }
                ui.label(cur_display);
                if ui.button("+").clicked() {
                    self.step_depth(1);
                }
            });
        }

        // === F3 — Islamic parameters (Islamic family cards only). ===
        if class.families.contains(&"Islamic") {
            ui.separator();
            if let Some(card) = self.selected_card() {
                let label = tess_core::browse::islamic_section_key(&card);
                ui.label(format!("islamic family: {label} · {ISLAMIC_FAMILY_DOC}"));
            }
            if let Some(contact) = class.contact_angle {
                ui.label(format!("θK/δ: {contact}"));
            }
        }
    }

    /// The Browse preview band's color-mode row: `default` (follow
    /// each tiling's own preview mode) plus the same eleven options as
    /// the Render detail panel, through the shared
    /// [`mode_selector_row`]. Records every option's rect for the
    /// headless click test (the `card_rects` precedent).
    fn draw_preview_mode_row(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Color mode");
            let picks = mode_selector_row(ui, self.preview_mode, true);
            self.preview_mode_rects =
                picks.iter().map(|(m, r, _)| (*m, *r)).collect();
            if let Some((m, _, true)) = picks.iter().find(|(_, _, c)| *c) {
                self.set_preview_mode(*m);
            }
        });
    }

    /// Render mode: Escape/arrow handling, the top strip (back / prev /
    /// next / params / reset), the full-window canvas, and the
    /// collapsible bottom params / color-mode / symmetry panel.
    fn draw_render(&mut self, ctx: &egui::Context) {
        // Escape returns to Browse exactly as left (same tab +
        // selection), and Left/Right walk the tab order (the TUI's
        // render-mode prev/next). All three sit behind the Browse
        // keyboard guard (the `+`/`−` pattern) for the G2a center
        // field: a focused TextEdit locks its arrows (egui's
        // focus-lock filter, so egui's own spatial focus-jump stays
        // out of it too) WITHOUT consuming the events, and an
        // unguarded binding would change tilings mid-edit. Escape is
        // never swallowed: egui surrenders the field's focus in
        // begin_pass (before the frame runs), so the Escape press
        // that leaves the edit also exits here. (Before the center
        // field the binding could stay unguarded: buttons never take
        // focus on click and a focused DragValue ignores left/right,
        // drag_value.rs.)
        if !ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.mode = GuiMode::Browse;
                // The pane pairing (the TUI's :735/:540-era Escape rule):
                // the render's entry identity is dropped, and `exp_tab`
                // is DELIBERATELY HELD — a pane-opened render returns to
                // the pane, a registry-opened one was never in the pane.
                self.exp_render = None;
                // The entry's flag-derived toggles never leak into a
                // registry render (the next pane open re-applies them).
                self.clear_exp_flags();
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowLeft)) {
                self.walk_render(-1);
            }
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowRight)) {
                self.walk_render(1);
            }
        }

        egui::TopBottomPanel::top("render_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button("← back").clicked() {
                    self.mode = GuiMode::Browse;
                    // Same pane pairing as Escape.
                    self.exp_render = None;
                    self.clear_exp_flags();
                }
                ui.separator();
                if ui.button("◀").clicked() {
                    self.walk_render(-1);
                }
                if ui.button("▶").clicked() {
                    self.walk_render(1);
                }
                let params_label = if self.params_open { "params ▾" } else { "params ▴" };
                if ui.button(params_label).clicked() {
                    self.params_open = !self.params_open;
                }
                // G2a — the GUI twin of the export's `--center`: a
                // user-specified viewport center next to the canvas
                // (the drag-pan and the `⟲ reset` stay as they are;
                // this is the THIRD center writer and the only
                // user-SPECIFIED one). Both commit paths land in
                // [`GuiApp::apply_center_input`] — a direct
                // `viewport.center` assignment, never `reset_view`,
                // `select_id` or the `default_view_center` hook (the
                // M220 invariant). Declared BEFORE the stretchy name
                // label: the right-to-left cluster overruns leftward
                // into the slack on narrow windows (later widgets win
                // hit-testing — the name label has always eaten that
                // overflow; controls must not). Arrows typed in the
                // field never trigger the walk: they ride the field's
                // focus-lock filter behind the keyboard guard above.
                ui.separator();
                let center_field = ui.add(
                    egui::TextEdit::singleline(&mut self.center_input)
                        .hint_text("center X,Y")
                        .id(center_input_id())
                        .desired_width(90.0),
                );
                let center_enter =
                    center_field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let center_resp = ui.button("⌖ set").on_hover_text(
                    "set the viewport center to the field (world X,Y) — the GUI twin of --center; \
                     Enter in the field does the same",
                );
                self.center_set_rect = Some(center_resp.rect);
                if center_enter || center_resp.clicked() {
                    self.apply_center_input();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.label(self.app.tiling().name());
                    // The honest no-status-line adjustment: a pane-opened
                    // render marks itself yellow beside the tiling name,
                    // so the flag-carrying canvas is never mistaken for
                    // a registry render (which one, and what is still
                    // export-only, the detail card captions per entry).
                    if let Some(i) = self.exp_render {
                        if let Some(e) = tess_core::experimental::entries().get(i) {
                            ui.label(
                                egui::RichText::new(format!("[EXPERIMENTAL {}]", e.id))
                                    .color(egui::Color32::from_rgb(255, 200, 60))
                                    .strong(),
                            );
                            // The `--param` failure rides the marker
                            // (this bar is the GUI's status line — the
                            // pane's detail card is hidden while the
                            // render is open): a named param error is
                            // never a silent subset.
                            if let Some(err) = &self.exp_param_err {
                                ui.label(
                                    egui::RichText::new(format!("param error: {err}"))
                                        .color(egui::Color32::from_rgb(230, 80, 80))
                                        .strong(),
                                );
                            }
                        }
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("⟲ reset").clicked() {
                        self.app.reset_view();
                    }
                    ui.separator();
                    // Landing B aperiodic canvas toggles (right-to-left
                    // layout: declared after the zoom cluster, they land
                    // left of it). Off states draw the canvas exactly as
                    // before; each hover explains the family law.
                    ui.checkbox(&mut self.large_tile_outline, "large-tile outline")
                        .on_hover_text(
                            "Outline the large tiles of an aperiodic family card \
                             (all hats / all spectres / the turtle prototile) in orange — \
                             the canvas twin of --large-tile-outline",
                        );
                    ui.checkbox(&mut self.highlight_reflected, "highlight reflected")
                        .on_hover_text(
                            "Fill reflected (mirror-image) tiles in a lightened accent of \
                             their own mode color — the canvas twin of --highlight-reflected",
                        );
                    ui.checkbox(&mut self.tile_marks, "tile marks")
                        .on_hover_text(
                            "Dot the isohedral (IH) cards with their copies map: an aspect-class \
                             glyph per copy plus an arrow per edge naming the copy across it — \
                             the canvas twin of --tile-marks (same identity model as the SVG)",
                        );
                    ui.checkbox(&mut self.prototile_insets, "prototile insets")
                        .on_hover_text(
                            "Inside each parent tile of the 14 shaped Nonperiodic cards, draw \
                             the substitution children's outlines at child scale in violet — \
                             the canvas twin of --prototile-insets (same dissection model \
                             as the SVG)",
                        );
                    ui.checkbox(&mut self.strapwork_bands, "strapwork bands")
                        .on_hover_text(
                            "Islamic strapwork mode: paint the wall map's face classes with the \
                             restrained islamic 3-tone palette (star / petal / background) — the \
                             canvas twin of --strapwork-bands (same DecorationPlan model as the \
                             SVG); non-islamic and never-clean cards surface an honest canvas \
                             error instead of painting",
                        );
                    ui.separator();
                    // Physical zoom cluster (wheel/pinch don't arrive on
                    // every desktop): +/− step around the canvas center,
                    // the percentage label doubles as zoom-reset.
                    if ui.button("+").clicked() {
                        self.zoom_by_step(1);
                    }
                    if ui
                        .button(self.zoom_label())
                        .on_hover_text("reset zoom to 100%")
                        .clicked()
                    {
                        self.zoom_reset();
                    }
                    if ui.button("−").clicked() {
                        self.zoom_by_step(-1);
                    }
                });
            });
        });

        if self.params_open {
            egui::TopBottomPanel::bottom("render_params").show(ctx, |ui| {
                self.draw_params(ui);
                ui.separator();
                ui.label("Color mode");
                let picks = mode_selector_row(ui, Some(self.app.color_mode), false);
                if let Some((m, _, true)) = picks.iter().find(|(_, _, c)| *c) {
                    // Same funnel as the Browse preview band: the
                    // canvas recolors live (paint reads `color_mode`)
                    // and the preview override follows, so Browse
                    // previews recolor to the detail view's choice.
                    self.set_preview_mode(*m);
                }
                ui.separator();
                let m = self.metadata();
                ui.horizontal(|ui| {
                    ui.label(format!("wallpaper group: {}", m.symmetry.group));
                    ui.label(format!("lattice: {}", m.symmetry.lattice));
                });
                if let Some([l1, l2]) = m.periodic {
                    ui.label(format!(
                        "basis: ({:.2},{:.2}) ({:.2},{:.2})",
                        l1.x, l1.y, l2.x, l2.y
                    ));
                }
                if let Some(n) = m.symmetry.notes {
                    ui.label(n);
                }
                ui.separator();
                self.draw_detail_view(ui);
            });
        }

        self.draw_canvas(ctx);
    }

    /// The full-width tab band: one selectable label per category in
    /// `TilingCategory::ALL` order with the card count (the match
    /// count while a search is active), then the search field, all in
    /// one wrapping row.
    fn draw_tab_row(&mut self, ui: &mut egui::Ui) {
        let searching = !self.search.trim().is_empty();
        // Two-phase: read tab state in the band, apply the click after,
        // so the band loop's borrow of `self.tabs` does not collide
        // with the mutable `select_tab` call.
        let mut clicked: Option<usize> = None;
        let mut exp_clicked = false;
        ui.horizontal_wrapped(|ui| {
            for (i, tab) in self.tabs.iter().enumerate() {
                let count = if searching {
                    tab_match_count(tab, &self.search)
                } else {
                    tab.card_count()
                };
                if ui
                    .selectable_label(
                        i == self.active_tab,
                        format!("{} ({})", tab.category, count),
                    )
                    .clicked()
                {
                    clicked = Some(i);
                }
            }
            // The trailing EXPERIMENTAL PANE pill (mirrors the TUI's
            // tab bar): yellow — apart from the shipped surface's
            // selection styling, so nothing in the pane can be mistaken
            // for a built-in — and trailing, never replacing a registry
            // pill. The count is ALWAYS the entry table's size: search
            // never scopes the pane (registry pills search-filter; this
            // one does not). The name + tooltip cue (pane render fix):
            // "PANE" separates the curated postings surface from the
            // registry's own Experimental card tab, and the tooltip
            // says so on hover.
            let exp_label =
                format!("EXPERIMENTAL PANE ({})", tess_core::experimental::entries().len());
            if ui
                .selectable_label(
                    self.exp_tab,
                    egui::RichText::new(&exp_label).color(egui::Color32::from_rgb(255, 200, 60)),
                )
                .on_hover_text("curated postings — not a registry category")
                .clicked()
            {
                exp_clicked = true;
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("search")
                    // Explicit id so the `/` key can `request_focus`
                    // it (the G5 search-focus binding) and the
                    // headless focus test can assert it.
                    .id(browse_search_id())
                    .desired_width(160.0),
            );
            // Physical card-size controls (the wheel/pinch gestures
            // don't arrive on every desktop): one column per press, the
            // count label doubles as reset-to-default. "+" = bigger
            // cards (fewer columns), "−" = smaller (more).
            ui.separator();
            if ui.button("−").clicked() {
                self.step_card_columns(1);
            }
            let cols_label = if self.card_grid_cols >= 1 {
                format!("{}×", self.card_grid_cols)
            } else {
                "cards".to_string()
            };
            if ui
                .button(cols_label)
                .on_hover_text("reset card size")
                .clicked()
            {
                self.set_card_target_w(CARD_TARGET_W);
            }
            if ui.button("+").clicked() {
                self.step_card_columns(-1);
            }
        });
        if let Some(i) = clicked {
            if self.exp_tab {
                // Leaving the pane through a registry pill: restore that
                // tab's card even when the index is unchanged — the
                // pane's Enter path moved the selection to the entry's
                // base tiling, so `select_tab`'s early-return would
                // leave it stranded in another tab's domain.
                self.exp_tab = false;
                self.restore_tab(i);
            } else {
                self.select_tab(i);
            }
        }
        if exp_clicked {
            self.exp_tab = true;
        }
    }

    /// Prev/next in the selected tiling's own tab (the tab you entered
    /// render from), wrapping — mirrors the TUI's `walk`, which
    /// follows the selected tiling's category. Updates the selection
    /// and that tab's selection memory so returning to Browse lands on
    /// the walked card.
    fn walk_render(&mut self, step: i32) {
        if let Some(cur) = self.exp_render {
            // A pane-opened render walks the curated ENTRY list, never
            // a registry tab — and never `tab_selected` (the pane is not
            // in the tab indexing domain). 0-safe, wrapping: the TUI's
            // render-mode entry walk.
            let n = tess_core::experimental::entries().len();
            let Some(next) = walk_index(n, Some(cur), step) else {
                return;
            };
            self.exp_cursor = next;
            self.exp_render = Some(next);
            let entry = &tess_core::experimental::entries()[next];
            self.select_id_synced(entry.tiling);
            // The walk re-applies the NEXT entry's flags (same contract
            // as `open_exp_entry`), then its `--param` overrides (the
            // open order select → flags → params); a named param
            // failure captions the detail card like on open.
            self.apply_exp_flags(entry);
            self.exp_param_err =
                tess_core::experimental::apply_pane_params(&mut self.app, entry.flags)
                    .err();
            return;
        }
        let ci = self
            .tabs
            .iter()
            .position(|t| t.card_index_of(self.app.selected_id()).is_some())
            .unwrap_or(self.active_tab);
        let tab = &self.tabs[ci];
        let next = match walk_index(
            tab.cards.len(),
            tab.card_index_of(self.app.selected_id()),
            step,
        ) {
            Some(i) => i,
            None => return,
        };
        let id = tab.cards[next].id;
        self.select_id_synced(id);
        self.tab_selected[ci] = Some(id.to_string());
    }

    /// The TUI's search jump: when the search text changes, the active
    /// tab moves to the first tab with at least one match. The
    /// selection itself is untouched (the user picks a card explicitly);
    /// an empty query never jumps.
    fn search_jump(&mut self) {
        if self.search.trim() == self.search_at_jump.trim() {
            return;
        }
        if let Some(idx) = first_matching_tab(&self.tabs, &self.search) {
            self.active_tab = idx;
        }
        self.search_at_jump = self.search.clone();
    }

    /// Select a tiling from the card grid: the app selection plus the
    /// active tab's selection memory, then enter Render mode (the
    /// full-window canvas), with the params panel re-expanded — the
    /// TUI's `open_render` (cursor kept in sync so `Esc` returns to
    /// this card).
    fn select_card(&mut self, id: &str) {
        self.select_id_synced(id);
        self.tab_selected[self.active_tab] = Some(id.to_string());
        // A registry-opened render is never pane-owned: Esc from here
        // lands on the grid, and Left/Right walk the tab, not the
        // entry list. Any flag-derived pane state clears with it.
        self.exp_render = None;
        self.clear_exp_flags();
        self.mode = GuiMode::Render;
        self.params_open = true;
    }

    /// Switch the active tab, restoring that tab's remembered card
    /// (per-tab selection memory; the canvas shows it on the next
    /// entry to Render).
    fn select_tab(&mut self, idx: usize) {
        if idx == self.active_tab {
            return;
        }
        self.restore_tab(idx);
    }

    /// The restoration half of [`GuiApp::select_tab`] without the
    /// same-index early return: make `idx` the active tab and restore its
    /// remembered card. Used by the pane exits (band click, Tab wrap),
    /// where the index can be unchanged while the selection is not.
    fn restore_tab(&mut self, idx: usize) {
        self.active_tab = idx;
        if let Some(id) = entry_selection(&self.tabs[idx], self.tab_selected[idx].as_deref()) {
            self.select_id_synced(id);
            self.tab_selected[idx] = Some(id.to_string());
        }
    }

    /// The active tab's cards passing the current search filter, in
    /// grid order — the list the browse cursor walks (the same
    /// predicate `draw_card_grid` snapshots, so a cursor position is
    /// an index into what the user actually sees).
    fn browse_filtered_ids(&self) -> Vec<&'static str> {
        self.tabs[self.active_tab]
            .cards
            .iter()
            .filter(|c| search_matches(c, &self.search))
            .map(|c| c.id)
            .collect()
    }

    /// The G4 browse cursor: the selected card's index in the
    /// filtered list. DERIVED from the selection (risk-of-drift rule:
    /// the `walk_render` precedent moves the selection itself, so
    /// `tab_selected` per-tab memory, `select_tab` restores, the
    /// `search_jump` tab jump and the grid's scroll-to-selected
    /// machinery all follow the cursor for free). When the selection
    /// is filtered out (or lives in another tab after a search jump),
    /// the TUI's `highlighted_card` fallback chain: the tab's
    /// remembered card if it is in the list, else the first match.
    fn browse_cursor_index(&self) -> Option<usize> {
        let ids = self.browse_filtered_ids();
        if ids.is_empty() {
            return None;
        }
        if let Some(i) = ids.iter().position(|id| *id == self.app.selected_id()) {
            return Some(i);
        }
        Some(
            self.tab_selected[self.active_tab]
                .as_deref()
                .and_then(|m| ids.iter().position(|id| *id == m))
                .unwrap_or(0),
        )
    }

    /// Walk the browse cursor by `step` (±1 horizontally, ±cols
    /// vertically, wrapping — the TUI's `move_cursor`), moving the
    /// SELECTION itself so the per-tab selection memory updates in
    /// the same stroke (constraint: cursor and `tab_selected` cannot
    /// drift). Unlike `select_card` this stays in Browse — the cursor
    /// moves the highlight, `Enter`/[`GuiApp::browse_open`] opens.
    fn browse_walk(&mut self, step: i32) {
        let ids = self.browse_filtered_ids();
        let Some(cur) = self.browse_cursor_index() else {
            return;
        };
        let Some(next) = walk_index(ids.len(), Some(cur), step) else {
            return;
        };
        let id = ids[next];
        self.select_id_synced(id);
        self.tab_selected[self.active_tab] = Some(id.to_string());
    }

    /// `Enter`/`Space`: open the cursor's card through the EXACT
    /// click path ([`GuiApp::select_card`] — selection + memory +
    /// Render + re-expanded panel), the TUI's `open_render` analogue.
    fn browse_open(&mut self) {
        let Some(i) = self.browse_cursor_index() else {
            return;
        };
        let id = self.browse_filtered_ids()[i];
        self.select_card(id);
    }

    /// The Browse keyboard model (G4+G5 — the TUI `handle_key` Browse
    /// arm mirrored), reached from `draw_browse` only while no widget
    /// owns the keyboard, so nothing fires while the search field is
    /// being typed in (the exact `+`/`−` guard):
    ///
    /// * arrows + `j`/`k`/`l` — walk the filtered grid; the row step
    ///   is the last recorded column count (`card_grid_cols`, ≥ 1
    ///   before the first grid pass). `h` steps left ONLY without
    ///   Shift: egui `Key::H` carries no letter case, so uppercase
    ///   `H` (Shift+H) is routed to the About panel instead — see the
    ///   `H` handler in [`eframe::App::update`] (the deliberate
    ///   deviation from the TUI, which owns no About panel).
    /// * `Enter` / `Space` — open the cursor's card.
    /// * `1`–`9` / `0` — jump to tab 1–9/10 (out-of-range digits are
    ///   ignored, the TUI's `switch_tab_to` ceiling: no tab past the
    ///   tenth has a digit).
    /// * `/` — focus the search field via `request_focus` on its
    ///   explicit id. The search text is kept (a GUI field is edited
    ///   in place; the TUI's `/`-clears-search would re-key
    ///   `search_at_jump` for no benefit).
    /// * `Tab` / `Shift+Tab` — wrap the band through the trailing
    ///   EXPERIMENTAL pane position ([`GuiApp::walk_tab_band`], the
    ///   TUI's `switch_tab` parity — ODM-1).
    fn browse_keys(&mut self, ctx: &egui::Context) {
        let (tab_jump, up, down, left, right, open, slash, tab_fwd, tab_back) = ctx.input(|i| {
            let tab = BROWSE_TAB_KEYS
                .iter()
                .find(|(k, _)| i.key_pressed(*k))
                .map(|&(_, idx)| idx);
            // Lowercase `h` (no Shift) walks left; Shift+H belongs to
            // the About panel. `key_pressed` cannot express the case
            // split (it ignores modifiers), so inspect the events.
            let h_left = i.events.iter().any(|e| {
                matches!(e, egui::Event::Key { key: egui::Key::H, pressed: true, modifiers, .. } if !modifiers.shift)
            });
            // ODM-1: Tab/BackTab (egui reports Shift+Tab as `Tab` with
            // the Shift modifier) walk the band through the trailing
            // EXPERIMENTAL position — the TUI's `switch_tab` parity.
            let mut tab_fwd = false;
            let mut tab_back = false;
            for e in &i.events {
                if let egui::Event::Key { key: egui::Key::Tab, pressed: true, modifiers, .. } = e {
                    if modifiers.shift {
                        tab_back = true;
                    } else {
                        tab_fwd = true;
                    }
                }
            }
            (
                tab,
                i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::K),
                i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::J),
                i.key_pressed(egui::Key::ArrowLeft) || h_left,
                i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::L),
                i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Space),
                i.key_pressed(egui::Key::Slash),
                tab_fwd,
                tab_back,
            )
        });
        if tab_fwd {
            self.walk_tab_band(1);
            return;
        }
        if tab_back {
            self.walk_tab_band(-1);
            return;
        }
        if let Some(idx) = tab_jump {
            if idx < self.tabs.len() {
                self.select_tab(idx);
            }
            return;
        }
        let cols = self.card_grid_cols.max(1) as i32;
        if up {
            self.browse_walk(-cols);
        }
        if down {
            self.browse_walk(cols);
        }
        if left {
            self.browse_walk(-1);
        }
        if right {
            self.browse_walk(1);
        }
        if open {
            self.browse_open();
        }
        if slash {
            ctx.memory_mut(|m| m.request_focus(browse_search_id()));
            // A real integration pairs the Slash press with Text("/")
            // in the same frame, and a TextEdit processes text the
            // frame it gains focus (builder.rs checks has_focus when
            // drawn) — without this, `/` would open the field already
            // filtered on "/". Only the guard branch reaches here (no
            // field had focus), so dropping the paired text is safe.
            ctx.input_mut(|i| {
                if let Some(pos) = i
                    .events
                    .iter()
                    .rposition(|e| matches!(e, egui::Event::Text(t) if t == "/"))
                {
                    i.events.remove(pos);
                }
            });
        }
    }

    /// The card grid filling the window: section headers (from
    /// `tess_core::section_key` — the crystal systems on the Wallpaper
    /// tab, the rank bands on the Laves tab) between rows of cards,
    /// each card = preview image + name + truncated description +
    /// small "group · lattice" line. Responsive column count
    /// ([`columns_for_width`]) with the cards stretched to fill: the
    /// column width is the available width minus the inter-column
    /// spacing, split among the columns ([`card_col_w`]), and each
    /// card allocates exactly that width ([`draw_card`]'s explicit
    /// allocation), so the grid fills the window edge to edge without
    /// overflowing.
    fn draw_card_grid(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        // Geometry diagnostics for the headless pass test: record the
        // rects of THIS pass only, so assertions read the last pass.
        self.card_rects.clear();
        // F1: the preview pool starts with the first grid pass (the
        // tabs have landed by then — `draw_browse` guards the pending
        // state). Gated on `!cfg!(test)` so the headless grid tests
        // keep their synchronous textures (`draw_card` falls back to
        // the sync path while `preview_txs` is empty).
        if !cfg!(test) && self.preview_txs.is_empty() {
            self.start_preview_pool(ctx);
        }
        let tab = &self.tabs[self.active_tab];
        // Owned snapshot of the filtered, in-order cards. The grid
        // closure below needs `&mut self` (texture cache, selection),
        // so no borrow of `self.tabs` may survive into it: every field
        // of `CardMeta` is `Copy`, so a struct literal copies each card
        // without requiring a `Clone` impl on the shared type.
        let cards: Vec<tess_core::CardMeta> = tab
            .cards
            .iter()
            .filter(|c| search_matches(c, &self.search))
            .map(|c| tess_core::CardMeta {
                id: c.id,
                name: c.name,
                description: c.description,
                category: c.category,
                group: c.group,
                lattice: c.lattice,
                notes: c.notes,
                params: c.params,
                class: c.class,
            })
            .collect();
        if cards.is_empty() {
            ui.label(if self.search.trim().is_empty() {
                "(no tilings in this tab)"
            } else {
                "(no matches)"
            });
            return;
        }
        // The Wallpaper tab (one card per group) opens with the
        // explicit catalog note — since M85 all 17 groups are
        // represented, the note reports the completed catalog.
        if tab.category == tess_core::TilingCategory::Wallpaper {
            ui.add(
                egui::Label::new(egui::RichText::new(
                    tess_core::wallpaper_gap_note(),
                )
                .small()
                .weak())
                .wrap_mode(egui::TextWrapMode::Wrap),
            );
            ui.add_space(2.0);
        }
        // Responsive columns over the current card target width ([`
        // columns_for_width`], fully dynamic — at least one, no
        // upper bound); the column width is the available width
        // minus the grid's horizontal spacing, split among the
        // columns ([`card_col_w`]). The preview image scales with
        // the target ([`card_img_size`] — ctrl+wheel / pinch / +/-
        // change it), and the card height follows so the grid stays
        // orthogonal at every zoom level.
        let avail = ui.available_width();
        let cols = columns_for_width(avail, self.card_target_w);
        let col_w = card_col_w(avail, cols, GRID_SPX);
        let img = card_img_size(self.card_target_w);
        self.card_grid_col_w = col_w;
        // Record the pass geometry for the +/− column-stepping
        // controls (they compute the next regime's target from these).
        self.card_grid_avail = avail;
        self.card_grid_cols = cols;
        // Copy the category out of the tab before the grid closure:
        // the closure takes `&mut self`, so no borrow of `self.tabs`
        // (or of `tab`) may survive into it.
        let tab_category = tab.category;
        // Scroll the selection into view only when (tab, selection)
        // actually changed since the last frame — the TUI's
        // last_highlighted guard; without it, manual scrolling would
        // be snapped back on every render.
        let changed = self.last_highlighted.0 != self.active_tab
            || self.last_highlighted.1 != self.app.selected_id();
        egui::Grid::new("card_grid").spacing([GRID_SPX, 8.0]).show(ui, |ui| {
            // Section the (already-ordered) card snapshot by
            // `section_key`; the snapshot is a local, so the closure
            // holds no borrows of `self` besides the `&mut` it needs
            // for the texture cache and click handling.
            for section in sectionize(tab_category, &cards) {
                if !section.header.is_empty() {
                    ui.end_row();
                    ui.add(egui::Label::new(egui::RichText::new(
                        section.header.to_string(),
                    )
                    .strong()
                    .color(SECTION_COLOR)));
                    ui.end_row();
                }
                for row in section.cards.chunks(cols) {
                    for card in row {
                        self.draw_card(ctx, ui, card, col_w, img, changed);
                    }
                    ui.end_row();
                }
            }
        });
        if changed {
            self.last_highlighted = (
                self.active_tab,
                self.app.selected_id().to_string(),
            );
        }
    }

    /// One card: preview texture (generated lazily, visible cards
    /// only), the two-line name, a truncated description, and a small
    /// "group · lattice" symmetry line — all STACKED vertically.
    ///
    /// The body is built with explicit geometry, no inherited layout:
    /// egui's `Grid` places cells inside a left-to-right ui, and
    /// `Frame::show`'s content child inherits that layout (`Ui::new_child`
    /// keeps the parent's `Layout` when the builder gives none), which
    /// flowed image + name + description + symmetry sideways — the
    /// description truncated to "…" and each card's min_rect grew past
    /// its column, overflowing the row. So instead of a Frame: the card
    /// allocates its exact cell rect ([`col_w`] × [`card_total_h`]) up
    /// front, paints fill/stroke on that rect (rounding 6.0 — the
    /// look the old `Frame` had), and draws the content in an explicit
    /// [`egui::Layout::top_down`] child inset by [`CARD_INNER_MARGIN`],
    /// where each single-line (ellipsized, never wrapped) label
    /// truncates at the full inner width. Every card gets the identical
    /// rect, so the grid stays orthogonal. Clicking selects the tiling
    /// and opens Render mode; the selected card gets the highlight fill
    /// and stroke.
    fn draw_card(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        card: &tess_core::CardMeta,
        col_w: f32,
        img: (u32, u32),
        scroll_to_selected: bool,
    ) {
        let selected = card.id == self.app.selected_id();
        let img_size = egui::vec2(img.0 as f32, img.1 as f32);
        let total_h = card_total_h(img.1);
        // The exact cell. Inside the grid, `next_cell` = max(allocated,
        // prev_col_width) = col_w, so the cell size — and the grid's
        // total width — are decided here, independent of the content.
        let (card_rect, _cell) =
            ui.allocate_exact_size(egui::vec2(col_w, total_h), egui::Sense::hover());
        self.card_rects.push(card_rect);
        // Lazy texture generation: generate (or reuse) the texture only
        // when the card's rect is near the scroll area's clip rect, so
        // the first frame pays only for the cards actually in view.
        // Production runs this through the async path (F1): a miss
        // enqueues the preview on the worker pool and the card shows
        // its dim placeholder until the texture is uploaded in-frame;
        // without a pool (tests) it is exactly the synchronous path.
        let handle = if ui.clip_rect().expand(32.0).intersects(card_rect) {
            self.card_texture_async(ctx, card, img.0, img.1)
        } else {
            None
        };
        // The card's look, painted straight onto the allocated rect:
        // fill + outline with the old Frame's rounding and colors
        // (selected: highlight fill + thicker cyan stroke).
        ui.painter().rect_filled(
            card_rect,
            6.0,
            if selected { SELECTED_FILL } else { egui::Color32::TRANSPARENT },
        );
        ui.painter().rect_stroke(
            card_rect,
            6.0,
            egui::Stroke::new(
                if selected { 2.0_f32 } else { 1.0_f32 },
                if selected { SELECTED_STROKE } else { CARD_STROKE },
            ),
        );
        // The content: an explicit TopDown child inset by the margin.
        // (Explicit `layout` is the whole point — without it, `new_child`
        // inherits the grid's horizontal flow.) Detached from the
        // parent's layout on purpose: the cell was already allocated,
        // and the child's painter shares the context's shape list, so
        // its shapes paint without merging min_rects back.
        let mut content = ui.new_child(
            egui::UiBuilder::new()
                .id_salt(card.id)
                .max_rect(egui::Rect::from_min_size(
                    card_rect.min + egui::vec2(CARD_INNER_MARGIN, CARD_INNER_MARGIN),
                    egui::vec2(card_inner_w(col_w, CARD_INNER_MARGIN), card_inner_h(img.1)),
                ))
                .layout(egui::Layout::top_down(egui::Align::LEFT)),
        );
        // Explicit row spacing (not the style's item spacing): the
        // card's content height is a constant, so all cards line up in
        // an orthogonal grid.
        content.spacing_mut().item_spacing.y = 0.0;
        match &handle {
            Some(h) => {
                content.add(egui::Image::from_texture(h).fit_to_exact_size(img_size));
            }
            None => {
                let (r, _) = content.allocate_exact_size(img_size, egui::Sense::hover());
                // Async pending preview (production only): a dim fill
                // in the same slot, so an in-flight card reads as
                // "rendering" rather than an empty hole. Gated on the
                // pool being live — the no-pool (test) path keeps the
                // historical shape stream exactly.
                if !self.preview_txs.is_empty() {
                    content
                        .painter()
                        .rect_filled(r, 4.0, egui::Color32::from_rgb(36, 39, 47));
                }
            }
        }
        content.add_space(CARD_ROW_SPX);
        // The card title: up to two lines of the name, each ellipsized
        // at the inner width. Both rows are always reserved (an empty
        // second line still takes its height, same pattern as the
        // empty-description case), so every card keeps the uniform
        // card size.
        let tlines = title_lines(card.name, NAME_CHARS_PER_LINE);
        content.add(
            egui::Label::new(egui::RichText::new(tlines[0].clone()).strong().size(16.0))
                .truncate(),
        );
        content.add_space(CARD_ROW_SPX);
        content.add(
            egui::Label::new(egui::RichText::new(tlines[1].clone()).strong().size(16.0))
                .truncate(),
        );
        content.add_space(CARD_ROW_SPX);
        // The schema summary sits directly under the name (the declared
        // classification facts, composed by tess-core; falls back to the
        // description fragment when the schema adds nothing). An empty
        // label still reserves the row's height, so a card without a
        // summary keeps the uniform card size.
        //
        // E13: the per-tiling citation (source/year — the one schema
        // segment `summary_line` composes for it) is dropped here.
        // The citation lives in the detail view's PART 2 source line
        // (and the Islamic F3 block), never on the card — tess-core is
        // not reachable from this job, so the strip is the card-side
        // half of the move.
        let (sym, summary) = tess_core::browse::attr_lines(card);
        let summary = strip_citation(&summary, citation_segment(card).as_deref());
        let desc = if summary.is_empty() {
            truncate_text(card.description, DESC_CHARS)
        } else {
            summary
        };
        content.add(
            egui::Label::new(egui::RichText::new(desc).size(13.0).color(DESC_COLOR))
                .truncate(),
        );
        content.add_space(CARD_ROW_SPX);
        // Symmetry line: "group · lattice" for periodic cards; the
        // declared translational character for the nonperiodic world
        // (never a bare "— · —").
        content.add(
            egui::Label::new(egui::RichText::new(sym).size(12.0).color(SYM_COLOR))
                .truncate(),
        );
        drop(content);
        // Click/hover on the exact cell rect, with a stable explicit id
        // (survives search/filter changes re-ordering the auto ids).
        let resp = ui.interact(card_rect, ui.id().with(card.id), egui::Sense::click());
        if resp.hovered() && !selected {
            ui.painter()
                .rect_stroke(card_rect, 6.0, egui::Stroke::new(1.0_f32, HOVER_STROKE));
        }
        if scroll_to_selected && selected {
            ui.scroll_to_rect(card_rect, Some(egui::Align::Center));
        }
        if resp.clicked() {
            let id = card.id.to_string();
            self.select_card(&id);
        }
    }

    /// The card preview texture for `card` at `w`×`h` pixels, lazily
    /// generated on first use and cached per (id, params-string, size).
    ///
    /// Window derivation is the TUI thumbnail's two-pass approach,
    /// shared via `tess_core::app`: a bounded ±10-world-unit probe
    /// captures the lattice basis (or the mean tile extent for
    /// aperiodic patches), `preview_window` fits the card aspect, and
    /// the generation retries with a shrinking window on refusal.
    ///
    /// Deliberately stays origin-centered: the `Tiling::default_view_center()`
    /// hook is consumed by the main view only (`App::new` / `reset_view`,
    /// via the hooked viewport), so a recentered thumbnail here would
    /// diverge from the main view's default framing. The ±10-unit probe
    /// and `preview_window` never read the hook; this card stays an
    /// identity view exactly like the TUI thumbnail, and the main view's
    /// per-tiling default is what changes.
    /// Rasterization uses the shared `tess_core::raster` with the
    /// identity palette, so pixel indices are positions in the
    /// effective mode's ramp (full 8-bit colors; the TUI maps the same
    /// indices to xterm-256). Colors follow the effective preview mode
    /// ([`GuiApp::card_preview_mode`]: the preview band's override
    /// while one is set, else the tiling's default) through
    /// [`ColorMode::preview_mode`] (`Single` falls back to `Proto`,
    /// which would render a featureless slab) — the TUI thumb
    /// semantics when no override is active. The ramp is selected per
    /// mode (mirroring [`paint::tile_rgb`]'s match) before the pixel
    /// loop: `Gray`/`PatternGray`/`Role`/`Metatile`/`Orientation`/
    /// `Level` each use their dedicated ramp; `Single`/`Pattern`/`Proto`
    /// /`Shape` fall back to the shared rainbow `PALETTE`. The identity
    /// palette has one entry per slot of the selected ramp, so a
    /// classification class lands on the ramp's own slot — the
    /// 8-entry rainbow-only map was hazard 2 and is gone.
    ///
    /// `glb-binary-n7` is the one tiling whose preview is rendered
    /// with overridden params (see `preview_params`): at its default
    /// scale 2.75 the preview window lands in the depth-4 budget band
    /// (cell-frame area ≈ 11.7 → est d=3 = 226, est d=4 = 858,
    /// est d=5 = 3264 > VIEW_BUDGET 2500 — the budget rule picks the
    /// largest d within budget, depth 4), which is ~7× more expensive
    /// per tile than the depth-3 probe and ~80% of the card's wall
    /// time. The preview is pinned to depth 3 via the tiling's own
    /// `depth` param instead of the rescaled-scale override it
    /// replaces (est d=3 = 226 ✓ — the preview generates ≈ that many
    /// tiles, same structural win). The window is unchanged (derived
    /// from the unmodified probe, which still runs at scale 2.75 and
    /// itself lands on depth 3); the rendered pattern keeps the
    /// default scale, so it is chunkier than the old finer-scaled
    /// preview — acceptable at card sizes. Only the preview generate
    /// + shrink-retry see the pin; the probe, the window derivation
    /// and every other tiling are untouched.
    fn card_texture(
        &mut self,
        ctx: &egui::Context,
        card: &tess_core::CardMeta,
        w: u32,
        h: u32,
    ) -> egui::TextureHandle {
        self.preview_texture(ctx, card.id, w, h)
    }

    /// The production (F1) card texture: a cache hit returns the
    /// handle immediately; a miss ENQUEUEs the preview job on the
    /// worker pool and returns `None` — the card's placeholder arm
    /// draws its body in the meantime, and
    /// [`GuiApp::poll_async_work`] uploads the result in-frame when
    /// it lands. No double generation: a key is enqueued only while
    /// it is in neither `card_textures` nor `in_flight`, and once
    /// uploaded it stays cached for the session (a tab switch
    /// away/back hits the cache — the cache is global, keyed by
    /// `(card, params, mode, size)`). The no-pool fallback (tests —
    /// the pool start is `cfg!(test)`-gated — or before the first
    /// grid pass) keeps the exact synchronous behavior.
    fn card_texture_async(
        &mut self,
        ctx: &egui::Context,
        card: &tess_core::CardMeta,
        w: u32,
        h: u32,
    ) -> Option<egui::TextureHandle> {
        let tiling = self
            .app
            .registry()
            .get(card.id)
            .expect("card id must be registered");
        let params = ParamSet::default_for(tiling.params());
        let preview_params = preview_params(&params, tiling.id());
        let params_str = preview_params_str(tiling.params(), &preview_params);
        let mode = self.card_preview_mode(tiling).preview_mode();
        let key = card_key(card.id, &params_str, mode, w, h);
        if let Some(t) = self.card_textures.get(&key) {
            return Some(t.clone());
        }
        if !self.preview_txs.is_empty() {
            if !self.in_flight.contains(&key) {
                self.in_flight.insert(key.clone());
                let n = self.preview_txs.len();
                let idx = self.preview_rr % n;
                self.preview_rr = idx.wrapping_add(1);
                let _ = self.preview_txs[idx].send(PreviewJob {
                    key: key.clone(),
                    id: card.id,
                    mode,
                    w,
                    h,
                    params_str: params_str.clone(),
                });
            }
            None
        } else {
            // No pool (tests): synchronous generation, byte-identical
            // to the historical path.
            Some(self.card_texture(ctx, card, w, h))
        }
    }

    /// Start the preview worker pool (F1): `PREVIEW_WORKERS` std
    /// threads, each with a cheap clone of the loaded registry (`Arc`
    /// card sharing — the eager registry build is paid ONCE on the
    /// tab-load worker, not per preview thread), rasterizing
    /// previews off the UI thread and sending `(key, ColorImage)`
    /// results over the channel; [`GuiApp::poll_async_work`] uploads
    /// them in-frame. The UI thread holds the N per-worker job
    /// `Sender`s in `preview_txs` — dropping the app drops all of
    /// them, disconnecting every worker's `recv` and exiting the
    /// threads. Started once, on the first production grid pass (by
    /// which point the tab list has landed); tests never start it (the
    /// start site is `cfg!(test)`-gated), so the headless grid tests
    /// keep their synchronous textures. `ctx` is a clone of the eframe
    /// context so each worker can `request_repaint` from its own thread
    /// after sending a result — the loop is event-driven (no continuous
    /// repaint), so a finished job must wake the UI thread or its
    /// `ColorImage` would sit in the channel until the next user input.
    fn start_preview_pool(&mut self, ctx: &egui::Context) {
        // One job channel PER worker (fan-out). mpsc receivers are not
        // cloneable, so the UI thread holds the N job `Sender`s and
        // round-robins enqueues across them ([`GuiApp::card_texture_async`]).
        // Each worker owns its own `Receiver` and pulls until its sender
        // is dropped (app close → all `preview_txs` drop → every worker's
        // `recv` disconnects → the threads exit). Results funnel to a
        // single `res_rx` the UI thread polls in-frame.
        let (res_tx, res_rx) = std::sync::mpsc::channel::<(String, egui::ColorImage)>();
        // Cloned from the loaded `App` registry: `Registry::Clone`
        // shares the `Arc<dyn Tiling>` cards, so each worker's copy is
        // cheap and no worker rebuilds the Hankin/θ-field constructors.
        let loaded_registry = self.app.registry().clone();
        for _ in 0..PREVIEW_WORKERS {
            let (wtx, wrx) = std::sync::mpsc::channel::<PreviewJob>();
            let res_tx = res_tx.clone();
            let registry = loaded_registry.clone();
            let wake = ctx.clone();
            // F2 phase 2: each worker shares the L2 disk store (a cheap
            // `Clone` — one `PathBuf` behind it). `None` in test builds.
            let store = self.preview_store.clone();
            std::thread::Builder::new()
                .name("tess-preview".into())
                .spawn(move || {
                    while let Ok(job) = wrx.recv() {
                        let img = run_preview_job(store.as_ref(), &registry, &job);
                        if res_tx.send((job.key, img)).is_err() {
                            break;
                        }
                        // Cross-thread wake-up: upload happens in the
                        // very next frame, not on the next user input.
                        wake.request_repaint();
                    }
                })
                .expect("preview worker spawn");
            self.preview_txs.push(wtx);
        }
        drop(res_tx);
        self.preview_rx = Some(res_rx);
    }

    /// The shared preview raster path of the card grid and the
    /// EXPERIMENTAL pane: generate tiling `id` at exactly `w`×`h`,
    /// cached per `(id, preview params, mode, size)`. The exact pixel
    /// size is IN the key, so a pane preview never re-keys a card-grid
    /// texture (or vice versa). The pipeline is [`GuiApp::card_texture`]'s
    /// (±10-unit probe → preview window → shrink-retry → raster → ramp).
    ///
    /// F2 phase 2 — the tiers, in order: L1 memory cache → L2 disk
    /// store ([`preview_image_from_store`]: a canonical hit downscales
    /// in milliseconds and needs no generate at all) → live
    /// generation. This path stays SYNCHRONOUS (it serves the
    /// EXPERIMENTAL pane, which must not block on a 30-CPU-s
    /// `render_canonical`): self-heal happens only in the pool's
    /// [`run_preview_job`].
    fn preview_texture(
        &mut self,
        ctx: &egui::Context,
        id: &'static str,
        w: u32,
        h: u32,
    ) -> egui::TextureHandle {
        self.preview_texture_with_params(ctx, id, None, w, h)
    }

    /// [`GuiApp::preview_texture`] with an optional param-set override:
    /// the pane's detail card passes its entry's `--param`-resolved set
    /// (`tess_core::experimental::pane_params`, falling back to the
    /// card defaults on a named error), so the pane thumbnail renders
    /// the entry's ACTUAL configuration (the 2026-12-06 consolidation
    /// carriers). The override rides the cache key's params segment —
    /// it never collides with a card-grid default-keyed texture — and
    /// the L2 store's key (a warmed `--param` render can hit). `None`
    /// is the plain-defaults path: every card-grid caller and the
    /// worker pool stay untouched.
    fn preview_texture_with_params(
        &mut self,
        ctx: &egui::Context,
        id: &'static str,
        override_params: Option<ParamSet>,
        w: u32,
        h: u32,
    ) -> egui::TextureHandle {
        let tiling = self
            .app
            .registry()
            .get(id)
            .expect("card id must be registered");
        let params = match override_params {
            Some(p) => p,
            None => ParamSet::default_for(tiling.params()),
        };
        let preview_params = preview_params(&params, tiling.id());
        let params_str = preview_params_str(tiling.params(), &preview_params);
        let mode = self.card_preview_mode(tiling).preview_mode();
        let key = card_key(id, &params_str, mode, w, h);
        if let Some(t) = self.card_textures.get(&key) {
            return t.clone();
        }
        let img = self
            .preview_store
            .as_ref()
            .and_then(|store| preview_image_from_store(store, id, &params_str, mode, w, h))
            .unwrap_or_else(|| {
                preview_image_with_params(self.app.registry(), id, Some(&params), mode, w, h)
            });
        let handle = ctx.load_texture(key.clone(), img, egui::TextureOptions::LINEAR);
        self.card_textures.insert(key, handle.clone());
        handle
    }
}

impl GuiApp {
    /// One physical zoom step on the Render canvas (`dir` +1 in, −1
    /// out, factor [`RENDER_ZOOM_STEP`] — the TUI's convention),
    /// anchored at the last canvas pass's center so the view stays
    /// put while zooming. Before the first canvas pass there is no
    /// anchor and the viewport center holds.
    fn zoom_by_step(&mut self, dir: i32) {
        let factor = if dir >= 0 {
            RENDER_ZOOM_STEP
        } else {
            1.0 / RENDER_ZOOM_STEP
        };
        let anchor = self.canvas_rect.map(|rect| {
            let c = rect.center();
            self.app.viewport.screen_to_world(
                (c.x - rect.min.x) as f64,
                (c.y - rect.min.y) as f64,
                rect.width() as f64,
                rect.height() as f64,
            )
        });
        self.app.zoom(factor, anchor);
    }

    /// Reset the zoom to the construction baseline (the zoom label's
    /// 100%); the center is untouched (⟲ reset re-centers).
    fn zoom_reset(&mut self) {
        if self.zoom_default > 0.0 {
            self.app.viewport.zoom = self.zoom_default;
        }
    }

    /// The G2a apply (the center field's two commit paths — the `set`
    /// button and Enter-in-field — funnel here): parse the field
    /// ([`parse_center_input`], the CLI `--center` shape) and write
    /// `app.viewport.center` DIRECTLY, exactly like a pan. No
    /// `select_id`, no `reset_view`, no `default_view_center` hook:
    /// those stay the only center re-seeds (the M220 invariant pinned
    /// by `select_id_preserves_user_pan_and_zoom`). A malformed or
    /// non-finite input is a silent no-op — the user's framing
    /// survives a typo. The canvas `RenderKey` includes the center,
    /// so the next `draw_canvas` pass regenerates in the new framing.
    fn apply_center_input(&mut self) {
        if let Some((x, y)) = parse_center_input(&self.center_input) {
            self.app.viewport.center = tess_core::Vec2::new(x, y);
        }
    }

    /// The zoom label shown between the −/+ buttons — the current zoom
    /// as a percentage of the construction baseline. Doubles as the
    /// reset button.
    fn zoom_label(&self) -> String {
        if self.zoom_default > 0.0 {
            let pct = (self.app.viewport.zoom / self.zoom_default * 100.0)
                .round()
                .max(1.0);
            format!("{pct:.0}%")
        } else {
            "zoom".to_string()
        }
    }

    /// The canvas cache key for `w` x `h`: the tiling id, the parameter
    /// fingerprint, the viewport (center + zoom), the canvas size, and
    /// the strapwork-bands toggle — everything that determines what the
    /// canvas paints. Callers pass the current viewport size so a window
    /// resize is a distinct key. Color mode is deliberately absent (see
    /// [`RenderKey`]).
    fn cache_key(&self, w: u32, h: u32) -> RenderKey {
        let v = &self.app.viewport;
        RenderKey {
            id: self.app.selected_id().to_string(),
            params: self.params_fingerprint(),
            center_x: v.center.x,
            center_y: v.center.y,
            zoom: v.zoom,
            w,
            h,
            strapwork_bands: self.strapwork_bands,
            strapwork_delta_deg: self.strapwork_delta_deg,
            strapwork: self.strapwork,
            decoration: self.decoration,
            medallion_weave: self.medallion_weave,
            interstitial_weave: self.interstitial_weave.clone(),
            motif: self.motif.clone(),
            construction_lines: self.construction_lines,
            construction_classes: self.construction_classes.clone(),
            symmetry_overlay: self.symmetry_overlay,
            vertex_orbits: self.vertex_orbits,
            dual_overlay: self.dual_overlay,
        }
    }

    /// The experimental render state — the fused wall map (or the
    /// named refusal), the symmetry overlay, the vertex orbits, the
    /// decoration plan (or the named refusal), and the dual tiles (or
    /// the named refusal) — computed once per regeneration, mirroring
    /// the CLI export's dispatch in `crates/tess-tui/src/main.rs`
    /// (the authoritative flag→API map) one-for-one. `None` when no
    /// experimental flag is on — the canvas stays byte-identical.
    fn compute_exp(
        &self,
        result: &tess_core::TilingResult,
        tiling_id: &str,
        region: &tess_core::BBox,
    ) -> Option<ExpCache> {
        // The full set of flags that drive the experimental passes.
        let any = self.decoration.is_some()
            || self.medallion_weave
            || self.interstitial_weave.is_some()
            || self.motif.is_some()
            || self.construction_lines
            || self.symmetry_overlay
            || self.vertex_orbits
            || self.dual_overlay
            || self.strapwork.is_some();
        if !any {
            return None;
        }
        let tiling: &dyn tess_core::Tiling = self.app.tiling();
        let tiles = &result.tiles;
        // ── The fused wall map dispatch (main.rs 1290-1460, order:
        // construction → interstitial → motif → medallion-weave →
        // plain delta; δ-free construction first by design). ──
        // The construction arm is keyed off the FLAG (not the angle):
        // `--strapwork` is consumed by the caption law / decoration
        // parse-law and is filtered to `None` while construction is on
        // (the map is δ-free).
        let walls: Result<tess_tilings::medallion::weave::FusedWeave, String> =
            if self.construction_lines {
                // The δ-free construction render (islamic expansion,
                // phase 2): the medallion chord layer as full supporting
                // lines, class-filtered. Non-carrier cards are a named
                // refusal — never a silent no-op. The all-empty
                // class-set refusal is the silent-no-op the census
                // found: a class set entirely off the carrier's
                // arrangement would render a blank page with exit 0.
                let classes = self
                    .construction_classes
                    .as_deref()
                    .unwrap_or(&tess_core::construction::DEFAULT_CLASSES);
                let wv = match tess_tilings::medallion::weave::fused_construction_lines(
                    tiling,
                    tiles,
                    region,
                    classes,
                ) {
                    Some(w) => w,
                    None => {
                        return Some(ExpCache {
                            walls: Err(format!(
                                "--construction-lines is not carried by tiling '{tiling_id}' (carriers: {})",
                                tess_tilings::medallion::weave::construction_carriers().join(", ")
                            )),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                };
                let extra: &[tess_core::strapwork::Wall] =
                    wv.med.as_ref().map_or(&[], |m| m.extra.as_slice());
                let empty =
                    tess_core::construction::empty_classes(extra, classes);
                if empty.len() == classes.len() && !empty.is_empty() {
                    let deg = |c: u8| 15 * c as u32;
                    let join_list = |v: &[u8]| -> String {
                        let d: Vec<String> =
                            v.iter().map(|c| format!("{}°", deg(*c))).collect();
                        match d.len() {
                            0 => String::new(),
                            1 => d[0].clone(),
                            2 => format!("{} and {}", d[0], d[1]),
                            _ => format!(
                                "{} and {}",
                                d[..d.len() - 1].join(", "),
                                d[d.len() - 1]
                            ),
                        }
                    };
                    return Some(ExpCache {
                        walls: Err(format!(
                            "--construction-lines resolves to zero canonical lines on tiling '{tiling_id}': the class set is entirely off the carrier's arrangement (empty classes: {}; the carrier's effective alphabet is {}; add a class the carrier actually draws)",
                            join_list(&empty),
                            join_list(&tess_core::construction::arrangement_alphabet(extra)),
                        )),
                        overlay: None,
                        orbits: None,
                        decoration: None,
                        dual: None,
                    });
                }
                Ok(wv)
            } else if let Some(raw) = &self.interstitial_weave {
                // Declared interstitial secondary (islamic expansion,
                // phase 1): the card's chosen interstice figure fused into
                // the same medallion layer as the primary record. The
                // raw token is validated upstream by `parse_pane_flags`;
                // a non-carrier card is a named refusal.
                let delta = match self.strapwork {
                    Some(d) => d,
                    None => {
                        return Some(ExpCache {
                            walls: Err(format!(
                                "--interstitial-weave requires --strapwork DEG"
                            )),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                };
                let sel = match raw.split_once(':') {
                    Some(("plain", deg_s)) => match deg_s.parse::<f64>() {
                        Ok(deg) => tess_tilings::medallion::weave::InterstitialSel::Plain { deg },
                        Err(_) => {
                            return Some(ExpCache {
                                walls: Err(format!(
                                    "bad --interstitial-weave '{raw}': angle is not a number"
                                )),
                                overlay: None,
                                orbits: None,
                                decoration: None,
                                dual: None,
                            });
                        }
                    },
                    Some(("star", deg_s)) => match deg_s.parse::<f64>() {
                        Ok(deg) => tess_tilings::medallion::weave::InterstitialSel::Star { deg },
                        Err(_) => {
                            return Some(ExpCache {
                                walls: Err(format!(
                                    "bad --interstitial-weave '{raw}': angle is not a number"
                                )),
                                overlay: None,
                                orbits: None,
                                decoration: None,
                                dual: None,
                            });
                        }
                    },
                    Some((kind, _)) => {
                        return Some(ExpCache {
                            walls: Err(format!(
                                "bad --interstitial-weave '{raw}': unknown kind '{kind}' (expected plain or star)"
                            )),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                    None => {
                        return Some(ExpCache {
                            walls: Err(format!(
                                "bad --interstitial-weave '{raw}': expected plain:<deg> or star:<deg>"
                            )),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                };
                match tess_tilings::medallion::weave::fused_weave_interstitial(
                    tiling,
                    tiles,
                    region,
                    delta,
                    sel,
                ) {
                    Some(w) => Ok(w),
                    None => Err(format!(
                        "--interstitial-weave is not carried by tiling '{tiling_id}' (carriers: {})",
                        tess_tilings::medallion::weave::interstitial_carriers().join(", ")
                    )),
                }
            } else if let Some(motif) = &self.motif {
                // The §22e motif layer: a tiling that carries no row for
                // the motif is a named refusal (never a silent fall-back).
                let delta = match self.strapwork {
                    Some(d) => d,
                    None => {
                        return Some(ExpCache {
                            walls: Err(format!("--motif {motif} requires --strapwork DEG")),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                };
                match tess_tilings::medallion::weave::fused_weave_motif(
                    tiling,
                    tiles,
                    region,
                    delta,
                    motif,
                ) {
                    Some(w) => Ok(w),
                    None => Err(format!(
                        "--motif {motif} is not carried by tiling '{tiling_id}' (carriers: {})",
                        tess_tilings::medallion::weave::motif_carriers(motif).join(", ")
                    )),
                }
            } else if self.medallion_weave {
                let delta = match self.strapwork {
                    Some(d) => d,
                    None => {
                        return Some(ExpCache {
                            walls: Err("--medallion-weave requires --strapwork DEG".to_string()),
                            overlay: None,
                            orbits: None,
                            decoration: None,
                            dual: None,
                        });
                    }
                };
                Ok(tess_tilings::medallion::weave::fused_weave(
                    tiling,
                    tiles,
                    region,
                    delta,
                ))
            } else if let Some(delta) = self.strapwork {
                Ok(tess_tilings::medallion::weave::FusedWeave {
                    walls: tess_core::strapwork::walls(tiles, delta),
                    med: None,
                })
            } else {
                Ok(tess_tilings::medallion::weave::FusedWeave {
                    walls: Vec::new(),
                    med: None,
                })
            };
        // The decoration gate: the plan is built on the SAME wall map
        // the renderer paints, on the padded region (the hairline inset
        // drops vertices that sit exactly on the region edge) — the same
        // `plan_decoration` / `plan_decoration_medallion` the CLI
        // decoration arm consumes, so the canvas and the SVG never drift.
        let decoration: Option<Result<tess_core::strapwork::DecorationPlan, String>> =
            self.decoration.map(|style| {
                let padded = region.padding(-1e-9);
                match &walls {
                    Err(msg) => Err(msg.clone()),
                    Ok(w) => {
                        let plan = match &w.med {
                            None => tess_core::strapwork::plan_decoration(
                                &w.walls,
                                0.1,
                                style,
                                &padded,
                            ),
                            Some(m) => tess_core::strapwork::plan_decoration_medallion(
                                &w.walls,
                                0.1,
                                style,
                                &padded,
                                Some(&m.ctx()),
                            ),
                        };
                        plan.map_err(|e| e.to_string())
                    }
                }
            });
        // The C5 certified-symmetry overlay: derived from the rendered
        // patch when the flag is on and the tiling is periodic; a silent
        // no-op (None) on aperiodic tilings, mirroring the export's law.
        let overlay = if self.symmetry_overlay {
            result.periodic.map(|p| {
                tess_core::symmetry::overlay::derive_overlay(
                    tiles,
                    result.symmetry.group,
                    p,
                    *region,
                )
            })
        } else {
            None
        };
        // The C1 vertex-figure-class orbit dots: derived purely from the
        // emitted tiles.
        let orbits: Option<Vec<tess_core::svg::VertexOrbit>> = if self.vertex_orbits {
            Some(tess_core::svg::vertex_orbits(tiles))
        } else {
            None
        };
        // The centered dual pair: the primal tiles + the centroid dual,
        // painted as a second mesh pass with the walls once on top. Built
        // only when decoration is NOT active — the CLI's decoration arm
        // never touches the dual (decoration wins), so the canvas skips
        // the (expensive) dual generation there too.
        let dual: Option<Result<Vec<tess_core::Tile>, String>> = if self.dual_overlay
            && self.decoration.is_none()
        {
            Some(self.compute_dual(tiling_id, region))
        } else {
            None
        };
        Some(ExpCache {
            walls,
            overlay,
            orbits,
            decoration,
            dual,
        })
    }

    /// The dual overlay's tile set: the third step of the export's
    /// `render_dual_overlay` — `dual_primal_for` → `dual` → `generate`.
    /// Returns the named refusal string (the canvas twin of the export's
    /// exit-1), never a partial overlay.
    fn compute_dual(
        &self,
        tiling_id: &str,
        region: &tess_core::BBox,
    ) -> Result<Vec<tess_core::Tile>, String> {
        let card = tess_tilings::dual::dual_primal_for(tiling_id).ok_or_else(|| {
            format!(
                "card '{tiling_id}' is not dualizable: --dual-overlay renders a card + its centroid dual, available for the 31 LatticeTiling cards (the Laves, dual-and-regular set — see `tess-tui list`) and all 81 isohedral cards; non-lattice cards (aperiodic, girih, hankin, non-lattice wallpaper families) carry no centroid dual"
            )
        })?;
        let dual_tiling = tess_tilings::dual::dual(&card, self.app.params()).ok_or_else(|| {
            format!(
                "card '{tiling_id}': centroid dual is degenerate (no dual cells); refusing to emit a partial overlay"
            )
        })?;
        let dual_result = dual_tiling.generate(
            self.app.params(),
            &tess_core::Query {
                region: *region,
            },
        );
        if let Some(msg) = dual_result.message {
            return Err(msg.to_string());
        }
        // Self-dual regular: square is self-dual — the dual (a half-cell
        // shift of the same grid) paints on top of the primal, nearly
        // identical geometry. Note, never a refusal (the canvas keeps the
        // primal pass for the benefit of the eye).
        if tiling_id == "square" {
            eprintln!(
                "note: 'square' is self-dual — the dual overlay double-paints nearly identical geometry (the dual is the same grid shifted by half a cell); the canvas is still written"
            );
        }
        Ok(dual_result.tiles)
    }

    /// The islamic strapwork-bands plan for the canvas (the
    /// `strapwork_bands` toggle): scoped to islamic-family cards through
    /// the same `tess_tilings::families::classify_into` the CLI's
    /// `--strapwork-bands` uses; the wall map is built at the pane-set
    /// contact angle `delta_deg` — the toggle-only path pins the
    /// canonical [`STRAPWORK_BANDS_GUI_DELTA_DEG`] (pre-fix behavior,
    /// kept for back-compat) and a pane-opened entry carries its own
    /// `--strapwork` value (the pane render fix) — and planned through
    /// the shared `plan_decoration` Fill pass — one decoration model,
    /// two renderers, so the canvas and the SVG never drift on *which*
    /// faces exist. Every refusal is honest: a non-islamic card, or a
    /// never-clean card (odd-degree vertices at the requested angle),
    /// fails with a user-facing string — never a silent 2-tone paint.
    fn compute_strapwork_plan(
        result: &tess_core::TilingResult,
        tiling_id: &str,
        region: &tess_core::BBox,
        delta_deg: f64,
        fused: Option<&std::result::Result<
            tess_tilings::medallion::weave::FusedWeave,
            String,
        >>,
    ) -> std::result::Result<tess_core::strapwork::DecorationPlan, String> {
        let islamic = tess_tilings::families::classify_into(tiling_id)
            .map(|c| c.families.contains(&"Islamic"))
            .unwrap_or(false);
        if !islamic {
            return Err(
                "strapwork-bands is scoped to islamic substrates; this tiling is not an islamic card"
                    .to_string(),
            );
        }
        // The wall map the bands fills are built from: the fused set
        // (construction/interstitial/motif/medallion, or the plain δ
        // map) whenever an experimental wall arm is active — the same
        // walls the CLI's `--strapwork-bands` consumes — and the plain
        // δ-walls otherwise (the toggle-only path, byte-identical to
        // pre-fix). A wall-map refusal propagates as the bands error.
        let walls: Vec<tess_core::strapwork::Wall> = match fused {
            Some(Ok(w)) => w.walls.clone(),
            Some(Err(msg)) => return Err(msg.clone()),
            None => tess_core::strapwork::walls(&result.tiles, delta_deg),
        };
        // The same hairline inset the CLI's --strapwork-bands arm
        // feeds (main.rs 1506-1517): drops vertices that sit exactly on
        // the region edge — a zero-face plan can otherwise render a
        // blank page where the CLI draws faces.
        tess_core::strapwork::plan_decoration(
            &walls,
            0.1,
            tess_core::strapwork::Decoration::Fill,
            &region.padding(-1e-9),
        )
        .map_err(|e| e.to_string())
    }

    /// Whether the cached canvas result is stale for `key` (never seen,
    /// or any component differs). A cheap field-wise comparison — the
    /// whole point of the cache is that this, not the generator, decides
    /// whether a frame regenerates.
    fn should_regen(&self, key: &RenderKey) -> bool {
        self.render_cache.as_ref().map(|c| &c.key) != Some(key)
    }

    fn draw_canvas(&mut self, ctx: &egui::Context) {
        let (painter, response, rect) = egui::CentralPanel::default()
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let resp = ui.interact(rect, ui.id().with("canvas"), egui::Sense::drag());
                (ui.painter_at(rect), resp, rect)
            })
            .inner;

        // egui's zoom_delta() is 1.0 when there is no zoom this frame
        // (0.0 is NOT the neutral value — that check would run every frame).
        let z = ctx.input(|i| i.zoom_delta());
        if z != 1.0 {
            let anchor = response.hover_pos().map(|p| {
                self.app.viewport.screen_to_world(
                    (p.x - rect.min.x) as f64,
                    (p.y - rect.min.y) as f64,
                    rect.width() as f64,
                    rect.height() as f64,
                )
            });
            self.app.zoom(z as f64, anchor);
        }
        // Physical zoom keys (+/−): same step as the top-strip buttons,
        // anchored at the canvas center (the wheel anchors at the
        // cursor; keys have none). Skipped while a widget owns the
        // keyboard — a param DragValue in edit mode may want '-' as a
        // sign.
        if !ctx.wants_keyboard_input() {
            let (zin, zout) = ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                )
            });
            let anchor = Some(self.app.viewport.screen_to_world(
                rect.width() as f64 / 2.0,
                rect.height() as f64 / 2.0,
                rect.width() as f64,
                rect.height() as f64,
            ));
            if zin {
                self.app.zoom(RENDER_ZOOM_STEP, anchor);
            }
            if zout {
                self.app.zoom(1.0 / RENDER_ZOOM_STEP, anchor);
            }
        }
        // Record for the zoom buttons' anchor (before the message
        // early-return below, so they anchor correctly even while the
        // too-many-tiles message shows).
        self.canvas_rect = Some(rect);
        if response.dragged() {
            let d = response.drag_delta();
            self.app.pan(d.x as f64, d.y as f64);
        }

        let w = rect.width().max(1.0) as u32;
        let h = rect.height().max(1.0) as u32;
        // Only regenerate when something that determines the result
        // changed: the tiling, any parameter, the viewport, or the size.
        // The canvas is painted every frame, but frames that do not
        // change any of those reuse the stored result — otherwise every
        // queued X11 event during a slow-frame would kick off another
        // multi-second generation (the OS "not responding" storm).
        let key = self.cache_key(w, h);
        if self.should_regen(&key) {
            let result = self.app.result(w, h);
            self.render_cache_misses += 1;
            // The experimental passes: the fused wall map, the symmetry
            // overlay, the vertex orbits, the decoration plan, and the
            // dual tiles — computed once per regeneration (the wall map
            // + `plan_decoration` is expensive — never a per-frame
            // recompute) and stored on the cache entry. `None` when no
            // experimental flag is on — the canvas stays byte-identical.
            let tiling_id = self.app.selected_id().to_string();
            let region = self.app.viewport.world_bbox(w, h);
            let exp = self.compute_exp(&result, &tiling_id, &region);
            // M245 strapwork-bands: the decoration plan is computed once
            // per regeneration and stored on the cache entry, keyed by
            // the toggle. It reuses the fused wall map whenever a wall
            // map is on (construction-lines / interstitial / motif /
            // medallion / plain delta) — the CLI's bands arm consumes
            // the same fused walls — and falls back to the plain δ-walls
            // only for the toggle-only path (byte-identical to pre-fix).
            // Decoration and bands are mutually exclusive (the CLI
            // refuses the combo), so bands is not computed when the
            // decoration arm is active.
            let strapwork = if self.strapwork_bands && self.decoration.is_none() {
                Some(Self::compute_strapwork_plan(
                    &result,
                    &tiling_id,
                    &region,
                    self.strapwork_delta_deg,
                    exp.as_ref().map(|e| &e.walls),
                ))
            } else {
                None
            };
            self.render_cache =
                Some(RenderCache { key, result, strapwork, exp });
        }
        let cache = self.render_cache.as_ref().unwrap();
        let result = &cache.result;

        let (br, bg_, bb) = paint::rgb(paint::BORDER);
        let (ar, ag, ab) = paint::rgb(paint::BACKGROUND);
        painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(ar, ag, ab));

        if let Some(msg) = &result.message {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(16.0),
                egui::Color32::from_rgb(224, 108, 117),
            );
            return;
        }

        // Experimental early-returns — the CLI's exit-1 twins. A wall-map
        // refusal (unsupported card / empty class set / missing DEG) and a
        // dual refusal surface as the same centered red text the
        // result.message path uses, and return before a single tile is
        // painted — the CLI emits no SVG in either case. Decoration is
        // handled further down (it needs to_screen); it rides the same
        // centered-refusal channel.
        if let Some(exp) = &cache.exp {
            if let Err(msg) = &exp.walls {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    msg,
                    egui::FontId::proportional(16.0),
                    egui::Color32::from_rgb(224, 108, 117),
                );
                return;
            }
            if let Some(Err(msg)) = &exp.dual {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    msg,
                    egui::FontId::proportional(16.0),
                    egui::Color32::from_rgb(224, 108, 117),
                );
                return;
            }
        }

        let zoom = self.app.viewport.zoom as f32;
        let center = self.app.viewport.center;
        let to_screen = |p: tess_core::Vec2| {
            egui::pos2(
                rect.center().x + (p.x - center.x) as f32 * zoom,
                rect.center().y - (p.y - center.y) as f32 * zoom,
            )
        };

        let border = egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(br, bg_, bb));
        // Landing B large-tile accent stroke (the `large_tile_outline`
        // toggle): the same family law as the SVG Pass 3
        // (`tess_core::svg::large_tile_outlined`) at
        // `LARGE_TILE_STROKE_FACTOR` × the base grout width, painted over
        // all grout. Off emits no shape at all.
        let accent = egui::Stroke::new(
            1.0_f32 * tess_core::svg::LARGE_TILE_STROKE_FACTOR as f32,
            {
                let (r, g, b) = paint::rgb(tess_core::svg::LARGE_TILE_ACCENT);
                egui::Color32::from_rgb(r, g, b)
            },
        );
        // ── Decoration twin (Kaplan §3.7): the decorated style replaces
        // the tiling render — paper (already painted) + faces → band
        // fills → side lines → interlace break quads → over-strand patches
        // → over-line segments, in the CLI's decoration arm order
        // (`crates/tess-tui/src/main.rs`). Faces use the CLI's fixed
        // two-tone law (`FacePaint::TwoTone` — the decoration arm never
        // palette-selects); the band fills' hole is repainted in paper
        // color to mimic the SVG's even-odd rule (epaint has no evenodd).
        // The decoration arm paints no tiling, walls, or overlays, so
        // both the base-mesh pass below and every experimental pass
        // after it are skipped by returning here. Dual-overlay is never
        // computed while decoration is on (decoration wins, documented).
        // A plan-level refusal (degenerate walls, etc.) surfaces on the
        // canvas as the same centered red text the result.message path
        // uses — never a partial decoration.
        if self.decoration.is_some() {
            let Some(exp) = &cache.exp else {
                // Invariant: decoration is on, so compute_exp returned
                // Some(_). Defensive: if it ever doesn't, render nothing
                // rather than a misleading tiling.
                return;
            };
            let Some(plan) = exp.decoration.as_ref() else {
                // Invariant: decoration is on, so exp.decoration is Some.
                return;
            };
            let plan = match plan {
                Ok(p) => p,
                Err(msg) => {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        msg,
                        egui::FontId::proportional(16.0),
                        egui::Color32::from_rgb(224, 108, 117),
                    );
                    return;
                }
            };
            let (pr, pg, pb) = paint::rgb(paint::BACKGROUND);
            let (br2, bg2, bb2) = paint::rgb(paint::BORDER);
            let (wr, wg, wb) = paint::rgb(tess_core::svg::DECOR_BAND);
            let line_w_px = plan.line_w * zoom as f64;
            // Faces: the wall-map face classes, painted two-tone.
            for (ring, cls) in &plan.faces {
                if ring.len() < 3
                    || ring.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let (r, g, b) = tess_core::svg::face_paint_rgb(
                    tess_core::svg::FacePaint::TwoTone,
                    *cls,
                    (pr, pg, pb),
                );
                let color = egui::Color32::from_rgb(r, g, b);
                let screen: Vec<egui::Pos2> = ring.iter().map(|p| to_screen(*p)).collect();
                let tris = tess_core::Polygon::new(ring.clone()).triangulate();
                let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                for p in &screen {
                    mesh.colored_vertex(*p, color);
                }
                for t in tris {
                    mesh.add_triangle(t[0], t[1], t[2]);
                }
                painter.add(egui::Shape::Mesh(mesh));
            }
            // Band fills: the outer ring (strand), then the hole repainted
            // in paper color — the even-odd rule's stand-in.
            let paper_color = egui::Color32::from_rgb(pr, pg, pb);
            for (outer, hole) in &plan.band_fills {
                if outer.len() < 3
                    || outer.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let color = egui::Color32::from_rgb(wr, wg, wb);
                let screen: Vec<egui::Pos2> = outer.iter().map(|p| to_screen(*p)).collect();
                let tris = tess_core::Polygon::new(outer.clone()).triangulate();
                let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                for p in &screen {
                    mesh.colored_vertex(*p, color);
                }
                for t in tris {
                    mesh.add_triangle(t[0], t[1], t[2]);
                }
                painter.add(egui::Shape::Mesh(mesh));
                if let Some(ho) = hole {
                    if ho.len() >= 3
                        && !ho.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                    {
                        let screen_h: Vec<egui::Pos2> =
                            ho.iter().map(|p| to_screen(*p)).collect();
                        let tris_h = tess_core::Polygon::new(ho.clone()).triangulate();
                        let mut mesh_h = egui::Mesh::with_texture(egui::TextureId::default());
                        for p in &screen_h {
                            mesh_h.colored_vertex(*p, paper_color);
                        }
                        for t in tris_h {
                            mesh_h.add_triangle(t[0], t[1], t[2]);
                        }
                        painter.add(egui::Shape::Mesh(mesh_h));
                    }
                }
            }
            // Side lines of every band (round caps/joins are egui's
            // default path stroke).
            let side_stroke = egui::Stroke::new(line_w_px as f32, egui::Color32::from_rgb(br2, bg2, bb2));
            for (ring, closed) in &plan.side_lines {
                if ring.len() < 2
                    || ring.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let screen: Vec<egui::Pos2> = ring.iter().map(|p| to_screen(*p)).collect();
                if *closed {
                    painter.add(egui::Shape::closed_line(screen, side_stroke));
                } else {
                    painter.add(egui::Shape::line(screen, side_stroke));
                }
            }
            // Interlace: background-coloured break quads…
            for quad in &plan.break_quads {
                if quad.len() < 3
                    || quad.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let screen: Vec<egui::Pos2> = quad.iter().map(|p| to_screen(*p)).collect();
                let tris = tess_core::Polygon::new(quad.clone()).triangulate();
                let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                for p in &screen {
                    mesh.colored_vertex(*p, paper_color);
                }
                for t in tris {
                    mesh.add_triangle(t[0], t[1], t[2]);
                }
                painter.add(egui::Shape::Mesh(mesh));
            }
            // …then the over-strand repainted across the break…
            for patch in &plan.break_patch {
                if patch.len() < 3
                    || patch.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let color = egui::Color32::from_rgb(wr, wg, wb);
                let screen: Vec<egui::Pos2> = patch.iter().map(|p| to_screen(*p)).collect();
                let tris = tess_core::Polygon::new(patch.clone()).triangulate();
                let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                for p in &screen {
                    mesh.colored_vertex(*p, color);
                }
                for t in tris {
                    mesh.add_triangle(t[0], t[1], t[2]);
                }
                painter.add(egui::Shape::Mesh(mesh));
            }
            // …and its side lines redrawn.
            for segs in &plan.over_lines {
                for (a, b) in segs {
                    if !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite() {
                        continue;
                    }
                    painter.add(egui::Shape::line(vec![to_screen(*a), to_screen(*b)], side_stroke));
                }
            }
            return;
        }
        // One ear-clipped triangulation per (proto, vertex-count, layout)
        // triple: the index triples transfer between two copies of a
        // prototile only when their vertex lists are *directly similar
        // with the index correspondence i↔i* — same polygon up to
        // translation, rotation, and uniform scale, starting at the same
        // structural vertex, traversed the same way. The first two key
        // components handle penrose, whose unpaired boundary triangles
        // (3 vertices) share proto 0/1 with 4-vertex rhombi; reusing a
        // 4-vertex triangulation on a 3-vertex mesh yields an
        // out-of-range index (epaint asserts in Mesh::is_valid → crash),
        // and reusing a 3-vertex one on a rhombus leaves it half
        // unfilled (dark background shows through). The layout
        // fingerprint handles everything else: the chair tiling emits
        // four rotation classes that all share proto 0 and 6 vertices,
        // but whose vertex lists start at different structural corners —
        // reusing one class's triangulation on another overfilled the
        // notch (concave reflex vertex) and the fill bled across the
        // tile walls into the neighboring chairs. The fingerprint is
        // invariant under translation/rotation/scale but changes under
        // cyclic shifts and mirrors, so every genuinely distinct vertex
        // layout gets its own triangulation. (egui's `convex_polygon`
        // fans the fill from vertex 0, which overfills concave tiles
        // such as the star-cross 16-gons; the mesh fill + line-loop
        // outline below is concave-safe.)
        let mut tri_cache: std::collections::HashMap<(u8, usize, u64), Vec<[u32; 3]>> =
            std::collections::HashMap::new();
        // Two passes, all fills before all outlines (the same fix SVG
        // export documents at `crates/tess-core/src/svg.rs` L15-31):
        // egui paints shapes in add order, and a `closed_line` stroke
        // (1.0 px) straddles its polygon edge — half a pixel pokes into
        // EVERY neighbor — so an interleaved per-tile pass lets a
        // later-drawn neighbor's fill cover the earlier tile's outline
        // half along the shared edge. For taylor-socolar, whose hexagons
        // are partitioned into 8 convex pieces including thin chord
        // strips (the "straps"), a strip loses its grout border on
        // every side shared with a later-drawn piece and visually merges
        // into the surrounding hexagon. Emitting all outlines after all
        // fills makes the border symmetric and order-independent.
        let mut outline_pts: Vec<Vec<egui::Pos2>> = Vec::with_capacity(result.tiles.len());
        let mut accent_pts: Vec<Vec<egui::Pos2>> = Vec::new();
        // The pattern-mode gray-collapse guard, detected once on the tile set
        // this canvas is about to fill (see [`tess_core::paint::PatternGuard`]).
        // Inactive unless this is a `Pattern` view in which every tile lands on
        // palette slot 0, so every other canvas frame colors exactly as before.
        let collapse = tess_core::paint::PatternGuard::detect(self.app.color_mode, &result.tiles);
        for tile in &result.tiles {
            let pts = &tile.poly.pts;
            if pts.len() < 3 {
                continue;
            }
            let screen: Vec<egui::Pos2> = pts.iter().map(|p| to_screen(*p)).collect();
            let (r, g, b) = paint::rgb(paint::tile_rgb_guarded(
                self.app.color_mode,
                tile,
                self.highlight_reflected,
                collapse,
            ));
            let color = egui::Color32::from_rgb(r, g, b);
            let tris = tri_cache
                .entry((tile.proto, pts.len(), layout_fingerprint(pts)))
                .or_insert_with(|| tile.poly.triangulate());
            let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
            for p in &screen {
                mesh.colored_vertex(*p, color);
            }
            for t in tris {
                mesh.add_triangle(t[0], t[1], t[2]);
            }
            painter.add(egui::Shape::Mesh(mesh));
            outline_pts.push(screen.clone());
            if self.large_tile_outline && tess_core::svg::large_tile_outlined(tile) {
                accent_pts.push(screen);
            }
        }
        for screen in &outline_pts {
            painter.add(egui::Shape::closed_line(screen.clone(), border));
        }
        // The accent trails every grout line (document order = paint
        // order), mirroring the SVG pass-3 ordering.
        for screen in &accent_pts {
            painter.add(egui::Shape::closed_line(screen.clone(), accent));
        }
        // Dual-overlay second mesh pass (the export's tandem render — primal,
        // then the centroid dual, then the walls once on top). The dual
        // tiles paint through the same law as the primal pass — fills,
        // outlines, large-tile accents — with their own per-set pattern
        // guard. Skipped on a refusal (the early-return above surfaces the
        // named refusal instead). The decoration arm never paints this —
        // it returned above.
        let mut dual_outline_pts: Vec<Vec<egui::Pos2>> = Vec::new();
        let mut dual_accent_pts: Vec<Vec<egui::Pos2>> = Vec::new();
        if self.dual_overlay {
            if let Some(exp) = &cache.exp {
                if let Some(Ok(dual_tiles)) = &exp.dual {
                    let dual_collapse = tess_core::paint::PatternGuard::detect(
                        self.app.color_mode,
                        dual_tiles,
                    );
                    for tile in dual_tiles {
                        let pts = &tile.poly.pts;
                        if pts.len() < 3 {
                            continue;
                        }
                        let screen: Vec<egui::Pos2> = pts.iter().map(|p| to_screen(*p)).collect();
                        let (r, g, b) = paint::rgb(paint::tile_rgb_guarded(
                            self.app.color_mode,
                            tile,
                            self.highlight_reflected,
                            dual_collapse,
                        ));
                        let color = egui::Color32::from_rgb(r, g, b);
                        let tris = tri_cache
                            .entry((tile.proto, pts.len(), layout_fingerprint(pts)))
                            .or_insert_with(|| tile.poly.triangulate());
                        let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                        for p in &screen {
                            mesh.colored_vertex(*p, color);
                        }
                        for t in tris {
                            mesh.add_triangle(t[0], t[1], t[2]);
                        }
                        painter.add(egui::Shape::Mesh(mesh));
                        dual_outline_pts.push(screen.clone());
                        if self.large_tile_outline && tess_core::svg::large_tile_outlined(tile) {
                            dual_accent_pts.push(screen);
                        }
                    }
                    for screen in &dual_outline_pts {
                        painter.add(egui::Shape::closed_line(screen.clone(), border));
                    }
                    for screen in &dual_accent_pts {
                        painter.add(egui::Shape::closed_line(screen.clone(), accent));
                    }
                }
            }
        }
        // Wall pass (the fused wall map, painted once after every tile
        // body — tiles, then the dual, then the marks): the same round-cap
        // grout the CLI's `svg_walls` emits, at the shared
        // `0.012 × min(w, h)` world-unit width. Both the decoration arm
        // (returned above) and the dual arm (walls on top, same pass)
        // flow through this. An empty set is byte-identical to no pass.
        if let Some(exp) = &cache.exp {
            if let Ok(wv) = &exp.walls {
                if !wv.walls.is_empty() {
                    let min_dim = rect.width().min(rect.height());
                    let wall_stroke = egui::Stroke::new(
                        (0.012 * min_dim as f64).max(0.003 * zoom as f64) as f32,
                        egui::Color32::from_rgb(br, bg_, bb),
                    );
                    for wall in &wv.walls {
                        if !wall.a.x.is_finite() || !wall.a.y.is_finite()
                            || !wall.b.x.is_finite() || !wall.b.y.is_finite()
                        {
                            continue;
                        }
                        painter.add(egui::Shape::line(
                            vec![to_screen(wall.a), to_screen(wall.b)],
                            wall_stroke,
                        ));
                    }
                }
            }
        }
        // C4 tile marks (the `tile_marks` toggle): built through the same
        // `Tiling::tile_marks` hook the SVG export consumes — one identity
        // model, two renderers, so the canvas and the SVG can never drift
        // on *which* marks exist. Open polylines (glyph ray stars, edge-pair
        // shaft + barb) at the shared `TILE_MARK_STROKE_FACTOR` × the base
        // grout width, each in its own mark color, trailing every grout.
        // Off adds no shape at all; non-isohedral cards emit an empty list.
        if self.tile_marks && !self.dual_overlay {
            let marks = self.app.tiling().tile_marks(&result.tiles, self.app.params());
            for m in marks {
                // Same law as the SVG's `deco_d`: any non-finite coordinate
                // drops the whole mark (never a partial polyline).
                if m.pts.len() < 2
                    || m.pts
                        .iter()
                        .any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let (r, g, b) = paint::rgb(m.color);
                let stroke =
                    egui::Stroke::new(tess_core::svg::TILE_MARK_STROKE_FACTOR as f32, {
                        egui::Color32::from_rgb(r, g, b)
                    });
                let screen: Vec<egui::Pos2> = m.pts.iter().map(|p| to_screen(*p)).collect();
                painter.add(egui::Shape::line(screen, stroke));
            }
        }
        // D4 prototile insets (the `prototile_insets` toggle): built
        // through the same `Tiling::prototile_insets` hook the SVG export
        // consumes — one dissection model, two renderers, so the canvas
        // and the SVG can never drift on *which* children exist. Closed
        // polylines (each child's outline) at the shared
        // `PROTOTILE_INSET_STROKE_FACTOR` × the base grout width, in the
        // shared violet accent, trailing every grout line. Off adds no
        // shape at all; degenerate / non-shape cards emit an empty list.
        if self.prototile_insets && !self.dual_overlay {
            let insets =
                self.app.tiling().prototile_insets(&result.tiles, self.app.params());
            for ins in insets {
                let pts = &ins.poly.pts;
                // Same law as the SVG's inset pass: fewer than 3 vertices
                // (or any non-finite coordinate) drops the whole child
                // outline (never a partial polyline).
                if pts.len() < 3
                    || pts
                        .iter()
                        .any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let (r, g, b) = paint::rgb(tess_core::svg::PROTOTILE_INSET_ACCENT);
                let stroke =
                    egui::Stroke::new(tess_core::svg::PROTOTILE_INSET_STROKE_FACTOR as f32, {
                        egui::Color32::from_rgb(r, g, b)
                    });
                let screen: Vec<egui::Pos2> = pts.iter().map(|p| to_screen(*p)).collect();
                painter.add(egui::Shape::closed_line(screen, stroke));
            }
        }
        // ── C5 certified-symmetry overlay (`symmetry_overlay`) and C1
        // vertex-orbit dots (`vertex_orbits`): the same derived groups the
        // SVG export consumes, fed through the same geometry helpers —
        // cell → closed gold outline, spokes → rose circles (one per
        // center, `fold` spokes at 2πk/fold), mirrors → solid green lines
        // slab-clipped to the region (via the private `line_bbox_endpoints`,
        // the same law as the SVG), glides → dashed cyan lines (3:2 dash
        // at the shared stroke), orbits → one filled circle per vertex,
        // ORBIT_A (figure class 0) / ORBIT_B (class 1) alternating. Both
        // are skipped when the dual arm is active — the CLI's dual arm
        // paints neither — and the decoration arm returned above.
        if !self.dual_overlay {
            if let Some(exp) = &cache.exp {
                let min_dim = rect.width().min(rect.height());
                let region = self.app.viewport.world_bbox(
                    rect.width().max(1.0) as u32,
                    rect.height().max(1.0) as u32,
                );
                if let Some(ov) = &exp.overlay {
                    let stroke_px = (0.008 * min_dim as f64).max(0.002 * zoom as f64) as f32;
                    let (cr, cg, cb) = paint::rgb(tess_core::svg::OVERLAY_CELL_GOLD);
                    let (rr, rg, rb) = paint::rgb(tess_core::svg::OVERLAY_ROT_ROSE);
                    let (mr, mg, mb) = paint::rgb(tess_core::svg::OVERLAY_MIRROR_GREEN);
                    let (gr, gg, gb) = paint::rgb(tess_core::svg::OVERLAY_GLIDE_CYAN);
                    // Unit cell: closed gold parallelogram.
                    if ov.cell.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
                        let screen: Vec<egui::Pos2> =
                            ov.cell.iter().map(|p| to_screen(*p)).collect();
                        painter.add(egui::Shape::closed_line(
                            screen,
                            egui::Stroke::new(stroke_px, egui::Color32::from_rgb(cr, cg, cb)),
                        ));
                    }
                    let radius = 0.12 * ov.scale * zoom as f64;
                    let spoke = 0.28 * ov.scale * zoom as f64;
                    // Rotation centers: rose filled circle + `fold` spokes.
                    let mut centers = ov.centers.clone();
                    centers.sort_by(|a, b| {
                        a.point
                            .x
                            .partial_cmp(&b.point.x)
                            .unwrap()
                            .then_with(|| a.point.y.partial_cmp(&b.point.y).unwrap())
                            .then_with(|| a.fold.cmp(&b.fold))
                    });
                    let rose_color = egui::Color32::from_rgb(rr, rg, rb);
                    for c in &centers {
                        if !c.point.x.is_finite() || !c.point.y.is_finite() {
                            continue;
                        }
                        painter.add(egui::Shape::Circle(egui::epaint::CircleShape::filled(
                            to_screen(c.point),
                            radius as f32,
                            rose_color,
                        )));
                        let n = c.fold as i64;
                        for k in 0..n {
                            let ang = std::f64::consts::TAU * k as f64 / n as f64;
                            let tip = tess_core::Vec2::new(
                                c.point.x + spoke * ang.cos(),
                                c.point.y + spoke * ang.sin(),
                            );
                            painter.add(egui::Shape::line(
                                vec![to_screen(c.point), to_screen(tip)],
                                egui::Stroke::new(stroke_px, rose_color),
                            ));
                        }
                    }
                    // Mirrors: solid green lines clipped to the region.
                    let mut mirrors = ov.mirrors.clone();
                    mirrors.sort_by(|a, b| {
                        let sa = a.point.dot(tess_core::Vec2::new(-a.direction.y, a.direction.x));
                        let sb = b.point.dot(tess_core::Vec2::new(-b.direction.y, b.direction.x));
                        a.direction
                            .x
                            .partial_cmp(&b.direction.x)
                            .unwrap()
                            .then_with(|| a.direction.y.partial_cmp(&b.direction.y).unwrap())
                            .then_with(|| sa.partial_cmp(&sb).unwrap())
                    });
                    for m in &mirrors {
                        if let Some((a, b)) = line_bbox_endpoints(m.point, m.direction, &region) {
                            painter.add(egui::Shape::line(
                                vec![to_screen(a), to_screen(b)],
                                egui::Stroke::new(
                                    stroke_px,
                                    egui::Color32::from_rgb(mr, mg, mb),
                                ),
                            ));
                        }
                    }
                    // Glides: dashed cyan lines (dash 3× / gap 2× stroke).
                    let mut glides = ov.glides.clone();
                    glides.sort_by(|a, b| {
                        let sa = a.point.dot(tess_core::Vec2::new(-a.direction.y, a.direction.x));
                        let sb = b.point.dot(tess_core::Vec2::new(-b.direction.y, b.direction.x));
                        a.direction
                            .x
                            .partial_cmp(&b.direction.x)
                            .unwrap()
                            .then_with(|| a.direction.y.partial_cmp(&b.direction.y).unwrap())
                            .then_with(|| sa.partial_cmp(&sb).unwrap())
                    });
                    let dash_on = (3.0 * stroke_px as f64).max(0.001 * zoom as f64) as f32;
                    let dash_off = (2.0 * stroke_px as f64).max(0.001 * zoom as f64) as f32;
                    for g in &glides {
                        if let Some((a, b)) = line_bbox_endpoints(g.point, g.direction, &region) {
                            for shape in egui::Shape::dashed_line_with_offset(
                                &[to_screen(a), to_screen(b)],
                                egui::Stroke::new(stroke_px, egui::Color32::from_rgb(gr, gg, gb)),
                                &[dash_on],
                                &[dash_off],
                                0.0,
                            ) {
                                painter.add(shape);
                            }
                        }
                    }
                }
                // C1 vertex-figure-class orbit dots: one filled circle per
                // vertex, alternating ORBIT_A / ORBIT_B by orbit index.
                if let Some(orbits) = &exp.orbits {
                    let radius_px = (0.008 * min_dim as f64).max(0.003 * zoom as f64) as f32;
                    for (i, orbit) in orbits.iter().enumerate() {
                        let (r, g, b) = paint::rgb(if i % 2 == 0 {
                            tess_core::svg::ORBIT_A
                        } else {
                            tess_core::svg::ORBIT_B
                        });
                        let color = egui::Color32::from_rgb(r, g, b);
                        for p in &orbit.points {
                            if !p.x.is_finite() || !p.y.is_finite() {
                                continue;
                            }
                            painter.add(egui::Shape::Circle(egui::epaint::CircleShape::filled(
                                to_screen(*p),
                                radius_px,
                                color,
                            )));
                        }
                    }
                }
            }
        }
        // M245 strapwork bands (the `strapwork_bands` toggle): the canvas
        // twin of the TUI's `--strapwork-bands` mode. The wall map's face
        // classes are painted through the SHARED colour law
        // `svg::face_paint_rgb` under the pane-set palette
        // (`strapwork_palette`: classic = the shipped M245 rule — class
        // 0 = star lapis, class 1 = petal ochre, else = background;
        // a pane-opened entry carries its own `--palette` mode) — the
        // same `DecorationPlan` and the same class→rgb mapping the SVG
        // export consumes, so the canvas and the SVG never drift on
        // *which* faces exist nor on their colors. The faces are the
        // dominant fused layer: they are painted last, on top of the
        // base tiling (the mode "replaces the tiling render" exactly as
        // the CLI dispatch does). A non-islamic card or a never-clean
        // card surfaces an honest centered error in the
        // `result.message` style instead of painting — never a silent
        // 2-tone. Off adds no shape at all (byte-identical canvas).
        if !self.dual_overlay {
          if let Some(outcome) = &cache.strapwork {
            match outcome {
                Err(msg) => {
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        msg,
                        egui::FontId::proportional(16.0),
                        egui::Color32::from_rgb(224, 108, 117),
                    );
                }
                Ok(plan) => {
                    for (ring, cls) in &plan.faces {
                        // Same law as the SVG's face pass (`deco_d`):
                        // fewer than 3 vertices, or any non-finite
                        // coordinate, drops the whole face (never a
                        // partial polygon).
                        if ring.len() < 3
                            || ring
                                .iter()
                                .any(|p| !p.x.is_finite() || !p.y.is_finite())
                        {
                            continue;
                        }
                        let bg = paint::rgb(tess_core::svg::DECOR_FACE_BG);
                        let (r, g, b) = tess_core::svg::face_paint_rgb(
                            self.strapwork_palette.face_paint(),
                            *cls,
                            bg,
                        );
                        let color = egui::Color32::from_rgb(r, g, b);
                        let screen: Vec<egui::Pos2> =
                            ring.iter().map(|p| to_screen(*p)).collect();
                        // Concave-safe fill: the same ear-clipped
                        // triangulation the tile mesh uses (egui's
                        // convex_polygon would overfill concave faces,
                        // e.g. the star-cross notches).
                        let tris = tess_core::Polygon::new(ring.clone()).triangulate();
                        let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                        for p in &screen {
                            mesh.colored_vertex(*p, color);
                        }
                        for t in tris {
                            mesh.add_triangle(t[0], t[1], t[2]);
                        }
                        painter.add(egui::Shape::Mesh(mesh));
                    }
                }
            }
          }
        }
    }

    fn draw_params(&mut self, ui: &mut egui::Ui) {
        ui.label("Parameters");
        let specs = self.app.tiling().params();
        if specs.is_empty() {
            ui.label("(none)");
            return;
        }
        for spec in specs {
            let cur = self
                .app
                .param_value(spec.id)
                .unwrap_or_else(|| spec.default_value());
            let next = ui
                .horizontal(|ui| {
                    ui.label(spec.label);
                    match spec.kind {
                        ParamKind::Float { min, max, step, .. } => {
                            let mut f = cur.as_f64().unwrap_or(0.0);
                            let changed = ui
                                .add(egui::DragValue::new(&mut f).range(min..=max).speed(step))
                                .changed();
                            changed.then_some(ParamValue::Float(f))
                        }
                        ParamKind::Angle { min, max, step, .. } => {
                            let mut f = cur.as_f64().unwrap_or(0.0);
                            let changed = ui
                                .add(egui::DragValue::new(&mut f).range(min..=max).speed(step))
                                .changed();
                            changed.then_some(ParamValue::Angle(f))
                        }
                        ParamKind::Int { min, max, step, .. } => {
                            let mut i = cur.as_i64().unwrap_or(0);
                            let changed = ui
                                .add(
                                    egui::DragValue::new(&mut i)
                                        .range(min..=max)
                                        .speed(step as f64),
                                )
                                .changed();
                            changed.then_some(ParamValue::Int(i))
                        }
                        ParamKind::Bool { default } => {
                            let mut b = cur.as_bool().unwrap_or(default);
                            let changed = ui.checkbox(&mut b, "").changed();
                            changed.then_some(ParamValue::Bool(b))
                        }
                    }
                })
                .inner;
            if let Some(v) = next {
                self.app.set_param_value(spec.id, v);
            }
        }
    }
}

// The canvas fills each tile with a mesh whose index triples come from
// a triangulation cached per prototile. Penrose is the only tiling that
// emits 3-vertex tiles: a Robinson triangle whose twin was culled at
// the view boundary (penrose.rs culls children per refinement step).
// Such a triangle shares its proto (0/1) with 4-vertex rhombi, so the
// cache must key on the vertex count as well: reusing a 4-vertex
// triangulation on a 3-vertex mesh yields an out-of-range index (the
// tessellator then panics — the crash-on-resize), and reusing a
// 3-vertex one on a rhombus leaves half of it unfilled (the dark
// sliver that reads as "dark-gray tiles" in mono mode).
//
// The metadata tests lock the side-panel contract: the probe region is a
// tiny box at the origin and must produce tiles for every registered
// tiling, and panel metadata must come from the cache, not from
// view-sized generation.
#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::OnceLock;

    use super::layout_fingerprint;
    use super::STRAPWORK_BANDS_GUI_DELTA_DEG;

    /// Shared, process-wide browse-tabs fixture: built once per test
    /// binary and reused by every test that needs the browser model.
    /// The tabs are pure (registry + classification, no test state),
    /// so sharing is behavior-identical to each test rebuilding them
    /// (the expensive ~10 s `browse_tabs_with` copy).
    static SHARED_TABS: OnceLock<Vec<tess_core::Tab>> = OnceLock::new();

    fn shared_tabs() -> &'static Vec<tess_core::Tab> {
        SHARED_TABS.get_or_init(|| {
            tess_core::browse_tabs_with(
                &tess_tilings::registry(),
                tess_tilings::classification,
            )
        })
    }

    /// A fresh [`super::GuiApp`] with the shared tabs fixture, mirroring
    /// `GuiApp::new()`'s field initialization exactly (the registry, the
    /// selection, the active tab, and the zoom baseline are all rebuilt
    /// per test, exactly as `new()` does). Private-field access is fine:
    /// these tests are a child module of `ui`.
    fn fresh_gui() -> super::GuiApp {
        fresh_gui_with(tess_tilings::registry())
    }

    /// Variant of [`fresh_gui`] with a caller-supplied registry — used by
    /// the `default_view_center` hook pin, which needs a single-tiling
    /// registry so the override (and not the 246-tiling full registry's
    /// first tiling) is what `App::new` seeds.
    fn fresh_gui_with(registry: tess_core::Registry) -> super::GuiApp {
        let app = tess_core::App::new(registry, 60.0);
        // The zoom label's 100% baseline: the construction zoom.
        let zoom_default = app.viewport.zoom;
        // Rebuild the tabs from the shared fixture: cheap (one
        // `Vec<CardMeta>` clone per tab; `CardMeta` is `Copy` and the
        // `TilingCategory` is `Copy`, but `Tab` itself is not `Clone`).
        let tabs: Vec<tess_core::Tab> = shared_tabs()
            .iter()
            .map(|t| tess_core::Tab {
                category: t.category,
                cards: t.cards.clone(),
            })
            .collect();
        let selected = app.selected_id().to_string();
        let active_tab = tabs
            .iter()
            .position(|t| t.cards.iter().any(|c| c.id == selected))
            .unwrap_or(0);
        let mut tab_selected = vec![None; tabs.len()];
        tab_selected[active_tab] = Some(selected.clone());
        super::GuiApp {
            app,
            mode: super::GuiMode::Browse,
            params_open: true,
            meta: None,
            render_cache: None,
            render_cache_misses: 0,
            tabs,
            active_tab,
            tab_selected,
            exp_tab: false,
            exp_cursor: 0,
            exp_render: None,
            exp_param_err: None,
            search_at_jump: String::new(),
            last_highlighted: (active_tab, selected),
            card_textures: HashMap::new(),
            card_target_w: super::CARD_TARGET_W,
            search: String::new(),
            card_rects: Vec::new(),
            card_grid_col_w: 0.0,
            card_grid_cols: 0,
            card_grid_avail: 0.0,
            canvas_rect: None,
            zoom_default,
            about_open: false,
            preview_mode: None,
            highlight_reflected: false,
            large_tile_outline: false,
            tile_marks: false,
            prototile_insets: false,
            decoration: None,
            medallion_weave: false,
            interstitial_weave: None,
            motif: None,
            construction_lines: false,
            construction_classes: None,
            symmetry_overlay: false,
            vertex_orbits: false,
            dual_overlay: false,
            strapwork: None,
            strapwork_bands: false,
            strapwork_delta_deg: STRAPWORK_BANDS_GUI_DELTA_DEG,
            strapwork_palette: tess_core::svg::Palette::Classic,
            preview_mode_rects: Vec::new(),
            center_input: String::new(),
            center_set_rect: None,
            // The async fields stay in their test defaults: no pending
            // tab load (the fixture tabs above are already loaded) and
            // no worker pool (the pool start is `cfg!(test)`-gated), and
            // no L2 store (F2 phase 2: the L2 read path is exercised by
            // dedicated tests that inject one through the field).
            tabs_rx: None,
            in_flight: std::collections::HashSet::new(),
            preview_txs: Vec::new(),
            preview_rr: 0,
            preview_rx: None,
            preview_store: None,
        }
    }

    #[test]
    fn gui_app_new_seeds_viewport_from_default_view_center_hook() {
        use tess_tilings::families::quasiperiodic::golden_rhomboid::GoldenRhomboidTiling;
        let registry = tess_core::Registry::new().register(GoldenRhomboidTiling);
        let gui = fresh_gui_with(registry);
        assert_eq!(gui.app.selected_id(), "golden-rhomboid");
        let c = gui.app.viewport.center;
        assert!(
            (c.x - 5.14).abs() < 1e-12 && (c.y - 3.67).abs() < 1e-12,
            "GUI GuiApp::new must seed the hook, got {:?}",
            c
        );
    }

    #[test]
    fn penrose_cache_valid_for_all_tiles() {
        let mut app = tess_core::App::new(tess_tilings::registry(), 60.0);
        app.select_id("penrose");
        let result = app.result(800, 600);
        assert!(result.message.is_none(), "{:?}", result.message);
        let mut cache: HashMap<(u8, usize, u64), Vec<[u32; 3]>> = HashMap::new();
        let mut n3 = 0usize;
        for tile in &result.tiles {
            let n = tile.poly.pts.len();
            if n == 3 {
                n3 += 1;
            }
            let tris = cache
                .entry((tile.proto, n, layout_fingerprint(&tile.poly.pts)))
                .or_insert_with(|| tile.poly.triangulate());
            for [a, b, c] in tris {
                assert!(
                    (*a as usize) < n && (*b as usize) < n && (*c as usize) < n,
                    "proto {} tile with {n} vertices got out-of-range cached index",
                    tile.proto
                );
            }
        }
        assert!(
            n3 > 0,
            "expected 3-vertex boundary triangles in the default penrose view, got 0"
        );
    }

    #[test]
    fn metadata_probe_covers_every_tiling() {
        let mut app = tess_core::App::new(tess_tilings::registry(), 60.0);
        let probe = tess_core::BBox::new(
            tess_core::Vec2::new(-0.5, -0.5),
            tess_core::Vec2::new(0.5, 0.5),
        );
        let ids: Vec<&'static str> = app.registry().iter().map(|t| t.id()).collect();
        for id in ids {
            app.select_id(id);
            let r = app.result_region(probe);
            assert!(
                !r.tiles.is_empty(),
                "{id}: metadata probe region produced no tiles"
            );
        }
    }

    #[test]
    fn metadata_cache_tracks_tiling_switch() {
        let mut gui = fresh_gui();
        let before = gui.metadata().symmetry.group;
        gui.app.select_id("penrose");
        let after = gui.metadata().symmetry.group;
        assert_ne!(before, after, "metadata did not refresh on tiling switch");
    }

    /// The canvas fills each tile from a triangulation cached per
    /// (proto, vertex-count) — the exact cache `draw_canvas` builds.
    /// Simulate it for EVERY registered tiling at the default view and
    /// assert the cached triangulation is complete (n − 2 triangles) and
    /// valid (indices in range). This guards the whole class of
    /// "some tiles render unfilled" bugs: a cache entry computed from a
    /// polygon of a different shape, or a broken triangulation, shows up
    /// here as a wrong triangle count or an out-of-range index.
    /// A cached triangulation is only valid for a tile whose vertex list is
/// directly similar (i↔i) to the tile that seeded the cache entry. The
/// failure mode this guards against — the chair bug — is invisible to
/// index-bounds and triangle-count checks: a fan triangulation computed
/// for one orientation, applied to a rotated copy whose vertex 0 sits
/// at a different structural corner, still yields n−2 in-range
/// triangles but *overfills the concave notch*, and the fill bleeds
/// across the tile walls. Overfill shows up as Σ|triangle areas| >
/// polygon area, so every cache HIT is area-checked here; fresh
/// entries are triangulated from the tile itself and covered by the
/// tess-core triangulate tests.
#[test]
    fn tri_cache_valid_for_all_tilings() {
        let mut app = tess_core::App::new(tess_tilings::registry(), 60.0);
        let ids: Vec<&'static str> = app.registry().iter().map(|t| t.id()).collect();
        for id in ids {
            app.select_id(id);
            let result = app.result(800, 600);
            assert!(result.message.is_none(), "{id}: {:?}", result.message);
            assert!(!result.tiles.is_empty(), "{id}: no tiles at default view");
            let mut cache: HashMap<(u8, usize, u64), Vec<[u32; 3]>> = HashMap::new();
            for tile in &result.tiles {
                let n = tile.poly.pts.len();
                assert!(n >= 3, "{id}: {n}-vertex tile");
                let (tris, fresh) = match cache
                    .entry((tile.proto, n, layout_fingerprint(&tile.poly.pts)))
                {
                    std::collections::hash_map::Entry::Occupied(e) => {
                        (e.into_mut(), false)
                    }
                    std::collections::hash_map::Entry::Vacant(e) => {
                        (e.insert(tile.poly.triangulate()), true)
                    }
                };
                assert_eq!(tris.len(), n - 2, "{id}: {n}-gon triangulation size");
                for [a, b, c] in tris.iter() {
                    assert!(
                        (*a as usize) < n && (*b as usize) < n && (*c as usize) < n,
                        "{id}: out-of-range index for proto {} {n}-gon",
                        tile.proto
                    );
                }
                if !fresh {
                    // Cached reuse: the seeded triangulation must still
                    // cover exactly this tile's polygon.
                    let pa = tile.poly.area();
                    let ta: f64 = tris
                        .iter()
                        .map(|[a, b, c]| {
                            let p = &tile.poly.pts[*a as usize];
                            let q = &tile.poly.pts[*b as usize];
                            let r = &tile.poly.pts[*c as usize];
                            ((q.x - p.x) * (r.y - p.y)
                                - (q.y - p.y) * (r.x - p.x))
                                .abs()
                                * 0.5
                        })
                        .sum();
                    assert!(
                        (ta - pa).abs() <= 1e-6 * pa,
                        "{id}: cached triangulation for proto {} {n}-gon \
                         covers {ta} != polygon {pa} (misaligned vertex \
                         lists — fill would bleed across tile walls)",
                        tile.proto
                    );
                }
            }
        }
    }

    /// The layout fingerprint must distinguish exactly the cases where
    /// sharing a triangulation is valid: rotation/translation copies
    /// hash equal (index correspondence survives), while cyclic shifts
    /// and mirrors hash differently (they do not).
    #[test]
    fn layout_fingerprint_matches_only_aligned_copies() {
        let v2 = |x: f64, y: f64| tess_core::Vec2::new(x, y);
        // A concave L-shape (the chair prototile).
        let a = [
            v2(0.0, 0.0),
            v2(2.0, 0.0),
            v2(2.0, 1.0),
            v2(1.0, 1.0),
            v2(1.0, 2.0),
            v2(0.0, 2.0),
        ];
        // 90° rotation + translation: every vertex maps i↔i — same key.
        let rot: Vec<tess_core::Vec2> =
            a.iter().map(|p| v2(-p.y + 5.0, p.x + 3.0)).collect();
        assert_eq!(
            layout_fingerprint(&a),
            layout_fingerprint(&rot),
            "rotation/translation copies must share a cache entry"
        );
        // Uniform scale: same key.
        let scaled: Vec<tess_core::Vec2> = a.iter().map(|p| v2(p.x * 3.0, p.y * 3.0)).collect();
        assert_eq!(layout_fingerprint(&a), layout_fingerprint(&scaled));
        // Cyclic shift of the same polygon: vertex 0 sits at a different
        // structural corner — must NOT share (this is exactly the chair
        // failure mode).
        let mut shifted = a[1..].to_vec();
        shifted.push(a[0]);
        assert_ne!(
            layout_fingerprint(&a),
            layout_fingerprint(&shifted),
            "cyclically shifted lists must get their own triangulation"
        );
        // Mirror: conjugate ratios — must not share.
        let mirrored: Vec<tess_core::Vec2> = a.iter().map(|p| v2(p.x, -p.y)).collect();
        assert_ne!(layout_fingerprint(&a), layout_fingerprint(&mirrored));
    }

    // ---- Tab/card browser pure logic (UI-2) -------------------------

    fn card_fix(
        id: &'static str,
        category: tess_core::TilingCategory,
        group: Option<tess_core::WallpaperGroup>,
        lattice: Option<tess_core::LatticeKind>,
    ) -> tess_core::CardMeta {
        tess_core::CardMeta {
            id,
            name: id,
            description: "",
            category,
            group,
            lattice,
            notes: None,
            params: 0,
            class: tess_core::TilingClass::EMPTY,
        }
    }

    /// Search matches on name, id, or description, case-insensitively;
    /// an empty (whitespace) query matches everything.
    #[test]
    fn search_matches_fields_and_empty_query() {
        let tabs = shared_tabs();
        let real = tabs
            .iter()
            .find_map(|t| t.cards.iter().find(|c| c.id == "penrose"))
            .expect("penrose card");
        assert!(super::search_matches(real, ""), "empty query must match");
        assert!(super::search_matches(real, "   "), "whitespace query must match");
        let name = real.name.to_lowercase();
        assert!(super::search_matches(real, &name), "name match");
        assert!(
            super::search_matches(real, real.name.to_uppercase().as_str()),
            "case-insensitive name match"
        );
        assert!(super::search_matches(real, "PENROSE"), "id match (case-insensitive)");
        // A description fragment (char-safe, not a byte slice).
        let desc: String = real.description.chars().take(5).collect();
        assert!(!desc.is_empty(), "penrose must have a description");
        assert!(super::search_matches(real, &desc), "description match");
        assert!(!super::search_matches(real, "zzz-no-match"), "no field contains it");
        let other = card_fix("other", tess_core::TilingCategory::Uniform, None, None);
        assert!(!super::search_matches(&other, "penrose"));
    }

    /// `tab_match_count` counts exactly the matching cards in a tab.
    #[test]
    fn tab_match_count_counts_only_matches() {
        let cards = vec![
            card_fix("a", tess_core::TilingCategory::Uniform, None, None),
            card_fix(
                "b",
                tess_core::TilingCategory::Uniform,
                None,
                None,
            ),
        ];
        let mut tab = tess_core::Tab {
            category: tess_core::TilingCategory::Uniform,
            cards,
        };
        tab.cards[1].name = "needle";
        assert_eq!(super::tab_match_count(&tab, "needle"), 1);
        assert_eq!(super::tab_match_count(&tab, ""), 2, "empty query: all");
        assert_eq!(super::tab_match_count(&tab, "zzz"), 0);
    }

    /// The search jump target is the FIRST tab with a match, in tab
    /// order; empty query or no match anywhere is `None`.
    #[test]
    fn first_matching_tab_is_the_first_tab_with_a_match() {
        let mk = |cat: tess_core::TilingCategory, id: &'static str| tess_core::Tab {
            category: cat,
            cards: vec![card_fix(id, cat, None, None)],
        };
        let mut tabs = vec![
            mk(tess_core::TilingCategory::Uniform, "alpha"),
            mk(tess_core::TilingCategory::Laves, "beta"),
            mk(
                tess_core::TilingCategory::Quasiperiodic,
                "gamma",
            ),
        ];
        // Give tabs 1 and 2 a shared name fragment that tab 0 lacks.
        tabs[1].cards[0].name = "betta-hunter";
        tabs[2].cards[0].name = "betta-fighter";
        assert_eq!(
            super::first_matching_tab(&tabs, "betta"),
            Some(1),
            "first matching tab wins"
        );
        assert_eq!(super::first_matching_tab(&tabs, ""), None);
        assert_eq!(super::first_matching_tab(&tabs, "zzz"), None);
    }

    /// Sectioning is by maximal runs of equal `section_key` in
    /// first-appearance order (non-contiguous repeats get their own
    /// runs), preserving card order.
    #[test]
    fn sectionize_runs_preserve_order_and_split_noncontiguous_keys() {
        let wp = tess_core::TilingCategory::Wallpaper;
        let p1 = tess_core::WallpaperGroup::P1;
        let cmm = tess_core::WallpaperGroup::Cmm;
        let cards = vec![
            card_fix("o1", wp, Some(p1), Some(tess_core::LatticeKind::Oblique)),
            card_fix("r1", wp, Some(tess_core::WallpaperGroup::Pm), Some(tess_core::LatticeKind::Rectangular)),
            card_fix("c1", wp, Some(cmm), Some(tess_core::LatticeKind::CenteredRectangular)),
            card_fix("r2", wp, Some(tess_core::WallpaperGroup::Pg), Some(tess_core::LatticeKind::Rectangular)),
            card_fix("s1", wp, Some(tess_core::WallpaperGroup::P4m), Some(tess_core::LatticeKind::Square)),
            card_fix("h1", wp, Some(tess_core::WallpaperGroup::P6m), Some(tess_core::LatticeKind::Hexagonal)),
            card_fix(
                "n1",
                tess_core::TilingCategory::Uniform,
                None,
                None,
            ),
        ];
        let sections = super::sectionize(wp, &cards);
        let headers: Vec<&str> = sections.iter().map(|s| s.header).collect();
        assert_eq!(
            headers,
            vec!["oblique", "rectangular", "centered", "rectangular", "square", "hexagonal", ""]
        );
        // Every card exactly once, in order.
        let flat: Vec<&str> = sections
            .iter()
            .flat_map(|s| s.cards.iter())
            .map(|c| c.id)
            .collect();
        assert_eq!(flat, vec!["o1", "r1", "c1", "r2", "s1", "h1", "n1"]);
    }

    /// On the real Wallpaper tab the sections are the crystal-system
    /// runs in `browse_tabs` order; the first card of each section sets
    /// the header, and every card is covered exactly once.
    #[test]
    fn sectionize_real_wallpaper_tab() {
        let tabs = shared_tabs();
        let wp = tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Wallpaper)
            .expect("wallpaper tab");
        assert!(!wp.cards.is_empty(), "wallpaper tab must not be empty");
        let sections = super::sectionize(tess_core::TilingCategory::Wallpaper, &wp.cards);
        let mut covered = 0usize;
        for s in &sections {
            assert!(!s.cards.is_empty());
            if !s.header.is_empty() {
                assert_eq!(
                    s.header,
                    tess_core::section_key(tess_core::TilingCategory::Wallpaper, &s.cards[0]),
                    "header must come from the section's first card"
                );
            }
            covered += s.cards.len();
        }
        assert_eq!(covered, wp.cards.len());
        // Crystal-system order: no section may re-appear before a later
        // crystal system (oblique before rectangular before centered
        // before square before hexagonal).
        let rank = |h: &str| match h {
            "" => 9,
            "oblique" => 0,
            "rectangular" => 1,
            "centered" => 2,
            "square" => 3,
            "hexagonal" => 4,
            _ => panic!("unexpected header {h:?}"),
        };
        let mut max_rank = 0u8;
        for s in &sections {
            let r = rank(s.header);
            assert!(
                r >= max_rank,
                "section order violated: {:?}",
                sections.iter().map(|x| x.header).collect::<Vec<_>>()
            );
            max_rank = r;
        }
    }

    /// Entering a tab restores the remembered card if it is still in
    /// the tab, else the first card.
    #[test]
    fn entry_selection_restores_remembered_or_first() {
        let cat = tess_core::TilingCategory::Uniform;
        let mut tab = tess_core::Tab {
            category: cat,
            cards: vec![
                card_fix("first", cat, None, None),
                card_fix("second", cat, None, None),
            ],
        };
        assert_eq!(
            super::entry_selection(&tab, Some("second")),
            Some("second"),
            "remembered card in tab is restored"
        );
        assert_eq!(
            super::entry_selection(&tab, Some("missing")),
            Some("first"),
            "remembered card gone: fall back to first"
        );
        assert_eq!(super::entry_selection(&tab, None), Some("first"));
        // A tab with no cards at all.
        tab.cards.clear();
        assert_eq!(super::entry_selection(&tab, None), None);
    }

    /// The texture cache key distinguishes (id, params, mode, size).
    /// The mode component (the preview band's recolor) must not let a
    /// mode change reuse a stale texture, and the size stays the last
    /// `|WxH` segment the col-pruning relies on.
    #[test]
    fn card_key_distinguishes_id_params_mode_size() {
        use tess_core::view::ColorMode;
        assert_eq!(
            super::card_key("chair", "scale=1", ColorMode::Proto, 120, 90),
            "chair|scale=1|proto|120x90"
        );
        assert_ne!(super::card_key("chair", "scale=1", ColorMode::Proto, 120, 90), super::card_key("chair", "scale=2", ColorMode::Proto, 120, 90));
        assert_ne!(super::card_key("chair", "scale=1", ColorMode::Proto, 120, 90), super::card_key("chair", "scale=1", ColorMode::Proto, 121, 90));
        assert_ne!(super::card_key("chair", "scale=1", ColorMode::Proto, 120, 90), super::card_key("other", "scale=1", ColorMode::Proto, 120, 90));
        // The new mode axis: same id/params/size, different mode → different key.
        assert_ne!(super::card_key("chair", "scale=1", ColorMode::Proto, 120, 90), super::card_key("chair", "scale=1", ColorMode::Shape, 120, 90));
        // The `|WxH` suffix contract the prune relies on survives the new segment.
        assert!(super::card_key("chair", "scale=1", ColorMode::Orientation, 120, 90).ends_with("|120x90"));
    }

    /// The params component of the cache key is the preview's actual
    /// values in declaration order — pinned so the preview cache key is
    /// stable across runs (the determinism contract).
    #[test]
    fn preview_params_str_pinned() {
        let registry = tess_tilings::registry();
        let star = registry.get("star-cross").expect("star-cross registered");
        let specs = star.params();
        assert_eq!(specs.len(), 3);
        assert_eq!(
            specs.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
            vec!["scale", "rotation", "star_radius"]
        );
        let got = super::preview_params_str(specs, &tess_core::params::ParamSet::default_for(specs));
        assert_eq!(got, "scale=1,rotation=0°,star_radius=0.50");
        assert_eq!(
            got,
            super::preview_params_str(specs, &tess_core::params::ParamSet::default_for(specs)),
            "deterministic"
        );
        // A parameterless declaration yields the empty params-string.
        assert_eq!(
            super::preview_params_str(&[], &tess_core::params::ParamSet::EMPTY),
            ""
        );
    }

    /// Truncation is char-safe (descriptions hold non-ASCII, e.g. the
    /// en dash) and appends an ellipsis only when it cuts.
    #[test]
    fn truncate_text_char_safe() {
        assert_eq!(super::truncate_text("abc", 5), "abc");
        assert_eq!(super::truncate_text("abcd", 4), "abcd");
        assert_eq!(super::truncate_text("abcdef", 4), "abc…");
        assert_eq!(super::truncate_text("abcdef", 1), "…");
        // The en dash in the Ammann–Beenker name: no byte-slice panic.
        let s = "Ammann–Beenker tiling";
        assert_eq!(super::truncate_text(s, 6), "Amman…");
        assert_eq!(super::truncate_text(s, s.chars().count()), s);
    }

    // ---- Single-pane browser pure logic (UI-3) ----------------------

    /// `columns_for_width` fits whole target-width cards with no
    /// upper bound (the target width is the squash floor, not a
    /// column cap), and degrades to a single column on degenerate
    /// widths.
    #[test]
    fn columns_for_width_is_fully_dynamic() {
        assert_eq!(super::columns_for_width(240.0, 240.0), 1, "exactly one target width");
        assert_eq!(super::columns_for_width(239.0, 240.0), 1, "narrow → 1");
        assert_eq!(super::columns_for_width(480.0, 240.0), 2, "exactly 2");
        assert_eq!(super::columns_for_width(479.0, 240.0), 1);
        assert_eq!(super::columns_for_width(640.0, 240.0), 2, "mid-size unchanged");
        assert_eq!(super::columns_for_width(1200.0, 240.0), 5, "previously clamped to 4");
        assert_eq!(super::columns_for_width(4000.0, 240.0), 16, "ultra-wide");
        assert_eq!(super::columns_for_width(100_000.0, 240.0), 416, "no upper clamp");
        assert_eq!(super::columns_for_width(0.0, 240.0), 1, "zero width");
        assert_eq!(super::columns_for_width(f32::NAN, 240.0), 1, "non-finite width");
        assert_eq!(super::columns_for_width(1000.0, 0.0), 1, "non-positive card width");
    }

    /// `walk_index` wraps at both ends, handles empty tabs, and
    /// tolerates a missing or out-of-range cursor.
    #[test]
    fn walk_index_wraps_and_degrades() {
        assert_eq!(super::walk_index(5, Some(0), -1), Some(4), "prev wraps to last");
        assert_eq!(super::walk_index(5, Some(4), 1), Some(0), "next wraps to first");
        assert_eq!(super::walk_index(5, Some(2), 1), Some(3));
        assert_eq!(super::walk_index(5, Some(2), -1), Some(1));
        assert_eq!(super::walk_index(1, Some(0), 1), Some(0), "single card: stays");
        assert_eq!(super::walk_index(0, Some(0), 1), None, "empty tab");
        assert_eq!(super::walk_index(5, None, 1), Some(1), "missing cursor starts at 0");
        assert_eq!(super::walk_index(5, None, -1), Some(4));
        assert_eq!(
            super::walk_index(5, Some(9), 1),
            Some(0),
            "out-of-range cursor clamps to last, then wraps"
        );
    }

    // ---- Browse grid width/height math (UI-4) -----------------------

    /// The width math fills the window exactly: with
    /// `col_w = card_col_w(avail, cols, GRID_SPX)` each card's outer
    /// (grid-cell) width is exactly `col_w`, so
    /// `cols·col_w + (cols−1)·GRID_SPX == avail` — this is what keeps
    /// the right-most column from being clipped.
    #[test]
    fn card_grid_fills_the_width_exactly() {
        for &avail in &[800.0, 960.0, 1280.0, 1920.0, 100_000.0] {
            let cols = super::columns_for_width(avail, super::CARD_TARGET_W);
            // Fully dynamic: the count is exactly the floor of
            // `avail / CARD_TARGET_W` (≥1), not a clamped range.
            assert_eq!(cols, (avail / super::CARD_TARGET_W).floor() as usize);
            let col_w = super::card_col_w(avail, cols, super::GRID_SPX);
            let cell_w = super::card_outer_w(
                super::card_inner_w(col_w, super::CARD_INNER_MARGIN),
                super::CARD_INNER_MARGIN,
            );
            let total = cols as f32 * cell_w + (cols - 1) as f32 * super::GRID_SPX;
            assert!(
                (total - avail).abs() < 1e-3,
                "avail={avail} cols={cols}: total {total} must equal avail"
            );
        }
    }

    /// `card_inner_w` and `card_outer_w` are inverses (the inner
    /// width clamps at zero when the column is narrower than the two
    /// margins).
    #[test]
    fn card_width_inner_outer_round_trip() {
        for &col_w in &[20.0, 100.0, 240.0, 230.5, 1000.0] {
            let w = super::card_inner_w(col_w, super::CARD_INNER_MARGIN);
            assert!(w >= 0.0);
            assert!(
                (super::card_outer_w(w, super::CARD_INNER_MARGIN) - col_w).abs() < 1e-6,
                "col_w={col_w}"
            );
        }
        // A column narrower than the two margins clamps the inner
        // width to 0; the frame keeps its margins.
        assert_eq!(super::card_inner_w(4.0, super::CARD_INNER_MARGIN), 0.0);
        assert_eq!(
            super::card_outer_w(0.0, super::CARD_INNER_MARGIN),
            2.0 * super::CARD_INNER_MARGIN
        );
    }

    /// The preview image scales linearly with the card target width
    /// (default → the historical 120×90) and keeps the 4:3 preview
    /// aspect at every zoom level.
    #[test]
    fn card_img_size_scales_with_target() {
        assert_eq!(super::card_img_size(super::CARD_TARGET_W), (120, 90));
        assert_eq!(super::card_img_size(super::CARD_W_MAX), (240, 180));
        assert_eq!(super::card_img_size(super::CARD_W_MIN), (75, 56));
        assert_eq!(super::card_img_size(192.0), (96, 72));
        for &t in &[
            super::CARD_W_MIN,
            192.0,
            super::CARD_TARGET_W,
            300.0,
            super::CARD_W_MAX,
        ] {
            let (w, h) = super::card_img_size(t);
            assert_eq!(h, w * super::CARD_IMG_H / super::CARD_IMG_W, "4:3 at {t}");
        }
    }

    /// The card-size control clamps to [`super::CARD_W_MIN,
    /// super::CARD_W_MAX`] and, on every actual change, prunes preview
    /// textures of other sizes (the cache is keyed by exact pixel
    /// size, so stale-size textures are dead weight under continuous
    /// wheel zoom). Pruning is exercised through a real headless pass:
    /// textures are generated at the default size, resizing drops
    /// them, and the next pass regenerates at the new size.
    #[test]
    fn set_card_target_w_clamps_and_prunes_textures() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0));
        let pass = |gui: &mut super::GuiApp| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("browser")
                        .show(ui, |ui| gui.draw_card_grid(ctx, ui));
                });
            });
        };
        for _ in 0..2 {
            pass(&mut gui);
        }
        assert!(
            gui.card_textures.keys().any(|k| k.ends_with("|120x90")),
            "default pass generates 120x90 textures"
        );
        // Resize: every stale-size texture is pruned immediately (the
        // new size regenerates on the next draw pass).
        gui.set_card_target_w(360.0);
        assert_eq!(gui.card_target_w, 360.0);
        assert!(
            gui.card_textures.is_empty(),
            "120x90 textures pruned on resize"
        );
        pass(&mut gui);
        assert!(
            gui.card_textures.keys().all(|k| k.ends_with("|180x135")),
            "zoomed pass regenerates at the new size"
        );
        // Clamps: way past the max lands exactly on it, way below the
        // min on it.
        gui.set_card_target_w(10_000.0);
        assert_eq!(gui.card_target_w, super::CARD_W_MAX);
        gui.set_card_target_w(0.0);
        assert_eq!(gui.card_target_w, super::CARD_W_MIN);
    }

    /// PRUNE-ON-TARGET-CHANGE (phase-2a recon hardening): while target
    /// A (the default 120x90 preview) is active, textures are generated
    /// and cached; switching the target width prunes every stale-size
    /// entry at the moment of the change (the `retain` in
    /// `set_card_target_w_impl`) — the next generation under B never
    /// reuses A's textures. Distinct from the headless-pass prune pin:
    /// this one drives the production cache directly and pins the
    /// synchronous (not lazy, not next-pass) prune semantics.
    #[test]
    fn card_texture_cache_pruned_on_target_change() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        let card = card_fix(
            "penrose",
            tess_core::TilingCategory::Uniform,
            None,
            None,
        );
        // While target A is active: generate (the default 120x90 size).
        let _a_handle = gui.card_texture(&ctx, &card, 120, 90);
        assert_eq!(
            gui.card_textures.len(), 1,
            "A's texture generated and cached"
        );
        assert!(
            gui.card_textures.keys().all(|k| k.ends_with("|120x90")),
            "A-size textures under the default target"
        );
        // Switch target A → B (360.0 → 180x135): A's entries are dropped
        // synchronously, before any regeneration pass runs.
        gui.set_card_target_w(360.0);
        assert_eq!(
            gui.card_textures.len(), 0,
            "A's entries pruned at the target-change moment"
        );
        // Generate under target B: only B-size entries exist; A's stay gone.
        let _b_handle = gui.card_texture(&ctx, &card, 180, 135);
        assert_eq!(gui.card_textures.len(), 1);
        assert!(
            gui.card_textures.keys().all(|k| k.ends_with("|180x135")),
            "B's textures regenerated at the new size"
        );
    }

    /// KEY SENSITIVITY (phase-2a recon hardening): the card-texture cache
    /// is keyed by (id, params_str, mode, size) — `card_key`. Same id + same
    /// params + same size through the real production path = a HIT (no
    /// regeneration; the same texture handle is reused). The same id at
    /// the same size with a different params_str keys to a DIFFERENT
    /// entry, so the cache never silently reuses a stale texture across
    /// a params change. The production card path always renders at the
    /// tiling's default params (the TUI card semantics), so the
    /// params_str-change side is pinned via the production `card_key`
    /// plus the real map entry count — no production counter is needed.
    #[test]
    fn card_texture_cache_key_sensitive_to_params_str() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        let card = card_fix(
            "star-cross",
            tess_core::TilingCategory::Uniform,
            None,
            None,
        );
        // Same id + same params + same size → HIT.
        let h1 = gui.card_texture(&ctx, &card, 120, 90);
        let entries = gui.card_textures.len();
        let h2 = gui.card_texture(&ctx, &card, 120, 90);
        assert_eq!(
            gui.card_textures.len(), entries,
            "same key must hit (no regeneration)"
        );
        assert!(h1 == h2, "the hit reuses the same texture handle");
        // Same id + same size + different params_str → different key.
        let specs = gui
            .app
            .registry()
            .get(card.id)
            .expect("star-cross is registered")
            .params();
        let default_str = super::preview_params_str(
            specs,
            &tess_core::params::ParamSet::default_for(specs),
        );
        let changed_str = "scale=2,rotation=0°,star_radius=0.50";
        assert_ne!(default_str, changed_str);
        let k_default = super::card_key(card.id, &default_str, tess_core::view::ColorMode::Proto, 120, 90);
        let k_changed = super::card_key(card.id, &changed_str, tess_core::view::ColorMode::Proto, 120, 90);
        assert_ne!(
            k_default, k_changed,
            "params_str must be part of the cache key — otherwise a params change reuses a stale texture"
        );
    }

    /// Per-size keying (phase-2a recon hardening): the same card id at
    /// two sizes is two distinct map entries — the cache is keyed by the
    /// exact pixel size, so one size never silently reuses another's
    /// texture.
    #[test]
    fn card_texture_cache_keyed_per_size() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        let card = card_fix(
            "penrose",
            tess_core::TilingCategory::Uniform,
            None,
            None,
        );
        let _h120 = gui.card_texture(&ctx, &card, 120, 90);
        let _h180 = gui.card_texture(&ctx, &card, 180, 135);
        assert_eq!(
            gui.card_textures.len(), 2,
            "one entry per exact (id, params, size)"
        );
        assert!(gui.card_textures.keys().any(|k| k.ends_with("|120x90")));
        assert!(gui.card_textures.keys().any(|k| k.ends_with("|180x135")));
    }

    // ---- F2 phase 2: L2 disk store (card previews) -------------------

    /// A per-test temp dir for L2 store fixtures. Never inside the repo
    /// (a stray `resolve()` walk-up must not see it), and per-test by
    /// name so parallel tests in this binary don't share rows.
    fn temp_store_dir(name: &str) -> std::path::PathBuf {
        let mut dir = std::env::temp_dir();
        dir.push(format!("tess-gui-l2-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp store dir");
        dir
    }

    /// Store the canonical row for `star-cross`'s default card under
    /// the production key law (the same defaults → preview params →
    /// params_str → preview mode chain `tess-tui warm` uses) and return
    /// the (store dir, params_str, mode) the tests assert on.
    fn store_star_cross_row(dir: &std::path::Path) -> (String, tess_core::view::ColorMode) {
        let registry = tess_tilings::registry();
        let tiling = registry.get("star-cross").expect("star-cross registered");
        let defaults = tess_core::params::ParamSet::default_for(tiling.params());
        let effective = super::preview_params(&defaults, "star-cross");
        let params_str = super::preview_params_str(tiling.params(), &effective);
        let mode = tiling.default_color_mode().preview_mode();
        let render = tess_core::previews::render_canonical(tiling, &effective, &defaults, mode);
        let store = tess_core::previews::PreviewStore::at_dir(dir);
        store
            .store_render("star-cross", &params_str, mode, &render)
            .expect("store_render");
        (params_str, mode)
    }

    /// A canonical row stored under the exact `(id, params_str, mode)`
    /// triple serves any card size by downscale — no generation — with
    /// the same ramp mapping as the live pipeline, at the exact size.
    #[test]
    fn l2_store_hit_serves_downscaled_image() {
        let dir = temp_store_dir("hit");
        let (params_str, mode) = store_star_cross_row(&dir);
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        let img =
            super::preview_image_from_store(&store, "star-cross", &params_str, mode, 120, 90)
                .expect("L2 hit must serve the card");
        assert_eq!(img.size, [120, 90]);
        let mut distinct: std::collections::HashSet<[u8; 3]> = std::collections::HashSet::new();
        for y in 0..90usize {
            for x in 0..120usize {
                let px = img.pixels[y * 120 + x];
                distinct.insert([px.r(), px.g(), px.b()]);
            }
        }
        assert!(
            distinct.len() >= 3,
            "the canonical content must downscale to a real pattern (got {} colors)",
            distinct.len()
        );
        // The grout network (downscale transfers canonical BORDER
        // pixels as BORDER, exactly as the live boundary pass paints
        // it) must survive the downscale.
        let (br, bgr, bb) = tess_core::paint::rgb(tess_core::paint::BORDER);
        assert!(
            distinct.contains(&[br, bgr, bb]),
            "the grout color must survive the downscale"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An empty store is a clean miss (the live fallback runs).
    #[test]
    fn l2_store_absent_entry_is_miss() {
        let dir = temp_store_dir("absent");
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        assert!(
            super::preview_image_from_store(
                &store,
                "star-cross",
                "scale=1,rotation=0°,star_radius=0.50",
                tess_core::view::ColorMode::Proto,
                120,
                90
            )
            .is_none(),
            "an empty store must miss"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The params key is part of the store lookup: a row stored under
    /// one params string is invisible under another (a stale-params
    /// file is a miss, never a wrong image).
    #[test]
    fn l2_store_wrong_params_key_is_miss() {
        let dir = temp_store_dir("wrongparams");
        let (params_str, mode) = store_star_cross_row(&dir);
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        assert_eq!(
            params_str, "scale=1,rotation=0°,star_radius=0.50",
            "the default row's key (pinned by preview_params_str_pinned)"
        );
        assert!(
            super::preview_image_from_store(
                &store,
                "star-cross",
                "scale=2,rotation=0°,star_radius=0.50",
                mode,
                120,
                90
            )
            .is_none(),
            "a different params string must miss"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Aspects outside the canonical coverage range [0.5, 2.0] can't
    /// be served by the stored square: the downscale containment test
    /// fails and the caller falls back to live generation.
    #[test]
    fn l2_store_aspect_out_of_range_is_miss() {
        let dir = temp_store_dir("aspect");
        let (params_str, mode) = store_star_cross_row(&dir);
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        // In-range (the card's 4:3): hit.
        assert!(
            super::preview_image_from_store(&store, "star-cross", &params_str, mode, 120, 90)
                .is_some(),
            "4:3 is inside the canonical coverage"
        );
        // Aspect 10 and 0.1: both outside [0.5, 2.0] → miss.
        assert!(
            super::preview_image_from_store(&store, "star-cross", &params_str, mode, 200, 20)
                .is_none(),
            "aspect 10 must miss"
        );
        assert!(
            super::preview_image_from_store(&store, "star-cross", &params_str, mode, 20, 200)
                .is_none(),
            "aspect 0.1 must miss"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The pool's per-job body on a MISS: the displayed image comes
    /// from the live pipeline (byte-identical to the F1 path), and the
    /// store self-heals — the canonical row now validates on disk, so
    /// the next job for the same card is a HIT served byte-identical
    /// to the store downscale (no re-render, no live generation).
    #[test]
    fn run_preview_job_miss_self_heals_store() {
        let registry = tess_tilings::registry();
        let tiling = registry.get("star-cross").expect("star-cross registered");
        let defaults = tess_core::params::ParamSet::default_for(tiling.params());
        let effective = super::preview_params(&defaults, "star-cross");
        let params_str = super::preview_params_str(tiling.params(), &effective);
        let mode = tiling.default_color_mode().preview_mode();
        let dir = temp_store_dir("selfheal");
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        let job = super::PreviewJob {
            key: super::card_key("star-cross", &params_str, mode, 120, 90),
            id: "star-cross",
            mode,
            w: 120,
            h: 90,
            params_str: params_str.clone(),
        };
        // The miss: live image out, canonical healed in.
        let img = super::run_preview_job(Some(&store), &registry, &job);
        assert_eq!(img.size, [120, 90]);
        assert_eq!(
            &img.pixels,
            &super::preview_image(&registry, "star-cross", mode, 120, 90).pixels,
            "the miss's displayed image is the F1 live pipeline"
        );
        assert!(
            store.load("star-cross", &params_str, mode).is_some(),
            "the self-heal must have stored a valid canonical row"
        );
        // The hit: served byte-identical to the store downscale (a
        // live re-render would not be byte-identical to it).
        let img2 = super::run_preview_job(Some(&store), &registry, &job);
        let from_store =
            super::preview_image_from_store(&store, "star-cross", &params_str, mode, 120, 90)
                .expect("the healed row must validate");
        assert_eq!(
            &img2.pixels,
            &from_store.pixels,
            "a hit serves the store downscale, not a live re-render"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The pool's per-job body with NO store (test builds): the exact
    /// F1 live pipeline, byte-identical.
    #[test]
    fn run_preview_job_without_store_is_f1_live_path() {
        let registry = tess_tilings::registry();
        let job = super::PreviewJob {
            key: String::new(),
            id: "star-cross",
            mode: tess_core::view::ColorMode::Proto,
            w: 120,
            h: 90,
            params_str: String::new(),
        };
        let got = super::run_preview_job(None, &registry, &job);
        assert_eq!(
            &got.pixels,
            &super::preview_image(&registry, "star-cross", tess_core::view::ColorMode::Proto, 120, 90)
                .pixels,
            "no store → the byte-identical F1 live pipeline"
        );
    }

    /// The SYNC path (card grid no-pool fallback + the EXPERIMENTAL
    /// pane): with an injected store, a stored card and an unstored
    /// card both get exactly one cache entry each (L2-first, live
    /// fallback) and repeated calls are L1 cache hits.
    #[test]
    fn preview_texture_sync_path_reads_store_then_falls_back() {
        let dir = temp_store_dir("synccall");
        let _row = store_star_cross_row(&dir);
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        gui.preview_store = Some(tess_core::previews::PreviewStore::at_dir(&dir));
        // The stored card: served (L2 or live fallback — either way a
        // single cache entry) and cached.
        let h1 = gui.preview_texture(&ctx, "star-cross", 120, 90);
        assert_eq!(gui.card_textures.len(), 1);
        let h2 = gui.preview_texture(&ctx, "star-cross", 120, 90);
        assert!(h1 == h2, "the L1 hit reuses the handle");
        assert_eq!(gui.card_textures.len(), 1, "L1 hit — no regeneration");
        // An unstored card: the live fallback still renders.
        let _h3 = gui.preview_texture(&ctx, "penrose", 120, 90);
        assert_eq!(
            gui.card_textures.len(),
            2,
            "the unstored card falls back to live generation"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Headless full-registry card sweep — the trilogy-closing
    /// generation test: every built-in tiling, driven through the
    /// production `card_texture` path at the default card size
    /// (120x90): probe → shrink-retry window → raster → texture
    /// handle. Generation must not panic, and exactly one texture
    /// handle must be cached per registry id. The count assert is
    /// pinned to 285, so a registry change fails loudly right here.
    #[test]
    fn card_generation_sweep_covers_full_registry() {
        let registry = tess_tilings::registry();
        let ids: Vec<&'static str> = registry.iter().map(|t| t.id()).collect();
        assert_eq!(
            ids.len(),
            285,
            "sweep must enumerate the full registry — {} ids, expected 285",
            ids.len()
        );

        // The real cards from the canonical browse model — the same
        // source the production card grid passes to the card path.
        let tabs =
            tess_core::browse_tabs_with(&registry, tess_tilings::classification);
        let mut cards: HashMap<&'static str, tess_core::CardMeta> = HashMap::new();
        for tab in &tabs {
            for card in &tab.cards {
                cards.insert(card.id, *card);
            }
        }

        let ctx = egui::Context::default();
        let mut gui = super::GuiApp::new();
        let (w, h) = (120, 90);
        let mut family_times: HashMap<String, (usize, std::time::Duration)> = HashMap::new();
        let mut slowest: (&'static str, std::time::Duration) = ("", std::time::Duration::ZERO);
        let t0 = std::time::Instant::now();
        for id in &ids {
            let card = cards
                .get(id)
                .unwrap_or_else(|| panic!("{id}: no card in browse tabs"));
            let s = std::time::Instant::now();
            let _handle = gui.card_texture(&ctx, card, w, h);
            let dt = s.elapsed();
            if dt > slowest.1 {
                slowest = (*id, dt);
            }
            let cat = registry
                .get(id)
                .map(|t| format!("{:?}", t.category()))
                .unwrap_or_else(|| "?".into());
            let entry = family_times.entry(cat).or_default();
            entry.0 += 1;
            entry.1 += dt;
        }
        let elapsed = t0.elapsed();

        // (a) reaching this point means generation completed for every
        // id — the production path returned a handle without panicking.
        // (b) the cache now holds exactly one keyed entry per id, and
        // every entry is at the fixed card size.
        assert_eq!(
            gui.card_textures.len(),
            ids.len(),
            "one texture handle per registry id"
        );
        assert!(
            gui.card_textures
                .keys()
                .all(|k| k.ends_with("|120x90")),
            "all textures at the fixed card size"
        );
        eprintln!(
            "card_generation_sweep: {} ids in {:?} | slowest: {} {:?} | per-family: {}",
            ids.len(),
            elapsed,
            slowest.0,
            slowest.1,
            family_times
                .iter()
                .map(|(cat, (n, sum))| format!("{cat}={n}x{:?}", sum))
                .collect::<Vec<_>>()
                .join(", ")
        );

        // Semantic spot-assert (kept inside the sweep so the new
        // test count is exactly +1, not +2): at the 120x90 card
        // scale, "square" generates exactly the pinned tile count
        // through the same probe window the production card path
        // derives, proving the sweep's "generation succeeds" is not
        // vacuously green.
        let square = registry.get("square").expect("square is registered");
        let params = tess_core::params::ParamSet::default_for(square.params());
        let probe = square.generate(
            &params,
            &tess_core::Query {
                region: tess_core::BBox::new(
                    tess_core::Vec2::new(-10.0, -10.0),
                    tess_core::Vec2::new(10.0, 10.0),
                ),
            },
        );
        let window = tess_core::app::preview_window(
            probe.periodic,
            tess_core::app::mean_tile_side(&probe.tiles),
            120.0 / 90.0,
        );
        let result = square.generate(&params, &tess_core::Query { region: window });
        assert!(
            result.message.is_none(),
            "square should not refuse at card scale: {:?}",
            result.message
        );
        assert_eq!(
            result.tiles.len(),
            16,
            "pinned square tile count at 120x90 card scale"
        );
    }

    /// `card_target_for_cols` is the exact inverse of
    /// `columns_for_width` at the regime edge: for a sweep of
    /// width/cols pairs the round trip reproduces `cols` — the
    /// guarantee that makes column stepping land on a visible reflow
    /// every press. The cols=0 guard returns the min width.
    #[test]
    fn card_target_for_cols_round_trips_columns() {
        for &avail in &[320.0_f32, 901.0, 1280.0, 2560.0] {
            for cols in 1..=12 {
                let target = super::card_target_for_cols(avail, cols);
                assert_eq!(
                    super::columns_for_width(avail, target),
                    cols,
                    "avail {avail}, cols {cols}: target {target}"
                );
            }
        }
        assert_eq!(super::card_target_for_cols(901.0, 0), super::CARD_W_MIN);
    }

    /// The `−`/`+` card-size controls step exactly one column per
    /// press (each step lands the target on the new regime's edge),
    /// clamp at the 1-column and squash-floor column counts, and no-op
    /// before the first grid pass records the geometry.
    #[test]
    fn step_card_columns_steps_one_column_and_clamps() {
        let mut gui = fresh_gui();
        let avail = 901.0_f32;
        gui.card_grid_avail = avail;
        gui.card_target_w = super::card_target_for_cols(avail, 5);

        gui.step_card_columns(-1); // bigger cards: 5 -> 4 columns
        assert_eq!(gui.card_target_w, super::card_target_for_cols(avail, 4));
        gui.step_card_columns(1); // smaller cards: back to 5
        assert_eq!(gui.card_target_w, super::card_target_for_cols(avail, 5));

        // Clamp at one column.
        for _ in 0..10 {
            gui.step_card_columns(-1);
        }
        assert_eq!(gui.card_target_w, super::card_target_for_cols(avail, 1));

        // ...and at the column count of the squash floor (the same
        // ceiling the wheel path's CARD_W_MIN clamp induces).
        let max_cols = super::columns_for_width(avail, super::CARD_W_MIN);
        for _ in 0..max_cols + 5 {
            gui.step_card_columns(1);
        }
        assert_eq!(
            super::columns_for_width(avail, gui.card_target_w),
            max_cols,
            "stepping + never goes below the squash-floor column count"
        );

        // The no-op path only reads `card_grid_avail` (0.0 = no grid
        // pass yet): force that state and expect no change.
        let before = gui.card_target_w;
        gui.card_grid_avail = 0.0;
        gui.step_card_columns(1);
        gui.step_card_columns(-1);
        assert_eq!(gui.card_target_w, before);
    }

    /// The render zoom cluster: `+`/`−` multiply/divide the viewport
    /// zoom by exactly [`super::RENDER_ZOOM_STEP`], the label reads the
    /// percentage of the construction baseline, and clicking it resets
    /// to 100% (center untouched).
    #[test]
    fn render_zoom_steps_label_and_reset() {
        let mut gui = fresh_gui();
        assert_eq!(gui.zoom_label(), "100%");
        gui.zoom_by_step(1);
        assert!(
            (gui.app.viewport.zoom - 60.0 * super::RENDER_ZOOM_STEP).abs() < 1e-9,
            "one + step is one RENDER_ZOOM_STEP"
        );
        gui.zoom_by_step(-1);
        assert!((gui.app.viewport.zoom - 60.0).abs() < 1e-9);
        gui.app.viewport.zoom = 180.0;
        assert_eq!(gui.zoom_label(), "300%");
        gui.zoom_reset();
        assert_eq!(gui.app.viewport.zoom, 60.0);
        assert_eq!(gui.zoom_label(), "100%");
    }

    /// A real headless pass at a zoomed card size: every card
    /// allocates the zoomed cell (width = the pass's column width,
    /// height = [`super::card_total_h`] of the zoomed preview), and
    /// the grid still fills the window width exactly — the dynamic
    /// height path end-to-end, not just arithmetic.
    #[test]
    fn headless_pass_at_zoomed_card_size() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        gui.set_card_target_w(360.0);
        let (_iw, ih) = super::card_img_size(360.0);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 900.0));
        let mut col_w = 0.0;
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("browser")
                        .show(ui, |ui| gui.draw_card_grid(ctx, ui));
                });
            });
            col_w = gui.card_grid_col_w;
        }
        assert!(!gui.card_rects.is_empty(), "cards painted");
        for r in &gui.card_rects {
            assert!(
                (r.width() - col_w).abs() <= 1.0,
                "card width {} != col_w {col_w}",
                r.width()
            );
            assert!(
                (r.height() - super::card_total_h(ih)).abs() <= 0.01,
                "card height {} != card_total_h({ih}) {}",
                r.height(),
                super::card_total_h(ih)
            );
        }
    }

    /// The fixed card height is factored purely from constants:
    /// image, the two-line title, description, symmetry line, and the
    /// four row spacings, with the line heights ordered name ≥
    /// description ≥ symmetry. The pinned literal catches a
    /// card-height formula edited without re-deriving the sum.
    #[test]
    fn card_inner_h_is_factored_from_constants() {
        assert_eq!(
            super::card_inner_h(super::CARD_IMG_H),
            super::CARD_IMG_H as f32
                + 2.0 * super::CARD_NAME_LINE_H
                + super::CARD_DESC_LINE_H
                + super::CARD_SYM_LINE_H
                + 4.0 * super::CARD_ROW_SPX
        );
        // The default size keeps the historical constant's value.
        assert_eq!(super::card_inner_h(super::CARD_IMG_H), 168.0);
        assert!(
            super::card_inner_h(super::CARD_IMG_H) > super::CARD_IMG_H as f32,
            "text rows must add height below the image"
        );
        // Ordering of the line heights (local copies keep the
        // comparison non-const, so this is a real runtime check).
        let (name_h, desc_h, sym_h) =
            (super::CARD_NAME_LINE_H, super::CARD_DESC_LINE_H, super::CARD_SYM_LINE_H);
        assert!(name_h >= desc_h, "name row is the tallest text row");
        assert!(desc_h >= sym_h);
    }

    /// The line-height constants must cover the actual galley row
    /// heights at the card's font sizes; otherwise the text content
    /// would exceed the fixed card height and the cards would no
    /// longer be uniform. The default font is the embedded
    /// Ubuntu-Light, so the comparison is deterministic.
    #[test]
    fn card_line_heights_cover_the_galley_rows() {
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let row_h = |size: f32| ctx.fonts(|f| f.row_height(&egui::FontId::proportional(size)));
        assert!(
            super::CARD_NAME_LINE_H >= row_h(16.0),
            "name line {} < galley row height at 16 px",
            super::CARD_NAME_LINE_H
        );
        assert!(
            super::CARD_DESC_LINE_H >= row_h(13.0),
            "description line {} < galley row height at 13 px",
            super::CARD_DESC_LINE_H
        );
        assert!(
            super::CARD_SYM_LINE_H >= row_h(12.0),
            "symmetry line {} < galley row height at 12 px",
            super::CARD_SYM_LINE_H
        );
    }

    /// Global-space rects of all painted text. In epaint 0.29 a galley
    /// is painted as `Shape::Text` whose `galley.rect` is relative to
    /// the shape's `pos`; `Shape::Vec` is walked recursively for
    /// robustness.
    fn painted_text_rects(shapes: &[egui::epaint::ClippedShape]) -> Vec<egui::Rect> {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Rect>) {
            match shape {
                egui::Shape::Text(ts) => out.push(ts.galley.rect.translate(ts.pos.to_vec2())),
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for cs in shapes {
            walk(&cs.shape, &mut out);
        }
        out
    }

    /// The full (un-elided) text of every painted galley, one entry
    /// per text shape, following the same walk as
    /// [`painted_text_rects`]. In egui 0.29 a galley's `text()` is
    /// the full non-elided job text — exactly what an attribution
    /// assertion wants (an ellipsis would hide the line's tail).
    fn painted_text(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(ts) => out.push(ts.galley.text().to_string()),
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for cs in shapes {
            walk(&cs.shape, &mut out);
        }
        out
    }

    /// Run the real browse grid through real headless egui passes at
    /// `w`×`h`; return the LAST pass's `FullOutput` plus the card rects
    /// and column width that pass recorded.
    ///
    /// The Grid runs an invisible sizing pass and `request_discard`s on
    /// its first frame (`ctx.run` loops internally up to `max_passes`,
    /// default 2, and `FullOutput::append` keeps only the newest pass's
    /// shapes) — three whole runs anyway, so every asserted pass is far
    /// past any first-frame sizing behavior. `GuiApp::new()` is
    /// display-free (pure `tess_core` browser state), and the card
    /// textures raster through `tess_core::raster` +
    /// `ctx.load_texture` — all fine with no window.
    fn headless_grid_at(w: f32, h: f32) -> (egui::FullOutput, Vec<egui::Rect>, f32) {
        let ctx = egui::Context::default();
        let mut gui = super::GuiApp::new();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
        let mut out = egui::FullOutput::default();
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            out = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().id_salt("browser").show(ui, |ui| {
                        gui.draw_card_grid(ctx, ui);
                    });
                });
            });
        }
        (out, gui.card_rects.clone(), gui.card_grid_col_w)
    }

    /// The owner's complaints — rows overflowing the window, and the
    /// description rendering as "…" to the right of the name instead of
    /// below it — came from egui's Grid handing the card a left-to-right
    /// layout that `Frame::show`'s content child inherited. Arithmetic
    /// property tests failed twice to predict egui, so this test runs a
    /// REAL headless egui pass (no model of egui's layout math) and
    /// asserts on the actually-painted geometry at three window sizes —
    /// including a wide one (~10 columns), the regression guard for a
    /// fully dynamic column count at high counts:
    ///
    /// 1. No horizontal overflow: no painted shape's visible rect
    ///    (clipped) crosses the screen's right edge (+1 px slack).
    /// 2. Orthogonal grid: all recorded card rects share one width and
    ///    one height (±0.5), the exact allocated [`CARD_TOTAL_H`], and
    ///    a width equal to the pass's column width (±1.0).
    /// 3. Text stacks vertically: every galley centered inside a card
    ///    ends at or before the card's right edge (+1 px), and at least
    ///    one card holds ≥3 galleys whose left edges sit at the inner
    ///    left margin with strictly increasing min.y — name above
    ///    description above symmetry line (an LTR flow puts only the
    ///    name at the margin and drags the rest rightward).
    #[test]
    fn headless_egui_pass_grid_geometry() {
        for &(w, h) in &[(1200.0f32, 900.0f32), (640.0, 800.0), (2560.0, 900.0)] {
            let (out, card_rects, col_w) = headless_grid_at(w, h);
            let tag = format!("{w}x{h}");

            // (1) Nothing paints beyond the screen's right edge.
            for cs in &out.shapes {
                let vis = cs.clip_rect.intersect(cs.shape.visual_bounding_rect());
                assert!(
                    !vis.is_positive() || vis.right() <= w + 1.0,
                    "{tag}: shape paints past the screen's right edge: {:?}",
                    cs.shape
                );
            }

            // (2) Uniform, exactly-sized cards.
            assert!(
                card_rects.len() >= 3,
                "{tag}: the default tab shows several cards, got {}",
                card_rects.len()
            );
            let first = card_rects[0];
            for r in &card_rects {
                assert!(
                    (r.width() - first.width()).abs() <= 0.5
                        && (r.height() - first.height()).abs() <= 0.5,
                    "{tag}: card rects are not uniform: {first:?} vs {r:?}"
                );
                assert!(
                    (r.width() - col_w).abs() <= 1.0,
                    "{tag}: card width {} != col_w {col_w}",
                    r.width()
                );
                assert!(
                    (r.height() - super::card_total_h(super::CARD_IMG_H)).abs() <= 0.01,
                    "{tag}: card height {} != card_total_h(IMG_H) {}",
                    r.height(),
                    super::card_total_h(super::CARD_IMG_H)
                );
            }

            // (3) Text stacks vertically inside each card. Two parts:
            // every galley that lies in a card ends at/before its right
            // edge, AND — the stacking proof — each card shows ≥3
            // galleys whose left edge sits at the inner-left margin
            // (TopDown+LEFT puts every row there; an LTR-inherited flow
            // puts the name there and drags the description/symmetry
            // line to its right, where they truncate to "…") and whose
            // vertical center lies in the card, at strictly increasing
            // min.y: name above description above symmetry line.
            let galleys = painted_text_rects(&out.shapes);
            let mut cards_stacked = 0;
            for cr in &card_rects {
                let contained: Vec<egui::Rect> = galleys
                    .iter()
                    .copied()
                    .filter(|g| cr.contains(g.center()))
                    .collect();
                for g in &contained {
                    assert!(
                        g.right() <= cr.right() + 1.0,
                        "{tag}: text galley {g:?} sticks out right of card {cr:?}"
                    );
                    // No-clipping at the two-line-title budget: every
                    // card's text must fit the card height (the
                    // 2-line name grew the budget; a stale formula
                    // would clip the symmetry line below the card).
                    assert!(
                        g.bottom() <= cr.bottom() + 1.0,
                        "{tag}: text galley {g:?} is clipped below card {cr:?} (CARD_INNER_H budget too small)"
                    );
                    assert!(
                        g.top() >= cr.top() - 1.0,
                        "{tag}: text galley {g:?} is clipped above card {cr:?}"
                    );
                }
                let left_rows: Vec<egui::Rect> = galleys
                    .iter()
                    .copied()
                    .filter(|g| {
                        g.left() >= cr.left() - 0.5
                            && g.left() <= cr.left() + super::CARD_INNER_MARGIN + 1.0
                            && g.center().y > cr.top()
                            && g.center().y < cr.bottom()
                    })
                    .collect();
                if left_rows.len() >= 3 {
                    cards_stacked += 1;
                    let mut tops: Vec<f32> = left_rows.iter().map(|g| g.min.y).collect();
                    tops.sort_by(|a, b| a.total_cmp(b));
                    for pair in tops.windows(2) {
                        assert!(
                            pair[0] < pair[1],
                            "{tag}: text rows are not stacked: min.y {} !< {}",
                            pair[0],
                            pair[1]
                        );
                    }
                }
            }
            assert!(
                cards_stacked >= 1,
                "{tag}: no card stacks the name/description/symmetry lines\
                 at its inner-left margin ({} cards, {} galleys painted)",
                card_rects.len(),
                galleys.len()
            );

            // Wide case only: with a fully dynamic column count the
            // wide window runs ~10 columns — the tab's cards must
            // span more than one row of them (the `chunks(cols)`
            // path exercised at high column counts).
            if w >= 2560.0 {
                let cols = super::columns_for_width(w, super::CARD_TARGET_W);
                assert!(
                    card_rects.len() > cols,
                    "{tag}: {} cards do not span >1 row of {cols} columns",
                    card_rects.len()
                );
            }
        }
    }

    /// Render-mode prev/next walks the selected tiling's tab order and
    /// updates the per-tab selection memory, wrapping — so returning
    /// to Browse lands on the walked card (mirrors the TUI's `walk`).
    /// Also pins the mode switch on card selection.
    #[test]
    fn walk_render_walks_tab_order_and_updates_memory() {
        let mut gui = fresh_gui();
        let at = gui.active_tab;
        // Copy the &'static str ids out first: the walks below need
        // `&mut gui`, so no borrow of `gui.tabs` may survive.
        let (n, first_id, second_id, last_id): (usize, &'static str, &'static str, &'static str) =
            (
                gui.tabs[at].cards.len(),
                gui.tabs[at].cards[0].id,
                gui.tabs[at].cards[1].id,
                gui.tabs[at].cards.last().unwrap().id,
            );
        assert!(n >= 3, "initial tab has several cards");

        // Clicking a card enters Render mode with the panel expanded.
        gui.select_card(first_id);
        assert_eq!(gui.mode, super::GuiMode::Render);
        assert!(gui.params_open);
        assert_eq!(gui.app.selected_id(), first_id);

        // Walk forward: the selection and the tab memory follow.
        gui.walk_render(1);
        assert_eq!(gui.app.selected_id(), second_id, "next card in tab order");
        assert_eq!(gui.tab_selected[at].as_deref(), Some(second_id));

        // Step back, then walk all the way to the last card and
        // across the wrap to the first.
        gui.walk_render(-1);
        assert_eq!(gui.app.selected_id(), first_id);
        for _ in 1..n {
            gui.walk_render(1);
        }
        assert_eq!(gui.app.selected_id(), last_id, "walked to the last card");
        gui.walk_render(1);
        assert_eq!(gui.app.selected_id(), first_id, "wraps to the first card");
        assert_eq!(gui.tab_selected[at].as_deref(), Some(first_id));
    }

    /// The canvas result cache, driven headlessly through `draw_canvas`
    /// itself — the same path the render loop takes. First draw on a
    /// view = exactly one miss; an unchanged view = zero more; zoom,
    /// pan, param change, selection change and canvas resize each add
    /// exactly one (the one-to-one correspondence between a trigger and
    /// a regeneration is the whole point of the cache).
    #[test]
    fn canvas_cache_tracks_view_params_and_selection() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        let pass = |gui: &mut super::GuiApp, screen: egui::Rect| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });
        };

        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 1, "first draw generates");
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 1, "same view stays cached");

        // Zoom (the zoom label/button path mutates the viewport; the
        // cache key reads it fresh each pass).
        gui.app.viewport.zoom = 120.0;
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 2, "zoom regenerates");

        // Pan, restoring the baseline zoom first so this pass's miss is
        // the pan itself.
        gui.app.viewport.zoom = 60.0;
        gui.app.pan(7.0, 3.0);
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 3, "pan regenerates");

        // Parameter change (square tiling's `scale` param).
        let scale = tess_core::params::ParamId::new("scale");
        gui.app.set_param_value(scale, tess_core::params::ParamValue::Float(2.0));
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 4, "param change regenerates");

        // Selection change.
        gui.app.select_id("penrose");
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 5, "selection change regenerates");

        // Canvas resize (a different screen rect is a different key).
        let screen2 = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 500.0));
        pass(&mut gui, screen2);
        assert_eq!(gui.render_cache_misses, 6, "canvas resize regenerates");
        pass(&mut gui, screen2);
        assert_eq!(gui.render_cache_misses, 6, "same resized view stays cached");
    }

    /// The canvas cache stores a MAX_TILES refusal like any other
    /// result: two passes at a view that refuses (far-zoomed-out) draw
    /// it once, not once per frame.
    #[test]
    fn canvas_cache_caches_max_tiles_refusals() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        // Tiny zoom → a huge world region → a refused generation.
        gui.app.viewport.zoom = 0.01;
        let pass = |gui: &mut super::GuiApp| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });
        };
        pass(&mut gui);
        assert_eq!(gui.render_cache_misses, 1, "first draw generates (refusal)");
        assert!(
            gui.render_cache.as_ref().unwrap().result.message.is_some(),
            "zoom 0.01 at this canvas size refuses"
        );
        pass(&mut gui);
        assert_eq!(gui.render_cache_misses, 1, "refusal cached across frames");
    }

    /// Canvas z-order regression (the taylor-socolar "strap-eating" bug):
    /// the painter must emit every tile fill before every outline. A
    /// `closed_line` stroke (1.0 px) straddles its polygon edge — half a
    /// pixel pokes into EVERY neighbor — so an interleaved per-tile pass
    /// lets a later-drawn neighbor's fill cover the earlier tile's
    /// outline half along their shared edge. For taylor-socolar, whose
    /// hexagons are partitioned into 8 convex pieces including thin
    /// chord strips (the "straps"), a strip loses its grout border on
    /// every side shared with a later-drawn piece and visually merges
    /// into the surrounding hexagon. The identical bug and two-pass fix
    /// are documented for SVG export in
    /// `crates/tess-core/src/svg.rs` (L15-31). Pinned headlessly for
    /// taylor-socolar (the reported tiling) and chair (non-convex
    /// L-tromino pieces).
    #[test]
    fn canvas_paints_all_fills_before_all_outlines() {
        /// Walk a `ClippedShape` tree recursively, keeping everything in
        /// order (the canvas emits no nested Vec shapes in this path,
        /// but the walk mirrors `painted_text_rects` for robustness).
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }

        for id in ["taylor-socolar", "chair"] {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let mut gui = super::GuiApp::new();
            gui.app.select_id(id);
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });

            let (message, expect) = {
                let r = &gui.render_cache.as_ref().unwrap().result;
                (
                    r.message,
                    r.tiles.iter().filter(|t| t.poly.pts.len() >= 3).count(),
                )
            };
            assert!(
                message.is_none(),
                "{id}: default view refused: {message:?}"
            );
            assert!(expect >= 1, "{id}: expected at least one painted tile");

            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }

            // (a) The two-pass invariant: once the first outline appears,
            // no mesh may follow it (otherwise fills are interleaved with
            // outlines and later fills eat earlier outlines).
            let first_outline = shapes
                .iter()
                .position(|s| matches!(s, egui::Shape::Path(p) if p.closed));
            if let Some(pos) = first_outline {
                for s in shapes.iter().skip(pos + 1) {
                    assert!(
                        !matches!(s, egui::Shape::Mesh(_)),
                        "{id}: mesh painted after the first closed outline — \
                         fills and outlines are interleaved"
                    );
                }
            }

            // (b) One mesh and one outline per non-degenerate tile.
            let meshes = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::Mesh(_)))
                .count();
            let outlines = shapes
                .iter()
                .filter(|s| matches!(s, egui::Shape::Path(p) if p.closed))
                .count();
            assert_eq!(meshes, expect, "{id}: fill count != non-degenerate tile count");
            assert_eq!(outlines, expect, "{id}: outline count != non-degenerate tile count");
        }
    }

    /// Landing B canvas toggles, pinned headlessly on the emitted shape
    /// list (off = the exact pre-Landing-B list; on = the documented
    /// addition): `highlight_reflected` lightens reflected tiles' mesh
    /// fills by the spec blend without touching geometry, and
    /// `large_tile_outline` appends one orange 2-px `closed_line` per
    /// marked tile after ALL grout (mirroring the SVG pass order). An
    /// untagged, unreflected card keeps the identical shape list even
    /// with both on. The browse thumbnails are deliberately untouched by
    /// both toggles (documented call — the cards are identity previews).
    #[test]
    fn canvas_aperiodic_toggles_shape_list() {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }
        let accent32 = {
            let (r, g, b) = super::paint::rgb(tess_core::svg::LARGE_TILE_ACCENT);
            egui::Color32::from_rgb(r, g, b)
        };
        let pass = |gui: &mut super::GuiApp| -> Vec<egui::Shape> {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| gui.draw_canvas(ctx));
            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }
            shapes
        };
        // Per-mesh fill color (all vertices of one mesh share it).
        let mesh_colors = |shapes: &[egui::Shape]| -> Vec<egui::Color32> {
            shapes
                .iter()
                .filter_map(|s| match s {
                    egui::Shape::Mesh(m) => m.vertices.first().map(|v| v.color),
                    _ => None,
                })
                .collect()
        };

        let mut gui = super::GuiApp::new();
        assert!(
            !gui.highlight_reflected && !gui.large_tile_outline,
            "both canvas toggles default off"
        );
        gui.app.select_id("hat");
        let off = pass(&mut gui);
        let (expect, marked) = {
            let r = &gui.render_cache.as_ref().unwrap().result;
            assert!(r.message.is_none(), "default hat view refused: {:?}", r.message);
            (
                r.tiles.iter().filter(|t| t.poly.pts.len() >= 3).count(),
                r.tiles
                    .iter()
                    .filter(|t| t.poly.pts.len() >= 3 && tess_core::svg::large_tile_outlined(t))
                    .count(),
            )
        };
        assert!(expect > 0, "hat view must paint tiles");
        assert_eq!(
            off.iter().filter(|s| matches!(s, egui::Shape::Mesh(_))).count(),
            expect
        );
        assert!(
            !off.iter().any(|s| matches!(s, egui::Shape::Path(p) if p.stroke.color == egui::epaint::ColorMode::Solid(accent32))),
            "no accent stroke while the outline toggle is off"
        );

        // Outline on: one accent path per marked tile, trailing all grout,
        // at 2× the base 1.0 px stroke; fills byte-identical.
        gui.large_tile_outline = true;
        let on_o = pass(&mut gui);
        let accents: Vec<usize> = on_o
            .iter()
            .enumerate()
            .filter(|(_, s)| matches!(s, egui::Shape::Path(p) if p.stroke.color == egui::epaint::ColorMode::Solid(accent32)))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(accents.len(), marked, "{marked} marked tiles must carry accent strokes");
        let last_base = on_o
            .iter()
            .rposition(|s| matches!(s, egui::Shape::Path(p) if p.stroke.color != egui::epaint::ColorMode::Solid(accent32)))
            .unwrap();
        assert!(
            accents.iter().all(|&i| i > last_base),
            "accents must paint after every grout line"
        );
        for &i in &accents {
            if let egui::Shape::Path(p) = &on_o[i] {
                assert!(p.closed, "accent is a closed outline");
                assert_eq!(p.stroke.width, 2.0, "accent is 2× the base grout width");
            }
        }
        assert_eq!(
            mesh_colors(&off),
            mesh_colors(&on_o),
            "the outline toggle must not move any fill"
        );

        // Highlight on: fills follow the spec blend, geometry untouched.
        gui.large_tile_outline = false;
        gui.highlight_reflected = true;
        let on_f = pass(&mut gui);
        let (co, cf) = (mesh_colors(&off), mesh_colors(&on_f));
        assert_eq!(co.len(), cf.len(), "highlight adds/removes no meshes");
        let blend = |v: u8| (v as u32 + ((255 - v as u32) * 140 + 127) / 255) as u8;
        let changed = co.iter().zip(&cf).filter(|(a, b)| a != b).count();
        assert!(changed > 0, "the hat view contains reflected (H1) hats");
        for (a, b) in co.iter().zip(&cf) {
            if a != b {
                assert_eq!(
                    *b,
                    egui::Color32::from_rgb(blend(a.r()), blend(a.g()), blend(a.b())),
                    "highlighted fill is not the spec blend"
                );
            }
        }

        // Untagged, unreflected card: both on is the identical shape list.
        gui.app.select_id("square");
        gui.highlight_reflected = false;
        gui.large_tile_outline = false;
        let sq_off = pass(&mut gui);
        gui.highlight_reflected = true;
        gui.large_tile_outline = true;
        let sq_on = pass(&mut gui);
        assert_eq!(mesh_colors(&sq_off), mesh_colors(&sq_on), "square: no fill moves");
        assert_eq!(sq_off.len(), sq_on.len(), "square: no shape is added");
        assert!(
            !sq_on.iter().any(|s| matches!(s, egui::Shape::Path(p) if p.stroke.color == egui::epaint::ColorMode::Solid(accent32))),
            "square: no accent strokes"
        );
    }

    /// C4 canvas marks, pinned headlessly on the emitted shape list:
    /// `tile_marks` off = the exact pre-toggle list; on = one open (never
    /// closed) `Shape::line` per mark trailing every other shape, in each
    /// mark's own color at the shared `TILE_MARK_STROKE_FACTOR` width. The
    /// addition matches the shared `Tiling::tile_marks` hook exactly —
    /// one identity model, two renderers, so the canvas can never diverge
    /// from the SVG in *which* marks exist — and an untagged card adds
    /// nothing at all.
    #[test]
    fn canvas_tile_marks_shape_list() {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }
        let pass = |gui: &mut super::GuiApp| -> Vec<egui::Shape> {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| gui.draw_canvas(ctx));
            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }
            shapes
        };

        let mut gui = super::GuiApp::new();
        assert!(!gui.tile_marks, "the marks toggle defaults off");
        gui.app.select_id("ih1-p1-hexagon");
        let off = pass(&mut gui);
        // The shared hook's own output over the very same cached result —
        // the cross-renderer count-and-order authority.
        let marks = {
            let r = &gui.render_cache.as_ref().unwrap().result;
            assert!(r.message.is_none(), "default ih1 view refused: {:?}", r.message);
            gui.app.tiling().tile_marks(&r.tiles, gui.app.params())
        };
        let expect = marks.iter().filter(|m| m.pts.len() >= 2).count();
        assert!(expect > 0, "the ih1 view must place marks");
        let glyphs = marks
            .iter()
            .filter(|m| matches!(m.kind, tess_core::svg::TileMarkKind::Glyph))
            .count();
        assert!(glyphs > 0, "the census must include glyphs");

        gui.tile_marks = true;
        let on = pass(&mut gui);
        assert_eq!(on.len(), off.len() + expect, "one open polyline per mark");
        assert_eq!(
            &on[..off.len()],
            &off[..],
            "the marks must be a pure append: nothing before them changes"
        );
        for s in &on[off.len()..] {
            match s {
                egui::Shape::Path(p) => {
                    assert!(!p.closed, "marks are open polylines");
                    assert_eq!(
                        p.stroke.width,
                        tess_core::svg::TILE_MARK_STROKE_FACTOR as f32,
                        "shared stroke factor"
                    );
                }
                other => panic!("the marks layer adds only line shapes, got {other:?}"),
            }
        }
        // Colors ride in document order, straight from each mark.
        let got: Vec<egui::epaint::ColorMode> = on[off.len()..]
            .iter()
            .map(|s| match s {
                egui::Shape::Path(p) => p.stroke.color.clone(),
                _ => unreachable!(),
            })
            .collect();
        let want: Vec<egui::epaint::ColorMode> = marks
            .iter()
            .filter(|m| m.pts.len() >= 2)
            .map(|m| {
                let (r, g, b) = super::paint::rgb(m.color);
                egui::epaint::ColorMode::Solid(egui::Color32::from_rgb(r, g, b))
            })
            .collect();
        assert_eq!(got, want, "mark colors must match the hook, in order");

        // Untagged card: the toggle is a canvas no-op.
        gui.app.select_id("square");
        gui.tile_marks = false;
        let sq_off = pass(&mut gui);
        gui.tile_marks = true;
        let sq_on = pass(&mut gui);
        assert_eq!(sq_on, sq_off, "square: no copy identity, no shapes");
    }

    /// D4 canvas insets, pinned headlessly on the emitted shape list:
    /// `prototile_insets` off = the exact pre-toggle list; on = one CLOSED
    /// `Shape::line` per substitution child trailing every other shape, in
    /// the shared violet `PROTOTILE_INSET_ACCENT` at the shared
    /// `PROTOTILE_INSET_STROKE_FACTOR` width. The addition matches the
    /// shared `Tiling::prototile_insets` hook exactly — one dissection
    /// model, two renderers, so the canvas can never diverge from the SVG
    /// in *which* children exist — and a degenerate card adds nothing at
    /// all.
    #[test]
    fn canvas_prototile_insets_shape_list() {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }
        let pass = |gui: &mut super::GuiApp| -> Vec<egui::Shape> {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| gui.draw_canvas(ctx));
            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }
            shapes
        };

        let mut gui = super::GuiApp::new();
        assert!(!gui.prototile_insets, "the insets toggle defaults off");
        gui.app.select_id("chair");
        let off = pass(&mut gui);
        // The shared hook's own output over the very same cached result —
        // the cross-renderer count-and-order authority.
        let insets = {
            let r = &gui.render_cache.as_ref().unwrap().result;
            assert!(r.message.is_none(), "default chair view refused: {:?}", r.message);
            gui.app.tiling().prototile_insets(&r.tiles, gui.app.params())
        };
        let expect = insets.iter().filter(|i| i.poly.pts.len() >= 3).count();
        assert!(expect > 0, "the chair view must place insets");

        gui.prototile_insets = true;
        let on = pass(&mut gui);
        assert_eq!(on.len(), off.len() + expect, "one closed polyline per child");
        assert_eq!(
            &on[..off.len()],
            &off[..],
            "the insets must be a pure append: nothing before them changes"
        );
        let (r, g, b) = super::paint::rgb(tess_core::svg::PROTOTILE_INSET_ACCENT);
        let want_color = egui::epaint::ColorMode::Solid(egui::Color32::from_rgb(r, g, b));
        for s in &on[off.len()..] {
            match s {
                egui::Shape::Path(p) => {
                    assert!(p.closed, "insets are closed polylines");
                    assert_eq!(
                        p.stroke.width,
                        tess_core::svg::PROTOTILE_INSET_STROKE_FACTOR as f32,
                        "shared stroke factor"
                    );
                    assert_eq!(
                        p.stroke.color, want_color,
                        "insets are the shared violet accent"
                    );
                }
                other => panic!("the insets layer adds only line shapes, got {other:?}"),
            }
        }

        // Degenerate card: the toggle is a canvas no-op.
        gui.app.select_id("domino");
        gui.prototile_insets = false;
        let dm_off = pass(&mut gui);
        gui.prototile_insets = true;
        let dm_on = pass(&mut gui);
        assert_eq!(dm_on, dm_off, "domino: no child table, no shapes");
    }

    /// `strapwork_bands` — the canvas twin of the TUI's `--strapwork-bands`
    /// mode (M245): off → byte-identical shape list; on an ever-clean
    /// islamic card → one concave-safe mesh per wall-map face, vertex-
    /// coloured in the 3-tone palette (star lapis / petal ochre /
    /// background) and purely appended after the base canvas; on the
    /// never-clean card (girih-shesh-band, never-clean at every δ — F2
    /// TABLE §2) or a non-islamic card → one honest centered error text,
    /// zero face shapes.
    #[test]
    fn canvas_strapwork_bands_shape_list() {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }
        fn text_of(shape: &egui::Shape) -> Option<String> {
            match shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_string()),
                _ => None,
            }
        }
        let pass = |gui: &mut super::GuiApp| -> Vec<egui::Shape> {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| gui.draw_canvas(ctx));
            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }
            shapes
        };

        let mut gui = super::GuiApp::new();
        assert!(!gui.strapwork_bands, "the toggle defaults off");

        // Ever-clean islamic card at the canonical 60°: girih-star-cross
        // is ever-clean at every δ (F2 TABLE), and the zoomed-in view
        // (800×600 @120 → ±3.33×±2.5 world at scale 2.0 — tile-space
        // ±1.67×±1.25) keeps the region strictly inside the r=5 battery
        // window where the wall map is Eulerian.
        gui.app.select_id("girih-star-cross");
        gui.app.reset_view(); // islamic cards carry no center override → origin
        gui.app.set_param_value(
            tess_core::params::ParamId::new("scale"),
            tess_core::params::ParamValue::Float(2.0),
        );
        gui.app.viewport.zoom = 120.0;
        let off = pass(&mut gui);

        gui.strapwork_bands = true;
        let on = pass(&mut gui);

        // The plan the toggle drove — the same model the SVG consumes,
        // the cross-renderer count authority.
        let plan = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("the on-state cache entry carries the plan")
            .as_ref()
            .expect("girih-star-cross at the canonical 60° is ever-clean");
        let want: usize = plan
            .faces
            .iter()
            .filter(|(ring, _)| {
                ring.len() >= 3
                    && ring
                        .iter()
                        .all(|p| p.x.is_finite() && p.y.is_finite())
            })
            .count();
        assert!(want > 0, "the girih-star-cross view must place faces");

        assert_eq!(
            on.len(),
            off.len() + want,
            "one mesh per face, purely appended after the base canvas"
        );
        assert_eq!(
            &on[..off.len()],
            &off[..],
            "nothing before the faces changes"
        );

        // The 3-tone palette: every appended face mesh is vertex-coloured
        // in star (lapis) / petal (ochre) / background only — and the
        // view contains both star and petal faces (never the two-tone
        // bone, never a fabricated tone).
        let (sr, sg, sb) = super::paint::rgb(tess_core::svg::DECOR_FACE_STAR);
        let (pr, pg, pb) = super::paint::rgb(tess_core::svg::DECOR_FACE_PETAL);
        let (gr, gg, gb) = super::paint::rgb(tess_core::svg::DECOR_FACE_BG);
        let star = egui::Color32::from_rgb(sr, sg, sb);
        let petal = egui::Color32::from_rgb(pr, pg, pb);
        let ground = egui::Color32::from_rgb(gr, gg, gb);
        let (mut n_star, mut n_petal) = (0usize, 0usize);
        for s in &on[off.len()..] {
            let egui::Shape::Mesh(mesh) = s else {
                panic!("the bands layer adds only meshes, got {s:?}");
            };
            assert!(!mesh.indices.is_empty(), "each face mesh carries triangles");
            for v in &mesh.vertices {
                match v.color {
                    c if c == star => n_star += 1,
                    c if c == petal => n_petal += 1,
                    c if c == ground => {}
                    other => panic!("face vertex carries a non-3-tone colour {other:?}"),
                }
            }
        }
        assert!(n_star > 0, "the view must contain star (class 0) faces");
        assert!(n_petal > 0, "the view must contain petal (class 1) faces");

        // Off again: the canvas is byte-identical to the first off state
        // (the pure-append law, in both directions).
        gui.strapwork_bands = false;
        let off2 = pass(&mut gui);
        assert_eq!(off2, off, "toggling off restores the byte-identical canvas");

        // Never-clean card: girih-shesh-band is never-clean at every δ
        // (F2 TABLE §2) — an honest centered error, zero face shapes.
        gui.app.select_id("girih-shesh-band");
        gui.app.reset_view();
        let sc_off = pass(&mut gui);
        gui.strapwork_bands = true;
        let sc_on = pass(&mut gui);
        assert_eq!(
            sc_on.len(),
            sc_off.len() + 1,
            "the honest error adds exactly one text shape"
        );
        assert_eq!(
            &sc_on[..sc_off.len()],
            &sc_off[..],
            "the base canvas is untouched on the never-clean path"
        );
        let err = text_of(sc_on.last().unwrap()).expect("the appended shape is the error text");
        assert!(
            err.contains("odd-degree"),
            "the never-clean error names the gate: {err:?}"
        );

        // Non-islamic card: the scope refusal is named, and nothing is
        // painted (no silent 2-tone).
        gui.strapwork_bands = false;
        gui.app.select_id("square");
        gui.app.reset_view();
        let sq_off = pass(&mut gui);
        gui.strapwork_bands = true;
        let sq_on = pass(&mut gui);
        assert_eq!(
            sq_on.len(),
            sq_off.len() + 1,
            "the refusal adds exactly one text shape"
        );
        assert_eq!(
            &sq_on[..sq_off.len()],
            &sq_off[..],
            "the base canvas is untouched on the scope-refusal path"
        );
        let err = text_of(sq_on.last().unwrap()).expect("the appended shape is the refusal text");
        assert!(
            err.contains("islamic"),
            "the refusal names the scope: {err:?}"
        );
    }

    /// The pane render fix — flag application: opening a pane entry
    /// sets the canvas-carried toggles (and the bands twin's δ/palette)
    /// from the entry's flags, walking re-applies the NEXT entry's
    /// flags, Escape runs the REAL exit path and clears the derived
    /// state (it never leaks into a registry render).
    #[test]
    fn pane_open_applies_entry_flags_and_clears_on_exit() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let id_pos = |s: &str| {
            tess_core::experimental::entries()
                .iter()
                .position(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        let mut gui = fresh_gui();
        gui.exp_tab = true;
        // exp-penrose-motif22e-orbits: the delta-driven motif arm is
        // canvas-live (motif 22e + vertex-orbits; --strapwork 60
        // drives the wall map and records the twin's angle).
        gui.exp_cursor = id_pos("exp-penrose-motif22e-orbits");
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render);
        assert_eq!(gui.exp_render, Some(id_pos("exp-penrose-motif22e-orbits")));
        assert_eq!(gui.motif.as_deref(), Some("22e"), "the motif arm applies");
        assert!(gui.vertex_orbits, "the vertex-orbits overlay applies");
        assert_eq!(gui.strapwork, Some(60.0), "the delta-driven wall-map angle");
        assert_eq!(gui.strapwork_delta_deg, 60.0);
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        assert!(!gui.highlight_reflected && !gui.large_tile_outline);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        assert!(gui.decoration.is_none() && !gui.construction_lines);
        assert!(!gui.tile_marks && !gui.prototile_insets && !gui.strapwork_bands);
        // Walk → the first flag-free AH entry (exp-ah-col-20-80): the
        // θ-field is baked into the card's per-class seeds, so the
        // entry carries NO flags — the penrose-derived state (motif,
        // vertex-orbits, wall-map angle) drops back to the base
        // tiling only.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_render, Some(id_pos("exp-ah-col-20-80")));
        assert!(
            gui.motif.is_none(),
            "the flag-free entry drops the motif arm's state"
        );
        assert!(!gui.vertex_orbits, "the flag-free entry drops vertex-orbits");
        assert_eq!(gui.strapwork, None, "the flag-free entry drops the wall-map angle");
        assert_eq!(gui.strapwork_delta_deg, STRAPWORK_BANDS_GUI_DELTA_DEG);
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        assert!(!gui.highlight_reflected && !gui.large_tile_outline);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        assert!(gui.decoration.is_none() && !gui.construction_lines);
        assert!(!gui.tile_marks && !gui.prototile_insets && !gui.strapwork_bands);
        // Walk the rest of the flag-free roster (seventeen more
        // steps, through to the LAST entry,
        // exp-zellij-star8-saft-patch): the
        // canvas stays on the base tiling the whole way — no entry
        // re-applies a derived state.
        for _ in 0..17 {
            pane_out(
                &mut gui,
                &ectx,
                screen,
                vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)],
            );
        }
        assert_eq!(
            gui.exp_render,
            Some(id_pos("exp-zellij-star8-saft-patch"))
        );
        assert!(gui.motif.is_none() && !gui.vertex_orbits);
        assert_eq!(gui.strapwork, None);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        // A final Right wraps to the FIRST entry (penrose): the
        // delta-driven motif arm re-applies on the wrap.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_render, Some(id_pos("exp-penrose-motif22e-orbits")));
        assert_eq!(gui.motif.as_deref(), Some("22e"), "the motif arm re-applies on the wrap");
        assert!(gui.vertex_orbits, "the vertex-orbits overlay re-applies");
        assert_eq!(gui.strapwork, Some(60.0), "the wall-map angle re-applies");
        assert_eq!(gui.strapwork_delta_deg, 60.0);
        assert!(!gui.highlight_reflected && !gui.large_tile_outline);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        assert!(!gui.tile_marks && !gui.prototile_insets && !gui.strapwork_bands);
        // Walk back: the flag-free entry drops the motif arm's state
        // again — the 2026-12-02 roster carries no fused-weave or
        // aperiodic-pair entry, so that machinery coverage below runs
        // through test-only fixtures, never a posted entry.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE)]);
        assert_eq!(
            gui.exp_render,
            Some(id_pos("exp-zellij-star8-saft-patch"))
        );
        assert!(gui.motif.is_none(), "the flag-free entry drops the motif arm's state");
        assert!(!gui.vertex_orbits);
        assert_eq!(gui.strapwork, None);
        // Escape (the real exit path): the derived state clears — no
        // leak into a registry render.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Escape, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_render, None);
        assert!(!gui.highlight_reflected && !gui.large_tile_outline);
        assert!(gui.motif.is_none() && !gui.vertex_orbits);
        assert_eq!(gui.strapwork, None);
        // The bands twin and the weave angle recording, driven
        // PROGRAMMATICALLY through the same `apply_exp_flags` mapping
        // the pane-open path uses (the bands/weave postings were
        // removed by the 2026-12-01 curation ruling — no pane entry
        // stands in for them; the fixtures below are test-only, never
        // posted): a bands entry's flags light the twin with its own
        // angle and the classic palette.
        let bands_fix = tess_core::experimental::ExpEntry {
            id: "exp-test-bands-fixture",
            title: "test fixture",
            tiling: "dodecagon-hexagram-honeycomb",
            flags: "--strapwork 60 --construction-lines --strapwork-bands --palette invert",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: tess_core::experimental::EXPERIMENTAL_STATUS,
        };
        gui.apply_exp_flags(&bands_fix);
        assert!(gui.strapwork_bands, "the bands flag applies on the GUI");
        assert_eq!(gui.strapwork_delta_deg, 60.0);
        assert_eq!(
            gui.strapwork_palette,
            tess_core::svg::Palette::Invert,
            "--palette invert reaches the canvas state"
        );
        assert!(gui.construction_lines, "the construction render applies");
        // The weave set at δ=75: the angle is RECORDED for the bands
        // twin, but bands stays off — the set's render is a weave
        // export, and the canvas must not misrepresent it.
        let weave_fix = tess_core::experimental::ExpEntry {
            id: "exp-test-weave-fixture",
            title: "test fixture",
            tiling: "dodecagon-hexagram-honeycomb",
            flags: "--medallion-weave --strapwork 75 --decoration outline \
                    --interstitial-weave star:26",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: tess_core::experimental::EXPERIMENTAL_STATUS,
        };
        gui.apply_exp_flags(&weave_fix);
        assert!(!gui.strapwork_bands, "a weave set never lights the bands twin");
        assert_eq!(
            gui.strapwork_delta_deg, 75.0,
            "the set's --strapwork 75 is the pane's angle"
        );
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        // The aperiodic pair (--highlight-reflected --large-tile-
        // outline): the last entry that carried it (exp-hat-hl-
        // outline-orbits) left the pane in the 2026-12-02 surgery;
        // the coverage stays, now through a test-only fixture.
        let aperiodic_fix = tess_core::experimental::ExpEntry {
            id: "exp-test-aperiodic-fixture",
            title: "test fixture",
            tiling: "hat",
            flags: "--highlight-reflected --large-tile-outline",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: tess_core::experimental::EXPERIMENTAL_STATUS,
        };
        gui.apply_exp_flags(&aperiodic_fix);
        assert!(
            gui.highlight_reflected && gui.large_tile_outline,
            "the aperiodic pair applies"
        );
        assert!(gui.motif.is_none() && !gui.vertex_orbits);
        assert_eq!(gui.strapwork, None);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        assert!(!gui.strapwork_bands);
        // A registry-opened render: the derived flags clear
        // (select_card's exit path).
        gui.select_card("square");
        assert!(!gui.strapwork_bands);
        assert_eq!(gui.strapwork_delta_deg, STRAPWORK_BANDS_GUI_DELTA_DEG);
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        assert_eq!(gui.exp_render, None);
    }

    /// The 2026-12-06 parametric consolidation on the GUI: opening a
    /// redirected pane entry (exp-ah-oct-70 → carrier ah-oct-25 with
    /// `--param theta=70`) lands the override on the LIVE App — the
    /// open order select → flags → params — walking re-applies the
    /// next entry's overrides, and the param-failure caption contract
    /// holds (a valid entry never captions; a named failure does; the
    /// exit clears it).
    #[test]
    fn pane_open_applies_entry_params_to_app() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let id_pos = |s: &str| {
            tess_core::experimental::entries()
                .iter()
                .position(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        let mut gui = fresh_gui();
        gui.exp_tab = true;
        // exp-ah-oct-70: the carrier ah-oct-25 at --param theta=70.
        gui.exp_cursor = id_pos("exp-ah-oct-70");
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render);
        assert_eq!(gui.exp_render, Some(id_pos("exp-ah-oct-70")));
        assert_eq!(
            gui.app.selected_id(),
            "ah-oct-25",
            "the parametric carrier is the selection"
        );
        assert_eq!(
            gui.app
                .param_value(tess_core::params::ParamId::new("theta")),
            Some(tess_core::params::ParamValue::Float(70.0)),
            "the --param theta=70 override lands on the live App"
        );
        assert_eq!(gui.exp_param_err, None, "a valid override never captions an error");
        // Walk to the NEXT entry (exp-ah-oct-80): the same carrier,
        // the override moves to theta=80 (walk re-applies, the open
        // order holds).
        pane_out(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)],
        );
        assert_eq!(gui.exp_render, Some(id_pos("exp-ah-oct-80")));
        assert_eq!(
            gui.app
                .param_value(tess_core::params::ParamId::new("theta")),
            Some(tess_core::params::ParamValue::Float(80.0)),
            "the walk re-applies the next entry's override"
        );
        // The failure path (test-only fixture — the live table carries
        // valid ids only): an unknown param id on the carrier captions
        // the NAMED error, and the exit clears it.
        let bad_fix = tess_core::experimental::ExpEntry {
            id: "exp-test-bad-param",
            title: "test fixture",
            tiling: "ah-oct-25",
            flags: "--param theta_nope=1",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: tess_core::experimental::EXPERIMENTAL_STATUS,
        };
        gui.select_id_synced(bad_fix.tiling);
        gui.apply_exp_flags(&bad_fix);
        gui.exp_param_err =
            tess_core::experimental::apply_pane_params(&mut gui.app, bad_fix.flags).err();
        let err = gui.exp_param_err
            .as_deref()
            .expect("the unknown id captions a named error");
        assert!(err.contains("unknown parameter 'theta_nope'"), "{err}");
        assert!(err.contains("ah-oct-25"), "the error names the carrier: {err}");
        // The exit path clears the caption (clear_exp_flags is the
        // shared exit reset — Escape, back and select_card all run it).
        gui.clear_exp_flags();
        assert_eq!(gui.exp_param_err, None);
    }

    /// The bands twin's δ/palette parameterization (the pane render
    /// fix, class (b)): the pane-carried angle RE-PLANS the wall map
    /// (δ is geometry — it enters the RenderKey), and the palette
    /// re-roles the face colours at paint time (no re-plan — same
    /// cached DecorationPlan, swapped vertex colours).
    #[test]
    fn bands_twin_replans_at_pane_delta_and_repaints_at_pane_palette() {
        fn walk(shape: &egui::Shape, out: &mut Vec<egui::Shape>) {
            match shape {
                egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, out)),
                s => out.push(s.clone()),
            }
        }
        let pass = |gui: &mut super::GuiApp| -> Vec<egui::Shape> {
            let ctx = egui::Context::default();
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| gui.draw_canvas(ctx));
            let mut shapes = Vec::new();
            for cs in &out.shapes {
                walk(&cs.shape, &mut shapes);
            }
            shapes
        };
        let (sr, sg, sb) = super::paint::rgb(tess_core::svg::DECOR_FACE_STAR);
        let (or_, og, ob) = super::paint::rgb(tess_core::svg::DECOR_BAND);
        let star = egui::Color32::from_rgb(sr, sg, sb);
        let ochre = egui::Color32::from_rgb(or_, og, ob);

        // girih-star-cross is ever-clean at every δ (F2 TABLE).
        let mut gui = super::GuiApp::new();
        gui.app.select_id("girih-star-cross");
        gui.app.reset_view();
        gui.app.set_param_value(
            tess_core::params::ParamId::new("scale"),
            tess_core::params::ParamValue::Float(2.0),
        );
        gui.app.viewport.zoom = 120.0;
        let off = pass(&mut gui);
        let misses_off = gui.render_cache_misses;

        // Bands on at the canonical δ: the appended tail is the face
        // mesh layer (pure-append law, proven by the shape-list test).
        gui.strapwork_bands = true;
        let on60 = pass(&mut gui);
        assert_eq!(gui.render_cache_misses, misses_off + 1, "δ60 re-plans");
        let plan_60 = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("ever-clean at the canonical angle")
            .as_ref()
            .expect("plan ok")
            .clone();
        let count_color = |shapes: &[egui::Shape], color: egui::Color32| -> usize {
            shapes[off.len()..]
                .iter()
                .filter_map(|s| match s {
                    egui::Shape::Mesh(m) => Some(m.vertices.iter().map(|v| v.color)),
                    _ => None,
                })
                .flatten()
                .filter(|c| *c == color)
                .count()
        };
        let n_star_classic = count_color(&on60, star);
        let n_ochre_classic = count_color(&on60, ochre);
        assert!(n_star_classic > 0, "classic: class-0 faces paint lapis");
        assert!(n_ochre_classic > 0, "classic: class-1 faces paint ochre");

        // Palette-only change (the pane-open state for --palette
        // invert): paint-time role swap at the SAME cached plan — no
        // re-plan, the arm pair swaps voices.
        gui.strapwork_palette = tess_core::svg::Palette::Invert;
        let painted = pass(&mut gui);
        assert_eq!(
            gui.render_cache_misses,
            misses_off + 1,
            "palette is a paint-time role swap: the cache holds"
        );
        let n_star_invert = count_color(&painted, star);
        let n_ochre_invert = count_color(&painted, ochre);
        assert_eq!(
            n_star_invert, n_ochre_classic,
            "invert: the petal arm re-roles to lapis (the arm swap, not a delete)"
        );
        assert_eq!(
            n_ochre_invert, n_star_classic,
            "invert: the star arm re-roles to ochre"
        );

        // δ = 75 (the pane-open state for a --strapwork 75 entry): the
        // key changes → exactly one regeneration → a DIFFERENT plan
        // (the δ pin is gone: the canvas twin honors the entry angle).
        gui.strapwork_palette = tess_core::svg::Palette::Classic;
        gui.strapwork_delta_deg = 75.0;
        let _on75 = pass(&mut gui);
        assert_eq!(
            gui.render_cache_misses,
            misses_off + 2,
            "δ is geometry: it enters the RenderKey and re-plans"
        );
        let plan_75 = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("ever-clean at 75 too")
            .as_ref()
            .expect("plan ok")
            .clone();
        assert_ne!(
            plan_60, plan_75,
            "the wall maps at 60° and 75° are different plans"
        );
    }

    /// `cache_key` is exactly the geometry the generator reads —
    /// stable under identical reads, divergent on zoom/pan/size/param/
    /// selection, and deliberately blind to color mode (painting reads
    /// it fresh every frame).
    #[test]
    fn cache_key_is_stable_and_sensitive() {
        let mut gui = fresh_gui();
        let key = gui.cache_key(800, 600);
        assert_eq!(key, gui.cache_key(800, 600), "stable across identical reads");

        let baseline_zoom = gui.app.viewport.zoom;
        gui.app.viewport.zoom = 120.0;
        assert_ne!(key, gui.cache_key(800, 600), "zoom enters the key");
        gui.app.viewport.zoom = baseline_zoom;
        assert_eq!(key, gui.cache_key(800, 600), "zoom restore");

        let baseline_center = gui.app.viewport.center;
        gui.app.viewport.center = tess_core::Vec2::new(1.0, -2.0);
        assert_ne!(key, gui.cache_key(800, 600), "center enters the key");
        gui.app.viewport.center = baseline_center;
        assert_eq!(key, gui.cache_key(800, 600), "center restore");

        assert_ne!(key, gui.cache_key(801, 600), "width enters the key");
        assert_ne!(key, gui.cache_key(800, 601), "height enters the key");

        let scale = tess_core::params::ParamId::new("scale");
        let old_scale = gui.app.param_value(scale).unwrap();
        gui.app.set_param_value(scale, tess_core::params::ParamValue::Float(2.0));
        assert_ne!(key, gui.cache_key(800, 600), "params enter the key");
        gui.app.set_param_value(scale, old_scale);
        assert_eq!(key, gui.cache_key(800, 600), "param restore");

        gui.app.select_id("penrose");
        assert_ne!(key, gui.cache_key(800, 600), "selection enters the key");
        gui.app.select_id("square");
        assert_eq!(key, gui.cache_key(800, 600), "selection restore");

        gui.app.cycle_color_mode();
        assert_eq!(key, gui.cache_key(800, 600), "color mode is excluded");
    }

    /// Fresh `should_regen` is the miss; same key is the hit — the
    /// exact decision `draw_canvas` makes per frame.
    #[test]
    fn should_regen_mirrors_cache_freshness() {
        let mut gui = fresh_gui();
        assert!(gui.should_regen(&gui.cache_key(800, 600)), "empty cache: regen");
        let key = gui.cache_key(800, 600);
        let result = gui.app.result(800, 600);
        gui.render_cache =
            Some(super::RenderCache { key: key.clone(), result, strapwork: None, exp: None });
        assert!(!gui.should_regen(&key), "same key: hit");
        gui.app.viewport.zoom = 120.0;
        assert!(gui.should_regen(&gui.cache_key(800, 600)), "new key: regen");
    }

    /// COLOR-MODE FAST PATH (phase-2a safety net): the geometry cache is
    /// blind to color mode — painting reads it live every frame and it
    /// never affects the generated geometry. Pinned through the headless
    /// `draw_canvas` pass itself: one pass generates, then cycling the
    /// paint-time state and re-running the pass reuses the stored result
    /// (misses unchanged, stored RenderKey identical, result verbatim).
    /// This is the contract the phase-2a off-thread generation must
    /// preserve — color must never become a regeneration trigger.
    ///
    /// The honest observable here is `render_cache_misses` plus the stored
    /// key identity (RenderCache exposes no generation counter or texture
    /// handle): a regeneration would both increment the miss counter and
    /// produce a fresh stored key.
    #[test]
    fn canvas_cache_recolors_without_regeneration() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        let pass = |gui: &mut super::GuiApp, screen: egui::Rect| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });
        };

        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 1, "first draw generates");
        let mode_before = gui.app.color_mode;
        let key_before = gui.render_cache.as_ref().unwrap().key.clone();
        let tiles_before = gui.render_cache.as_ref().unwrap().result.tiles.len();

        // A color-mode change is paint-time state, not a generation trigger.
        gui.app.cycle_color_mode();
        assert_ne!(gui.app.color_mode, mode_before, "color mode actually changed");

        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 1, "color-mode change must not regenerate");
        let after = gui.render_cache.as_ref().unwrap();
        assert_eq!(after.key, key_before, "same stored RenderKey after a color-mode-only change");
        assert_eq!(after.result.tiles.len(), tiles_before, "cached result reused verbatim");
    }

    /// SELECTION-CHANGE POLICY (phase-2a safety net): switching the
    /// tiling id regenerates exactly once and REPLACES the stored entry —
    /// a single slot, wholesale replacement — with no multi-entry retain.
    /// Pinned through the headless `draw_canvas` pass: select A, then B,
    /// then re-select A — misses go 1 -> 2 -> 3, and the re-selected A
    /// regenerates the identical key (state is not retained across the
    /// switch).
    #[test]
    fn canvas_cache_selection_change_is_wholesale_replacement() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        let pass = |gui: &mut super::GuiApp, screen: egui::Rect| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });
        };

        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 1, "first draw generates");
        let key_a = gui.render_cache.as_ref().unwrap().key.clone();

        gui.app.select_id("penrose");
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 2, "selection change regenerates exactly once");
        let key_b = gui.render_cache.as_ref().unwrap().key.clone();
        assert_ne!(key_b, key_a, "stored entry replaced by the new selection's key");
        assert_eq!(key_b.id, "penrose", "stored key is the new selection's");

        // Re-selecting regenerates from scratch — no multi-entry retain.
        gui.app.select_id("square");
        pass(&mut gui, screen);
        assert_eq!(gui.render_cache_misses, 3, "re-selecting regenerates");
        let key_a2 = gui.render_cache.as_ref().unwrap().key.clone();
        assert_eq!(key_a2, key_a, "re-selection re-generates the identical key (no retained state)");
    }

    /// PER-AXIS SIZE KEY (phase-2a safety net): a width-only or height-only
    /// change is a distinct key — pinning that the canvas-size fields are
    /// individually sensitive, not just jointly (existing one-to-one
    /// pin changes both axes together).
    #[test]
    fn canvas_cache_size_change_regenerates_per_axis() {
        let ctx = egui::Context::default();
        let mut gui = fresh_gui();
        let pass = |gui: &mut super::GuiApp, w: f32, h: f32| {
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, h));
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| {
                gui.draw_canvas(ctx);
            });
        };

        pass(&mut gui, 800.0, 600.0);
        assert_eq!(gui.render_cache_misses, 1, "first draw generates");
        pass(&mut gui, 800.0, 600.0);
        assert_eq!(gui.render_cache_misses, 1, "same size stays cached");

        pass(&mut gui, 801.0, 600.0);
        assert_eq!(gui.render_cache_misses, 2, "width-only change regenerates");
        pass(&mut gui, 801.0, 600.0);
        assert_eq!(gui.render_cache_misses, 2, "same resized view stays cached");

        pass(&mut gui, 801.0, 599.0);
        assert_eq!(gui.render_cache_misses, 3, "height-only change regenerates");

        pass(&mut gui, 800.0, 600.0);
        assert_eq!(gui.render_cache_misses, 4, "both-axis restore regenerates");
    }

    /// The About panel's headless pin: closed, nothing attribution-flavored
    /// paints; open, the app name + version, both attribution lines, and
    /// the docs pointer all paint. Driven through the same
    /// `draw_about` the render loop calls — attribution presence/absence
    /// is the whole contract (the H toggle / title-bar button live in
    /// `update`, untestable headlessly, as the other key handlers are).
    ///
    /// A window first does a sizing pass (invisible, no shapes painted)
    /// and the real paint lands on a later pass, so each state is run
    /// a few passes like the other headless window-adjacent tests —
    /// `pass` drives one `ctx.run`, mirroring the `headless_grid_at`
    /// loop.
    #[test]
    fn about_panel_attribution_text_toggles() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 700.0));
        let input = egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };
        let mut gui = fresh_gui();
        // Open toggles the state; the panel itself is drawn from a
        // fresh `draw_about` per pass. `out` is the last pass's output
        // (egui paints only the newest pass's shapes).
        let pass = |gui: &mut super::GuiApp, input: egui::RawInput| {
            let mut last = egui::FullOutput::default();
            for _ in 0..4 {
                last = ctx.run(input.clone(), |ctx| gui.draw_about(ctx));
            }
            last
        };
        assert!(!gui.about_open);
        let out = pass(&mut gui, input.clone());
        let text = painted_text(&out.shapes).join("\n");
        assert!(!text.contains("Tactile"), "closed panel painted a Tactile line: {text:?}");
        assert!(!text.contains("Jeandel"), "closed panel painted a Jeandel–Rao line: {text:?}");
        assert!(!text.contains("docs/tilings"), "closed panel painted the docs pointer: {text:?}");
        assert!(!text.contains(env!("CARGO_PKG_VERSION")), "closed panel painted its version line: {text:?}");

        // Open: every line paints.
        gui.about_open = true;
        let out = pass(&mut gui, input);
        let text = painted_text(&out.shapes).join("\n");
        for needle in [
            "tessellix",
            env!("CARGO_PKG_VERSION"),
            "Kaplan/Tactile",
            "isohedral",
            "Jeandel–Rao",
            "arXiv:1506.06492",
            "docs/tilings/*.md",
        ] {
            assert!(text.contains(needle), "open panel missing {needle:?}: {text:?}");
        }
    }

    // ---- preview color-mode band (the Browse selector re-color job) ----

    /// Drive one egui pass of the preview band's mode row through the
    /// production `draw_preview_mode_row`, optionally injecting a
    /// primary-button press+release at `click_at` (hovered first) —
    /// the headless click recipe; the M199 About test's pass-loop
    /// pattern, single pass per state.
    fn preview_row_pass(
        gui: &mut super::GuiApp,
        ectx: &egui::Context,
        screen: egui::Rect,
        click_at: Option<egui::Pos2>,
    ) -> egui::FullOutput {
        let mut events: Vec<egui::Event> = Vec::new();
        if let Some(pos) = click_at {
            events.push(egui::Event::PointerMoved(pos));
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        ectx.run(input, |ectx| {
            egui::CentralPanel::default().show(ectx, |ui| gui.draw_preview_mode_row(ui));
        })
    }

    /// The band paints `default` plus the eleven [`ColorMode::ALL`] labels
    /// and records twelve hit rects — the same option list as the
    /// Render detail panel through the shared `mode_selector_row`
    /// (whose render variant, without `include_default`, pins eleven).
    #[test]
    fn preview_mode_row_lists_default_plus_eleven_modes() {
        use tess_core::view::ColorMode;
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        let out = preview_row_pass(&mut gui, &ectx, screen, None);
        assert_eq!(gui.preview_mode_rects.len(), ColorMode::ALL.len() + 1);
        let text = painted_text(&out.shapes).join(" ");
        assert!(text.contains("default"), "band missing the default label: {text:?}");
        for m in ColorMode::ALL {
            assert!(text.contains(m.label()), "band missing mode label {:?}: {text:?}", m.label());
        }
        // The shared row's render-site variant (include_default = false,
        // as `draw_render` calls it) offers exactly the eleven modes.
        let out = ectx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |_ectx| {
                egui::CentralPanel::default().show(_ectx, |ui| {
                    let picks = super::mode_selector_row(ui, None, false);
                    assert_eq!(picks.len(), ColorMode::ALL.len());
                    assert!(picks.iter().all(|(m, ..)| m.is_some()), "render variant must not offer default");
                });
            },
        );
        let text = painted_text(&out.shapes).join(" ");
        assert!(!text.contains("default"), "render variant offered a default label: {text:?}");
    }

    /// Real headless clicks on the band drive the shared state: picking
    /// `shape` sets the override AND the canvas mode (`app.color_mode`),
    /// picking `default` clears the override and returns the canvas to
    /// the selected tiling's own default mode.
    #[test]
    fn preview_mode_row_clicks_drive_shared_state() {
        use tess_core::view::ColorMode;
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        // Pass 1: record the hit rects.
        preview_row_pass(&mut gui, &ectx, screen, None);
        let pos_of = |want: Option<ColorMode>| -> egui::Pos2 {
            gui.preview_mode_rects
                .iter()
                .find(|(m, _)| *m == want)
                .map(|(_, r)| *r)
                .expect("label rect recorded")
                .center()
        };
        let p_shape = pos_of(Some(ColorMode::Shape));
        let p_role = pos_of(Some(ColorMode::Role));
        let p_default = pos_of(None);
        let tiling_default = gui.app.tiling().default_color_mode();
        // Click "shape": preview override + canvas move together.
        preview_row_pass(&mut gui, &ectx, screen, Some(p_shape));
        assert_eq!(gui.preview_mode, Some(ColorMode::Shape));
        assert_eq!(gui.app.color_mode, ColorMode::Shape);
        // Click "role": the override follows, canvas stays in lockstep.
        preview_row_pass(&mut gui, &ectx, screen, Some(p_role));
        assert_eq!(gui.preview_mode, Some(ColorMode::Role));
        assert_eq!(gui.app.color_mode, ColorMode::Role);
        // Click "default": override cleared, canvas back to the
        // selected tiling's default mode.
        preview_row_pass(&mut gui, &ectx, screen, Some(p_default));
        assert_eq!(gui.preview_mode, None);
        assert_eq!(gui.app.color_mode, tiling_default);
    }

    /// The funnel's state contract, headless and direct (the click
    /// wiring above already proves the band reaches it):
    /// * `set_preview_mode(Some(m))` drives `app.color_mode = m`;
    /// * a real change clears the card-texture cache (keys embed the
    ///   effective mode, so previews regenerate in the new colors);
    /// * `card_preview_mode` is the override while set, else the
    ///   tiling's own default;
    /// * `select_id_synced` keeps an override across selection (where
    ///   bare `select_id` would reset the canvas mode), and with no
    ///   override reproduces the historical per-tiling default.
    #[test]
    fn preview_mode_funnel_state_and_selection_flow() {
        use tess_core::view::ColorMode;
        let mut gui = fresh_gui();
        let penrose_default = gui
            .app
            .registry()
            .get("penrose")
            .expect("penrose registered")
            .default_color_mode();
        let square_default = gui
            .app
            .registry()
            .get("square")
            .expect("square registered")
            .default_color_mode();
        // No override: each tiling previews in its own default mode.
        let penrose = gui.app.registry().get("penrose").expect("penrose");
        let square = gui.app.registry().get("square").expect("square");
        assert_eq!(gui.card_preview_mode(penrose), penrose_default);
        assert_eq!(gui.card_preview_mode(square), square_default);
        // Override: every tiling previews in the chosen mode, and the
        // canvas reads it live.
        gui.set_preview_mode(Some(ColorMode::Orientation));
        let penrose = gui.app.registry().get("penrose").expect("penrose");
        let square = gui.app.registry().get("square").expect("square");
        assert_eq!(gui.card_preview_mode(penrose), ColorMode::Orientation);
        assert_eq!(gui.card_preview_mode(square), ColorMode::Orientation);
        assert_eq!(gui.app.color_mode, ColorMode::Orientation);
        // Selection must NOT drop an explicit override (bare
        // `App::select_id` resets the canvas mode; the synced wrapper
        // re-applies it).
        gui.select_id_synced("square");
        assert_eq!(gui.app.selected_id(), "square");
        assert_eq!(gui.app.color_mode, ColorMode::Orientation);
        // Clearing the override returns the canvas to the CURRENT
        // tiling's default...
        gui.set_preview_mode(None);
        assert_eq!(gui.app.color_mode, square_default);
        // ...and selection then behaves historically (per-tiling default).
        gui.select_id_synced("penrose");
        assert_eq!(gui.app.color_mode, penrose_default);
    }

    /// End-to-end recolor through the production `card_texture` path:
    /// the default preview keys under the tiling's own default mode;
    /// picking Shape re-keys (and, by the funnel's clear, regenerates)
    /// the texture in shape colors — the user's report that previews
    /// could not be re-colored at all.
    #[test]
    fn card_texture_rekeys_under_preview_mode_override() {
        use tess_core::view::ColorMode;
        let ectx = egui::Context::default();
        let mut gui = fresh_gui();
        let card = card_fix(
            "penrose",
            tess_core::TilingCategory::Uniform,
            None,
            None,
        );
        let default_mode = gui
            .app
            .registry()
            .get("penrose")
            .expect("penrose registered")
            .default_color_mode()
            .preview_mode();
        let _h = gui.card_texture(&ectx, &card, 120, 90);
        assert_eq!(gui.card_textures.len(), 1);
        let key0 = super::card_key("penrose", "", default_mode, 120, 90);
        // Whatever the default, it is NOT shape mode here (penrose's
        // default is not Shape, else this test's contrast collapses).
        assert_ne!(default_mode, ColorMode::Shape);
        assert!(
            gui.card_textures.keys().any(|k| k.split('|').last() == key0.split('|').last()
                && k.split('|').nth(2) == Some(default_mode.label())),
            "default preview keyed under the default mode: {:?}",
            gui.card_textures.keys().collect::<Vec<_>>()
        );
        // Picking Shape clears the cache and re-keys the next generation.
        gui.set_preview_mode(Some(ColorMode::Shape));
        assert_eq!(gui.card_textures.len(), 0, "override change drops stale-mode textures");
        let _h2 = gui.card_texture(&ectx, &card, 120, 90);
        assert_eq!(gui.card_textures.len(), 1);
        let k = gui.card_textures.keys().next().unwrap().clone();
        assert_eq!(k.split('|').nth(2), Some(ColorMode::Shape.label()));
        assert!(k.ends_with("|120x90"), "size stays the final |WxH segment for pruning");
    }

    /// Drain the pending texture upload for `handle` from the headless
    /// `egui::Context`'s texture-manager delta queue. `card_texture` is
    /// test-only exercised without painting; the delta is the only
    /// channel through which the production pixel buffer can be read.
    fn drain_card_texture_bytes(ctx: &egui::Context, handle: &egui::TextureHandle) -> Vec<u8> {
        let id = handle.id();
        let delta = ctx.tex_manager().write().take_delta();
        let mut out = Vec::new();
        for (tid, img) in delta.set {
            if tid == id {
                if let egui::ImageData::Color(c) = img.image {
                    for p in c.pixels.iter() {
                        out.extend_from_slice(&[p.r(), p.g(), p.b(), p.a()]);
                    }
                }
            }
        }
        assert!(!out.is_empty(), "texture {id:?} must appear in the delta");
        out
    }

    /// Render one card in a given preview mode through the production
    /// `card_texture` path and return its raw RGBA bytes. Each call uses
    /// a fresh `GuiApp` so the cache starts empty and every mode pays
    /// the full rasterize+upload path (the M215 precedent).
    fn card_bytes(mode: tess_core::view::ColorMode) -> Vec<u8> {
        let ectx = egui::Context::default();
        let mut gui = fresh_gui();
        let card = card_fix(
            "penrose",
            tess_core::TilingCategory::Uniform,
            None,
            None,
        );
        gui.set_preview_mode(Some(mode));
        let handle = gui.card_texture(&ectx, &card, 120, 90);
        drain_card_texture_bytes(&ectx, &handle)
    }

    /// b2b4-hazard-verify HAZARD 2 pin, resolved by the ramp-selection
    /// fix: the mode-aware card path.
    ///
    /// `card_texture` classifies tiles with the effective preview mode
    /// (`mode = self.card_preview_mode(tiling).preview_mode()`) — the
    /// same classification indexes every mode of the SAME index-space
    /// group (`Pattern`/`PatternGray`/`Role` all classify as `seed % 8`) —
    /// and now maps each index through the mode's OWN ramp. The
    /// pre-fix pin asserted byte-identity across that group (both
    /// palettes were the same hardcoded rainbow `PALETTE`); the fix
    /// flips the pin: the same card in `Pattern`, `Role` and
    /// `PatternGray` now produces DIFFERENT buffers even though the
    /// classification index is identical — the three modes promise
    /// different ramps (`PALETTE` rainbow vs `ROLE_PALETTE` earth tones
    /// vs `PATTERN_GRAY_PALETTE` grays) and the card must show them.
    /// Same-ramp modes stay byte-identical: `Pattern` vs `Single`
    /// (Single falls back to `Proto` via `preview_mode` and the penrose
    /// card's `seed == proto`, so both render `PALETTE[seed % 8]`).
    /// The pre-fix `Pattern`/`Role` byte-identity was evidence of the
    /// mode-blind cop-out and is no longer a valid invariant.
    #[test]
    fn card_texture_pixels_differ_across_same_index_space_modes() {
        use tess_core::view::ColorMode;
        let pattern = card_bytes(ColorMode::Pattern);
        let role = card_bytes(ColorMode::Role);
        let pattern_gray = card_bytes(ColorMode::PatternGray);
        let single = card_bytes(ColorMode::Single);
        assert_ne!(pattern, role, "Pattern vs Role must differ (same index space, different ramps)");
        assert_ne!(pattern, pattern_gray, "Pattern vs PatternGray must differ (same index space, different ramps)");
        assert_eq!(pattern, single, "Pattern vs Single must stay byte-identical (same identity ramp; Single falls back to Proto)");
        // Non-vacuous: the card is not a solid block — the preview
        // genuinely contains more than one distinct color.
        let distinct: std::collections::HashSet<u32> = pattern
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], 0]))
            .collect();
        assert!(distinct.len() >= 2, "card should contain ≥2 distinct colors, got {}", distinct.len());
    }

    /// The same card in a mode whose classification actually differs
    /// (`Shape`: polygon-derived similarity class, not seed%8) must
    /// produce a byte-DIFFERENT buffer — the contrast pin shows the
    /// same-index-space pin cannot be vacuous: differing indices really
    /// land in this buffer, not just identical ramps.
    #[test]
    fn card_texture_pixel_bytes_differ_across_classification_modes() {
        use tess_core::view::ColorMode;
        let pattern = card_bytes(ColorMode::Pattern);
        let shape = card_bytes(ColorMode::Shape);
        assert_ne!(pattern, shape, "Pattern vs Shape must differ (different classification)");
    }

    // ---- F1+F3 detail view: four parts + Islamic parameters block ----
    //
    // These pins drive the production `draw_detail_view` headlessly
    // through the same shape as the M199 About and M215 band tests: a
    // factory-built `fresh_gui`, a single `ectx.run`, `painted_text` on
    // the returned shapes. The M215 click recipe (hover + press +
    // release in one pass, hover first) is reused for the stepper.

    /// One headless egui pass of the detail view, optionally injecting
    /// a primary-button press+release at `click_at` (hovered first).
    fn detail_view_pass(
        gui: &mut super::GuiApp,
        ectx: &egui::Context,
        screen: egui::Rect,
        click_at: Option<egui::Pos2>,
    ) -> egui::FullOutput {
        let mut events: Vec<egui::Event> = Vec::new();
        if let Some(pos) = click_at {
            events.push(egui::Event::PointerMoved(pos));
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            events.push(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
        }
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        ectx.run(input, |ectx| {
            egui::CentralPanel::default().show(ectx, |ui| gui.draw_detail_view(ui));
        })
    }

    fn detail_view_text(gui: &mut super::GuiApp, screen: egui::Rect) -> String {
        let ectx = egui::Context::default();
        let out = detail_view_pass(gui, &ectx, screen, None);
        painted_text(&out.shapes).join("\n")
    }

    fn detail_screen() -> egui::Rect {
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0))
    }

    /// The text-rect of a painted galley whose label is exactly `want`.
    /// `painted_text_rects` and `painted_text` walk the same shapes in
    /// the same order, so the zip is aligned.
    fn galley_rect(out: &egui::FullOutput, want: &str) -> Option<egui::Rect> {
        let rects = painted_text_rects(&out.shapes);
        let texts = painted_text(&out.shapes);
        rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == want)
            .map(|(r, _)| *r)
    }

    #[test]
    fn detail_view_paints_part1_and_part2_for_known_card() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("square");
        let ectx = egui::Context::default();
        let out = detail_view_pass(&mut gui, &ectx, screen, None);
        let text = painted_text(&out.shapes).join("\n");
        assert!(text.contains("prototiles: not declared"), "square missing prototiles line: {text:?}");
        assert!(text.contains("tile set: not declared"), "square missing tile-set line: {text:?}");
        assert!(text.contains("vertex config: 4⁴"), "square missing vertex config: {text:?}");
        assert!(text.contains("doc: docs/tilings/square.md"), "doc path missing: {text:?}");
        assert!(!text.contains("source:"), "square declares no source; got a source line: {text:?}");
        assert!(!text.contains("substitution depth"), "square has no depth param; got a depth row: {text:?}");
        assert!(!text.contains("islamic family"), "square is not Islamic; got the F3 block: {text:?}");
    }

    #[test]
    fn detail_view_paints_source_and_islamic_block_for_girih_decagon_patch() {
        // The one islamic-family card that declares a source/year pair.
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("girih-decagon-patch");
        let ectx = egui::Context::default();
        let out = detail_view_pass(&mut gui, &ectx, screen, None);
        let text = painted_text(&out.shapes).join("\n");
        assert!(text.contains("prototiles: 3"), "girih-decagon-patch missing prototiles: {text:?}");
        assert!(
            text.contains("tile set: girih decagon + bow-tie closed-cluster infill"),
            "girih-decagon-patch missing tile set: {text:?}"
        );
        assert!(text.contains("source: Lu & Steinhardt (2007)"), "source/year line wrong: {text:?}");
        assert!(text.contains("doc: docs/tilings/girih-decagon-patch.md"), "doc path missing: {text:?}");
        assert!(
            text.contains("islamic family: §2 — Girih tiles · docs/families/islamic.md"),
            "F3 section line missing: {text:?}"
        );
        assert!(
            !text.contains("θK/δ:"),
            "girih-decagon-patch declares no contact angle; got a placeholder: {text:?}"
        );
    }

    #[test]
    fn detail_view_paints_part3_reference_for_param_bearing_card() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("glb-binary-n7");
        let text = detail_view_text(&mut gui, screen);
        assert!(
            text.contains("parameters: 3 declared"),
            "glb-binary-n7 (3 params) missing the PART 3 reference: {text:?}"
        );
        assert!(text.contains("substitution depth"), "missing depth stepper: {text:?}");
    }

    #[test]
    fn detail_view_depth_stepper_click_advances_param_via_shared_funnel() {
        use tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID;
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("glb-binary-n7");
        let ectx = egui::Context::default();
        // Pass 1: paint and locate the "+" button galley.
        let out = detail_view_pass(&mut gui, &ectx, screen, None);
        assert_eq!(
            gui.app.param_value(DEPTH_ID).and_then(|v| v.as_i64()),
            Some(0),
            "glb-binary-n7 depth default must be 0"
        );
        let plus = galley_rect(&out, "+").expect("+ button galley painted");
        // Pass 2: a real headless click on "+".
        detail_view_pass(&mut gui, &ectx, screen, Some(plus.center()));
        assert_eq!(
            gui.app.param_value(DEPTH_ID).and_then(|v| v.as_i64()),
            Some(1),
            "+ click must advance the depth by one (shared step_by + set_param_value funnel)"
        );
    }

    #[test]
    fn detail_view_depth_stepper_present_for_golden_bee() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("golden-bee");
        let text = detail_view_text(&mut gui, screen);
        assert!(text.contains("substitution depth"), "golden-bee missing depth stepper: {text:?}");
        assert!(text.contains("parameters: 3 declared"), "golden-bee missing PART 3: {text:?}");
    }

    #[test]
    fn detail_view_f3_block_shows_contact_angle_for_pic_4_8_8() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("pic-4-8-8");
        let text = detail_view_text(&mut gui, screen);
        assert!(text.contains("θK/δ: θK 45°"), "pic-4-8-8 missing verbatim contact angle: {text:?}");
        assert!(
            text.contains("islamic family: §3 — Hankin constructions"),
            "pic-4-8-8 missing section label: {text:?}"
        );
        assert!(text.contains("docs/families/islamic.md"), "family doc cross-link missing: {text:?}");
    }

    #[test]
    fn detail_view_f3_block_omits_contact_angle_when_undeclared() {
        // hexagram declares nothing but the family tag — the F3 block
        // must still paint the section label, never a placeholder angle.
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("hexagram");
        let text = detail_view_text(&mut gui, screen);
        assert!(
            text.contains("islamic family: §1 — Classic compositions"),
            "hexagram missing section label: {text:?}"
        );
        assert!(text.contains("docs/families/islamic.md"), "family doc cross-link missing: {text:?}");
        assert!(!text.contains("θK/δ:"), "hexagram declares no contact angle; got a placeholder: {text:?}");
    }

    #[test]
    fn islamic_section_keys_partition_the_registry() {
        // The tess-core derivation must partition the live islamic-family
        // cards exactly — the full 75-card family across the five
        // sections (classic 8 / girih 8 / hankin 50 / najm 5 / andritz
        // 4), and the 65 primary-Islamic cards on the Islamic tab across
        // the four on-tab sections (classic 6 / girih 6 / hankin 48 /
        // najm 5). Live-registry counterpart of the tess-core fixture
        // tests; the label the F3 block prints can never drift from the
        // section the browse grid sorts under.
        let app = tess_core::App::new(tess_tilings::registry(), 60.0);
        let ids: Vec<&'static str> = app.registry().iter().map(|t| t.id()).collect();
        let islamic: Vec<&'static str> = ids
            .iter()
            .copied()
            .filter(|id| tess_tilings::classification(id).families.contains(&"Islamic"))
            .collect();
        assert_eq!(islamic.len(), 75, "expected 75 islamic-family tilings");

        // Full-family partition over the live browse model: every
        // Islamic-family card, wherever its primary tab is (the 9
        // off-tab members sit under Quasiperiodic / Nonperiodic /
        // Experimental — the two spaced cards ah-oct-sp-* are
        // Experimental-primary since the CARD-11 landing, pending user
        // evaluation).
        let tabs = shared_tabs();
        let islamic_cards: Vec<&tess_core::CardMeta> = tabs
            .iter()
            .flat_map(|t| t.cards.iter())
            .filter(|c| c.class.families.contains(&"Islamic"))
            .collect();
        assert_eq!(islamic_cards.len(), 75, "the browse model carries all 75 islamic cards");
        let mut browse_ids: Vec<&'static str> = islamic_cards.iter().map(|c| c.id).collect();
        let mut sorted_live = islamic.clone();
        sorted_live.sort_unstable();
        browse_ids.sort_unstable();
        assert_eq!(
            browse_ids, sorted_live,
            "browse-model islamic ids == live-registry islamic ids"
        );
        let mut counts: std::collections::BTreeMap<&'static str, usize> = std::collections::BTreeMap::new();
        for c in &islamic_cards {
            *counts.entry(tess_core::browse::islamic_section_key(c)).or_insert(0) += 1;
        }
        assert_eq!(counts.get("§1 — Classic compositions"), Some(&8), "§1 must hold 8 ids");
        assert_eq!(counts.get("§2 — Girih tiles"), Some(&8), "§2 must hold 8 ids");
        assert_eq!(counts.get("§3 — Hankin constructions"), Some(&50), "§3 must hold 50 ids");
        assert_eq!(counts.get("§4 — Najm templates"), Some(&5), "§4 must hold 5 ids");
        assert_eq!(counts.get("Andritz σ-frame walks"), Some(&4), "Andritz must hold 4 ids");
        assert_eq!(counts.values().sum::<usize>(), 75, "full family partitions to 75");

        // On-tab partition over the Islamic tab alone: the 10 off-tab
        // family members (incl. rosette-transform-penrose, the two
        // spaced cards ah-oct-sp-*, primary Experimental since the M254
        // re-home / CARD-11 landing, and this finite zellij patch,
        // primary Nonperiodic) drop out, and the Andritz section
        // has no on-tab member.
        let isl = tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Islamic)
            .expect("Islamic tab exists");
        assert_eq!(isl.cards.len(), 65, "the Islamic tab holds the 65 primary-Islamic cards");
        let mut on_counts: std::collections::BTreeMap<&'static str, usize> = std::collections::BTreeMap::new();
        for c in &isl.cards {
            *on_counts.entry(tess_core::section_key(tess_core::TilingCategory::Islamic, c)).or_insert(0) += 1;
        }
        assert_eq!(on_counts.get("§1 — Classic compositions"), Some(&6), "on-tab §1");
        assert_eq!(on_counts.get("§2 — Girih tiles"), Some(&6), "on-tab §2");
        assert_eq!(on_counts.get("§3 — Hankin constructions"), Some(&48), "on-tab §3");
        assert_eq!(on_counts.get("§4 — Najm templates"), Some(&5), "on-tab §4");
        assert_eq!(on_counts.len(), 4, "on-tab has exactly four sections (Andritz is off-tab only)");
        assert_eq!(on_counts.values().sum::<usize>(), 65, "on-tab partitions to 65");
    }

    // ---- E13: citations move to the detail view -------------------------
    //
    // The per-tiling citation (source/year) is the one schema segment
    // the card no longer paints: it lives in the detail view's PART 2
    // source line (and the Islamic F3 block). The card-side mechanism is
    // a post-filter on the composed summary — tess-core is untouched.

    /// One headless egui pass of the card grid for an already-configured
    /// `gui` (the `headless_grid_at` helper builds its own `GuiApp`;
    /// this one takes a caller-configured one, so an E13 pin can switch
    /// tabs/selection before the pass).
    fn card_grid_pass(
        gui: &mut super::GuiApp,
        screen: egui::Rect,
    ) -> egui::FullOutput {
        let ctx = egui::Context::default();
        let mut out = egui::FullOutput::default();
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            out = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    egui::ScrollArea::vertical().id_salt("browser").show(ui, |ui| {
                        gui.draw_card_grid(ctx, ui);
                    });
                });
            });
        }
        out
    }

    #[test]
    fn citation_segment_builds_source_and_year_pair() {
        let mut card = card_fix("demo", tess_core::TilingCategory::Aperiodic, None, None);
        card.class = tess_core::TilingClass {
            source: Some("Lu & Steinhardt"),
            year: Some("2007"),
            ..tess_core::TilingClass::EMPTY
        };
        assert_eq!(
            super::citation_segment(&card).as_deref(),
            Some("Lu & Steinhardt 2007"),
            "source+year must compose as one segment"
        );
    }

    #[test]
    fn citation_segment_source_only_year_only_and_absent() {
        let mut card = card_fix("demo", tess_core::TilingCategory::Aperiodic, None, None);
        card.class = tess_core::TilingClass {
            source: Some("Reinhardt"),
            ..tess_core::TilingClass::EMPTY
        };
        assert_eq!(
            super::citation_segment(&card).as_deref(),
            Some("Reinhardt"),
            "source-only must compose as the bare source"
        );
        card.class = tess_core::TilingClass {
            year: Some("1987"),
            ..tess_core::TilingClass::EMPTY
        };
        assert_eq!(
            super::citation_segment(&card).as_deref(),
            Some("1987"),
            "year-only must compose as the bare year"
        );
        card.class = tess_core::TilingClass::EMPTY;
        assert_eq!(
            super::citation_segment(&card),
            None,
            "no citation declared at all -> no segment"
        );
    }

    #[test]
    fn citation_segment_blank_source_is_none() {
        let mut card = card_fix("demo", tess_core::TilingCategory::Aperiodic, None, None);
        card.class = tess_core::TilingClass {
            source: Some("   "),
            ..tess_core::TilingClass::EMPTY
        };
        assert_eq!(
            super::citation_segment(&card),
            None,
            "a blank source trims to Nothing and must not paint a segment"
        );
    }

    #[test]
    fn citation_segment_skipped_when_name_echoes_the_citation() {
        // The skip rule (mirroring summary_line's push): a card whose
        // name already echoes the citation must not paint a segment.
        let mut card = card_fix(
            "lu-steinhardt-2007",
            tess_core::TilingCategory::Aperiodic,
            None,
            None,
        );
        card.name = "Lu & Steinhardt 2007";
        card.class = tess_core::TilingClass {
            source: Some("Lu & Steinhardt"),
            year: Some("2007"),
            ..tess_core::TilingClass::EMPTY
        };
        assert_eq!(
            super::citation_segment(&card),
            None,
            "the name already echoes the citation; no segment is passed"
        );
    }

    #[test]
    fn strip_citation_drops_only_the_citation_segment() {
        let s = "substitution · φ · 2 prototiles · Lu & Steinhardt 2007 · self-dual";
        assert_eq!(
            super::strip_citation(s, Some("Lu & Steinhardt 2007")),
            "substitution · φ · 2 prototiles · self-dual",
            "the citation segment must be dropped; every other segment survives"
        );
        // No citation -> untouched.
        assert_eq!(super::strip_citation(s, None), s);
        // The citation is the only segment -> empty string (the caller
        // falls back to the description fragment).
        assert_eq!(super::strip_citation("Lu & Steinhardt 2007", Some("Lu & Steinhardt 2007")), "");
    }

    #[test]
    fn card_summary_strips_the_citation_and_keeps_the_other_segments() {
        let mut card = card_fix("demo", tess_core::TilingCategory::Aperiodic, None, None);
        card.class = tess_core::TilingClass {
            method: Some("substitution"),
            inflation: Some("φ"),
            prototiles: Some(2),
            source: Some("Lu & Steinhardt"),
            year: Some("2007"),
            ..tess_core::TilingClass::EMPTY
        };
        // The real summary, composed by tess-core (untouched by this job).
        let (_sym, summary) = tess_core::browse::attr_lines(&card);
        assert!(
            summary.contains("Lu & Steinhardt 2007"),
            "the composed summary must contain the citation: {summary:?}"
        );
        let stripped = super::strip_citation(&summary, super::citation_segment(&card).as_deref());
        assert!(
            !stripped.contains("Lu & Steinhardt"),
            "the citation must be dropped from the card summary: {stripped:?}"
        );
        assert!(stripped.contains("substitution"), "method segment survives: {stripped:?}");
        assert!(stripped.contains("φ"), "inflation segment survives: {stripped:?}");
        assert!(stripped.contains("2 prototiles"), "prototiles segment survives: {stripped:?}");
    }

    #[test]
    fn card_grid_paints_no_citation_but_keeps_the_other_segments() {
        // girih-decagon-patch is the one islamic card that declares a
        // source/year pair; its grid card must paint no citation, while
        // the method/inflation/prototiles/tile-set segments survive.
        let mut gui = super::GuiApp::new();
        let tab_idx = gui
            .tabs
            .iter()
            .position(|t| t.cards.iter().any(|c| c.id == "girih-decagon-patch"))
            .expect("girih-decagon-patch card in some tab");
        gui.active_tab = tab_idx;
        gui.select_id_synced("girih-decagon-patch");
        gui.tab_selected[tab_idx] = Some("girih-decagon-patch".to_string());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        let out = card_grid_pass(&mut gui, screen);
        let text = painted_text(&out.shapes).join("\n");
        assert!(
            !text.contains("Lu & Steinhardt"),
            "card grid must not paint the citation: {text:?}"
        );
        assert!(!text.contains("2007"), "card grid must not paint the year: {text:?}");
        assert!(
            text.contains("Darb-i Imam substitution"),
            "method segment must survive on the card: {text:?}"
        );
        assert!(
            text.contains("3 prototiles"),
            "prototiles segment must survive on the card: {text:?}"
        );
        // The detail view still owns the citation.
        let screen = detail_screen();
        let detail = detail_view_text(&mut gui, screen);
        assert!(
            detail.contains("source: Lu & Steinhardt (2007)"),
            "detail view must still paint the source line: {detail:?}"
        );
    }

    // -----------------------------------------------------------------
    // G4+G5 — the Browse keyboard model, and G2a — the user-specified
    // viewport center. Headless key injection: one `ctx.run` per
    // frame, events ride `RawInput::events` (egui empties them after
    // the run's first internal pass, so each injected key fires
    // exactly once). The guard-swallowed branch gets the two-pass
    // treatment: pass 1 establishes focus, pass 2 injects the keys
    // and asserts nothing moved.
    // -----------------------------------------------------------------

    /// A `pressed: true` key event (egui 0.29 `Event::Key` shape).
    fn key_ev(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    /// One real headless frame of whichever mode `gui` is in (the
    /// same dispatch `update()` performs), with injected events.
    fn kbd_pass(
        gui: &mut super::GuiApp,
        ectx: &egui::Context,
        screen: egui::Rect,
        events: Vec<egui::Event>,
    ) {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        let _ = ectx.run(input, |ectx| match gui.mode {
            super::GuiMode::Browse => gui.draw_browse(ectx),
            super::GuiMode::Render => gui.draw_render(ectx),
        });
    }

    /// Park the cursor (selection) at filtered index `i` of the active
    /// tab, exactly the way the walk leaves it, and run one warm pass
    /// so `card_grid_cols` is the real grid's column count (0 before
    /// the first grid pass; the walk's `max(1)` fallback is a cold-
    /// startup detail no user hits).
    fn park_cursor(gui: &mut super::GuiApp, ectx: &egui::Context, screen: egui::Rect, i: usize) {
        let ids = gui.browse_filtered_ids();
        gui.select_id_synced(ids[i]);
        gui.tab_selected[gui.active_tab] = Some(ids[i].to_string());
        kbd_pass(gui, ectx, screen, Vec::new());
    }

    /// The G2a parse: the CLI `--center` shape (split on the first
    /// comma, both components finite `f64`) plus GUI trimming. Rejects
    /// everything the CLI's `split_once(',')` + `finite()` rejects —
    /// including `inf`/`NaN`, which parse but are not finite.
    #[test]
    fn parse_center_input_accepts_cli_shape_and_rejects_junk() {
        assert_eq!(super::parse_center_input("3.5,-2.25"), Some((3.5, -2.25)));
        // GUI-only refinement: a text box collects spaces argv never sees.
        assert_eq!(super::parse_center_input(" -0.5 , 4 "), Some((-0.5, 4.0)));
        assert_eq!(super::parse_center_input("0,0"), Some((0.0, 0.0)));
        assert_eq!(super::parse_center_input("3.5"), None, "no comma");
        assert_eq!(super::parse_center_input("1,2,3"), None, "second component not a number");
        assert_eq!(super::parse_center_input("a,b"), None);
        assert_eq!(super::parse_center_input(""), None);
        assert_eq!(super::parse_center_input("inf,0"), None, "inf parses but is not finite (the CLI finite() check)");
        assert_eq!(super::parse_center_input("0,nan"), None);
    }

    /// Guard branch A (no widget owns the keyboard): arrows and the
    /// lowercase vim keys walk the FILTERED grid, and the walk moves
    /// the selection itself — so `tab_selected` memory follows by
    /// construction (the cursor/`tab_selected` drift constraint is
    /// satisfied structurally, not by a sync call). `h` walks left
    /// only WITHOUT Shift (egui keys carry no case; Shift+H stays the
    /// About toggle handled in `update()`).
    #[test]
    fn browse_walk_keys_move_selection_and_tab_memory() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        let mut gui = fresh_gui();
        let ids = gui.browse_filtered_ids();
        assert!(ids.len() > 3, "tab 0 needs a walkable grid");
        park_cursor(&mut gui, &ectx, screen, 0);
        let cols = gui.card_grid_cols;
        assert!(cols >= 1, "a real grid pass must record the column count");

        // Right / left along the row.
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[1], "ArrowRight steps one card");
        assert_eq!(gui.tab_selected[0].as_deref(), Some(ids[1]), "tab memory moves with the cursor");
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::L, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[2], "l steps right (TUI vim key)");

        // Lowercase h steps left; Shift+H must NOT (it belongs to the
        // About panel — the deliberate case split over the TUI).
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::H, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[1], "plain h steps left");
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::H, egui::Modifiers::SHIFT)]);
        assert_eq!(gui.app.selected_id(), ids[1], "Shift+H must not walk (About panel territory)");
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[0], "ArrowLeft steps back");

        // Row stepping uses the real recorded column count; k returns.
        let row = cols % ids.len();
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowDown, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[row], "ArrowDown steps one row (cols recorded by the grid pass)");
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::K, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[0], "k steps back up one row");

        // Wrapping both ways (walk_index's rem_euclid, the TUI ceiling
        // semantics): left from 0 lands on the last card, right from
        // there returns.
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[ids.len() - 1], "walking left at 0 wraps to the last card");
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids[0], "walking right at the end wraps to the first");
    }

    /// G4: `Enter` opens the cursor's card through the EXACT click
    /// path (`select_card`) — selection + tab memory + Render mode +
    /// re-expanded params, the TUI's `open_render` mirror. `Space`
    /// opens identically.
    #[test]
    fn browse_enter_and_space_open_the_cursor_card_like_a_click() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        let mut gui = fresh_gui();
        let ids = gui.browse_filtered_ids();
        park_cursor(&mut gui, &ectx, screen, 1);

        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render, "Enter opens the cursor card");
        assert_eq!(gui.app.selected_id(), ids[1], "Enter opens the cursor, not the neighbor");
        assert_eq!(gui.tab_selected[gui.active_tab].as_deref(), Some(ids[1]));
        assert!(gui.params_open, "opening re-expands the params panel, like a click");

        // Back to Browse (Escape, no focus), move, open with Space.
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Escape, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Browse);
        park_cursor(&mut gui, &ectx, screen, 3);
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Space, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render, "Space opens like Enter");
        assert_eq!(gui.app.selected_id(), ids[3]);
    }

    /// G5: `1`–`9`/`0` jump tabs (the TUI's Browse digits: `'1'..='9'`
    /// → index − 1, `'0'` → 9; no tab past the tenth keeps a digit and
    /// no digit reaches past `tabs.len()`). The jumped tab restores its
    /// remembered card — `select_tab`, the click path — and the cursor
    /// (derived from the selection) is inside the new tab.
    #[test]
    fn browse_digit_keys_jump_tabs_within_bounds() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        let mut gui = fresh_gui();
        assert_eq!(
            super::BROWSE_TAB_KEYS.len(),
            10,
            "digits 1-9/0: ten keys, twelve tabs"
        );
        kbd_pass(&mut gui, &ectx, screen, Vec::new());

        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num3, egui::Modifiers::NONE)]);
        assert_eq!(gui.active_tab, 2, "Num3 selects the third tab");
        assert!(
            gui.tabs[2].card_index_of(gui.app.selected_id()).is_some(),
            "the jumped tab's selection must live in it"
        );
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num0, egui::Modifiers::NONE)]);
        assert_eq!(gui.active_tab, 9, "Num0 selects the tenth tab (the TUI's rule)");
        // Remembered-card restore rides along: visit 4 with a cursor,
        // leave, come back.
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num5, egui::Modifiers::NONE)]);
        let ids4 = gui.browse_filtered_ids();
        gui.select_id_synced(ids4[1]);
        gui.tab_selected[4] = Some(ids4[1].to_string());
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num2, egui::Modifiers::NONE)]);
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num5, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.selected_id(), ids4[1], "the tab's remembered card comes back");
    }

    /// G5 + guard branch B: `/` focuses the search field (through
    /// `request_focus` on its explicit id), and while the field owns
    /// the keyboard the whole walk/open/digit set is SWALLOWED — the
    /// exact `+`/`−` guard — while typed characters still land in the
    /// field (the failure mode this guards: typing `j`, digits, or
    /// `/` into a search would silently move the cursor or switch tabs).
    #[test]
    fn browse_slash_focuses_search_and_focused_field_swallows_the_keys() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0));
        let mut gui = fresh_gui();
        let ids = gui.browse_filtered_ids();
        park_cursor(&mut gui, &ectx, screen, 0);
        assert_eq!(ectx.memory(|m| m.focused()), None);

        // Guard branch A: `/` presses focus the search field.
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Slash, egui::Modifiers::NONE)]);
        assert_eq!(
            ectx.memory(|m| m.focused()),
            Some(super::browse_search_id()),
            "/ must focus the search field via its explicit id"
        );
        ectx.memory_mut(|m| m.surrender_focus(super::browse_search_id()));
        kbd_pass(&mut gui, &ectx, screen, Vec::new());

        // The real backend pairs the Slash press with `Text("/")` in
        // the same frame, and a TextEdit processes text on the frame
        // it gains focus — `/` must not open the field already
        // filtered on "/". browse_keys drops the paired character.
        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                key_ev(egui::Key::Slash, egui::Modifiers::NONE),
                egui::Event::Text("/".to_string()),
            ],
        );
        assert_eq!(
            ectx.memory(|m| m.focused()),
            Some(super::browse_search_id()),
            "the paired-text Slash must also focus the field"
        );
        assert_eq!(gui.search, "", "the paired '/' character must not reach the field");

        // Guard branch B: the full walk/open/digit barrage arrives
        // while the field is focused — nothing may move. The
        // `Text("z")` rides FIRST: egui's own TextEdit stops its
        // event loop at Enter (singleline surrenders focus there),
        // so a text char queued after Enter would never land — the
        // real keyboard pairs text with its key the same frame.
        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                key_ev(egui::Key::ArrowDown, egui::Modifiers::NONE),
                key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE),
                key_ev(egui::Key::Num3, egui::Modifiers::NONE),
                egui::Event::Text("z".to_string()),
                key_ev(egui::Key::Enter, egui::Modifiers::NONE),
            ],
        );
        assert_eq!(gui.app.selected_id(), ids[0], "arrows must not move the cursor while the field is focused");
        assert_eq!(gui.active_tab, 0, "digits must not jump tabs while the field is focused");
        assert_eq!(gui.mode, super::GuiMode::Browse, "Enter must not open while the field is focused");
        assert_eq!(gui.search, "z", "the typed character must land in the field");
        // Search now reads "z" — a filtered grid. The cursor derives
        // through the FILTERED list: on an all-filtered-out tab it is
        // None (no panic, no drift into filtered-out cards); on a tab
        // with matches it is a valid index into what is visible.
        let filtered = gui.browse_filtered_ids();
        let cur = gui.browse_cursor_index();
        if filtered.is_empty() {
            assert_eq!(cur, None, "an all-filtered-out tab has no cursor");
        } else {
            let cur = cur.expect("a non-empty filtered list has a cursor");
            assert!(cur < filtered.len(), "the cursor must index the filtered list");
        }
    }

    /// G2a + guard: the center field is a TextEdit whose focus-lock
    /// filter claims Left/Right (egui's `set_focus_lock_filter`), but
    /// egui does NOT consume the events — so the render view's arrow
    /// walk must sit behind the keyboard guard or it would change
    /// tilings mid-edit. Escape is never swallowed: egui surrenders
    /// the focus in `begin_pass` (memory/mod.rs), before the frame
    /// runs, so the Escape press that ends the edit also exits
    /// Render here. After the field lets go, the arrows walk again
    /// (positive control).
    #[test]
    fn render_walk_keys_swallowed_while_center_field_focused() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        gui.mode = super::GuiMode::Render;
        let before = gui.app.selected_id().to_string();
        kbd_pass(&mut gui, &ectx, screen, Vec::new());

        // Focus the field and let one pass draw it focused — that is
        // what installs the arrow filter (a real click does the same).
        ectx.memory_mut(|m| m.request_focus(super::center_input_id()));
        kbd_pass(&mut gui, &ectx, screen, Vec::new());
        assert!(ectx.wants_keyboard_input(), "the center field owns the keyboard");

        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE),
                key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE),
            ],
        );
        assert_eq!(gui.app.selected_id(), before, "Left/Right must not walk tilings mid-edit");
        assert_eq!(gui.mode, super::GuiMode::Render, "the field keeps focus on arrows");

        // Escape: egui surrenders the focus in begin_pass; with the
        // keyboard free again the same press exits Render (Escape is
        // never swallowed).
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Escape, egui::Modifiers::NONE)]);
        assert_eq!(ectx.memory(|m| m.focused()), None, "Escape surrenders the field's focus");
        assert_eq!(gui.mode, super::GuiMode::Browse, "the Escape that leaves the edit also exits Render");

        // Positive control: back in Render with no focus, Left walks.
        gui.mode = super::GuiMode::Render;
        kbd_pass(&mut gui, &ectx, screen, Vec::new());
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE)]);
        assert_ne!(gui.app.selected_id(), before, "Left walks once the field is gone");
    }

    /// G2a apply, `set` button path: a real headless click on the
    /// recorded button rect writes `viewport.center` EXACTLY (binary-
    /// exact inputs), regenerates the canvas cache (the center is in
    /// the RenderKey), and touches nothing else — zoom, selection and
    /// tab memory all survive (the M220 invariant: this is a pan-
    /// shaped write, never a `select_id`/`reset_view`/hook re-seed).
    /// A malformed field is a silent no-op.
    #[test]
    fn center_set_button_click_writes_center_and_regens() {
        let ectx = egui::Context::default();
        // A toolbar-wide window: the render bar's right-to-left cluster
        // overruns leftward into the name-label slack on narrow windows
        // (its existing quirk), so the click test runs at a width where
        // every control has clear space, like the default 1024×640 app.
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 800.0));
        let mut gui = fresh_gui();
        gui.mode = super::GuiMode::Render;
        gui.center_input = "3.5,-2.25".to_string();
        kbd_pass(&mut gui, &ectx, screen, Vec::new());
        let base = gui.render_cache_misses;
        assert!(base >= 1, "the first render pass generates");
        let rect = gui.center_set_rect.expect("the render bar must record the set button rect");

        let c = rect.center();
        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                egui::Event::PointerMoved(c),
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(3.5, -2.25), "the set click writes the center exactly");
        assert_eq!(gui.render_cache_misses, base + 1, "the center enters the RenderKey: the canvas regenerates exactly once (the one-to-one cache trigger, not first-frame layout settling)");

        // The write is pan-shaped: zoom, selection and memory survive
        // (M220: only App::new and ⟲ reset re-seed; select_id never
        // touches the camera).
        let zoom = gui.app.viewport.zoom;
        let selected = gui.app.selected_id().to_string();
        assert!(zoom > 0.0);
        gui.center_input = "0,0".to_string();
        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                egui::Event::PointerMoved(c),
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(0.0, 0.0));
        assert_eq!(gui.app.viewport.zoom, zoom, "setting the center never rescales");
        assert_eq!(gui.app.selected_id(), selected, "setting the center never re-selects (no M220 re-seed)");

        // Malformed input: the user's framing survives a typo.
        gui.center_input = "3.5".to_string();
        let misses_before = gui.render_cache_misses;
        kbd_pass(
            &mut gui,
            &ectx,
            screen,
            vec![
                egui::Event::PointerMoved(c),
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: c,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(0.0, 0.0), "a malformed field must not move the center");
        assert_eq!(gui.render_cache_misses, misses_before, "a no-op must not regenerate");
    }

    /// G2a apply, Enter path: Enter in the focused center field
    /// commits identically (TextEdit surrenders focus and egui does
    /// NOT consume the Enter event — lost_focus + key_pressed is the
    /// documented pairing), and focus release hands the keys back to
    /// the walk on the next press.
    #[test]
    fn center_field_enter_commits_and_hands_keys_back() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut gui = fresh_gui();
        gui.mode = super::GuiMode::Render;
        gui.center_input = "-12.75,0.5".to_string();
        kbd_pass(&mut gui, &ectx, screen, Vec::new());
        let base = gui.render_cache_misses;
        assert!(base >= 1, "the first render pass generates");

        ectx.memory_mut(|m| m.request_focus(super::center_input_id()));
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(-12.75, 0.5), "Enter in the field applies exactly like the set button");
        assert_eq!(gui.render_cache_misses, base + 1, "and regenerates exactly once (center is in the RenderKey)");
        assert_eq!(ectx.memory(|m| m.focused()), None, "Enter surrenders the field's focus");

        // Keys handed back: Left walks now.
        let before = gui.app.selected_id().to_string();
        kbd_pass(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowLeft, egui::Modifiers::NONE)]);
        assert_ne!(gui.app.selected_id(), before, "after Enter commits, the walk keys work again");
    }

    // ---- EXPERIMENTAL pane (the curated-surface port) ----

    /// One real headless frame of whichever mode `gui` is in (the exact
    /// `kbd_pass` dispatch — so `draw_browse` routes into the pane when
    /// `exp_tab`), returning the pass's `FullOutput` so text assertions
    /// can read the painted galleys.
    fn pane_out(
        gui: &mut super::GuiApp,
        ectx: &egui::Context,
        screen: egui::Rect,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        ectx.run(input, |ectx| match gui.mode {
            super::GuiMode::Browse => gui.draw_browse(ectx),
            super::GuiMode::Render => gui.draw_render(ectx),
        })
    }

    /// The painted galleys of a pass, joined for `contains` assertions.
    fn text_of(out: &egui::FullOutput) -> String {
        painted_text(&out.shapes).join("\n")
    }

    /// The rect of the first painted galley containing `needle`
    /// (panics when absent — the caller asserts existence by
    /// `text_of().contains` first when it wants a nicer message).
    fn painted_rect_containing(out: &egui::FullOutput, needle: &str) -> egui::Rect {
        painted_text_rects(&out.shapes)
            .into_iter()
            .zip(painted_text(&out.shapes))
            .find(|(_, t)| t.contains(needle))
            .map(|(r, _)| r)
            .unwrap_or_else(|| panic!("no painted galley contains {needle:?}"))
    }

    /// The headless click recipe (hover + press + release at `pos`, the
    /// `preview_row_pass` precedent: the three events land in one pass
    /// and `clicked()` fires).
    fn click_at(pos: egui::Pos2) -> Vec<egui::Event> {
        vec![
            egui::Event::PointerMoved(pos),
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    }

    /// The band carries BOTH names side by side (ODM-4): the trailing
    /// yellow `EXPERIMENTAL PANE (N)` pill with N = the entry table's
    /// size, and the registry's own `Experimental` card tab — and the
    /// pill's count is never search-scoped. The pill's hover tooltip
    /// names the surface ("curated postings — not a registry
    /// category"). Clicking the pill opens the pane and the next pass
    /// paints the entry list.
    #[test]
    fn experimental_band_pill_coexists_with_registry_tab_and_click_opens_pane() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        assert!(!gui.exp_tab);
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let texts = painted_text(&out.shapes);
        let entries = tess_core::experimental::entries();
        let pane_needle = format!("EXPERIMENTAL PANE ({})", entries.len());
        let reg_tab = tess_core::TilingCategory::Experimental;
        let reg = gui
            .tabs
            .iter()
            .find(|t| t.category == reg_tab)
            .expect("registry keeps an Experimental tab");
        let reg_needle = format!("{} ({})", reg_tab, reg.card_count());
        assert!(
            texts.iter().any(|t| t == &pane_needle),
            "trailing EXPERIMENTAL PANE pill missing from the band: {texts:?}"
        );
        assert!(
            texts.iter().any(|t| t == &reg_needle),
            "the registry's Experimental card tab must keep its own pill: {texts:?}"
        );
        // Search never scopes the pane (trap 5): with a registry filter
        // that matches nothing, the pill still reports the full table.
        gui.search = "zzz-no-such-card".to_string();
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        assert!(
            painted_text(&out.shapes)
                .iter()
                .any(|t| t == &pane_needle),
            "the pane label is the table count, never a search-match count"
        );
        gui.search.clear();
        // The pill's tooltip (pane render fix): hover over the pill and
        // the cue text paints — the surface distinction is stated, not
        // implied by color alone.
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let pill_r = painted_rect_containing(&out, &pane_needle);
        let hover = vec![egui::Event::PointerMoved(pill_r.center())];
        let _ = pane_out(&mut gui, &ectx, screen, hover.clone());
        let out = pane_out(&mut gui, &ectx, screen, hover);
        assert!(
            text_of(&out).contains("curated postings — not a registry category"),
            "the pane pill must tooltip its surface distinction"
        );
        // Click the pill → the pane opens; the next pass paints the
        // entry list, not the registry grid.
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let r = painted_rect_containing(&out, &pane_needle);
        pane_out(&mut gui, &ectx, screen, click_at(r.center()));
        assert!(gui.exp_tab, "the pill click opens the pane");
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        assert!(
            text_of(&out).contains(entries[0].id),
            "the opened pane must list the curated entries"
        );
    }

    /// A registry pill click leaves the pane and restores that tab's
    /// selection memory: even when the index is UNCHANGED (the
    /// `select_tab` early-return would strand the pane's base-tiling
    /// selection in another tab's domain), the grid lands back on the
    /// tab's remembered card.
    #[test]
    fn registry_pill_click_leaves_pane_and_restores_tab_memory() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        let uni = gui
            .tabs
            .iter()
            .position(|t| t.category == tess_core::TilingCategory::Uniform)
            .unwrap();
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let uni_label = format!(
            "{} ({})",
            tess_core::TilingCategory::Uniform,
            gui.tabs[uni].card_count()
        );
        let r = painted_rect_containing(&out, &uni_label);
        let p = r.center();
        gui.exp_tab = true;
        pane_out(&mut gui, &ectx, screen, Vec::new());
        // Same-index click while in the pane: leave + force-restore.
        pane_out(&mut gui, &ectx, screen, click_at(p));
        assert!(!gui.exp_tab, "a registry pill click leaves the pane");
        assert_eq!(gui.active_tab, uni);
        assert!(gui
            .tabs
            .iter()
            .any(|t| t.cards.iter().any(|c| c.id == gui.app.selected_id())),
            "the selection must be a registered card again");
        assert_eq!(
            gui.tab_selected[uni].as_deref(),
            Some(gui.app.selected_id()),
            "the tab's memory and the selection are in lockstep"
        );
    }

    /// The pane lists every curated entry (`[EXP]`-marked, cursor
    /// arrow on the selected row) and the detail card carries the
    /// honest full surface: title, id, status, base tiling, the
    /// monospace export command, provenance, the ORIGIN line, the note
    /// and the per-entry caption split (the pane render fix: what the
    /// canvas carries, what stays export-only). The lazy preview
    /// rasterizes at the pane's OWN cache-key size. Digits are ignored
    /// in the pane.
    #[test]
    fn experimental_pane_lists_and_details_entries() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.exp_tab = true;
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let text = text_of(&out);
        let entries = tess_core::experimental::entries();
        for e in entries {
            assert!(
                text.contains(e.id) && text.contains(e.title),
                "entry {} must be listed with its title",
                e.id
            );
        }
        assert!(text.contains("[EXP]"), "entries must be [EXP]-marked");
        assert!(text.contains('▶'), "the cursor row must be marked");
        let e = entries[0];
        for needle in [
            &format!("id: {}", e.id)[..],
            &format!("status: {}", e.status)[..],
            &format!("base tiling: {}", e.tiling)[..],
            "provenance:",
            "origin:",
            "Kaplan",
            "tess-tui export",
            "--motif 22e",
            // The per-entry caption split (the pane render fix): the
            // motif-22e entry's canvas carries the motif layer, the
            // delta-driven contact angle and the vertex-orbits
            // overlay; nothing stays export-only on the GUI.
            "canvas: + motif 22e, strapwork 60°, vertex-orbits",
        ] {
            assert!(
                text.contains(needle),
                "the detail card must carry {needle:?}: {text}"
            );
        }
        // The lazy preview entered the shared cache under the PANE's
        // own size — never a re-used card-grid texture.
        assert!(
            gui.card_textures.keys().any(|k| k.starts_with(&format!("{}|", e.tiling))
                && k.ends_with(&format!(
                    "|{}x{}",
                    super::EXP_PREVIEW_W,
                    super::EXP_PREVIEW_H
                ))),
            "the pane must rasterize its preview at its own key size: {:?}",
            gui.card_textures.keys().collect::<Vec<_>>()
        );
        // Digits stay registry-only: the pane ignores tab jumps.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Num1, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_cursor, 0, "digits must not move the pane cursor");
        // Down moves the cursor; the detail card follows.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowDown, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_cursor, 1);
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        assert!(
            text_of(&out).contains(&format!("id: {}", entries[1].id)),
            "the detail card must follow the cursor"
        );
    }

    /// The pane's key model: arrows/`hjkl` wrap the cursor (through
    /// both ends), `Enter` opens the entry into the full Render surface
    /// with the yellow `[EXPERIMENTAL <id>]` marker, Left/Right walk
    /// the ENTRY list, and Escape returns to Browse with the entry
    /// identity dropped but `exp_tab` HELD — while a registry-opened
    /// render was never in the pane.
    #[test]
    fn experimental_pane_enter_renders_walks_entries_esc_returns_to_pane() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.exp_tab = true;
        pane_out(&mut gui, &ectx, screen, Vec::new());
        let n = tess_core::experimental::entries().len();
        // Wrap forward through the last entry.
        gui.exp_cursor = n - 1;
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::J, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_cursor, 0, "the entry cursor wraps forward");
        // Wrap backward through the first entry.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::K, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_cursor, n - 1, "the entry cursor wraps backward");
        // Open entry 0: Render mode, the selection is the base tiling,
        // the render is pane-owned.
        gui.exp_cursor = 0;
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render);
        assert_eq!(gui.exp_render, Some(0));
        assert_eq!(gui.app.selected_id(), tess_core::experimental::entries()[0].tiling);
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        assert!(
            text_of(&out).contains(&format!(
                "[EXPERIMENTAL {}]",
                tess_core::experimental::entries()[0].id
            )),
            "the render bar must mark the pane-opened entry"
        );
        // Right walks the ENTRY list, not a registry tab.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_render, Some(1));
        assert_eq!(gui.exp_cursor, 1, "the pane cursor follows the walk");
        // Escape: Browse, entry identity dropped, the pane is held.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Escape, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Browse);
        assert_eq!(gui.exp_render, None);
        assert!(gui.exp_tab, "a pane-opened render escapes back to the pane");
        // The registry path: a registry-opened render must NOT land in
        // the pane.
        gui.exp_tab = false;
        gui.select_card("penrose");
        assert_eq!(gui.exp_render, None, "a registry render is never pane-owned");
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Escape, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Browse);
        assert!(!gui.exp_tab, "the registry render's Escape returns to the grid");
    }

    /// `/` is the pane→browse bridge: it leaves the pane AND focuses
    /// the search field, and the paired `/` Text never pre-types the
    /// filter (the exact `browse_keys` behavior).
    #[test]
    fn pane_slash_leaves_pane_and_focuses_search() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.exp_tab = true;
        pane_out(
            &mut gui,
            &ectx,
            screen,
            vec![
                key_ev(egui::Key::Slash, egui::Modifiers::NONE),
                egui::Event::Text("/".to_string()),
            ],
        );
        assert!(!gui.exp_tab, "`/` leaves the pane");
        assert_eq!(
            ectx.memory(|m| m.focused()),
            Some(super::browse_search_id()),
            "`/` focuses the search field"
        );
    }

    /// ODM-1: Tab/BackTab walk the band domain — every registry pill
    /// then the trailing pane, wrapping both ways (the TUI's
    /// `switch_tab` parity) — from the registry grid and out of the
    /// pane.
    #[test]
    fn tab_keys_wrap_through_the_experimental_pane() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        pane_out(&mut gui, &ectx, screen, Vec::new());
        // Pin the start: walk from the first registry pill.
        gui.active_tab = 0;
        // Forward: every registry tab then the pane, and the pane wraps
        // back to tab 0.
        for i in 0..gui.tabs.len() {
            assert_eq!(gui.active_tab, i, "walking the pills in order (pos {i})");
            assert!(!gui.exp_tab);
            pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Tab, egui::Modifiers::NONE)]);
        }
        assert!(gui.exp_tab, "Tab past the last registry tab opens the pane");
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Tab, egui::Modifiers::NONE)]);
        assert!(!gui.exp_tab, "Tab past the pane returns to the registry");
        assert_eq!(gui.active_tab, 0);
        // Backward: BackTab from tab 0 wraps into the pane; BackTab out
        // lands on the last registry tab.
        pane_out(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::Tab, egui::Modifiers::SHIFT)],
        );
        assert!(gui.exp_tab, "BackTab from the first tab wraps into the pane");
        pane_out(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::Tab, egui::Modifiers::SHIFT)],
        );
        assert!(!gui.exp_tab);
        assert_eq!(gui.active_tab, gui.tabs.len() - 1);
    }

    /// ODM-1 LIVE regression (F8 Phase A, 2026-12-01): the real
    /// `eframe::App::update` paints the title bar BEFORE `draw_browse`,
    /// and a focusable widget painted before the keyboard guard wedges
    /// the band walk — on a Tab frame egui auto-focuses the first
    /// focusable widget it draws (or native-cycles a held focus),
    /// `wants_keyboard_input()` goes true, and `browse_keys` /
    /// `pane_keys` (both behind the guard) never run, so Tab silently
    /// does nothing. Every other Tab test passes headlessly because
    /// `pane_out` draws no title bar; the live app's title-bar button
    /// wedged every Tab press (recon 2026-12-01: 13 presses, zero
    /// walk frames). This one paints the live ordering — a title bar
    /// with a focusable button first, then the mode surface — and
    /// asserts the walk still runs: from a clean state, on the second
    /// press (the first frame may leave focus behind), and out of the
    /// pane (whose `pane_keys` sits behind the same guard).
    #[test]
    fn tab_band_walk_survives_a_focusable_titlebar_widget() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();

        // The live `update()` ordering: title bar first (with a
        // focusable button — the wedge), then the mode surface.
        fn pass_with_titlebar(
            gui: &mut super::GuiApp,
            ectx: &egui::Context,
            screen: egui::Rect,
            events: Vec<egui::Event>,
        ) {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let _ = ectx.run(input, |ectx| {
                egui::TopBottomPanel::top("titlebar").show(ectx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("tessellix");
                        let _ = ui.button("About"); // focusable by default — the wedge
                    });
                });
                match gui.mode {
                    super::GuiMode::Browse => gui.draw_browse(ectx),
                    super::GuiMode::Render => gui.draw_render(ectx),
                }
            });
        }

        gui.active_tab = 0;
        // Clean state: the first Tab must walk despite the focusable
        // title-bar button (pre-fix: the button auto-focuses before the
        // guard is evaluated and the walk is skipped for good).
        pass_with_titlebar(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        assert_eq!(gui.active_tab, 1, "Tab walks the band from a clean state");
        assert!(!gui.exp_tab);
        // Second press: the first frame may have left focus behind; the
        // next Tab frame has to release it and walk again.
        pass_with_titlebar(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        assert_eq!(gui.active_tab, 2, "Tab walks on the next press too");

        // Out of the pane: `pane_keys` sits behind the same guard, so
        // the same wedge killed Tab there.
        gui.exp_tab = true;
        pass_with_titlebar(
            &mut gui,
            &ectx,
            screen,
            vec![key_ev(egui::Key::Tab, egui::Modifiers::NONE)],
        );
        assert!(!gui.exp_tab, "Tab out of the pane reaches the registry");
        assert_eq!(gui.active_tab, 0, "wrapping past the pane lands on tab 0");
    }

    /// Coexistence in the walk path: rendering and walking curated
    /// entries touches NO registry tab-selection memory — the pane
    /// lives outside `tab_selected`'s indexing domain (the same rule
    /// the TUI pins).
    #[test]
    fn pane_render_walk_never_touches_registry_tab_memory() {
        let ectx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        pane_out(&mut gui, &ectx, screen, Vec::new());
        let before = gui.tab_selected.clone();
        let at = gui.active_tab;
        gui.exp_tab = true;
        pane_out(&mut gui, &ectx, screen, Vec::new());
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::Enter, egui::Modifiers::NONE)]);
        assert_eq!(gui.mode, super::GuiMode::Render);
        // A full lap (one step per entry) wraps back to the first
        // entry — walk semantics at any table size.
        let n = tess_core::experimental::entries().len();
        for _ in 0..n {
            pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        }
        assert_eq!(gui.exp_render, Some(0), "the walk stepped through the entry list");
        assert_eq!(gui.exp_cursor, 0, "the pane cursor follows the walk");
        assert_eq!(gui.active_tab, at, "the registry tab is untouched");
        assert_eq!(gui.tab_selected, before, "per-tab memory is untouched");
    }

    /// §8.3.8 registry resolution (the GUI-side copy of the tess-tui
    /// test): every curated entry's base `tiling` resolves in the GUI's
    /// own registry — the pane previews and renders through
    /// `registry().get(id)`, so an unresolvable id would panic the
    /// detail card, not just mislabel it.
    #[test]
    fn every_pane_entry_tiling_resolves_in_the_registry() {
        let gui = fresh_gui();
        let entries = tess_core::experimental::entries();
        assert!(!entries.is_empty(), "the pane boots with postings");
        for e in entries {
            assert!(
                gui.app.registry().get(e.tiling).is_some(),
                "pane entry {} must point at a registered tiling (got {})",
                e.id,
                e.tiling
            );
        }
    }

    /// The production registry swap (`new_lazy` → `poll_async_work`):
    /// the one-card seed `App` is replaced by the worker's full registry
    /// WITHOUT resetting the placeholder-frame user state (`App::new`
    /// would reset viewport zoom/center, color mode, search and the
    /// param cursor to defaults). Two cheap Archimedean cards stand in
    /// for the loaded registry so the test never pays the eager build.
    #[test]
    fn lazy_registry_swap_carries_the_placeholder_frame_state() {
        let mut gui = super::GuiApp::new_unloaded(super::GuiApp::seed_registry());
        let loaded = tess_core::Registry::new()
            .register(tess_tilings::families::uniform::square::spec())
            .register(tess_tilings::families::uniform::hexagon::spec());
        gui.app.viewport.zoom = 91.5;
        gui.app.viewport.center = tess_core::Vec2::new(1.5, -2.5);
        gui.app.color_mode = tess_core::ColorMode::Pattern;
        gui.app.search = "carry".to_string();
        gui.app.param_cursor = 1;
        let tabs = tess_core::browse_tabs_with(&loaded, tess_tilings::classification);
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send((loaded, tabs)).expect("swap send");
        gui.tabs_rx = Some(rx);
        let ctx = egui::Context::default();
        gui.poll_async_work(&ctx);
        assert_eq!(gui.app.registry().len(), 2, "the loaded registry replaced the seed");
        assert_eq!(gui.app.selected_id(), "square", "seed and full first card agree");
        assert_eq!(gui.app.search, "carry");
        assert_eq!(gui.app.color_mode, tess_core::ColorMode::Pattern);
        assert_eq!(gui.app.param_cursor, 1);
        assert_eq!(gui.app.viewport.zoom, 91.5);
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(1.5, -2.5));
        assert_eq!(gui.tabs.len(), 12, "the 12-category tab table is assembled");
        let uniform = gui
            .tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Uniform)
            .expect("the Uniform tab assembles");
        assert_eq!(
            uniform.cards.len(),
            2,
            "both loaded Archimedean cards land in the Uniform tab"
        );
    }

}
