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
//! * **Render** — the canvas (drag-pan, wheel-zoom) fills the area to
//!   the right of the left control pane (when visible) to the window
//!   edges. The single-row top navigation strip carries, left to right:
//!   `← back`, `◀`/`▶` prev/next in the tab order, the zoom cluster
//!   `− [nnn%] +` (percentage label doubles as zoom-reset), the
//!   `Left Pane` toggle, and the bold set identifier (centered in the
//!   remaining span). The left pane carries the use-configurable
//!   controls: the tiling parameters (scale/rotation and θ/angle sliders
//!   when declared, plus the substitution-depth stepper),
//!   capability-gated display toggles (strapwork bands etc.), the
//!   color-mode drop-down, and the G2a `center X,Y` field + `⌖ set`
//!   (the GUI twin of the export's `--center`: a user-SPECIFIED
//!   viewport center written straight to `viewport.center`, never a
//!   `reset_view`/hook re-seed); the **Reset** section below View with
//!   the `Reset All` button (resets pan/zoom, every declared parameter,
//!   the color mode, display toggles and the center field to defaults);
//!   the **Set Details** section (symmetry/basis readout + card metadata,
//!   bold subtitle labels with values inline when space allows) sits
//!   above the `About` button pinned at the pane's bottom edge. The
//!   `Left Pane` toggle shows/hides the whole pane — when hidden, the
//!   canvas fills the window below the top strip. No bottom strip: the
//!   canvas reaches the window bottom. The `+`/`−` keys zoom around the canvas center
//!   (wheel anchors at the cursor). Escape or `← back` returns to Browse
//!   exactly as left (same tab + selection); the Escape/arrow walk keys
//!   share the same text-field guard as Browse (mid-edit arrows move the
//!   field's cursor, not the tiling).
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

use tess_core::view::ColorMode;

use preview::PreviewJob;

mod assembly;
mod cards;
mod layout;
mod preview;
mod search;
mod text;
#[cfg(test)]
mod tests;

// Test-only facade: re-import the child modules' helpers under their
// historical flat names, so the unchanged test bodies keep using
// `super::<name>` exactly as they did before the split. Migration
// scaffolding (REVIEW R11, minor): remove once the test bodies are
// re-pointed at their owning modules — do not let it become permanent.
#[cfg(test)]
use cards::*;
#[cfg(test)]
use layout::*;
#[cfg(test)]
use preview::*;
#[cfg(test)]
use search::*;
#[cfg(test)]
use text::*;
#[cfg(test)]
use tess_core::paint;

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
    /// Render mode: whether the left control pane is visible. Open by
    /// default on every entry to Render; the top-bar `Left Pane` toggle
    /// hides/shows the whole pane (controls, Set Details, About button).
    /// When hidden, the canvas fills the window below the top strip.
    left_pane_open: bool,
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
    /// Diagnostics: the number of canvas regenerations installed (one per
    /// synchronous regeneration / landed off-thread result). Counted so
    /// tests can pin the cache behavior — production only ever increments
    /// it.
    render_cache_misses: usize,
    /// The production canvas-generation worker (async render, same shape
    /// as the preview pool): the job sender, the finished-`RenderCache`
    /// receiver, and the latest [`RenderKey`] already submitted. All three
    /// are `None` in tests (the worker start is `cfg!(test)`-gated at the
    /// `draw_canvas` call site), so the headless cache tests keep their
    /// synchronous regeneration contract. Dropping `render_tx` disconnects
    /// the worker's receiver and exits its thread.
    render_tx: Option<std::sync::mpsc::Sender<RenderJob>>,
    render_rx: Option<std::sync::mpsc::Receiver<RenderCache>>,
    /// The key of the most recent render job submitted to the worker
    /// (whether still queued inside the channel or running). A frame whose
    /// miss key equals this does not enqueue a duplicate; a result whose
    /// key equals it clears the record. The worker coalesces its queue
    /// (drains to the newest queued job before generating), so rapid slider
    /// drags never build a backlog — the newest parameter value wins.
    render_requested: Option<RenderKey>,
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
    /// per-tiling source docs. Toggled by the Shift+H key and the About
    /// button (Browse title bar / Render left pane bottom); closed by
    /// Shift+H again or the panel's
    /// × button (lowercase `h` belongs to the Browse cursor — the
    /// G4 walk, see [`GuiApp::browse_keys`]). Purely an overlay — it
    /// enters no RenderKey/cache key.
    about_open: bool,
    /// The Browse preview color mode override (the preview band's mode
    /// selector): `None` = each card previews in its tiling's own
    /// default preview mode (the historical behavior); `Some(m)` =
    /// every preview renders in `m`. One shared state with the Render
    /// color-mode drop-down — both selectors write through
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
    /// Render-canvas toggle: prototile-inset overlay for the 17 shaped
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
    /// Render-canvas toggle: the islamic-scoped strapwork mode's band
    /// render (bands v5's `--strapwork-bands` in the canvas vocabulary) —
    /// thick ribbons along the BASE POLYGON EDGES of the displayed tiling
    /// (the user's round-4 ruling: the straps follow the base polygons,
    /// not a derived contact wall map — the v6 weave census decides the
    /// regime: crossings are censused and woven in BOTH regimes (the plan
    /// splits walls at interior proper crossings first), full interlace
    /// where the map weaves, flat bands where no break
    /// exists; the honest
    /// source-tagged verdict annotated on-canvas via
    /// [`tess_core::strapwork::edge_bands_annotation`]), coloured by
    /// strand class under the pane-set palette ([`Self::strapwork_palette`];
    /// classic — the common single-weave map is one class, the uniform
    /// ochre W85 strap). The base tiling stays visible between the bands.
    /// The strand source is the cached render's own tiles
    /// ([`tess_core::strapwork::edge_walls`]) — NO contact angle drives
    /// it (the v4 ruling drops the δ coupling; [`Self::strapwork_delta_deg`]
    /// remains pane-carried state for the wall-map arms only). Scoped to
    /// islamic-family cards via `tess_tilings::families::classify_into`;
    /// on any other card the toggle refuses honestly through the canvas
    /// `result.message` channel instead of painting. Off adds no shape at
    /// all (byte-identical canvas).
    strapwork_bands: bool,
    /// The strapwork wall-map contact angle the pane carried (the
    /// entry's `--strapwork` value, defaulting to the canonical
    /// [`STRAPWORK_BANDS_GUI_DELTA_DEG`] on the toggle-only path). Pane-set
    /// only — the canvas has no δ input of its own. STRAPWORK-BANDS v4:
    /// this field NO LONGER DRIVES the bands plan — the bands ride the
    /// base polygon edges, δ-free; the field remains as the pane-carried
    /// angle record for the wall-map arms (and the render key's back-compat
    /// geometry slot).
    strapwork_delta_deg: f64,
    /// The bands strand-class paint taxonomy: `classic` is the shipped
    /// rule (class 0 ochre, class 1 lapis, higher classes bone — the
    /// common single-weave map is one class, the uniform ochre W85
    /// strap; the toggle-only path, kept for back-compat); a pane-opened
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
    /// hook (the M220 invariant: only `App::new` and the `Reset All`
    /// button re-seed the camera). Enter while the field is focused, or the
    /// adjacent `set` button, are the two commit paths.
    center_input: String,
    /// Diagnostics for the headless center-control test: the `set`
    /// button's rect recorded by the last render-bar pass (the
    /// `card_rects` precedent — production never reads it).
    #[cfg_attr(not(test), allow(dead_code))]
    center_set_rect: Option<egui::Rect>,
    /// Diagnostics for the headless overlay tests: the `(label, rect)`
    /// pairs emitted by the last render-controls pass (the left
    /// margin). Cleared at the top of `draw_render`, pushed per emitted
    /// checkbox — a toggle whose capability is false never appears here
    /// (visibility matrix evidence); placement is asserted against
    /// `render_left_rect`. Production never reads it.
    #[cfg_attr(not(test), allow(dead_code))]
    toggle_rects: Vec<(String, egui::Rect)>,
    /// Diagnostics for the headless layout tests: the rects of the top
    /// navigation strip (`render_bar`) and the left control margin,
    /// recorded by the last `draw_render` pass. Production never reads
    /// them (the `card_rects` precedent).
    #[cfg_attr(not(test), allow(dead_code))]
    render_bar_rect: Option<egui::Rect>,
    #[cfg_attr(not(test), allow(dead_code))]
    render_left_rect: Option<egui::Rect>,
    /// Diagnostics for the headless color-mode drop-down test: the
    /// trigger combo's rect recorded by the last pass.
    #[cfg_attr(not(test), allow(dead_code))]
    color_mode_combo_rect: Option<egui::Rect>,
    /// Diagnostics for the headless θ-slider test: one entry per
    /// parameter editor emitted by the last `draw_params` pass —
    /// `(id, widget, min, max, step)`, `widget` ∈ `{"slider",
    /// "dragvalue", "checkbox"}` (`min`/`max`/`step` are `0.0` for the
    /// Bool checkbox). Proves the five AhParamCards' θ Float params
    /// render as sliders at the declared (or measured-tightened)
    /// envelope, while every non-θ Float/Angle/Int stays on DragValue.
    /// Production never reads it.
    #[cfg_attr(not(test), allow(dead_code))]
    param_widgets: Vec<(String, &'static str, f64, f64, f64)>,
}


/// What determines the canvas `TilingResult`: the tiling id, the
/// parameter fingerprint (every current parameter value, `|id=value`),
/// the viewport (center + zoom), the canvas size, and the strapwork-bands
/// toggle plus the experimental wall-map / overlay flags. Two frames with
/// equal keys draw identical geometry, so `draw_canvas` only regenerates
/// on a real change. Color mode is deliberately excluded: painting reads
/// it live every frame and it never affects the generated geometry. The
/// strapwork-bands toggle IS included (unlike the other paint-time
/// toggles) because the decoration plan it drives is expensive (the
/// base-edge wall set + `plan_decoration_bands`) and is therefore computed
/// once per cache regeneration and stored on the [`RenderCache`] — the
/// toggle must be a distinct key so a flip recomputes the plan rather than
/// reusing a stale one. The same reasoning applies to the experimental flags: the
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
    /// The pane-carried wall-map contact angle (bands v5: the bands plan
    /// is δ-free — it rides the base polygon edges — so this slot keeps
    /// the back-compat key geometry of the wall-map arms; a δ change
    /// still re-keys the cache, harmless and order-stable).
    strapwork_delta_deg: f64,
    /// The fused wall-map contact angle (`--strapwork`; geometry —
    /// a δ change re-plans the wall map). Distinct from
    /// `strapwork_delta_deg`, the pane-carried bands-twin angle record.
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

/// Honest per-tiling capability booleans for the five render-bar
/// overlays, derived from the freshly regenerated result (never a new
/// trait method — E3's "no new trait API" directive). They gate
/// VISIBILITY: a toggle whose capability is false is not emitted at all
/// (`GuiApp::current_caps`), so an inert card can never carry a silent
/// no-op checkbox. Cached alongside [`RenderCache`], keyed by the same
/// [`RenderKey`] so every regeneration refreshes them.
///
/// Derivation (no API change in tess-core / tess-tilings):
/// * `strapwork_bands` — the existing islamic classification predicate
///   (`tess_tilings::islamic_scope(id)`), minus
///   the built-in strapwork cards (`families::has_builtin_strapwork(id)`
///   — user ruling 2026-12-17: those cards draw their own interlace as
///   emitted ink tiles, so the toggle must not appear on their panes);
/// * `large_tile_outline` — any generated tile for which
///   `tess_core::svg::large_tile_outlined(tile)` is true
///   (Hat / Spectre / Turtle law);
/// * `highlight_reflected` — any generated tile with `tile.reflected`
///   (the hat today; any future reflected emitter is detected freely);
/// * `tile_marks` — the `Tiling::tile_marks` hook returning a non-empty
///   vec over this result's tiles (the isohedral cards today);
/// * `prototile_insets` — the `Tiling::prototile_insets` hook returning
///   a non-empty vec (the 14 dissection cards today).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ToggleCaps {
    strapwork_bands: bool,
    large_tile_outline: bool,
    highlight_reflected: bool,
    tile_marks: bool,
    prototile_insets: bool,
}

impl ToggleCaps {
    /// True when at least one overlay is relevant for this tiling — the
    /// second render-bar row is emitted only then (a card with no
    /// overlays costs no vertical space).
    fn any(&self) -> bool {
        self.strapwork_bands
            || self.large_tile_outline
            || self.highlight_reflected
            || self.tile_marks
            || self.prototile_insets
    }
}

/// The cached canvas result. Stored so the canvas repaints the same
/// geometry instead of regenerating on every frame; `render_cache_misses`
/// counts the regenerations. `strapwork` is `Some` only when the
/// `strapwork_bands` toggle is on (matching the key) — the islamic
/// decoration plan (or the honest refusal string) computed once per
/// regeneration. `caps` holds the honest overlay-capability booleans for
/// the result under `key` (see [`ToggleCaps`]).
struct RenderCache {
    key: RenderKey,
    result: tess_core::TilingResult,
    /// The exact parameter set the result was generated with — the
    /// paint-time hooks (`tile_marks` / `prototile_insets`) must read the
    /// values that belong to these tiles, even while a newer slider value
    /// is pending and this cached result is painted as the stale preview.
    params: tess_core::params::ParamSet,
    /// Per-tile ear-clipped triangulation index triples, aligned with
    /// `result.tiles` and computed once alongside the generation (a
    /// per-prototile-layout shared cache collapsed into the per-tile
    /// alignment). Kept on the cache so a repaint on an unchanged key —
    /// or a color-mode recolor — never re-fingerprints or re-triangulates.
    tile_tris: Vec<Vec<[u32; 3]>>,
    strapwork: Option<std::result::Result<tess_core::strapwork::DecorationPlan, String>>,
    caps: ToggleCaps,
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
    /// The tiling id this metadata belongs to (so a slider drag touching
    /// only the parameter values can keep the metadata until the pending
    /// canvas result lands — never a cross-card carry-over).
    id: String,
    symmetry: tess_core::SymmetryMeta,
    periodic: Option<[tess_core::Vec2; 2]>,
}

/// The render-time display flags snapshotted into a [`RenderJob`] — the
/// experimental wall-map/overlay flags plus the strapwork-bands toggle.
/// Everything a worker needs besides the key, params and region; the
/// paint-time toggles (`highlight_reflected`, `large_tile_outline`,
/// `tile_marks`, `prototile_insets`) are deliberately absent — they read
/// live every frame.
#[derive(Clone, Default)]
struct RenderFlags {
    decoration: Option<tess_core::strapwork::Decoration>,
    medallion_weave: bool,
    interstitial_weave: Option<String>,
    motif: Option<String>,
    construction_lines: bool,
    construction_classes: Option<Vec<u8>>,
    symmetry_overlay: bool,
    vertex_orbits: bool,
    dual_overlay: bool,
    strapwork: Option<f64>,
    strapwork_bands: bool,
}

/// One canvas generation request: everything a worker thread (or the
/// synchronous test path) needs to produce a [`RenderCache`] — the key
/// (tiling id, params fingerprint, viewport, canvas size, flags), the
/// exact parameter set, the world region, and the display-flag snapshot.
#[derive(Clone)]
struct RenderJob {
    key: RenderKey,
    params: tess_core::params::ParamSet,
    region: tess_core::geometry::BBox,
    flags: RenderFlags,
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
