//! TUI application: two-mode browser over the shared
//! [`tess_core::browse`] model, plus event loop and rendering.
//!
//! * **Browse** — a category tab bar over a responsive card grid.
//!   Cards in the Wallpaper and Laves tabs are grouped into section
//!   runs (crystal systems on the Wallpaper tab — oblique, rectangular,
//!   centered, square, hexagonal; rank bands on the Laves tab) with a
//!   bold header row above each section; the Wallpaper tab also opens
//!   with a catalog note (since M85 all 17 groups are represented, it
//!   reports the completed catalog); the grid scrolls by rows.
//!   `c` cycles the grid's preview color mode (through the 11
//!   [`ColorMode::ALL`] modes, starting from the highlighted card's
//!   current look), `d` resets to each card's own default preview
//!   mode (the historical behavior).
//! * **Render** — the selected tiling full-screen (one cell = one
//!   pixel, as before) with a status bar; `←`/`→` walk prev/next tiling
//!   in the current tab's order (the browse cursor follows, so `Esc`
//!   returns to exactly the right card); `p` toggles a params overlay
//!   strip at the bottom. `c`/`d` drive the same funnel as the grid —
//!   one effective color mode in both views.
//! * **Search** — `/` filters cards by name/id/description across all
//!   tabs; the tab bar shows per-tab match counts and the active tab
//!   jumps to the first tab with a match.
//! * **EXPERIMENTAL pane** — a yellow trailing pseudo-tab (after
//!   Nonperiodic, reached by Tab/BackTab wrap or click) over the
//!   curated entry table in [`crate::experimental`]: unproven design
//!   configurations (existing tiling + exact export flags + report
//!   provenance), one `[EXP]`-marked row each with a detail card.
//!   Not a [`TilingCategory`] and no registry card: the built-ins
//!   census is untouched. `Enter` renders the entry's base tiling
//!   with the entry's canvas-carried flags applied (the pane render
//!   fix — the aperiodic pair on the raster; everything else is
//!   captioned export-only per entry); `←`/`→` then walk the entry
//!   list, `Esc` returns to the pane.
//!
//! Mouse: left-click a tab to switch, left-click a card to select +
//! open Render, wheel scrolls the grid (Browse) or zooms (Render).
//! Hit-testing uses the card/tab rects stored during the last render;
//! [`tab_at`] / [`card_at`] are pure fns unit-tested without mouse
//! events (TestBackend cannot synthesize them).
//!
//! The dirty-flag render loop is kept: only a dirty frame regenerates
//! anything (the full tiling in Render, or ≤ one page of cached card
//! previews in Browse).

use std::io::{self, Stdout};
use std::time::Duration;

use crossterm::event::{
    self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use crossterm::ExecutableCommand;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::{Frame, Terminal};

use tess_core::app::App;
use tess_core::browse::{self, CardMeta, Tab};
use tess_core::category::TilingCategory;
use tess_core::paint;
use tess_core::params::ParamSet;
use tess_core::view::ColorMode;

use crate::raster;
use crate::thumb;

/// Target card size: ~26–30 columns × 12–14 rows (a two-line title
/// needs one extra row); the grid fits as many full-size cards as the
/// viewport allows (≥ 1 column, ≥ 1 row) and stretches them to fill.
const TARGET_CARD_W: u16 = 28;
/// Card-size bounds for the +/- keys and ctrl/shift+wheel (the
/// height follows at half the width; the default card is 28×14, so
/// the height target is `TARGET_CARD_W/2`).
const MIN_CARD_W: u16 = 22;
const MAX_CARD_W: u16 = 44;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Mode {
    Browse,
    Render,
    Search,
}

/// One row of the card grid plan: either a section header (or the
/// Wallpaper tab's catalog note) or one row of cards (indices into
/// the tab's card list).
#[derive(Debug)]
enum GridRow {
    Header(String),
    Cards(Vec<usize>),
}

struct Tui {
    app: App,
    tabs: Vec<Tab>,
    /// Active tab (Browse / Search) and the tab prev/next walks in
    /// Render (the selected tiling's own category).
    tab_idx: usize,
    /// True while the trailing EXPERIMENTAL pane (the curated entry
    /// table in [`crate::experimental`]) is the active pane. The pane
    /// is NOT a [`TilingCategory`]: it lives outside `tabs`,
    /// `cursors` and `scroll`, so the built-ins census is untouched.
    /// `tab_idx` keeps the last real tab to return to.
    exp_tab: bool,
    /// Cursor within the experimental entry list (a single-column
    /// list; `exp_scroll` is its topmost visible row, auto-clamped
    /// into view on draw).
    exp_cursor: usize,
    exp_scroll: usize,
    /// Set while Render mode was opened from an experimental entry:
    /// `←`/`→` then walk the entry list instead of the tiling's own
    /// category tab ([`Tui::walk`]).
    exp_render: Option<usize>,
    /// The last pane open/walk's `--param` failure (the named error
    /// from `tess_core::experimental::apply_pane_params`): `None`
    /// while every override resolved. Set on open/walk (select →
    /// flags → params order), cleared on pane exit and on cursor
    /// moves (a stale error must never caption a different entry),
    /// and rendered in the pane's detail card — the pane captions the
    /// failure, never renders a silent subset.
    exp_param_err: Option<String>,
    /// Per-tab card cursor, indexed by [`TilingCategory::ALL`] position.
    cursors: [usize; TilingCategory::ALL.len()],
    /// Per-tab grid scroll: index of the topmost grid row, same
    /// indexing. Clamped against the rendered plan on every draw.
    scroll: [usize; TilingCategory::ALL.len()],
    mode: Mode,
    search: String,
    /// Params overlay open in Render mode.
    params_open: bool,
    palette256: Vec<u8>,
    /// xterm-256 indices of the gray ramp (`paint::GRAY_PALETTE`),
    /// selected when the color mode is `Gray`.
    palette256_gray: Vec<u8>,
    /// xterm-256 indices of the pattern-gray ramp
    /// (`paint::PATTERN_GRAY_PALETTE`), selected when the color mode is
    /// `PatternGray`.
    palette256_pattern_gray: Vec<u8>,
    /// xterm-256 indices of the role ramp (`paint::ROLE_PALETTE`),
    /// selected when the color mode is `Role`.
    palette256_role: Vec<u8>,
    /// xterm-256 indices of the metatile ramp
    /// (`paint::METATILE_PALETTE`), selected when the color mode is
    /// `Metatile`.
    palette256_metatile: Vec<u8>,
    /// xterm-256 indices of the orientation ramp
    /// (`paint::ORIENTATION_PALETTE`), selected when the color mode is
    /// `Orientation`.
    palette256_orientation: Vec<u8>,
    /// xterm-256 indices of the level ramp (`paint::LEVEL_PALETTE`),
    /// selected when the color mode is `Level`.
    palette256_level: Vec<u8>,
    /// xterm-256 indices of the orbit ramp (`paint::ORBIT_PALETTE`),
    /// selected when the color mode is `Orbit`.
    palette256_orbit: Vec<u8>,
    /// Highlight twins of the eight ramps, in the selection order of
    /// [`Tui::twin256_for`] (rainbow, gray, pattern-gray, role, metatile,
    /// orientation, level, orbit). Built once with
    /// [`paint::reflected_palette_256`] — the `f` toggle passes the twin
    /// for the active ramp to [`raster::raster_aperiodic`], which paints
    /// reflected tiles through it.
    twin256: [Vec<u8>; 8],
    /// xterm-256 index of the large-tile outline accent: the cells
    /// [`raster::OUTLINE`] (the `o` toggle) paint with, the raster twin of
    /// [`tess_core::svg::LARGE_TILE_ACCENT`].
    outline256: u8,
    /// Render-canvas toggle `f`: highlight reflected tiles (Landing B's
    /// `--highlight-reflected` for the canvas). TUI-local state, like
    /// `preview_mode`; off by default.
    highlight_reflected: bool,
    /// Render-canvas toggle `o`: outline the aperiodic family cards' large
    /// tiles (Landing B's `--large-tile-outline` for the canvas). Off by
    /// default.
    large_tile_outline: bool,
    /// Render-canvas toggle `m`: per-tile identity marks for the isohedral
    /// cards (C4's `--tile-marks` in the canvas vocabulary). The canvas
    /// deliberately draws nothing for this toggle: the raster is a per-cell
    /// palette model (tile fills plus border/outline sentinels), and vector
    /// glyphs and edge-pair arrows with per-aspect/per-orbit colors do not
    /// survive cell quantization. The toggle therefore carries the status-
    /// line state matching the export flag's vocabulary only. Off by
    /// default, and toggling it never dirties the canvas.
    tile_marks: bool,
    /// Render-canvas toggle `i`: prototile-inset state for the 14 shaped
    /// Nonperiodic cards (D4's `--prototile-insets` in the canvas
    /// vocabulary). The canvas deliberately draws nothing for this
    /// toggle: the raster is a per-cell palette model (tile fills plus
    /// border/outline sentinels), and vector child outlines at 0.6× the
    /// border stroke do not survive cell quantization. The toggle
    /// therefore carries the status-line state matching the export
    /// flag's vocabulary only. Off by default, and toggling it never
    /// dirties the canvas.
    prototile_insets: bool,
    border256: u8,
    gap256: u8,
    /// Last rendered canvas size; pans scale with it.
    canvas_size: (u32, u32),
    /// Last rendered grid geometry (for cursor steps and paging).
    grid_cols: u16,
    grid_rows: u16,
    /// Browse-grid preview-mode override (M215's GUI pattern transplanted):
    /// `None` = every card previews in its own default preview mode
    /// (today's behavior); `Some(m)` = every card in the grid renders in
    /// `m`'s preview mode (the `Single`→`Proto` fallback is applied at
    /// the raster call, same as the default path). Also drives the
    /// Render canvas's `app.color_mode` through the same funnel, so
    /// the grid and the canvas always agree on one effective mode —
    /// see [`Tui::set_preview_mode`]. TUI-local state: never written to
    /// tess-core's [`App`].
    preview_mode: Option<ColorMode>,
    /// Last `(tab, highlighted card)` the grid auto-scrolled for: the
    /// grid snaps to the highlight only when it moves, so manual
    /// PgUp/PgDn/wheel scrolling is not undone on the next render.
    last_highlighted: (usize, Option<usize>),
    thumbs: thumb::CardCache,
    dirty: bool,
    /// Hit-test geometry from the last Browse render.
    tab_rects: Vec<Rect>,
    card_rects: Vec<(Rect, usize)>,
    /// Target card width for the browse grid (the height follows at
    /// half the width, keeping the 28×14 default aspect). Adjusted by
    /// Ctrl+wheel in steps of 2 within [22, 44]; plain wheel keeps
    /// scrolling.
    card_w: u16,
}

impl Tui {
    fn new() -> Self {
        let registry = tess_tilings::registry();
        // The classification table (tess-tilings::classification)
        // supplies each card's declared schema and drives the declared
        // tab sort orders (pentagon types, 2-uniform configurations,
        // Laves ranks, wallpaper crystal systems).
        let tabs = browse::browse_tabs_with(&registry, tess_tilings::classification);
        let palette256: Vec<u8> = paint::PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_gray: Vec<u8> = paint::GRAY_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_pattern_gray: Vec<u8> = paint::PATTERN_GRAY_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_role: Vec<u8> = paint::ROLE_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_metatile: Vec<u8> = paint::METATILE_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_orientation: Vec<u8> = paint::ORIENTATION_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_level: Vec<u8> = paint::LEVEL_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_orbit: Vec<u8> = paint::ORBIT_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let twin256: [Vec<u8>; 8] = [
            paint::reflected_palette_256(paint::palette_for(ColorMode::Pattern)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Gray)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::PatternGray)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Role)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Metatile)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Orientation)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Level)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Orbit)),
        ];
        let outline256 = paint::rgb_to_256(0xFF7A1A);
        Self {
            app: App::new(registry, 8.0),
            tabs,
            tab_idx: 0,
            exp_tab: false,
            exp_cursor: 0,
            exp_scroll: 0,
            exp_render: None,
            exp_param_err: None,
            cursors: [0; TilingCategory::ALL.len()],
            scroll: [0; TilingCategory::ALL.len()],
            mode: Mode::Browse,
            search: String::new(),
            params_open: false,
            palette256,
            palette256_gray,
            palette256_pattern_gray,
            palette256_role,
            palette256_metatile,
            palette256_orientation,
            palette256_level,
            palette256_orbit,
            twin256,
            outline256,
            highlight_reflected: false,
            large_tile_outline: false,
            tile_marks: false,
            prototile_insets: false,
            border256: paint::rgb_to_256(paint::BORDER),
            gap256: 124,
            canvas_size: (0, 0),
            grid_cols: 1,
            grid_rows: 1,
            thumbs: thumb::CardCache::new(),
            preview_mode: None,
            dirty: true,
            tab_rects: Vec::new(),
            card_rects: Vec::new(),
            card_w: TARGET_CARD_W,
            last_highlighted: (0, None),
        }
    }

    fn active_tab(&self) -> &Tab {
        &self.tabs[self.tab_idx]
    }

    fn cat_idx(&self, c: TilingCategory) -> usize {
        TilingCategory::ALL.iter().position(|a| *a == c).expect("ALL variant")
    }

    /// Tab/BackTab walk over the 12 registry tabs plus the trailing
    /// EXPERIMENTAL pane: the pane occupies position `tabs.len()` in
    /// the cycle (between Nonperiodic and Uniform, both ways). Digits
    /// jump only to the first ten tabs (`1`–`9`, `0`); Nonperiodic and
    /// Experimental are reached by the walk or a click.
    fn switch_tab(&mut self, delta: i32) {
        let n = self.tabs.len() + 1;
        let cur = if self.exp_tab {
            self.tabs.len()
        } else {
            self.tab_idx
        };
        let next = ((cur as i32 + delta).rem_euclid(n as i32)) as usize;
        self.exp_tab = next == self.tabs.len();
        if !self.exp_tab {
            self.tab_idx = next;
        }
        self.dirty = true;
    }

    fn switch_tab_to(&mut self, idx: usize) {
        if idx < self.tabs.len() {
            self.tab_idx = idx;
            self.exp_tab = false;
            self.dirty = true;
        } else if idx == self.tabs.len() {
            self.exp_tab = true;
            self.dirty = true;
        }
    }

    /// Move the browse cursor by `step` (±1 horizontally, ±cols
    /// vertically), wrapping within the active tab's card list.
    fn move_cursor(&mut self, step: i32) {
        let n = self.active_tab().cards.len() as i32;
        if n == 0 {
            return;
        }
        let ci = self.cat_idx(self.active_tab().category);
        let cur = (self.cursors[ci] as i32).rem_euclid(n);
        self.cursors[ci] = ((cur + step).rem_euclid(n)) as usize;
        self.dirty = true;
    }

    fn scroll_by(&mut self, step: i32) {
        let ci = self.cat_idx(self.active_tab().category);
        self.scroll[ci] = (self.scroll[ci] as i32 + step).max(0) as usize;
        self.dirty = true;
    }

    /// Move the EXPERIMENTAL pane's cursor by `step`, wrapping within
    /// the entry list.
    fn move_exp_cursor(&mut self, step: i32) {
        let n = crate::experimental::entries().len() as i32;
        if n == 0 {
            return;
        }
        self.exp_cursor = ((self.exp_cursor as i32 + step).rem_euclid(n)) as usize;
        // A cursor move retires the previous open/walk's param caption
        // with it — a stale `--param` error must never caption the
        // entry the detail card now shows (the next open recomputes).
        self.exp_param_err = None;
        self.dirty = true;
    }

    /// Card-size step: the target card width moves by `delta`
    /// (positive = larger cards), clamped to
    /// [`MIN_CARD_W, MAX_CARD_W`]; the height follows at half the
    /// width so the default 28×14 aspect is preserved. Resizing
    /// invalidates the thumbnail cache through its size-keyed entries.
    /// Bound to +/- in Browse and to ctrl/shift+wheel where the
    /// terminal reports wheel modifiers.
    fn resize_cards(&mut self, delta: i32) {
        let w = (self.card_w as i32 + delta).clamp(MIN_CARD_W as i32, MAX_CARD_W as i32);
        if w != self.card_w as i32 {
            self.card_w = w as u16;
            self.dirty = true;
        }
    }

    /// Cards of the active tab passing the search filter, in tab order.
    fn visible_cards(&self) -> Vec<usize> {
        let q = self.search.trim().to_lowercase();
        (0..self.active_tab().cards.len())
            .filter(|&i| q.is_empty() || matches_card(&self.active_tab().cards[i], &q))
            .collect()
    }

    /// The card the Browse grid highlights: the cursor's card when the
    /// search filter is empty (or the cursor's card still matches),
    /// otherwise the first match in the active tab.
    fn highlighted_card(&self) -> Option<usize> {
        let tab = self.active_tab();
        if tab.cards.is_empty() {
            return None;
        }
        let q = self.search.trim().to_lowercase();
        if q.is_empty() {
            return Some(self.cursors[self.cat_idx(tab.category)].min(tab.cards.len() - 1));
        }
        let cur = self.cursors[self.cat_idx(tab.category)];
        if cur < tab.cards.len() && matches_card(&tab.cards[cur], &q) {
            return Some(cur);
        }
        tab.cards.iter().position(|c| matches_card(c, &q))
    }

    /// Match counts per tab for the current search query.
    fn match_counts(&self) -> Vec<usize> {
        let q = self.search.trim().to_lowercase();
        self.tabs
            .iter()
            .map(|t| {
                if q.is_empty() {
                    t.cards.len()
                } else {
                    t.cards.iter().filter(|c| matches_card(c, &q)).count()
                }
            })
            .collect()
    }

    /// After a search keystroke: if the active tab has no match but
    /// some tab does, jump to the first matching tab (canonical order).
    fn apply_search_jump(&mut self) {
        let counts = self.match_counts();
        if counts[self.tab_idx] == 0 && counts.iter().any(|&c| c > 0) {
            self.tab_idx = counts.iter().position(|&c| c > 0).expect("checked");
            self.scroll[self.cat_idx(self.active_tab().category)] = 0;
        }
    }

    /// The single funnel for every color-mode change in either view —
    /// the M215 GUI funnel transplanted. Sets the grid's
    /// [`Tui::preview_mode`] override AND drives `app.color_mode`, so
    /// the Browse grid and the Render canvas always agree on one
    /// effective mode (the GUI's `set_preview_mode` precedent: the
    /// Browse<->Render bidirectional sync). The thumbnail cache is
    /// keyed by the effective mode, so a real change regenerates the
    /// grid lazily (a no-op does not re-key) — no cache clearing is
    /// needed. Unlike the GUI there is no second selector: the TUI's
    /// canvas is painted live every frame, so no canvas invalidation
    /// is needed either.
    ///
    /// Passing the same mode is a no-op: no dirty flag, no re-key.
    fn set_preview_mode(&mut self, m: Option<ColorMode>) {
        if self.preview_mode != m {
            self.preview_mode = m;
            self.dirty = true;
        }
        self.app.color_mode = m.unwrap_or_else(|| self.app.tiling().default_color_mode());
    }

    /// Set the explicit preview override, or clear it (`None` = each
    /// card's own default preview mode). `c` cycles the effective mode
    /// one step through [`ColorMode::ALL`]; `d` resets to the defaults.
    fn cycle_preview_mode(&mut self) {
        let current = self.effective_preview_mode();
        self.set_preview_mode(Some(current.next()));
    }

    /// The preview mode the grid/canvas is currently showing — the
    /// starting point for the cycle. An explicit override while set;
    /// otherwise the highlighted card's own default. Post
    /// `Single`→`Proto` fallback, matching the raster call.
    fn effective_preview_mode(&self) -> ColorMode {
        if let Some(m) = self.preview_mode {
            return m.preview_mode();
        }
        // The highlighted card's own default (what the user is looking
        // at; in Render the same card is the selected tiling).
        if let Some(i) = self.highlighted_card() {
            if let Some(c) = self.active_tab().cards.get(i) {
                if let Some(t) = self.app.registry().get(c.id) {
                    return t.default_color_mode().preview_mode();
                }
            }
        }
        self.app.tiling().default_color_mode().preview_mode()
    }

    /// `App::select_id` plus the preview-override re-application:
    /// `select_id` resets `app.color_mode` to the newly selected
    /// tiling's default (the tess-core behavior), but an explicit mode
    /// choice made in either selector is meant to survive card
    /// navigation, so while an override is set the canvas returns to
    /// it. With no override the historical per-tiling-default behavior
    /// is untouched (the M215 `select_id_synced` precedent). The browse
    /// grid always renders in the same effective mode, so the two views
    /// stay in sync through every selection path.
    fn select_id_synced(&mut self, id: &str) {
        self.app.select_id(id);
        if let Some(m) = self.preview_mode {
            self.app.color_mode = m;
        }
    }

    /// The highlight twin of the ramp selected for `mode` — the same mode
    /// match as the base `palette256*` selection at the raster call, in
    /// [`Tui::twin256`] slot order (rainbow, gray, pattern-gray, role,
    /// metatile, orientation, level, orbit).
    fn twin256_for(&self, mode: ColorMode) -> &[u8] {
        match mode {
            ColorMode::Gray => &self.twin256[1],
            ColorMode::PatternGray => &self.twin256[2],
            ColorMode::Role => &self.twin256[3],
            ColorMode::Metatile => &self.twin256[4],
            ColorMode::Orientation => &self.twin256[5],
            ColorMode::Level => &self.twin256[6],
            ColorMode::Orbit => &self.twin256[7],
            _ => &self.twin256[0],
        }
    }

    /// Select a card and enter the full-screen Render view. The browse
    /// cursor is kept in sync so `Esc` returns to this card.
    fn open_render(&mut self, card_idx: usize) {
        let id = match self.active_tab().cards.get(card_idx) {
            Some(c) => c.id,
            None => return,
        };
        let cat = self.active_tab().category;
        self.select_id_synced(id);
        self.cursors[self.cat_idx(cat)] = card_idx;
        self.exp_render = None;
        // A registry-opened render is never pane-owned: any
        // flag-derived pane state clears with it.
        self.clear_exp_flags();
        self.mode = Mode::Render;
        self.params_open = false;
        self.dirty = true;
    }

    /// Enter Render on an experimental entry's base tiling,
    /// remembering the entry so `←`/`→` walk the entry list and the
    /// status line carries the EXPERIMENTAL marker. The decorated
    /// flags themselves are export-only (the raster paints the plain
    /// tiling) — the pane shows the exact export command, and the
    /// gallery renders are the visual artifacts.
    fn open_exp_entry(&mut self, i: usize) {
        let Some(e) = crate::experimental::entries().get(i) else {
            return;
        };
        self.select_id_synced(e.tiling);
        // The pane render fix: the entry's flags override the bare
        // `select_id_synced` defaults — the aperiodic pair (the only
        // flags the raster canvas honors) applies from the parsed
        // entry; everything else is named by the detail card's
        // per-entry captions. A parse failure applies nothing.
        self.apply_exp_flags(e);
        // The `--param` overrides (the 2026-12-06 consolidation): the
        // THIRD step of the open order (select → flags → params) —
        // `select_id_synced` seeds the App params, the flags set the
        // raster toggles, and only now do the entry's parametric
        // overrides land on the live App (the raster canvas renders
        // through them). A named failure (unknown id / bad value) is
        // captured for the detail card — never a silent subset.
        self.exp_param_err =
            crate::experimental::apply_pane_params(&mut self.app, e.flags).err();
        self.exp_render = Some(i);
        self.mode = Mode::Render;
        self.params_open = false;
        self.dirty = true;
    }

    /// Apply the entry's flags to the render state (the pane render
    /// fix — pane-open overrides the bare `select_id_synced`
    /// defaults). TUI honesty: the raster carries ONLY the two
    /// aperiodic toggles (`--highlight-reflected` / `f`,
    /// `--large-tile-outline` / `o`); marks/insets toggles draw nothing
    /// here and the bands mode is export-only, so they are NOT set —
    /// the detail card captions them per entry instead. A parse
    /// failure applies nothing (both toggles reset off).
    fn apply_exp_flags(&mut self, e: &crate::experimental::ExpEntry) {
        match tess_core::experimental::parse_pane_flags(e.flags) {
            Ok(pf) => {
                self.highlight_reflected = pf.highlight_reflected;
                self.large_tile_outline = pf.large_tile_outline;
            }
            Err(_) => self.clear_exp_flags(),
        }
    }

    /// Reset the flag-derived render state to the off default — used on
    /// pane exit and parse failure (the derived state never leaks into
    /// a registry render). The param failure caption resets with it: a
    /// stale `--param` error must never outlive the open/walk that
    /// produced it.
    fn clear_exp_flags(&mut self) {
        self.exp_param_err = None;
        self.highlight_reflected = false;
        self.large_tile_outline = false;
    }

    /// Prev/next tiling in the selected tiling's own category tab
    /// (the tab order), updating the browse cursor so `Esc` lands on
    /// the walked card. While an EXPERIMENTAL entry opened Render,
    /// walks the curated entry list instead — the pane's list is the
    /// user's review queue, and the registry tabs are never mixed in.
    fn walk(&mut self, dir: i32) {
        if let Some(e) = self.exp_render {
            let entries = crate::experimental::entries();
            let n = entries.len() as i32;
            if n == 0 {
                return;
            }
            let next = ((e as i32 + dir).rem_euclid(n)) as usize;
            self.exp_cursor = next;
            self.exp_render = Some(next);
            self.select_id_synced(entries[next].tiling);
            // The walk re-applies the NEXT entry's flags (same contract
            // as `open_exp_entry`), then its `--param` overrides (the
            // open order select → flags → params); a named param
            // failure captions the detail card like on open.
            self.apply_exp_flags(&entries[next]);
            self.exp_param_err =
                crate::experimental::apply_pane_params(&mut self.app, entries[next].flags)
                    .err();
            self.dirty = true;
            return;
        }
        let ci = self.cat_idx(self.app.tiling().category());
        let tab = &self.tabs[ci];
        let n = tab.cards.len() as i32;
        if n == 0 {
            return;
        }
        let cur = tab.card_index_of(self.app.selected_id()).unwrap_or(0) as i32;
        let next = ((cur + dir).rem_euclid(n)) as usize;
        let id = tab.cards[next].id;
        self.cursors[ci] = next;
        self.select_id_synced(id);
        self.dirty = true;
    }

    fn pan(&mut self, dir_x: i32, dir_y: i32) {
        let (w, h) = self.canvas_size;
        // pan_screen drags the content by (dx, dy) screen pixels (y
        // down); negate both so the keys reveal in the direction they
        // name (h left, l right, j down, k up — vim scroll).
        self.app.pan(
            -dir_x as f64 * w as f64 * 0.3,
            -dir_y as f64 * h as f64 * 0.3,
        );
        self.dirty = true;
    }

    fn handle_key(&mut self, code: KeyCode, mods: KeyModifiers) -> bool {
        // Raw mode disables ISIG, so SIGINT never fires: Ctrl-C/Ctrl-Q
        // arrive as plain 'c'/'q' with CONTROL and would cycle color or
        // type. Treat them as quit.
        if mods.contains(KeyModifiers::CONTROL)
            && matches!(code, KeyCode::Char('c') | KeyCode::Char('q'))
        {
            return false;
        }
        match self.mode {
            Mode::Search => match code {
                KeyCode::Esc => {
                    self.search.clear();
                    self.mode = Mode::Browse;
                    self.dirty = true;
                }
                KeyCode::Enter => {
                    if let Some(i) = self.highlighted_card() {
                        self.open_render(i);
                    } else {
                        self.search.clear();
                        self.mode = Mode::Browse;
                        self.dirty = true;
                    }
                }
                KeyCode::Backspace => {
                    self.search.pop();
                    self.apply_search_jump();
                    self.dirty = true;
                }
                KeyCode::Tab => self.switch_tab(1),
                KeyCode::BackTab => self.switch_tab(-1),
                // Digits are reserved for tab jumps in search too.
                KeyCode::Char(c @ '1'..='9') => self.switch_tab_to((c as usize) - ('1' as usize)),
                KeyCode::Char('0') => self.switch_tab_to(9),
                KeyCode::Char(c) if c.is_ascii_graphic() || c == ' ' => {
                    self.search.push(c);
                    self.apply_search_jump();
                    self.dirty = true;
                }
                _ => {}
            },
            Mode::Browse if self.exp_tab => {
                // The EXPERIMENTAL pane: a single-column cursor over
                // the curated entry table (crate::experimental). Only
                // navigation, opening and the catalog-search escape
                // are bound here; card-size and preview-mode keys are
                // registry-grid surface.
                match code {
                    KeyCode::Char('q') => return false,
                    KeyCode::Tab => self.switch_tab(1),
                    KeyCode::BackTab => self.switch_tab(-1),
                    KeyCode::Up
                    | KeyCode::Char('k')
                    | KeyCode::Left
                    | KeyCode::Char('h') => self.move_exp_cursor(-1),
                    KeyCode::Down
                    | KeyCode::Char('j')
                    | KeyCode::Right
                    | KeyCode::Char('l') => self.move_exp_cursor(1),
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        let i = self.exp_cursor;
                        self.open_exp_entry(i);
                    }
                    KeyCode::PageUp => {
                        self.exp_scroll = self.exp_scroll.saturating_sub(5);
                        self.dirty = true;
                    }
                    KeyCode::PageDown => {
                        self.exp_scroll += 5;
                        self.dirty = true;
                    }
                    // '/' searches the built-in catalog: leave the
                    // pane (the curated table is small, and search is
                    // registry-card surface).
                    KeyCode::Char('/') => {
                        self.exp_tab = false;
                        self.search.clear();
                        self.mode = Mode::Search;
                        self.dirty = true;
                    }
                    _ => {}
                }
            }
            Mode::Browse => match code {
                KeyCode::Char('q') => return false,
                KeyCode::Char('/') => {
                    self.search.clear();
                    self.mode = Mode::Search;
                    self.dirty = true;
                }
                KeyCode::Tab => self.switch_tab(1),
                KeyCode::BackTab => self.switch_tab(-1),
                KeyCode::Char(c @ '1'..='9') => self.switch_tab_to((c as usize) - ('1' as usize)),
                KeyCode::Char('0') => self.switch_tab_to(9),
                // Card-grid size: +/- grows/shrinks the browse cards
                // (the height follows at half the width). The same
                // keys zoom the canvas in Render; ctrl/shift+wheel
                // does the same here, where the terminal reports
                // modifiers on wheel events.
                KeyCode::Char('+') | KeyCode::Char('=') => self.resize_cards(2),
                KeyCode::Char('-') | KeyCode::Char('_') => self.resize_cards(-2),
                // Color-mode funnel (M215's GUI selector, keyboard idiom):
                // `c` cycles the grid's effective preview mode one step
                // through ColorMode::ALL (starting from the highlighted
                // card's current look), `d` resets to each card's own
                // default preview mode. Both views share one effective
                // mode — the Render canvas and the grid always agree.
                KeyCode::Char('c') => self.cycle_preview_mode(),
                KeyCode::Char('d') => self.set_preview_mode(None),
                KeyCode::Up | KeyCode::Char('k') => self.move_cursor(-(self.grid_cols as i32)),
                KeyCode::Down | KeyCode::Char('j') => self.move_cursor(self.grid_cols as i32),
                KeyCode::Left | KeyCode::Char('h') => self.move_cursor(-1),
                KeyCode::Right | KeyCode::Char('l') => self.move_cursor(1),
                KeyCode::Enter | KeyCode::Char(' ') => {
                    if let Some(i) = self.highlighted_card() {
                        self.open_render(i);
                    }
                }
                KeyCode::PageUp => self.scroll_by(-(self.grid_rows as i32)),
                KeyCode::PageDown => self.scroll_by(self.grid_rows as i32),
                _ => {}
            },
            Mode::Render => match code {
                KeyCode::Esc | KeyCode::Char('b') => {
                    self.mode = Mode::Browse;
                    self.params_open = false;
                    self.exp_render = None;
                    // The entry's flag-derived toggles never leak into
                    // a registry render.
                    self.clear_exp_flags();
                    self.dirty = true;
                }
                KeyCode::Char('p') => {
                    if !self.app.tiling().params().is_empty() {
                        self.params_open = !self.params_open;
                        self.dirty = true;
                    }
                }
                KeyCode::Left => {
                    if self.params_open {
                        self.app.adjust_param(-1);
                        self.dirty = true;
                    } else {
                        self.walk(-1);
                    }
                }
                KeyCode::Right => {
                    if self.params_open {
                        self.app.adjust_param(1);
                        self.dirty = true;
                    } else {
                        self.walk(1);
                    }
                }
                KeyCode::Up if self.params_open => {
                    self.app.move_param_cursor(-1);
                    self.dirty = true;
                }
                KeyCode::Down if self.params_open => {
                    self.app.move_param_cursor(1);
                    self.dirty = true;
                }
                KeyCode::Char('h') => self.pan(-1, 0),
                KeyCode::Char('l') => self.pan(1, 0),
                KeyCode::Char('j') => self.pan(0, 1),
                KeyCode::Char('k') => self.pan(0, -1),
                KeyCode::Char('+') | KeyCode::Char('=') => {
                    self.app.zoom(1.3, None);
                    self.dirty = true;
                }
                KeyCode::Char('-') | KeyCode::Char('_') => {
                    self.app.zoom(1.0 / 1.3, None);
                    self.dirty = true;
                }
                KeyCode::Char('c') => self.cycle_preview_mode(),
                KeyCode::Char('d') => self.set_preview_mode(None),
                KeyCode::Char('f') => {
                    self.highlight_reflected = !self.highlight_reflected;
                    self.dirty = true;
                }
                KeyCode::Char('o') => {
                    self.large_tile_outline = !self.large_tile_outline;
                    self.dirty = true;
                }
                KeyCode::Char('m') => {
                    // Status-line state only — the raster never consumes
                    // the marks (see the field docs), so no dirty flag.
                    self.tile_marks = !self.tile_marks;
                }
                KeyCode::Char('i') => {
                    // Status-line state only — the raster never consumes
                    // the insets (see the field docs), so no dirty flag.
                    self.prototile_insets = !self.prototile_insets;
                }
                KeyCode::Char('r') => {
                    self.app.reset_view();
                    self.dirty = true;
                }
                _ => {}
            },
        }
        true
    }

    /// Mouse events. Hit-testing uses the rects from the last render;
    /// TestBackend cannot synthesize mouse events, so the hit tests
    /// themselves are covered by the pure [`tab_at`]/[`card_at`].
    fn handle_mouse(&mut self, me: MouseEvent) {
        match self.mode {
            Mode::Browse => match me.kind {
                // EXPERIMENTAL pane: wheel scrolls the entry list;
                // the card hit rects are cleared on the pane's draw,
                // so clicks select no card there (Tab/Enter keys open
                // the highlighted entry).
                MouseEventKind::ScrollUp if self.exp_tab => {
                    self.exp_scroll = self.exp_scroll.saturating_sub(1);
                    self.dirty = true;
                }
                MouseEventKind::ScrollDown if self.exp_tab => {
                    self.exp_scroll += 1;
                    self.dirty = true;
                }
                MouseEventKind::Down(MouseButton::Left) => {
                    if let Some(i) = tab_at(&self.tab_rects, me.column, me.row) {
                        self.switch_tab_to(i);
                    } else if let Some(i) = card_at(&self.card_rects, me.column, me.row) {
                        self.open_render(i);
                    }
                }
                // Resize on ctrl/shift+wheel: terminals that report wheel
                // modifiers let both through; terminals that swallow
                // them (some intercept ctrl+wheel for their own zoom)
                // still have the +/- keys.
                MouseEventKind::ScrollUp
                    if me
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::SHIFT) =>
                {
                    self.resize_cards(2);
                }
                MouseEventKind::ScrollDown
                    if me
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::SHIFT) =>
                {
                    self.resize_cards(-2);
                }
                MouseEventKind::ScrollUp => self.scroll_by(-1),
                MouseEventKind::ScrollDown => self.scroll_by(1),
                _ => {}
            },
            Mode::Render => match me.kind {
                MouseEventKind::ScrollUp => {
                    self.app.zoom(1.3, None);
                    self.dirty = true;
                }
                MouseEventKind::ScrollDown => {
                    self.app.zoom(1.0 / 1.3, None);
                    self.dirty = true;
                }
                _ => {}
            },
            Mode::Search => {}
        }
    }
}

/// Which tab rect contains (x, y)? Pure hit-test (unit-tested).
fn tab_at(rects: &[Rect], x: u16, y: u16) -> Option<usize> {
    rects
        .iter()
        .position(|r| r.contains(Position { x, y }))
}

/// Which card (index into its tab's card list) contains (x, y)?
/// Pure hit-test (unit-tested).
fn card_at(rects: &[(Rect, usize)], x: u16, y: u16) -> Option<usize> {
    rects
        .iter()
        .find(|(r, _)| r.contains(Position { x, y }))
        .map(|(_, i)| *i)
}

/// Case-insensitive card match on (name, id, description) — a thin
/// forwarder to [`tess_core::text::search_matches`], the single
/// predicate both front ends filter on (REVIEW R5). The shared
/// function trims/lowercases the query itself, so the call sites'
/// pre-lowercased queries pass through unchanged.
fn matches_card(c: &CardMeta, q: &str) -> bool {
    tess_core::text::search_matches(c, q)
}

/// Truncate to `max_chars` characters, appending `…` when cut — a thin
/// forwarder to [`tess_core::text::truncate_text`] (REVIEW R5: shared
/// with the GUI). Char-safe (descriptions hold non-ASCII); `max == 0`
/// yields the empty string (the shared documented rule — the historical
/// local copy returned a lone `…`).
fn truncate(s: &str, max_chars: usize) -> String {
    tess_core::text::truncate_text(s, max_chars)
}

/// Split a card title into exactly two lines of at most `per_line`
/// characters each — a thin forwarder to [`tess_core::text::title_lines`]
/// (REVIEW R5 convergence). A fitting name returns `[name, ""]` (the
/// renderer skips the empty second line, so one-line names render
/// exactly as before); a wrapped name breaks at the last word boundary
/// inside the first budget (a bare character cut only when no boundary
/// is reachable), so line two never starts mid-word when one was
/// reachable, and line two holds at most `per_line` characters with the
/// label-level truncation as a backstop — the same rule the GUI now
/// uses. `per_line == 0` is the safe `["", ""]` degenerate.
fn title_lines(name: &str, per_line: usize) -> [String; 2] {
    tess_core::text::title_lines(name, per_line)
}

/// Card grid geometry for a viewport: as many target-size cards as fit
/// (≥ 1 column, ≥ 1 row), stretched to fill. The card height target is
/// half the width target (the default 28×14 aspect).
fn grid_cols_rows(area: Rect, card_w: u16) -> (u16, u16, u16, u16) {
    let card_h = (card_w / 2).max(6);
    let cols = (area.width / card_w).max(1);
    let rows = (area.height / card_h).max(1);
    let cw = (area.width / cols).max(1);
    let ch = (area.height / rows).max(1);
    (cols, cw, rows, ch)
}

/// Plan the grid rows for the visible card indices of a tab: runs of
/// equal section key, each preceded by a header row when the key is
/// non-empty, split into rows of `cols` cards. The section keys are
/// tess-core's `section_key` (crystal systems on the Wallpaper tab,
/// rank bands on the Laves tab, the five `docs/families/islamic.md`
/// sections on the Islamic tab) — the TUI holds no section-key logic
/// of its own. The Wallpaper tab opens with the explicit catalog note:
/// while any wallpaper group lacked a realizer it listed them, and
/// since M85 (all 17 groups represented) it reports the completed
/// catalog.
fn plan_grid_rows(tab: &Tab, visible: &[usize], cols: u16) -> Vec<GridRow> {
    let mut rows = Vec::new();
    if tab.category == TilingCategory::Wallpaper && !visible.is_empty() {
        rows.push(GridRow::Header(browse::wallpaper_gap_note()));
    }
    let mut i = 0;
    while i < visible.len() {
        let key = browse::section_key(tab.category, &tab.cards[visible[i]]);
        let mut j = i;
        while j < visible.len()
            && browse::section_key(tab.category, &tab.cards[visible[j]]) == key
        {
            j += 1;
        }
        if !key.is_empty() {
            rows.push(GridRow::Header(key.to_string()));
        }
        for chunk in visible[i..j].chunks(cols as usize) {
            rows.push(GridRow::Cards(chunk.to_vec()));
        }
        i = j;
    }
    rows
}

pub fn run() -> io::Result<()> {
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    crossterm::terminal::enable_raw_mode()?;
    io::stdout().execute(crossterm::terminal::EnterAlternateScreen)?;
    io::stdout().execute(crossterm::event::EnableMouseCapture)?;
    let result = run_loop(&mut terminal);
    io::stdout().execute(crossterm::event::DisableMouseCapture)?;
    io::stdout().execute(crossterm::terminal::LeaveAlternateScreen)?;
    crossterm::terminal::disable_raw_mode()?;
    result
}

fn run_loop(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> io::Result<()> {
    let mut tui = Tui::new();
    loop {
        // Draw only when something changed: render() regenerates the
        // whole tiling (Render) or a page of card previews (Browse), so
        // an idle window must not spin on it. Every state change (key,
        // mouse, resize) sets `dirty`; render clears it.
        if tui.dirty {
            terminal.draw(|f| render(f, &mut tui))?;
        }
        if !event::poll(Duration::from_millis(60))? {
            continue;
        }
        match event::read()? {
            Event::Key(k) if k.kind == KeyEventKind::Press => {
                if !tui.handle_key(k.code, k.modifiers) {
                    break;
                }
            }
            Event::Mouse(me) => tui.handle_mouse(me),
            Event::Resize(_, _) => tui.dirty = true,
            _ => {}
        }
    }
    Ok(())
}

fn render(frame: &mut Frame, tui: &mut Tui) {
    let area = frame.area();
    match tui.mode {
        Mode::Render => render_render_view(frame, tui, area),
        Mode::Browse | Mode::Search => render_browse(frame, tui, area),
    }
    tui.dirty = false;
}

// -------------------------------------------------------------------
// Browse mode: [tab bar] / [card grid] / [status bar]
// -------------------------------------------------------------------

fn render_browse(frame: &mut Frame, tui: &mut Tui, area: Rect) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(area);
    render_tab_bar(frame, tui, outer[0]);
    if tui.exp_tab {
        render_exp_pane(frame, tui, outer[1]);
    } else {
        render_card_grid(frame, tui, outer[1]);
    }
    render_status_browse(frame, tui, outer[2]);
}

fn render_tab_bar(frame: &mut Frame, tui: &mut Tui, rect: Rect) {
    let counts = tui.match_counts();
    let mut spans = Vec::with_capacity(tui.tabs.len());
    tui.tab_rects.clear();
    let mut x = 0u16;
    for (i, tab) in tui.tabs.iter().enumerate() {
        let text = format!(" {} ({}) ", tab.category.label(), counts[i]);
        let w = text.chars().count() as u16;
        let style = if i == tui.tab_idx {
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::REVERSED)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        spans.push(Span::raw(text).style(style));
        tui.tab_rects.push(Rect::new(rect.x + x, rect.y, w, 1));
        x += w;
    }
    // The trailing EXPERIMENTAL pseudo-tab over the curated entry
    // table (crate::experimental): painted in yellow — apart from
    // the cyan selection of shipped surface — so nothing in the pane
    // can be mistaken for a built-in. The full word marks the tab
    // title itself (the pane's requirement); it is reached by
    // Tab/BackTab wrap and by click, not by a digit jump.
    {
        let n = crate::experimental::entries().len();
        let text = format!(" EXPERIMENTAL PANE ({n}) ");
        let w = text.chars().count() as u16;
        let style = if tui.exp_tab {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::REVERSED)
        } else {
            Style::default().fg(Color::Yellow)
        };
        spans.push(Span::raw(text).style(style));
        tui.tab_rects.push(Rect::new(rect.x + x, rect.y, w, 1));
    }
    frame
        .render_widget(Paragraph::new(Line::from(spans)), rect);
}

/// Height of one planned grid row in terminal rows.
fn row_height(row: &GridRow, card_h: u16) -> u16 {
    match row {
        GridRow::Header(_) => 1,
        GridRow::Cards(_) => card_h,
    }
}

/// How many consecutive plan rows fit below offset `off`.
fn visible_rows(plan: &[GridRow], off: usize, card_h: u16, height: u16) -> usize {
    let mut n = 0;
    let mut used = 0usize;
    for row in plan.iter().skip(off) {
        let rh = row_height(row, card_h) as usize;
        if used + rh > height as usize {
            break;
        }
        used += rh;
        n += 1;
    }
    n
}

/// Largest offset at which plan row `r` still renders in full: walk
/// backwards from `r` while the rows above still fit alongside `r`
/// itself (row `r` must fully occupy its own slot).
fn max_offset_for_row(plan: &[GridRow], r: usize, card_h: u16, height: u16) -> usize {
    let mut off = r;
    let mut used = row_height(&plan[r], card_h) as usize;
    while off > 0 {
        let rh = row_height(&plan[off - 1], card_h) as usize;
        if used + rh > height as usize {
            break;
        }
        used += rh;
        off -= 1;
    }
    off
}

fn render_card_grid(frame: &mut Frame, tui: &mut Tui, rect: Rect) {
    let (cols, card_w, _rows, card_h) = grid_cols_rows(rect, tui.card_w);
    tui.grid_cols = cols;
    let ci = tui.cat_idx(tui.active_tab().category);
    let visible = tui.visible_cards();
    let plan = plan_grid_rows(tui.active_tab(), &visible, cols);
    if plan.is_empty() {
        tui.scroll[ci] = 0;
        return;
    }
    // Keep the highlighted card in view — but only when the highlight
    // actually moved since the last draw, so manual PgUp/PgDn/wheel
    // scrolling is not snapped back to the cursor on every render.
    let hl = tui.highlighted_card();
    if tui.last_highlighted != (tui.tab_idx, hl) {
        tui.last_highlighted = (tui.tab_idx, hl);
        if let Some(h) = hl {
            let r = plan.iter().position(|row| match row {
                GridRow::Cards(idxs) => idxs.contains(&h),
                _ => false,
            })
            .unwrap_or(0);
            let off = tui.scroll[ci];
            tui.scroll[ci] = if r < off {
                r
            } else if r >= off.saturating_add(visible_rows(&plan, off, card_h, rect.height)) {
                max_offset_for_row(&plan, r, card_h, rect.height)
            } else {
                off
            };
        }
    }
    let off = tui.scroll[ci].min(plan.len().saturating_sub(1));

    tui.card_rects.clear();
    let mut y = rect.y;
    for row in plan[off..].iter() {
        let row_h = match row {
            GridRow::Header(_) => 1,
            GridRow::Cards(_) => card_h,
        };
        if y + row_h > rect.y + rect.height {
            break;
        }
        match row {
            GridRow::Header(key) => {
                let line = Line::from(Span::raw(format!("  {key}")).style(
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::BOLD),
                ));
                frame.render_widget(
                    Paragraph::new(line),
                    Rect::new(rect.x, y, rect.width, 1),
                );
            }
            GridRow::Cards(idxs) => {
                let hl = tui.highlighted_card();
                for (k, &card_i) in idxs.iter().enumerate() {
                    let crect = Rect::new(
                        rect.x + (k as u16) * card_w,
                        y,
                        card_w,
                        card_h,
                    );
                    tui.card_rects.push((crect, card_i));
                    render_card(frame, tui, crect, card_i, Some(card_i) == hl);
                }
            }
        }
        y += row_h;
    }
}

fn render_card(
    frame: &mut Frame,
    tui: &mut Tui,
    rect: Rect,
    card_idx: usize,
    selected: bool,
) {
    // Extract the card data first: the thumb cache lookup below takes
    // `&mut tui` and must not overlap a borrow of `tui.tabs`.
    // CardMeta is Copy, so the whole card copies out.
    let card: CardMeta = tui.active_tab().cards[card_idx];
    let (id, nparams) = (card.id, card.params);
    let border_style = if selected {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::REVERSED)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let iw = rect.width.saturating_sub(2) as usize;
    // The title: up to two lines (a long name wraps at the inner
    // width). The first line is the block title on the top border
    // (centered, as before); a wrapped second line is painted as the
    // first inner row, so the content starts under it. The split is
    // the shared `tess_core::text` rule: `[name, ""]` when the name
    // fits one line (the empty second line is skipped, so one-line
    // names render exactly as before), both lines ≤ `iw` chars.
    let tlines = title_lines(card.name, iw);
    let title_extra = usize::from(!tlines[1].is_empty());
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(tlines[0].as_str());
    frame.render_widget(block, rect);
    if title_extra > 0 {
        frame.render_widget(
            Paragraph::new(tlines[1].clone()).alignment(Alignment::Center),
            Rect::new(rect.x + 1, rect.y + 1, iw as u16, 1),
        );
    }

    let ih = rect.height.saturating_sub(2) as usize;
    if iw == 0 || ih == 0 {
        return;
    }
    let has_params = nparams > 0;
    // Attribute rows: the symmetry line (group · lattice for periodic
    // cards; the declared translational character for the nonperiodic
    // world — never a bare "— · —"), then the schema summary line
    // wrapped over up to two rows, then "params: n" when parameterized.
    let attr_rows = 3 + usize::from(has_params);
    let content = ih.saturating_sub(title_extra);
    let thumb_rows = content.saturating_sub(attr_rows).max(1);

    // Thumbnail: the tiling at its default params, in its default
    // preview color mode (proto fallback for `Single`). Cached per
    // (id, params, size); the first page of a tab generates ≤ one
    // screenful of small previews, never the whole tab.
    let t = tui
        .app
        .registry()
        .get(id)
        .expect("card id is registered");
    let params = ParamSet::default_for(t.params());
    // The effective grid mode: the browse-grid override while one is
    // set, else this card's own default — with the `Single`→`Proto`
    // fallback applied, matching the previous behavior.
    let mode = tui
        .preview_mode
        .unwrap_or_else(|| t.default_color_mode())
        .preview_mode();
    // Ramp selection, mirroring the Render canvas's match: the fixed
    // rainbow-only palette was the same mode-blind hazard 2 the GUI
    // browse path had — every non-rainbow mode rendered rainbow thumbnails.
    let palette256: &[u8] = match mode {
        ColorMode::Gray => &tui.palette256_gray,
        ColorMode::PatternGray => &tui.palette256_pattern_gray,
        ColorMode::Role => &tui.palette256_role,
        ColorMode::Metatile => &tui.palette256_metatile,
        ColorMode::Orientation => &tui.palette256_orientation,
        ColorMode::Level => &tui.palette256_level,
        ColorMode::Orbit => &tui.palette256_orbit,
        _ => &tui.palette256,
    };
    let pv = tui.thumbs.get_or_generate(
        t,
        &params,
        palette256,
        iw as u32,
        thumb_rows as u32,
        mode,
    );
    let map = |c: u8| match c {
        raster::BORDER => Color::Indexed(tui.border256),
        raster::GAP => Color::Indexed(tui.gap256),
        c => Color::Indexed(c),
    };
    let buf = frame.buffer_mut();
    let thumb = &pv.thumb;
    for r in 0..thumb_rows.min(thumb.rows.len()) {
        for x in 0..iw.min(thumb.w as usize) {
            let (top, bot) = thumb.rows[r][x];
            let cell = &mut buf[Position {
                x: rect.x + 1 + x as u16,
                y: rect.y + 1 + title_extra as u16 + r as u16,
            }];
            cell.set_char('▀');
            cell.set_style(Style::default().fg(map(top)).bg(map(bot)));
        }
    }

    // Attribute lines below the thumbnail: the symmetry line, the
    // schema summary (or the description fragment for unclassified
    // cards), and "params: n" only for parameterized tilings.
    let y0 = rect.y + 1 + title_extra as u16 + thumb_rows as u16;
    if y0 + attr_rows as u16 <= rect.y + rect.height {
        let (line1, line2) = browse::attr_lines(&card);
        let dim = Style::default().fg(Color::Gray);
        let dimmer = Style::default().fg(Color::DarkGray);
        frame.render_widget(
            Paragraph::new(truncate(&line1, iw)).style(dim),
            Rect::new(rect.x + 1, y0, iw as u16, 1),
        );
        frame.render_widget(
            Paragraph::new(line2)
                .style(dimmer)
                .wrap(Wrap { trim: false }),
            Rect::new(rect.x + 1, y0 + 1, iw as u16, 2),
        );
        if has_params {
            frame.render_widget(
                Paragraph::new(truncate(&format!("params: {}", nparams), iw)).style(dim),
                Rect::new(rect.x + 1, y0 + 3, iw as u16, 1),
            );
        }
    }
}

fn render_status_browse(frame: &mut Frame, tui: &mut Tui, rect: Rect) {
    let status = match tui.mode {
        Mode::Search => format!(
            " search> {} │ {} match(es) · enter open · esc cancel · tab/1-9/0 switch",
            truncate(&tui.search, 24),
            tui.match_counts().iter().sum::<usize>()
        ),
        // The EXPERIMENTAL pane's own status line: the registry
        // status line (with its "tab i/n" denominator) belongs to
        // the card grid.
        _ if tui.exp_tab => format!(
            " ⚗ EXPERIMENTAL PANE · {} curated entries (unproven) │ curated postings — not a registry category │ arrows move · enter renders (canvas flags applied; the rest export-only per entry) · tab switches panes · / searches the catalog · q quit",
            crate::experimental::entries().len()
        ),
        _ => {
            let mode_hint = match tui.preview_mode {
                Some(m) => format!(" · mode {}", m.label()),
                None => String::new(),
            };
            format!(
                " {} (tab {}/{}) │ arrows/hjkl move · enter open · tab/1-9/0 tabs · pgup/pgdn/wheel scroll · +/- card size · c/d preview-mode{} · / search · q quit",
                tui.active_tab().category.label(),
                tui.tab_idx + 1,
                tui.tabs.len(),
                mode_hint
            )
        }
    };
    frame.render_widget(
        Paragraph::new(truncate(&status, rect.width as usize))
            .style(Style::default().fg(Color::DarkGray)),
        rect,
    );
}

// -------------------------------------------------------------------
// EXPERIMENTAL pane: the trailing pseudo-tab over crate::experimental
// -------------------------------------------------------------------

/// The curated entry pane: a single-column `[EXP] <id>` list (left)
/// and the highlighted entry's detail card (right) — title, id and
/// status, base tiling, the exact export command, provenance and
/// note, the per-entry caption split (the pane render fix: what the
/// raster carries — only the aperiodic pair — and the honest
/// export-only remainder), under a base-tiling thumbnail from the
/// shared thumb cache. The raster cannot draw the decorated flags
/// (strapwork bands, weaves and interlace have no raster twin), so
/// the canvas shows the plain base tiling plus the applied aperiodic
/// toggles while the detail card names every omitted layer per
/// entry — never a silent identity; the gallery renders under
/// `.scratch/experimental-tab/gallery/` are the visual artifacts.
/// Everything here is yellow-bordered and `[EXP]`-marked — nothing
/// in the pane reads as shipped surface.
fn render_exp_pane(frame: &mut Frame, tui: &mut Tui, rect: Rect) {
    // The card-grid hit rects belong to the browse grid: stale rects
    // must not swallow clicks while the pane is up.
    tui.card_rects.clear();
    let entries = crate::experimental::entries();
    if rect.width == 0 || rect.height == 0 {
        return;
    }
    // Empty state (a ruled drop can empty the table): render the
    // pane's one honest sentence instead of a blank screen, detail
    // panel suppressed. Strictly BEFORE the `entries.len() - 1`
    // scroll clamp below, which would underflow on an empty table.
    if entries.is_empty() {
        frame.render_widget(
            Paragraph::new(Text::from(Span::styled(
                crate::experimental::empty_state_line(),
                Style::default().fg(Color::Gray),
            )))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Yellow))
                    .title(" EXPERIMENTAL PANE · 0 curated entries "),
            ),
            rect,
        );
        return;
    }
    let list_w = 34u16.min(rect.width);
    let (list, detail) = if rect.width > list_w + 24 {
        (
            Rect::new(rect.x, rect.y, list_w, rect.height),
            Rect::new(
                rect.x + list_w,
                rect.y,
                rect.width - list_w,
                rect.height,
            ),
        )
    } else {
        (rect, Rect::ZERO)
    };
    // Keep the cursor row in view (single-column rows of height 1
    // inside the 2-row border).
    let visible = list.height.saturating_sub(2) as usize;
    if visible > 0 {
        if tui.exp_cursor < tui.exp_scroll {
            tui.exp_scroll = tui.exp_cursor;
        } else if tui.exp_cursor >= tui.exp_scroll + visible {
            tui.exp_scroll = tui.exp_cursor + 1 - visible;
        }
    }
    let off = tui.exp_scroll.min(entries.len() - 1);
    let lines: Vec<Line> = entries[off..]
        .iter()
        .enumerate()
        .map(|(k, e)| {
            let i = off + k;
            let sel = i == tui.exp_cursor;
            let style = if sel {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::REVERSED)
            } else {
                Style::default().fg(Color::Gray)
            };
            let row = format!("{} [EXP] {}", if sel { "▶" } else { " " }, e.id);
            Line::from(
                Span::raw(truncate(&row, list.width.saturating_sub(3) as usize)).style(style),
            )
        })
        .collect();
    frame.render_widget(
        Paragraph::new(Text::from(lines)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Yellow))
                .title(format!(" EXPERIMENTAL PANE · {} curated entries ", entries.len())),
        ),
        list,
    );
    if detail.width == 0 {
        return;
    }
    let e = &entries[tui.exp_cursor.min(entries.len() - 1)];
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow))
        .title(" unproven design configuration ");
    let inner = block.inner(detail);
    frame.render_widget(block, detail);
    let iw = inner.width as usize;
    let ih = inner.height as usize;
    if iw < 4 || ih < 4 {
        return;
    }
    // Top: the base tiling's thumbnail (the raster's honest share of
    // the design); bottom: the metadata, wrapped.
    let thumb_h = (inner.height / 2).clamp(3, ih.saturating_sub(5).max(3) as u16);
    let t = tui
        .app
        .registry()
        .get(e.tiling)
        .expect("entry tiling is registered");
    // The thumbnail renders the entry's ACTUAL configuration (the
    // 2026-12-06 consolidation): the `--param` overrides resolved
    // against the carrier's specs; a named error falls back to the
    // card defaults HERE (the open/walk path captions the error — the
    // thumbnail never blocks on it). The params ride the thumb cache
    // key, so an override never collides with a default-keyed entry.
    let params = crate::experimental::pane_params(t, e.flags)
        .unwrap_or_else(|_| ParamSet::default_for(t.params()));
    let mode = tui
        .preview_mode
        .unwrap_or_else(|| t.default_color_mode())
        .preview_mode();
    let palette256: &[u8] = match mode {
        ColorMode::Gray => &tui.palette256_gray,
        ColorMode::PatternGray => &tui.palette256_pattern_gray,
        ColorMode::Role => &tui.palette256_role,
        ColorMode::Metatile => &tui.palette256_metatile,
        ColorMode::Orientation => &tui.palette256_orientation,
        ColorMode::Level => &tui.palette256_level,
        ColorMode::Orbit => &tui.palette256_orbit,
        _ => &tui.palette256,
    };
    let pv = tui.thumbs.get_or_generate(
        t,
        &params,
        palette256,
        iw.max(1) as u32,
        thumb_h as u32,
        mode,
    );
    let map = |c: u8| match c {
        raster::BORDER => Color::Indexed(tui.border256),
        raster::GAP => Color::Indexed(tui.gap256),
        c => Color::Indexed(c),
    };
    let buf = frame.buffer_mut();
    let thumb = &pv.thumb;
    for r in 0..(thumb_h as usize).min(thumb.rows.len()) {
        for x in 0..iw.min(thumb.w as usize) {
            let (top, bot) = thumb.rows[r][x];
            let cell = &mut buf[Position {
                x: inner.x + x as u16,
                y: inner.y + r as u16,
            }];
            cell.set_char('▀');
            cell.set_style(Style::default().fg(map(top)).bg(map(bot)));
        }
    }
    let dim = Style::default().fg(Color::Gray);
    let dimmer = Style::default().fg(Color::DarkGray);
    let yellow = Style::default().fg(Color::Yellow);
    let bold = Style::default()
        .fg(Color::Yellow)
        .add_modifier(Modifier::BOLD);
    let mut lines = vec![
        Line::from(Span::styled(e.title, bold)),
        Line::from(Span::raw(format!("id: {} · status: {}", e.id, e.status))).style(dim),
        Line::from(Span::raw(format!("base tiling: {}", e.tiling))).style(dim),
        Line::from(vec![
            Span::styled("export: ", bold),
            Span::raw(crate::experimental::command_line(e)),
        ]),
        Line::from(Span::raw(format!("provenance: {}", e.provenance))).style(dim),
        Line::from(Span::raw(format!("origin: {}", e.origin))).style(dim),
        Line::from(Span::raw(e.note)).style(dim),
    ];
    // The pane render fix — the per-entry caption split (shared with
    // the GUI, one source): the flags this raster carries on top of
    // the base tiling, and the honest export-only remainder. Never the
    // old blanket "SVG-export-only" line, which read identically for
    // every entry.
    let (applied, omitted) = crate::experimental::pane_caption_lines(
        e.flags,
        tess_core::experimental::PaneSurface::Tui,
    );
    lines.push(Line::from(Span::styled(applied, yellow)));
    if let Some(omitted) = omitted {
        lines.push(Line::from(Span::raw(omitted)).style(dimmer));
    }
    // The `--param` failure caption: the last open/walk's named error
    // (unknown id / bad value). The pane captions it, never renders a
    // silent subset; cleared on pane exit and on cursor moves (see
    // `exp_param_err`).
    if let Some(err) = &tui.exp_param_err {
        lines.push(Line::from(Span::styled(
            format!("param error: {err}"),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));
    }
    let text = Text::from(lines);
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: false }),
        Rect::new(
            inner.x,
            inner.y + thumb_h,
            inner.width,
            ih.saturating_sub(thumb_h as usize) as u16,
        ),
    );
}

// -------------------------------------------------------------------
// Render mode: [full-area canvas] / [params strip] / [status bar]
// -------------------------------------------------------------------

fn render_render_view(frame: &mut Frame, tui: &mut Tui, area: Rect) {
    let specs = tui.app.tiling().params();
    let strip_h = if tui.params_open {
        (specs.len() as u16).saturating_add(2).max(3)
    } else {
        0
    };
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(1),
            Constraint::Length(strip_h),
            Constraint::Length(1),
        ])
        .split(area);
    let canvas = outer[0];
    let (w, h) = (canvas.width as u32, canvas.height as u32);
    tui.canvas_size = (w, h);

    // Generate the tiling for the full-area view; raster at 1 cell =
    // 1 px (a space glyph shows only its background, so the pixel
    // color goes to `bg`).
    let result = tui.app.result(w, h);
    if w > 0 && h > 0 {
        if let Some(msg) = result.message {
            frame.render_widget(
                Paragraph::new(msg.to_string())
                    .style(Style::default().fg(Color::Red))
                    .alignment(Alignment::Center),
                canvas,
            );
        } else {
            let bbox = tui.app.viewport.world_bbox(w, h);
            let palette256: &[u8] = match tui.app.color_mode {
                ColorMode::Gray => &tui.palette256_gray,
                ColorMode::PatternGray => &tui.palette256_pattern_gray,
                ColorMode::Role => &tui.palette256_role,
                ColorMode::Metatile => &tui.palette256_metatile,
                ColorMode::Orientation => &tui.palette256_orientation,
                ColorMode::Level => &tui.palette256_level,
        ColorMode::Orbit => &tui.palette256_orbit,
                _ => &tui.palette256,
            };
            // Landing B canvas toggles: `f` threads the ramp's highlight
            // twin (reflected tiles paint through it), `o` marks the
            // aperiodic family cards' large tiles (grout cells of their
            // boundary read raster::OUTLINE). Both off ⇒ both `None` ⇒
            // byte-identical to the pre-Landing-B raster.
            let r = raster::raster_aperiodic(
                &result.tiles,
                &bbox,
                w,
                h,
                tui.app.color_mode,
                palette256,
                tui.highlight_reflected.then(|| tui.twin256_for(tui.app.color_mode)),
                tui.large_tile_outline
                    .then_some(&tess_core::svg::large_tile_outlined as &dyn Fn(&_) -> bool),
            );
            let buf = frame.buffer_mut();
            for sy in 0..h {
                for sx in 0..w {
                    let px = match r.at(sx, sy) {
                        raster::BORDER => Color::Indexed(tui.border256),
                        raster::GAP => Color::Indexed(tui.gap256),
                        raster::OUTLINE => Color::Indexed(tui.outline256),
                        c => Color::Indexed(c),
                    };
                    let cell = &mut buf[Position {
                        x: canvas.x + sx as u16,
                        y: canvas.y + sy as u16,
                    }];
                    cell.set_char(' ');
                    cell.set_style(Style::default().fg(px).bg(px));
                }
            }
        }
    }

    if tui.params_open {
        render_params_strip(frame, tui, outer[1]);
    }

    let t = tui.app.tiling();
    // Active Landing B canvas toggles show in the status line (off adds
    // nothing, keeping the line's pre-Landing-B bytes intact).
    let mut aperiodic_flags = String::new();
    if tui.highlight_reflected {
        aperiodic_flags.push_str(" · f:reflect-hl");
    }
    if tui.large_tile_outline {
        aperiodic_flags.push_str(" · o:large-outline");
    }
    if tui.tile_marks {
        aperiodic_flags.push_str(" · m:tile-marks");
    }
    if tui.prototile_insets {
        aperiodic_flags.push_str(" · i:prototile-insets");
    }
    let exp_prefix = match tui.exp_render {
        Some(i) => {
            let mut s = format!(
                "[EXPERIMENTAL {}] ",
                crate::experimental::entries()[i].id
            );
            // The `--param` failure rides the marker: this status line
            // is the TUI's only surface while Render is open (the pane
            // detail card is hidden), and a named param error is never
            // a silent subset.
            if let Some(err) = &tui.exp_param_err {
                s.push_str(&format!("param error: {err} · "));
            }
            s
        }
        None => String::new(),
    };
    let walk_hint = if tui.exp_render.is_some() {
        " ←/→ prev/next entry"
    } else {
        " ←/→ prev/next"
    };
    let status = format!(
        " {}{} [{}] · {} · tiles {}{} │ esc back{} · hjkl pan · +/- zoom · c/d color cycle/reset · f/o/m/i aperiodic toggles · r reset · p params",
        exp_prefix,
        t.name(),
        t.id(),
        result.symmetry.group,
        result.tiles.len(),
        aperiodic_flags,
        walk_hint,
    );
    frame.render_widget(
        Paragraph::new(truncate(&status, outer[2].width as usize))
            .style(Style::default().fg(Color::DarkGray)),
        outer[2],
    );
}

fn render_params_strip(frame: &mut Frame, tui: &mut Tui, rect: Rect) {
    let t = tui.app.tiling();
    let w = rect.width.saturating_sub(2) as usize;
    let max_lines = rect.height.saturating_sub(2) as usize;
    let lines: Vec<Line> = t
        .params()
        .iter()
        .enumerate()
        .take(max_lines)
        .map(|(i, spec)| {
            let v = tui
                .app
                .param_value(spec.id)
                .map(|v| v.display())
                .unwrap_or_else(|| spec.default_value().display());
            let cursor = i == tui.app.param_cursor;
            let marker = if cursor { "▶ " } else { "  " };
            let style = if cursor {
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Gray)
            };
            Line::from(truncate(&format!("{}{} = {}", marker, spec.label, v), w)).style(style)
        })
        .collect();
    frame.render_widget(
        Paragraph::new(Text::from(lines)).block(
            Block::default()
                .title(" params (p/esc close) ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        ),
        rect,
    );
}

#[cfg(test)]
mod tests {
    use std::sync::OnceLock;

    use super::*;
    use ratatui::backend::TestBackend;

    /// Shared, process-wide browse-tabs fixture: built once per test
    /// binary and reused by every test that needs the browser model.
    /// The tabs are pure (registry + classification, no test state),
    /// so sharing is behavior-identical to each test rebuilding them
    /// (the expensive ~10 s `browse_tabs_with` copy).
    static SHARED_TABS: OnceLock<Vec<Tab>> = OnceLock::new();

    fn shared_tabs() -> &'static Vec<Tab> {
        SHARED_TABS.get_or_init(|| {
            // PERF (M312, test-only): the M304 process-level shared
            // registry (one build per test binary) instead of a fresh
            // ~158 s build; the tabs are pure over the registry.
            browse::browse_tabs_with(
                crate::export_registry(),
                tess_tilings::classification,
            )
        })
    }

    /// A fresh [`Tui`] with the shared tabs fixture, mirroring
    /// `Tui::new()`'s field initialization exactly (the registry, the
    /// cursors/scroll, the thumbs cache, the palettes, and the dirty
    /// flag are all rebuilt per test, exactly as `new()` does).
    /// Private-field access is fine: these tests are a child module of
    /// `app_ui`.
    fn fresh_tui() -> Tui {
        // Review R3 (test-only): clone the process-wide shared registry
        // — `crate::export_registry()`, the M304 `OnceLock<Registry>`
        // fixture the shared tabs fixture above is built from — instead
        // of a fresh full-registry build per call (~47 s wall in debug;
        // `Registry` is `Clone` over `Arc<dyn Tiling>`, so the clone is
        // a cheap shallow copy). Deliberately NOT a second `OnceLock`
        // here: the main.rs/thumb.rs/experimental.rs tests still
        // populate `export_registry`'s cache in this same test binary,
        // so a separate static would build the registry twice.
        let registry = crate::export_registry().clone();
        // Rebuild the tabs from the shared fixture: cheap (one
        // `Vec<CardMeta>` clone per tab; `CardMeta` is `Copy` and the
        // `TilingCategory` is `Copy`, but `Tab` itself is not `Clone`).
        let tabs: Vec<Tab> = shared_tabs()
            .iter()
            .map(|t| Tab {
                category: t.category,
                cards: t.cards.clone(),
            })
            .collect();
        let palette256: Vec<u8> = paint::PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_gray: Vec<u8> = paint::GRAY_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_pattern_gray: Vec<u8> = paint::PATTERN_GRAY_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_role: Vec<u8> = paint::ROLE_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_metatile: Vec<u8> = paint::METATILE_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_orientation: Vec<u8> = paint::ORIENTATION_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_level: Vec<u8> = paint::LEVEL_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let palette256_orbit: Vec<u8> = paint::ORBIT_PALETTE
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect();
        let twin256: [Vec<u8>; 8] = [
            paint::reflected_palette_256(paint::palette_for(ColorMode::Pattern)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Gray)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::PatternGray)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Role)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Metatile)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Orientation)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Level)),
            paint::reflected_palette_256(paint::palette_for(ColorMode::Orbit)),
        ];
        let outline256 = paint::rgb_to_256(0xFF7A1A);
        Tui {
            app: App::new(registry, 8.0),
            tabs,
            tab_idx: 0,
            exp_tab: false,
            exp_cursor: 0,
            exp_scroll: 0,
            exp_render: None,
            exp_param_err: None,
            cursors: [0; TilingCategory::ALL.len()],
            scroll: [0; TilingCategory::ALL.len()],
            mode: Mode::Browse,
            search: String::new(),
            params_open: false,
            palette256,
            palette256_gray,
            palette256_pattern_gray,
            palette256_role,
            palette256_metatile,
            palette256_orientation,
            palette256_level,
            palette256_orbit,
            twin256,
            outline256,
            highlight_reflected: false,
            large_tile_outline: false,
            tile_marks: false,
            prototile_insets: false,
            border256: paint::rgb_to_256(paint::BORDER),
            gap256: 124,
            canvas_size: (0, 0),
            grid_cols: 1,
            grid_rows: 1,
            thumbs: thumb::CardCache::new(),
            preview_mode: None,
            dirty: true,
            tab_rects: Vec::new(),
            card_rects: Vec::new(),
            card_w: TARGET_CARD_W,
            last_highlighted: (0, None),
        }
    }

    /// Count cells with the given symbol across the whole buffer.
    fn count_symbol(terminal: &Terminal<TestBackend>, sym: &str) -> usize {
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .filter(|c| c.symbol() == sym)
            .count()
    }

    /// Whole-buffer text with newlines per row (for substring checks).
    fn buffer_text(terminal: &Terminal<TestBackend>) -> String {
        let buf = terminal.backend().buffer();
        let w = buf.area.width as usize;
        let mut s = String::new();
        for (i, c) in buf.content.iter().enumerate() {
            if i > 0 && i % w == 0 {
                s.push('\n');
            }
            s.push_str(c.symbol());
        }
        s
    }

    fn key(tui: &mut Tui, code: KeyCode) {
        assert!(tui.handle_key(code, KeyModifiers::NONE));
    }

    // ---- browse model × real registry ------------------------------

    #[test]
    fn registry_tabs_classify_every_tiling_once() {
        let tui = Tui::new();
        assert_eq!(tui.tabs.len(), 12, "one tab per TilingCategory::ALL entry");
        // Multi-tab membership (M76): a tiling appears in its primary
        // tab plus every secondary tab, so the tab sizes sum to the
        // membership census of the registry-wide census constants.
        let total: usize = tui.tabs.iter().map(|t| t.cards.len()).sum();
        assert_eq!(
            total,
            tess_tilings::census::TAB_MEMBERSHIPS,
            "tab sizes must sum to the census membership count"
        );
        let counts: Vec<usize> = tui.tabs.iter().map(|t| t.cards.len()).collect();
        assert_eq!(counts, tess_tilings::census::PER_TAB_SIZES.to_vec());
    }

    /// Gate (a) of the M254 re-home, at the registry level: the card's
    /// own `Tiling::category()` reports the new variant, `ALL` carries
    /// that variant in exactly one slot (last, right after
    /// `Nonperiodic`), exactly one browse tab claims the card — and the
    /// FAMILY claim is untouched (this is a tab move, not a
    /// registration or family change).
    #[test]
    fn rosette_transform_penrose_classifies_experimental_exactly_once() {
        // PERF (M312, test-only): M304 shared registry, not a fresh build.
        let registry = crate::export_registry();
        let tiling = registry
            .get("rosette-transform-penrose")
            .expect("the re-homed card stays registered (249 built-ins)");
        assert_eq!(tiling.category(), TilingCategory::Experimental);
        assert_eq!(tiling.category().label(), "Experimental");
        let slots: Vec<usize> = TilingCategory::ALL
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == TilingCategory::Experimental)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(slots, vec![11], "one ALL slot, the last one");
        assert_eq!(
            TilingCategory::ALL[10],
            TilingCategory::Nonperiodic,
            "the staging tab was appended after Nonperiodic"
        );
        let tabs = browse::browse_tabs_with(&registry, tess_tilings::classification);
        let homes: Vec<TilingCategory> = tabs
            .iter()
            .filter(|t| t.cards.iter().any(|c| c.id == "rosette-transform-penrose"))
            .map(|t| t.category)
            .collect();
        assert_eq!(
            homes,
            vec![TilingCategory::Experimental],
            "exactly one tab holds the card (no secondary memberships)"
        );
        assert!(
            tess_tilings::classification("rosette-transform-penrose")
                .families
                .contains(&"Islamic"),
            "the re-home is a tab move, not a family change"
        );
    }

    /// Gate (b): the new tab's contents and the tab the card left —
    /// `Experimental` is exactly the ten uniform star cards (wave 1:
    /// dodecagonal, octagonal, hexagram; wave 2: square-hexagon,
    /// tri-star; wave 3: the two {12/5} dodecagram forms; wave 4: the
    /// three 8*π/12 heavy-star forms) plus the re-homed Penrose rosette,
    /// the Fig. 3.42d Ammann–Beenker rosette and the periodic
    /// trihexagonal 3.6.3.6 rosette (registry order), the
    /// Quasiperiodic tab no longer lists the Penrose rosette and drops
    /// to 23.
    #[test]
    fn experimental_tab_houses_the_rehomed_rosette_card() {
        let tui = Tui::new();
        assert_eq!(tui.tabs.len(), TilingCategory::ALL.len());
        let exp = &tui.tabs[11];
        assert_eq!(exp.category, TilingCategory::Experimental);
        let ids: Vec<&str> = exp.cards.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "star-dodecagonal",
                "star-octagonal",
                "hexagram-hexagon-triangle",
                "star-square-hexagon",
                "tristar-dodecagonal",
                "dodecagram-triangle",
                "dodecagram-triangle-square-hexagon",
                "heavy-star-square-triangle",
                "heavy-star-tetrastar-triangle",
                "heavy-star-octagon-square-triangle",
                "ah-oct-sp-cb-50-70",
                "ah-oct-sp-tri-50-70-50p0001",
                "rosette-transform-penrose",
                "rosette-transform-ammann-beenker",
                "rosette-transform-trihexagonal",
            ]
        );
        let qp = &tui.tabs[TilingCategory::ALL
            .iter()
            .position(|c| *c == TilingCategory::Quasiperiodic)
            .unwrap()];
        assert!(
            !qp.cards.iter().any(|c| c.id == "rosette-transform-penrose"),
            "the Quasiperiodic tab must no longer list the re-homed card"
        );
        assert_eq!(qp.cards.len(), 23, "Quasiperiodic 24 - 1");
    }

    /// Gate (c): the rendered tab bar covers every `ALL` entry in
    /// `ALL` order — twelve registry pills, each carrying its live card
    /// count — and the marked EXPERIMENTAL pane trails behind them (at
    /// position `tabs.len()`), never in place of a registry tab.
    #[test]
    fn tab_bar_covers_the_twelve_registry_tabs_then_the_pane() {
        let mut term = Terminal::new(TestBackend::new(246, 30)).unwrap();
        let mut tui = Tui::new();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        let row0 = text.lines().next().unwrap();
        assert_eq!(tui.tabs.len(), 12);
        assert_eq!(tui.tab_rects.len(), 13, "twelve tabs + the pane");
        let mut after = 0usize;
        for (i, tab) in tui.tabs.iter().enumerate() {
            assert_eq!(tab.category, TilingCategory::ALL[i], "ALL order");
            let pill = format!("{} ({})", tab.category.label(), tab.cards.len());
            let at = row0
                .find(&pill)
                .unwrap_or_else(|| panic!("tab bar missing {pill}: {row0}"));
            assert!(
                at >= after,
                "pills out of ALL order: {pill} at {at}, previous ended {after}: {row0}"
            );
            after = at + pill.len();
        }
        let pane = format!("EXPERIMENTAL PANE ({})", crate::experimental::entries().len());
        let pane_at = row0
            .find(pane.as_str())
            .unwrap_or_else(|| panic!("the EXPERIMENTAL PANE pill must trail the tabs: {row0}"));
        assert!(
            pane_at > after,
            "the pane trails the twelfth registry tab: {row0}"
        );
    }

    #[test]
    fn wallpaper_tab_sorted_by_crystal_system_then_group() {
        let tui = fresh_tui();
        let wall = &tui.tabs[3];
        assert_eq!(wall.category, TilingCategory::Wallpaper);
        let keys: Vec<&'static str> = wall
            .cards
            .iter()
            .map(|c| browse::section_key(TilingCategory::Wallpaper, c))
            .collect();
        // Section (conventional crystal-system) rank is non-decreasing
        // along the tab — the sort key is the wallpaper group's
        // conventional lattice, not the representative's measured
        // lattice (a p1 card on a centered-rectangular cell still
        // displays under oblique).
        let ranks: Vec<u8> = wall
            .cards
            .iter()
            .map(|c| {
                section_rank(browse::section_key(TilingCategory::Wallpaper, c))
            })
            .collect();
        assert!(
            ranks.windows(2).all(|w| w[0] <= w[1]),
            "section rank must be non-decreasing: {ranks:?}"
        );
        // Sections appear in first-appearance order: oblique,
        // rectangular, centered, square, hexagonal.
        let mut seen: Vec<&'static str> = Vec::new();
        for &k in &keys {
            if !k.is_empty() && !seen.contains(&k) {
                seen.push(k);
            }
        }
        assert_eq!(
            seen,
            vec!["oblique", "rectangular", "centered", "square", "hexagonal"],
            "sections must appear in crystal-system order"
        );
    }

    /// The crystal-system rank of a Wallpaper section key (mirrors the
    /// conventional-lattice display order).
    fn section_rank(key: &'static str) -> u8 {
        match key {
            "oblique" => 0,
            "rectangular" => 1,
            "centered" => 2,
            "square" => 3,
            "hexagonal" => 4,
            _ => 9,
        }
    }

    // ---- tab bar ----------------------------------------------------

    #[test]
    fn tab_bar_shows_all_categories_with_counts() {
        // Width: every pill is " {label} ({count}) ", so the twelve
        // registry tabs run 219 columns and the trailing EXPERIMENTAL
        // PANE pill takes the row to 243. The old 200 columns already
        // cut the pane (the eleven tabs ended at 201); the M254 staging
        // pill spans columns 202-219, so it was invisible there — 246
        // keeps the whole row, pane included, on screen.
        let mut term = Terminal::new(TestBackend::new(246, 30)).unwrap();
        let mut tui = Tui::new();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        let row0 = text.lines().next().unwrap();
        for (label, n) in [
            ("Uniform", 12),
("Two-Uniform", 20),
            ("Duals & variants", 112),
            ("Wallpaper", 17),
("Pentagon Types", 15),
("Isohedral", 81),
("Islamic", 55),
            ("Bonds & dissections", 8),
            ("Quasiperiodic", 23),
            ("Aperiodic", 6),
            ("Nonperiodic", 25),
            ("Experimental", 15),
        ] {
            assert!(
                row0.contains(&format!("{} ({n})", label)),
                "tab bar missing {label} ({n}): {row0}"
            );
        }
    }

    // ---- card grid ----------------------------------------------------

    #[test]
    fn grid_paints_wallpaper_cards_and_sections() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        key(&mut tui, KeyCode::Char('4')); // Wallpaper tab
        term.draw(|f| render(f, &mut tui)).unwrap();
        let mut text = buffer_text(&term);
        // First card name painted.
        assert!(
            text.contains(tui.tabs[3].cards[0].name),
            "first wallpaper card name missing"
        );
        // The catalog note opens the tab. Since M85 all 17 groups are
        // represented, it reports the completed catalog; the header is
        // a single-line row that truncates, so pin the truncation-proof
        // prefix.
        assert!(
            text.contains("complete catalog: all 17 wallpaper groups"),
            "wallpaper catalog note missing: {text}"
        );
        assert!(
            count_symbol(&term, "▀") > 100,
            "card thumbnails not painted"
        );
        // Section headers: scroll through the whole tab and collect
        // the distinct headers in first-appearance order.
        let mut seen: Vec<&str> = Vec::new();
        for _ in 0..12 {
            for h in ["oblique", "rectangular", "centered", "square", "hexagonal"] {
                if text.contains(h) && !seen.contains(&h) {
                    seen.push(h);
                }
            }
            key(&mut tui, KeyCode::PageDown);
            term.draw(|f| render(f, &mut tui)).unwrap();
            text = buffer_text(&term);
        }
        assert_eq!(
            seen,
            vec!["oblique", "rectangular", "centered", "square", "hexagonal"],
            "wallpaper sections must appear in crystal-system order"
        );
    }

    /// The Laves tab's grid plan is driven entirely by tess-core's
    /// `section_key` — the TUI holds no section-key logic of its own
    /// (the same wiring as the Wallpaper tab). The plan's header rows
    /// must equal the distinct non-empty keys tess-core reports for
    /// the Laves cards, in first-appearance order, and the tab must
    /// never pick up the Wallpaper-only catalog note.
    ///
    /// Note the honest state at this checkout: tess-core's section_key
    /// extension to the Laves tab lands in a separate tess-core/tess-gui
    /// landing (the Laves tab returns `""` until it lands). This pin
    /// therefore asserts the contract, not the keys — at HEAD it pins
    /// zero headers, and the moment the extension lands it pins the
    /// three contiguous runs in order (11 band / 81 isohedral variants /
    /// 20 2-uniform duals) with zero TUI-side changes.
    #[test]
    fn laves_grid_plan_surfaces_tess_core_section_keys() {
        let tabs = shared_tabs();
        let lv = tabs
            .iter()
            .find(|t| t.category == TilingCategory::Laves)
            .unwrap();
        // Expected headers: distinct non-empty section_key values for
        // the Laves cards, in first-appearance order.
        let mut expected: Vec<&'static str> = Vec::new();
        for c in &lv.cards {
            let k = browse::section_key(TilingCategory::Laves, c);
            if !k.is_empty() && !expected.contains(&k) {
                expected.push(k);
            }
        }
        let visible: Vec<usize> = (0..lv.cards.len()).collect();
        let plan = plan_grid_rows(lv, &visible, 2);
        // Card-row integrity: the plan must carry every Laves card in
        // order, regardless of how many header rows it opens.
        let carried: Vec<usize> = plan
            .iter()
            .filter_map(|r| match r {
                GridRow::Cards(idxs) => Some(idxs.iter().copied()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(
            carried, visible,
            "plan must carry every Laves card in order, in card rows"
        );
        let headers: Vec<String> = plan
            .iter()
            .filter_map(|r| match r {
                GridRow::Header(k) => Some(k.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            headers,
            expected,
            "Laves grid plan must render exactly the headers tess-core reports"
        );
        // The Wallpaper-only catalog note must not leak onto the Laves tab.
        assert!(
            !headers.iter().any(|h| h.contains("catalog")),
            "Laves tab must not render the Wallpaper catalog note: {headers:?}"
        );
    }

    /// Contract pin for the Islamic tab (D3): the grid plan for the
    /// Islamic tab surfaces exactly the section headers tess-core's
    /// `section_key` derives for the Islamic cards (in first-appearance
    /// order), and the card rows stay intact. The derivation is id-free
    /// (declared construction facts), so the pin asserts the live
    /// partition: the 30 on-tab cards form four contiguous runs —
    /// §1 Classic compositions / §2 Girih tiles / §3 Hankin
    /// constructions / §4 Najm templates.
    #[test]
    fn islamic_grid_plan_surfaces_tess_core_section_keys() {
        let tabs = shared_tabs();
        let isl = tabs
            .iter()
            .find(|t| t.category == TilingCategory::Islamic)
            .unwrap();
        // Expected headers: distinct non-empty section_key values for
        // the Islamic cards, in first-appearance order.
        let mut expected: Vec<&'static str> = Vec::new();
        for c in &isl.cards {
            let k = browse::section_key(TilingCategory::Islamic, c);
            if !k.is_empty() && !expected.contains(&k) {
                expected.push(k);
            }
        }
        let visible: Vec<usize> = (0..isl.cards.len()).collect();
        let plan = plan_grid_rows(isl, &visible, 2);
        // Card-row integrity: the plan must carry every Islamic card in
        // order, regardless of how many header rows it opens.
        let carried: Vec<usize> = plan
            .iter()
            .filter_map(|r| match r {
                GridRow::Cards(idxs) => Some(idxs.iter().copied()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(
            carried, visible,
            "plan must carry every Islamic card in order, in card rows"
        );
        let headers: Vec<String> = plan
            .iter()
            .filter_map(|r| match r {
                GridRow::Header(k) => Some(k.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            headers,
            expected,
            "Islamic grid plan must render exactly the headers tess-core reports"
        );
        // The distinct section keys are the four on-tab §-sections, in
        // first-appearance order (the Andritz section has no on-tab
        // member, so it never appears).
        assert_eq!(
            expected,
            vec![
                "§1 — Classic compositions",
                "§2 — Girih tiles",
                "§3 — Hankin constructions",
                "§4 — Najm templates",
            ],
            "the Islamic tab sections are the four on-tab §-sections in first-appearance order"
        );
        // The Wallpaper-only catalog note must not leak onto the
        // Islamic tab.
        assert!(
            !headers.iter().any(|h| h.contains("catalog")),
            "Islamic tab must not render the Wallpaper catalog note: {headers:?}"
        );
    }

    /// Painted-grid mirror of the Wallpaper header test
    /// for the Laves tab: the grid paints Laves cards headlessly, never
    /// the Wallpaper-only catalog note, and every painted header is a
    /// key tess-core's section_key reports for the Laves tab.
    #[test]
    fn grid_paints_laves_cards_and_sections() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        key(&mut tui, KeyCode::Char('3')); // Laves tab
        assert_eq!(tui.tab_idx, 2);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let mut text = buffer_text(&term);
        // First card name painted.
        assert!(
            text.contains(tui.tabs[2].cards[0].name),
            "first Laves card name missing"
        );
        assert!(
            count_symbol(&term, "\u{2580}") > 100,
            "Laves card thumbnails not painted"
        );
        // The Wallpaper-only catalog note must not leak onto the Laves tab.
        assert!(
            !text.contains("complete catalog"),
            "Laves tab must not show the Wallpaper catalog note"
        );
        // Scroll through the whole tab collecting painted headers;
        // every painted header must be a key tess-core reports for the
        // Laves tab (at this checkout that set is empty; after the
        // tess-core Laves extension lands it is the rank-band trio).
        let tabs = shared_tabs();
        let lv = &tabs[2];
        let mut expected: Vec<&'static str> = Vec::new();
        for c in &lv.cards {
            let k = browse::section_key(TilingCategory::Laves, c);
            if !k.is_empty() && !expected.contains(&k) {
                expected.push(k);
            }
        }
        let mut seen: Vec<&str> = Vec::new();
        // Single-row steps (Down auto-scrolls the cursor into view): at
        // 112 cards a PageDown stride can hop a section header across
        // the page boundary; one row at a time paints every header.
        for _ in 0..140 {
            for h in expected.iter().copied().chain(["isohedral variants", "2-uniform duals", "self-dual regulars & Catalan duals"]) {
                if text.contains(h) && !seen.contains(&h) {
                    seen.push(h);
                }
            }
            key(&mut tui, KeyCode::Down);
            term.draw(|f| render(f, &mut tui)).unwrap();
            text = buffer_text(&term);
        }
        assert_eq!(
            seen, expected,
            "painted Laves headers must equal the keys tess-core reports"
        );
    }

    #[test]
    fn tab_switch_keeps_per_tab_cursor_and_scroll() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Right); // Uniform cursor → 1
        assert_eq!(tui.cursors[0], 1);
        key(&mut tui, KeyCode::Tab); // → Two-Uniform
        assert_eq!(tui.tab_idx, 1);
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.cursors[1], 1);
        key(&mut tui, KeyCode::BackTab); // → Uniform again
        assert_eq!(tui.tab_idx, 0);
        assert_eq!(tui.cursors[0], 1, "Uniform cursor remembered");
        assert_eq!(tui.cursors[1], 1, "Two-Uniform cursor remembered");
        // Number keys jump.
        key(&mut tui, KeyCode::Char('6'));
        assert_eq!(tui.tab_idx, 5);
        key(&mut tui, KeyCode::Char('0'));
        assert_eq!(tui.tab_idx, 9);
        // Wrap both ways (twelve registry tabs plus the trailing
        // EXPERIMENTAL pane: Aperiodic is digit-jump '0' = index 9,
        // Tab walks on to Nonperiodic at index 10, then to the
        // Experimental staging tab at index 11, then to the
        // EXPERIMENTAL pane, then wraps to Uniform — and BackTab
        // wraps to the pane from Uniform).
        key(&mut tui, KeyCode::Tab);
        assert_eq!(tui.tab_idx, 10);
        assert!(!tui.exp_tab);
        key(&mut tui, KeyCode::Tab);
        assert_eq!(tui.tab_idx, 11);
        assert!(
            !tui.exp_tab,
            "the Experimental registry tab follows Nonperiodic"
        );
        assert_eq!(
            tui.tabs[11].category,
            TilingCategory::Experimental,
            "index 11 is the staging tab"
        );
        key(&mut tui, KeyCode::Tab);
        assert!(tui.exp_tab, "the EXPERIMENTAL pane follows Experimental");
        key(&mut tui, KeyCode::Tab);
        assert_eq!(tui.tab_idx, 0);
        assert!(!tui.exp_tab, "wrapping past the pane returns to Uniform");
        key(&mut tui, KeyCode::BackTab);
        assert!(tui.exp_tab, "BackTab wraps to the EXPERIMENTAL pane");
        key(&mut tui, KeyCode::BackTab);
        assert_eq!(tui.tab_idx, 11);
        assert!(!tui.exp_tab);
    }

    #[test]
    fn cursor_moves_wrap_and_autoscroll() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let n = tui.tabs[0].cards.len();
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.cursors[0], 1);
        // Walk to the last card of the tab.
        for _ in 1..(n - 1) {
            key(&mut tui, KeyCode::Right);
        }
        assert_eq!(tui.cursors[0], n - 1, "cursor at the last card");
        // The grid auto-scrolls so the cursor stays in view.
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(tui.scroll[0] > 0, "grid should auto-scroll to the cursor");
        let last_name = tui.tabs[0].cards[n - 1].name;
        let text = buffer_text(&term);
        // Card titles are two-line: compare against the same split the
        // renderer uses (line 1, and line 2 when the name wraps — the
        // shared split's second line is empty for one-line names).
        for line in title_lines(last_name, 31) {
            if line.is_empty() {
                continue;
            }
            assert!(
                text.contains(&line),
                "cursor card title line {line:?} should be visible after auto-scroll"
            );
        }
        // Wrapping within the tab: last → 0 → last.
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.cursors[0], 0, "cursor wraps within the tab");
        key(&mut tui, KeyCode::Left);
        assert_eq!(tui.cursors[0], n - 1);
    }

    // ---- render round trip --------------------------------------------

    #[test]
    fn enter_opens_render_and_esc_returns_to_grid() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('4')); // Wallpaper
        key(&mut tui, KeyCode::Right); // cursor → card 1
        let (tab, card) = (3usize, 1usize);
        let id = tui.tabs[tab].cards[card].id;
        let name = tui.tabs[tab].cards[card].name;
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.app.selected_id(), id);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("esc back"),
            "render status bar missing the esc back hint: {text}"
        );
        assert!(text.contains(name), "status bar should name the tiling");
        // Canvas painted full-area (no more 30-col side panel): count
        // the blank cells with a non-default background.
        let buf = term.backend().buffer();
        let w = buf.area.width as usize;
        let mut painted = 0usize;
        for y in 0..(buf.area.height as usize - 1) {
            for x in 0..w {
                let c = &buf.content[y * w + x];
                if c.symbol() == " " && c.style().bg != Some(Color::Reset) {
                    painted += 1;
                }
            }
        }
        assert!(
            painted > 1500,
            "full-area canvas should be painted, got {painted} cells"
        );
        // Esc → Browse, same tab + cursor (selection preserved).
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.mode, Mode::Browse);
        assert_eq!(tui.tab_idx, tab);
        assert_eq!(tui.cursors[tab], card);
        assert_eq!(tui.app.selected_id(), id);
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(
            count_symbol(&term, "▀") > 50,
            "grid should be back with card thumbnails"
        );
    }

    #[test]
    fn render_prev_next_walks_tab_order() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('5')); // Pentagon Types
        // The walk follows the SELECTED tiling's own category tab; the
        // Pentagon Types tab is primary membership, so walking stays in
        // it (the Wallpaper tab is all secondary membership).
        let (i0, i1, n1, last_id, last_idx) = {
            let tab = &tui.tabs[4];
            (
                tab.cards[0].id,
                tab.cards[1].id,
                tab.cards[1].name,
                tab.cards[tab.cards.len() - 1].id,
                tab.cards.len() - 1,
            )
        };
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.app.selected_id(), i0);
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.app.selected_id(), i1);
        assert_eq!(tui.cursors[4], 1, "browse cursor follows the walk");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains(n1), "status bar should show the next tiling");
        // Wrap around: ← twice from card 1 lands on the last card.
        key(&mut tui, KeyCode::Left);
        key(&mut tui, KeyCode::Left);
        assert_eq!(tui.app.selected_id(), last_id);
        assert_eq!(tui.cursors[4], last_idx);
    }

    #[test]
    fn render_paints_full_area_canvas_regression() {
        // Regression: the canvas blit puts the pixel color on the
        // BACKGROUND of a space glyph; the whole canvas region must be
        // painted (nothing left at the default background).
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Enter); // first tiling → Render
        term.draw(|f| render(f, &mut tui)).unwrap();
        let buf = term.backend().buffer();
        let w = buf.area.width as usize;
        let h = (buf.area.height as usize) - 1; // above the status bar
        let mut painted = 0usize;
        for y in 0..h {
            for x in 0..w {
                let c = &buf.content[y * w + x];
                if c.style().bg != Some(Color::Reset) {
                    painted += 1;
                }
            }
        }
        assert!(
            painted > w * h * 9 / 10,
            "canvas should be almost fully painted, got {painted}/{total}",
            total = w * h
        );
    }

    // ---- search ---------------------------------------------------------

    #[test]
    fn search_filters_cards_jumps_tab_and_opens_match() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('4')); // start in Wallpaper
        key(&mut tui, KeyCode::Char('/'));
        for c in "penrose".chars() {
            key(&mut tui, KeyCode::Char(c));
        }
        assert_eq!(tui.mode, Mode::Search);
        // Active tab jumped to the first tab with a match.
        let counts = tui.match_counts();
        assert!(counts.iter().any(|&c| c > 0), "penrose must match");
        assert_eq!(tui.tab_idx, counts.iter().position(|&c| c > 0).unwrap());
        assert!(counts[tui.tab_idx] > 0);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("search> penrose"),
            "status bar should show the query"
        );
        // Non-matching cards of the active tab are hidden.
        let q = "penrose";
        let nonmatch = tui.tabs[tui.tab_idx]
            .cards
            .iter()
            .find(|c| !matches_card(c, q))
            .expect("active tab has non-matching cards");
        assert!(
            !text.contains(nonmatch.name),
            "non-matching card {} should be hidden",
            nonmatch.name
        );
        // Enter opens the highlighted match.
        let hl = tui.highlighted_card().expect("a match is highlighted");
        let expected = tui.tabs[tui.tab_idx].cards[hl].id;
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.app.selected_id(), expected);
        assert_eq!(tui.cursors[tui.tab_idx], hl);
        // Esc back to Browse cancels the query (back to the grid).
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.mode, Mode::Browse);
        key(&mut tui, KeyCode::Char('/'));
        key(&mut tui, KeyCode::Char('p'));
        key(&mut tui, KeyCode::Esc); // cancel
        assert_eq!(tui.mode, Mode::Browse);
        assert!(tui.search.is_empty());
        term.draw(|f| render(f, &mut tui)).unwrap();
        // All cards of the tab visible again.
        let text = buffer_text(&term);
        let mut shown = 0;
        for c in &tui.tabs[tui.tab_idx].cards {
            if text.contains(c.name) {
                shown += 1;
            }
        }
        // At least the first visible row of cards is back.
        assert!(shown >= 1);
    }

    #[test]
    fn search_tab_bar_shows_match_counts() {
        // Width: the searched bar is the same twelve pills carrying
        // per-tab match counts (219 columns, 243 with the EXPERIMENTAL
        // PANE pill), and a query only shrinks the digits — 240 keeps
        // every registry tab visible, which 200 no longer did (the pane
        // pill needs 246 to fully fit; this test asserts only the
        // registry pills).
        let mut term = Terminal::new(TestBackend::new(240, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('/'));
        for c in "hat".chars() {
            key(&mut tui, KeyCode::Char(c));
        }
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        let row0 = text.lines().next().unwrap();
        let counts = tui.match_counts();
        for (i, n) in counts.iter().enumerate() {
            let label = tui.tabs[i].category.label();
            assert!(
                row0.contains(&format!("{label} ({n})")),
                "search tab bar should show match count for {label}: {row0}"
            );
        }
    }

    /// REVIEW R5 cross-UI consistency (TUI side): the local text
    /// wrappers must return exactly the shared [`tess_core::text`]
    /// results on the same fixtures the GUI-side test
    /// (`cross_ui_text_helpers_agree_with_shared_core` in tess-gui)
    /// pins — a long wrapped name over 2×per_line, a Unicode name, and
    /// the degenerate budgets. Both UIs delegating to one shared fn is
    /// what makes their rendered browse text agree.
    #[test]
    fn text_helpers_match_shared_core() {
        let card = shared_tabs()
            .iter()
            .find_map(|t| t.cards.iter().find(|c| c.id == "penrose"))
            .expect("penrose card");
        // search: the wrapper forwards (the shared fn trims/lowercases
        // the query itself; these call sites used to pre-lowercase).
        for q in ["", "   ", "PENROSE", "robinson", "p3", "zzz-no-match"] {
            assert_eq!(
                matches_card(card, q),
                tess_core::text::search_matches(card, q),
                "search_matches must agree on {q:?}"
            );
        }
        // truncate: budgets incl. the degenerate zero and char-safety.
        for (s, max) in [
            ("abc", 5usize),
            ("abcd", 4),
            ("abcdef", 4),
            ("abcdef", 1),
            ("abcdef", 0),
            ("Ammann–Beenker tiling", 6),
            ("Girih 🜁 star", 7),
            ("", 3),
        ] {
            assert_eq!(
                truncate(s, max),
                tess_core::text::truncate_text(s, max),
                "truncate must agree on ({s:?}, {max})"
            );
        }
        // title: the canonical [String; 2] split — fitting names, word
        // boundaries, hard cuts, the over-2×budget ellipsis and the
        // Unicode char-safety.
        for (name, per_line) in [
            ("Penrose P3", 24usize),
            ("golden rhomboid triangle inflation hierarchy p3 family", 12),
            ("supercalifragilistic expialidocious", 12),
            ("Ammann–Beenker 花 inflation 🜁 tiling", 16),
            ("anything", 0),
        ] {
            assert_eq!(
                title_lines(name, per_line),
                tess_core::text::title_lines(name, per_line),
                "title_lines must agree on ({name:?}, {per_line})"
            );
        }
        // The convergence rule, pinned on this side too: both lines
        // hold ≤ per_line (the GUI's old 2×per_line second-line budget
        // is gone — GUI and TUI now print the same card text).
        for (name, per_line) in [
            ("golden rhomboid triangle inflation hierarchy p3 family", 12usize),
            ("Ammann–Beenker 花 inflation 🜁 tiling", 16),
        ] {
            let lines = title_lines(name, per_line);
            assert!(lines[0].chars().count() <= per_line, "line 1 over budget");
            assert!(lines[1].chars().count() <= per_line, "line 2 over budget");
        }
    }

    // ---- params overlay ---------------------------------------------------

    #[test]
    fn params_overlay_toggles_and_adjusts() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('4'));
        let ci = tui.tabs[3]
            .cards
            .iter()
            .position(|c| c.params > 0)
            .expect("the Wallpaper tab has parameterized tilings");
        tui.cursors[3] = ci;
        key(&mut tui, KeyCode::Enter);
        let specs = tui.app.tiling().params();
        assert!(!specs.is_empty());
        let before = tui.app.param_value(specs[0].id).map(|v| v.display());
        key(&mut tui, KeyCode::Char('p'));
        assert!(tui.params_open);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("params (p/esc close)"),
            "params strip missing: {text}"
        );
        assert!(text.contains(specs[0].label), "param label missing");
        key(&mut tui, KeyCode::Right); // adjust under the cursor
        let after = tui.app.param_value(specs[0].id).map(|v| v.display());
        assert_ne!(before, after, "the parameter should step");
        // Canvas still regenerated (no panic), status bar intact.
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(buffer_text(&term).contains("esc back"));
        // p closes again.
        key(&mut tui, KeyCode::Char('p'));
        assert!(!tui.params_open);
    }

    // ---- mouse hit tests (pure fns) -------------------------------------

    #[test]
    fn tab_at_and_card_at_hit_test() {
        // rect (x, w) spans x..x+w (exclusive end): the second tab
        // covers 14..=40, so 41 is the first outside column.
        let tabs = vec![Rect::new(0, 0, 14, 1), Rect::new(14, 0, 27, 1)];
        assert_eq!(tab_at(&tabs, 3, 0), Some(0));
        assert_eq!(tab_at(&tabs, 15, 0), Some(1));
        assert_eq!(tab_at(&tabs, 40, 0), Some(1), "last column of tab 2");
        assert_eq!(tab_at(&tabs, 41, 0), None, "outside all tabs");
        assert_eq!(tab_at(&tabs, 5, 5), None, "wrong row");
        let cards = vec![
            (Rect::new(0, 1, 30, 14), 0usize),
            (Rect::new(30, 1, 30, 14), 3usize), // tab index, not slot
        ];
        assert_eq!(card_at(&cards, 5, 5), Some(0));
        assert_eq!(card_at(&cards, 35, 5), Some(3));
        assert_eq!(card_at(&cards, 5, 20), None, "below the cards");
        assert_eq!(card_at(&[], 0, 0), None, "no cards rendered yet");
    }

    #[test]
    fn mouse_clicks_switch_tab_and_open_render() {
        // Exercise the mouse path end to end: render a Browse frame so
        // the hit-test rects are populated, then dispatch synthesized
        // MouseEvents (the event loop's match arm is plain state
        // mutation — safe to drive from a test).
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(!tui.tab_rects.is_empty());
        assert!(!tui.card_rects.is_empty());
        // Click the first tab → stay on tab 0 (and it is a hit).
        let (rx, ry) = (tui.tab_rects[0].x, tui.tab_rects[0].y);
        let before = tui.tab_idx;
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: rx + 1,
            row: ry,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(tui.tab_idx, before);
        // Click a rendered card → Render on that card.
        let (crect, cidx) = tui.card_rects[0];
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: crect.x + 1,
            row: crect.y + 1,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(
            tui.app.selected_id(),
            tui.tabs[tui.tab_idx].cards[cidx].id
        );
        // Wheel in Render zooms.
        let z0 = tui.app.viewport.zoom;
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE,
        });
        assert!(tui.app.viewport.zoom > z0);
        // Wheel in Browse scrolls the grid.
        key(&mut tui, KeyCode::Esc);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let s0 = tui.scroll[0];
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(tui.scroll[0], s0 + 1);
        // Ctrl+wheel in Browse resizes the cards (plain wheel above
        // scrolled); the size clamps to the [22, 44] width window and
        // plain scroll still works after resizing. Shift+wheel is an
        // accepted alias for terminals that pass it through.
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollUp,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::CONTROL,
        });
        assert_eq!(tui.card_w, TARGET_CARD_W + 2);
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::SHIFT,
        });
        assert_eq!(tui.card_w, TARGET_CARD_W, "shift+wheel mirrors ctrl+wheel");
        for _ in 0..20 {
            tui.resize_cards(2);
        }
        assert_eq!(tui.card_w, MAX_CARD_W, "size clamps at the maximum");
        for _ in 0..40 {
            tui.resize_cards(-2);
        }
        assert_eq!(tui.card_w, MIN_CARD_W, "size clamps at the minimum");
        let s1 = tui.scroll[0];
        tui.handle_mouse(MouseEvent {
            kind: MouseEventKind::ScrollDown,
            column: 5,
            row: 5,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!(tui.scroll[0], s1 + 1, "plain wheel still scrolls");
        // Larger cards → fewer columns fit the same viewport.
        tui.card_w = TARGET_CARD_W;
        let (c28, _, r28, _) = grid_cols_rows(Rect::new(0, 0, 280, 140), 28);
        let (c44, _, r44, _) = grid_cols_rows(Rect::new(0, 0, 280, 140), 44);
        assert_eq!((c28, r28), (10, 10));
        assert_eq!((c44, r44), (6, 6));
    }

    /// The +/- keys resize the browse card grid (the same keys zoom
    /// the canvas in Render mode — mode-dependent behavior), stepping
    /// by 2 and clamping to the [22, 44] width window.
    #[test]
    fn plus_minus_keys_resize_browse_cards() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert_eq!(tui.card_w, TARGET_CARD_W);
        // '=' (unshifted) and '+' (shifted on US layouts) both grow.
        key(&mut tui, KeyCode::Char('='));
        assert_eq!(tui.card_w, TARGET_CARD_W + 2);
        key(&mut tui, KeyCode::Char('+'));
        assert_eq!(tui.card_w, TARGET_CARD_W + 4);
        // '-' and '_' both shrink.
        key(&mut tui, KeyCode::Char('-'));
        key(&mut tui, KeyCode::Char('_'));
        assert_eq!(tui.card_w, TARGET_CARD_W);
        // Clamps hold via the keys too.
        for _ in 0..20 {
            key(&mut tui, KeyCode::Char('+'));
        }
        assert_eq!(tui.card_w, MAX_CARD_W);
        for _ in 0..30 {
            key(&mut tui, KeyCode::Char('-'));
        }
        assert_eq!(tui.card_w, MIN_CARD_W);
        // The keys never fire in Search mode: the search field gets
        // its characters instead.
        key(&mut tui, KeyCode::Char('/'));
        key(&mut tui, KeyCode::Char('+'));
        assert_eq!(tui.card_w, MIN_CARD_W, "search input does not resize");
        assert_eq!(tui.search, "+");
        key(&mut tui, KeyCode::Esc);
    }

    // ---- classification schema rendering ----------------------------------

    /// The schema summary adds information instead of echoing the
    /// card name: pinned lines for representative families.
    #[test]
    fn attr_lines_compose_schema_summaries() {
        let tabs = shared_tabs();
        let line2 = |id: &str| -> String {
            for tab in tabs {
                if let Some(c) = tab.cards.iter().find(|c| c.id == id) {
                    return browse::attr_lines(c).1;
                }
            }
            panic!("{id} not found in any tab");
        };
        let line1 = |id: &str| -> String {
            for tab in tabs {
                if let Some(c) = tab.cards.iter().find(|c| c.id == id) {
                    return browse::attr_lines(c).0;
                }
            }
            panic!("{id} not found in any tab");
        };
        // Uniform: the vertex config is in the name, so the summary
        // skips it; Schläfli, uniformity, dual remain.
        assert_eq!(
            line2("square"),
            "{4,4} · regular · self-dual"
        );
        // "(4.8²)" is already in the card name — the summary skips it.
        assert_eq!(
            line2("truncated-square"),
            "t{4,4} · semiregular · dual: tetrakis square"
        );
        // Pentagon: "type 6" is in the name, so the summary leads with
        // the isohedral class and attribution.
        assert_eq!(line2("pentagon-6"), "2-isohedral · Kershner 1968");
        // Cairo joins the Pentagon tab as the typed type-4 member.
        // "type 4" and the face config are in the name, so the summary
        // leads with the isohedral class and the dual.
        assert_eq!(
            line2("cairo-pentagonal"),
            "1-isohedral · dual: snub square"
        );
        assert_eq!(line1("cairo-pentagonal"), "p4g · square");
        // Quasiperiodic: the symmetry line replaces "— · —" with the
        // declared translational character + point order.
        assert_eq!(line1("penrose"), "quasiperiodic · 5-fold");
        assert_eq!(line2("penrose"), "substitution · φ · Penrose 1974");
        // Aperiodic monotile ("monotile" is echoed by the name and skipped;
        // chirality and the reflection fact follow).
        assert_eq!(line1("hat"), "aperiodic");
        assert_eq!(
            line2("hat"),
            "metatile substitution · φ² · Smith et al. 2023 · einstein · mixed chirality · reflected copies"
        );
        // Islamic construction data.
        assert_eq!(
            line2("pic-4-8-8"),
            "Hankin polygons-in-contact · 4.8.8 · θK 45°"
        );
        // Quasiperiodic substitution cards keep method + inflation
        // (the window-fitting pair — attribution is dropped).
        assert_eq!(
            line2("ammann-beenker"),
            "substitution · 1+√2"
        );
        // Limit-periodic rep-tile.
        assert_eq!(line1("chair"), "limit-periodic");
    }

    /// The "hide absent fields" rule, over every card in the registry:
    /// no attribute line is ever empty, no line ever renders a
    /// placeholder like "— · —" or "N/A", and nonperiodic cards
    /// (no declared group) state their translational character
    /// instead. The exact `"periodic"` clause covers the one card
    /// whose substitution is a pure translation (a periodic lattice
    /// tiling kept in the Nonperiodic category per the program
    /// mandate) — it must stay an exact match, because every other
    /// character ("quasiperiodic", "aperiodic", "limit-periodic",
    /// "non-periodic") *contains* "periodic" as a substring, and a
    /// `contains` clause would make the whole check vacuous.
    #[test]
    fn attr_lines_never_render_placeholders() {
        let tabs = shared_tabs();
        for tab in tabs {
            for c in &tab.cards {
                let (l1, l2) = browse::attr_lines(c);
                assert!(!l1.is_empty(), "{}: empty symmetry line", c.id);
                assert!(!l2.is_empty(), "{}: empty summary line", c.id);
                assert!(!l1.contains("—"), "{}: em-dash in {l1:?}", c.id);
                assert!(!l2.contains("N/A"), "{}: N/A in summary", c.id);
                if c.group.is_none() {
                    assert!(
                        l1 == "periodic"
                            || l1.contains("quasiperiodic")
                            || l1.contains("aperiodic")
                            || l1.contains("limit-periodic")
                            || l1.contains("non-periodic"),
                        "{}: nonperiodic symmetry line states the translational character: {l1:?}",
                        c.id
                    );
                }
            }
        }
    }

    /// The Pentagon tab sorts by the declared type number: the
    /// sequential type order 1, 2, 3, 4 (cairo), 5 (floret), …, 15 (the
    /// Hirschhorn pentagon is a Nonperiodic primary, not a type).
    #[test]
    fn pentagon_tab_orders_types_sequentially() {
        let tabs = shared_tabs();
        let pent = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::PentagonTypes)
            .unwrap()];
        let types: Vec<Option<u8>> = pent.cards.iter().map(|c| c.class.pentagon_type).collect();
        // 1..=15 in sequence — the typed cards only: the two isohedral
        // pentagon interlocks (ih27/ih29) are isohedral variants and no
        // longer appear in this tab.
        let expected: Vec<Option<u8>> = (1u8..=15).map(Some).collect();
        assert_eq!(types, expected, "types 1..=15 in sequence");
    }

    /// The Two-Uniform tab sorts by vertex configuration: shared
    /// configurations (the ₁/₂ pairs) sort together, ahead of the
    /// config-less remainder (none today).
    #[test]
    fn two_uniform_tab_groups_configurations() {
        let tabs = shared_tabs();
        let tu = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::TwoUniform)
            .unwrap()];
        assert_eq!(tu.cards.len(), 20);
        let configs: Vec<Option<&'static str>> =
            tu.cards.iter().map(|c| c.class.vertex_config).collect();
        assert!(
            configs.iter().all(|c| c.is_some()),
            "every 2-uniform card declares a configuration: {configs:?}"
        );
        // The three configuration pairs are adjacent (n4/n3, n14/n15,
        // n20/n19 — the ₁/₂ subscript sorts beside its sibling).
        let find = |prefix: &str| {
            configs
                .iter()
                .position(|c| c.unwrap_or("").starts_with(prefix))
                .unwrap()
        };
        for (a, b) in [
            ("(4⁴; 3³.4²)₁", "(4⁴; 3³.4²)₂"),
            ("(3⁶; 3³.4²)₁", "(3⁶; 3³.4²)₂"),
            ("(3⁶; 3⁴.6)₁", "(3⁶; 3⁴.6)₂"),
        ] {
            assert_eq!(find(a) + 1, find(b), "{a} and {b} must be adjacent");
        }
    }

    /// The Laves tab sorts by declared rank: the three self-dual
    /// regulars, then the Laves proper, then the 2-uniform duals.
    #[test]
    fn laves_tab_sorts_by_declared_rank() {
        let tabs = shared_tabs();
        let lv = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::Laves)
            .unwrap()];
        assert_eq!(lv.cards.len(), 112);
        let ranks: Vec<Option<u8>> = lv.cards.iter().map(|c| c.class.laves_rank).collect();
        let sorted = ranks.windows(2).all(|w| w[0] <= w[1]);
        assert!(sorted, "laves_rank must be non-decreasing: {ranks:?}");
        assert_eq!(ranks[0], Some(0), "self-dual regulars first");
        assert_eq!(*ranks.last().unwrap(), Some(2), "2-uniform duals last");
    }

    /// The Arrangements tab sorts the paver-bond catalog ahead of the
    /// Pythagorean section (the six bonds first, then the two
    /// dissections). Registry order is preserved within each bucket
    /// (stable sort).
    #[test]
    fn arrangements_tab_orders_paver_bond_first() {
        let tabs = shared_tabs();
        let arr = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::Arrangements)
            .unwrap()];
        let ids: Vec<&str> = arr.cards.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "basketweave",
                "herringbone",
                "running-bond",
                "stack-bond",
                "herringbone-45",
                "basketweave-3",
                "pythagorean",
                "windmill",
            ]
        );
    }

    /// The Quasiperiodic tab sorts by declared fold order: the fourfold
    /// entry first, then the five/tenfold families, then sevenfold,
    /// fourteenfold, twelvefold and eightfold, and the point-order-less
    /// cards last (stable within each rank).
    #[test]
    fn quasiperiodic_tab_sorts_by_fold_order() {
        let tabs = shared_tabs();
        let qp = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::Quasiperiodic)
            .unwrap()];
        let ids: Vec<&str> = qp.cards.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "fibonacci-fibonacci",
                "penrose",
                "penrose-p1",
                "penrose_p2",
                "penrose-pentagon",
                "girih-quasiperiodic",
                "andritz-bowtie-hexagon",
                "andritz-bowtie-hexagon-10gon-1",
                "andritz-bowtie-hexagon-10gon-2",
                "andritz-bowtie-hexagon-10gon-3",
                "glb-binary-n7",
                "girih-14-fold",
                "shield",
                "stampfli",
                "fractalizing-3-12-12",
                "wis-12-fold",
                "ammann-beenker",
                "ammann-beenker-tri",
                "ammann-a4",
                "golden-bee",
                "golden-triangle",
                "golden-rhomboid",
                "ammann-a3",
            ]
        );
    }

    /// The Aperiodic tab sorts the one-dimensional einstein monotiles
    /// first, then the cap, then the strongly aperiodic forcing/Wang
    /// realizations (registry order preserved within each rank).
    #[test]
    fn aperiodic_tab_orders_einstein_then_cap_then_strongly_aperiodic() {
        let tabs = shared_tabs();
        let ap = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::Aperiodic)
            .unwrap()];
        let ids: Vec<&str> = ap.cards.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "hat",
                "turtle",
                "spectre",
                "cap",
                "taylor-socolar",
                "jeandel-rao",
            ]
        );
    }

    /// The Nonperiodic tab sorts the square-lattice rep-tiles first,
    /// then the triangular-lattice rep-tiles, then the remaining
    /// cards (registry order preserved within each rank).
    #[test]
    fn nonperiodic_tab_orders_ominoes_then_iamonds_then_the_rest() {
        let tabs = shared_tabs();
        let np = &tabs[tabs
            .iter()
            .position(|t| t.category == TilingCategory::Nonperiodic)
            .unwrap()];
        let ids: Vec<&str> = np.cards.iter().map(|c| c.id).collect();
        assert_eq!(
            ids,
            vec![
                "armchair",
                "chair",
                "p-pentomino",
                "pregnant-chair",
                "octiamond-reptile",
                "sphinx",
                "pentiamond-ac-factor-2",
                "pentiamond-ac-factor-3",
                "pentiamond-ad-factor-2",
                "rhombus-hexiamond-rep-4",
                "rep-4-trapezoid",
                "pinwheel",
                "hirschhorn",
                "sugimoto-decagonal",
                "tangram",
                "right-isosceles-rep-4",
                "half-hex",
                "domino",
                "period-doubling",
                "thue-morse",
                "period-tripling",
                "girih-decagon-patch",
                "girih-isfahan-portal",
                "zellij-star8-saft-patch",
                "zellij-vcvc-filler-patch",
            ]
        );
    }

    /// The golden-rhomboid card name echoes every declared schema
    /// segment (method, inflation, source), so its line 2 falls back
    /// to the description fragment — cut at the last word boundary
    /// within the one-line budget, never a mid-word cut past the GUI
    /// window (the E13 exception; the name stays untouched).
    #[test]
    fn golden_rhomboid_line2_is_word_boundary_truncated_fragment() {
        let tabs = shared_tabs();
        for tab in tabs {
            if let Some(c) = tab.cards.iter().find(|c| c.id == "golden-rhomboid") {
                let line2 = browse::attr_lines(c).1;
                assert_eq!(line2, "Bielefeld golden-rhomboid-triangle…");
                assert!(
                    line2.chars().count() <= 40,
                    "fallback fragment must fit the one-line budget"
                );
                return;
            }
        }
        panic!("golden-rhomboid not found in any tab");
    }

    // ---- preview-mode selector (c/d) -----------------------------------

    #[test]
    fn browse_cycle_key_sets_override_and_dirties() {
        let mut term = Terminal::new(TestBackend::new(160, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(!tui.dirty, "render clears the dirty flag");
        assert_eq!(tui.preview_mode, None);
        // Start point: the highlighted card's own default preview mode
        // (post Single→Proto fallback) — what the grid currently shows.
        let expected = tui.effective_preview_mode().next();
        key(&mut tui, KeyCode::Char('c'));
        assert_eq!(
            tui.preview_mode,
            Some(expected),
            "c must set the override to the next mode"
        );
        assert_eq!(
            tui.app.color_mode, expected,
            "the canvas must follow the grid through the same funnel"
        );
        assert!(tui.dirty, "a real mode change must dirty");
        // The status bar advertises the override (label + c/d hint).
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("c/d preview-mode"),
            "browse status bar must show the c/d hint: {text}"
        );
        assert!(
            text.contains(&format!("mode {}", expected.label())),
            "browse status bar must show the effective mode label: {text}"
        );
    }

    #[test]
    fn browse_reset_key_clears_override_and_is_noop_when_already_default() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(!tui.dirty);
        // With no override set, 'd' is a no-op: no dirty, no state move.
        key(&mut tui, KeyCode::Char('d'));
        assert_eq!(tui.preview_mode, None);
        assert!(!tui.dirty, "resetting when already default must not dirty");
        // Cycle → reset.
        key(&mut tui, KeyCode::Char('c'));
        assert!(tui.preview_mode.is_some());
        let default = tui.app.tiling().default_color_mode();
        term.draw(|f| render(f, &mut tui)).unwrap(); // clear dirty
        key(&mut tui, KeyCode::Char('d'));
        assert_eq!(tui.preview_mode, None, "d must clear the override");
        assert_eq!(
            tui.app.color_mode, default,
            "clearing the override returns the canvas to the tiling default"
        );
        assert!(tui.dirty, "clearing an override must dirty");
    }

    #[test]
    fn cycle_from_raw_override_resumes_at_the_next_mode() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('c'));
        let first = tui.preview_mode.unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('c'));
        assert_eq!(tui.preview_mode, Some(first.next()), "c must advance the override");
        assert_eq!(tui.app.color_mode, first.next());
    }

    #[test]
    fn override_survives_open_render_and_walk() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Char('c'));
        let override_mode = tui.preview_mode.unwrap();
        let before = tui.app.selected_id().to_string();
        // Browse → Render: select_id must re-apply the override.
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.app.selected_id(), before);
        assert_eq!(
            tui.app.color_mode, override_mode,
            "entering Render must keep the override on the canvas"
        );
        assert_eq!(tui.preview_mode, Some(override_mode));
        // Walk: select_id must re-apply the override too (the canvas
        // must not revert to the walked tiling's default).
        key(&mut tui, KeyCode::Right);
        assert_ne!(tui.app.selected_id(), before);
        assert_eq!(
            tui.app.color_mode, override_mode,
            "walking in Render must keep the override on the canvas"
        );
        // Esc back to the Browse grid: the override persists.
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.mode, Mode::Browse);
        assert_eq!(tui.preview_mode, Some(override_mode));
    }

    #[test]
    fn render_keys_share_the_grid_funnel_and_stay_in_sync() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Enter); // Browse → Render on the first card
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.preview_mode, None);
        // c in Render drives the same funnel: grid state + canvas move.
        let expected = tui.effective_preview_mode().next();
        key(&mut tui, KeyCode::Char('c'));
        assert_eq!(
            tui.preview_mode,
            Some(expected),
            "c in Render must set the grid override"
        );
        let override_mode = tui.preview_mode.unwrap();
        assert_eq!(tui.app.color_mode, override_mode);
        // Canvas matches the grid: same labels.
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("c/d color"),
            "render status bar must advertise c/d: {text}"
        );
        // d in Render resets both views together.
        key(&mut tui, KeyCode::Char('d'));
        assert_eq!(tui.preview_mode, None);
        assert_eq!(tui.app.color_mode, tui.app.tiling().default_color_mode());
    }

    // ---- misc --------------------------------------------------------------

    #[test]
    fn dirty_loop_does_not_redraw_when_idle() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        term.draw(|f| render(f, &mut tui)).unwrap();
        assert!(!tui.dirty, "render clears the dirty flag");
        // A non-mutating key (e.g. 'x' in Browse) leaves state alone.
        assert!(tui.handle_key(KeyCode::Char('x'), KeyModifiers::NONE));
        assert!(!tui.dirty, "unbound keys must not mark dirty");
    }

    #[test]
    fn debug_dump_screen() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        key(&mut tui, KeyCode::Char('4'));
        term.draw(|f| render(f, &mut tui)).unwrap();
        println!("\n=== browse (wallpaper) ===\n{}", buffer_text(&term));
        key(&mut tui, KeyCode::Enter);
        term.draw(|f| render(f, &mut tui)).unwrap();
        println!("\n=== render ===\n{}", buffer_text(&term));
    }

    // ---- browse-card ramp selection (hazard 2 TUI mirror) -----------

    /// The xterm-256 ramp for `mode`, selected exactly as the browse
    /// path selects it (mirroring the Render canvas's match) — kept
    /// inline here so the pin exercises the same contract the call site
    /// enforces.
    fn browse_palette256(tui: &Tui, mode: ColorMode) -> &[u8] {
        match mode {
            ColorMode::Gray => &tui.palette256_gray,
            ColorMode::PatternGray => &tui.palette256_pattern_gray,
            ColorMode::Role => &tui.palette256_role,
            ColorMode::Metatile => &tui.palette256_metatile,
            ColorMode::Orientation => &tui.palette256_orientation,
            ColorMode::Level => &tui.palette256_level,
        ColorMode::Orbit => &tui.palette256_orbit,
            _ => &tui.palette256,
        }
    }

    /// Render one card through the production `generate_for` path with
    /// the browse path's palette selection (same as the browse-grid
    /// thumbnail), and return its packed half-block rows.
    fn card_rows(tui: &Tui, mode: ColorMode, w: u32, h: u32) -> Vec<Vec<(u8, u8)>> {
        // PERF (M312, test-only): M304 shared registry, not a fresh build.
        let reg = crate::export_registry();
        let t = reg.get("penrose").expect("penrose registered");
        let params = ParamSet::default_for(t.params());
        let palette256 = browse_palette256(tui, mode);
        let p = thumb::generate_for(t, &params, palette256, w, h, mode.preview_mode());
        p.thumb.rows
    }

    /// TUI mirror of the GUI's hazard-2 pin (`card_texture_pixels_differ_
    /// across_same_index_space_modes`): the browse-grid path selects
    /// the mode's own ramp, so same-index-space modes (`Pattern`/
    /// `PatternGray`/`Role` — all `seed % 8`) produce DIFFERENT
    /// thumbnails, while same-ramp modes (`Pattern` vs `Single` —
    /// `Single` falls back to `Proto` and the penrose card's
    /// `seed == proto`) stay byte-identical.
    #[test]
    fn browse_card_pixels_differ_across_same_index_space_modes() {
        let tui = fresh_tui();
        let pattern = card_rows(&tui, ColorMode::Pattern, 24, 8);
        let role = card_rows(&tui, ColorMode::Role, 24, 8);
        let pattern_gray = card_rows(&tui, ColorMode::PatternGray, 24, 8);
        let single = card_rows(&tui, ColorMode::Single, 24, 8);
        assert_ne!(pattern, role, "Pattern vs Role must differ (same index space, different ramps)");
        assert_ne!(pattern, pattern_gray, "Pattern vs PatternGray must differ (same index space, different ramps)");
        assert_eq!(pattern, single, "Pattern vs Single must stay byte-identical (same identity ramp; Single falls back to Proto)");
        // Non-vacuous: the card is not a solid block — the preview
        // genuinely contains more than one distinct color.
        let distinct: std::collections::HashSet<(u8, u8)> = pattern
            .iter()
            .flatten()
            .filter(|(a, b)| *a != raster::GAP && *b != raster::GAP)
            .copied()
            .collect();
        assert!(distinct.len() >= 2, "card should contain ≥2 distinct colors, got {}", distinct.len());
    }

    // ---- Landing B: canvas toggles (f / o) -------------------------------

    /// The Render canvas's background colors, cell by cell — the canvas's
    /// complete visible state (fills and grout are pure bg color on space
    /// glyphs).
    fn canvas_bgs(tui: &mut Tui) -> Vec<Option<Color>> {
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| render(f, tui)).unwrap();
        let buf = term.backend().buffer();
        (0..buf.area.height as usize * buf.area.width as usize)
            .map(|i| buf.content[i].style().bg)
            .collect()
    }

    #[test]
    fn aperiodic_toggle_keys_and_status() {
        let mut tui = fresh_tui();
        assert!(
            !tui.highlight_reflected && !tui.large_tile_outline,
            "both canvas toggles default off"
        );
        tui.app.select_id("hat");
        tui.mode = Mode::Render;
        key(&mut tui, KeyCode::Char('f'));
        assert!(tui.highlight_reflected, "'f' turns the reflect highlight on");
        key(&mut tui, KeyCode::Char('o'));
        assert!(tui.large_tile_outline, "'o' turns the large-tile outline on");
        key(&mut tui, KeyCode::Char('f'));
        assert!(!tui.highlight_reflected, "'f' toggles back off");
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains("o:large-outline"), "status must show the on flag: {text}");
        assert!(!text.contains("f:reflect-hl"), "off flag adds no status segment: {text}");
        key(&mut tui, KeyCode::Char('f'));
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains("f:reflect-hl"), "status must show both on flags: {text}");
    }

    #[test]
    fn status_bar_tab_denominator_matches_the_tab_count() {
        let mut tui = fresh_tui();
        let n = tui.tabs.len();
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains(&format!("(tab 1/{n})")),
            "first tab must show the live denominator ({n} tabs): {text}"
        );
        tui.tab_idx = n - 1;
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains(&format!("(tab {n}/{n})")),
            "last tab must show n/n, not a hardcoded denominator: {text}"
        );
}

    #[test]
    fn tile_marks_toggle_key_and_status() {
        // C4 TUI exposure: 'm' toggles the flag and its status fragment.
        // The canvas deliberately never consumes the marks (per-cell
        // palette model — see the field docs), pinned here so the raster
        // can never silently change under this key.
        let mut tui = fresh_tui();
        assert!(!tui.tile_marks, "the tile-marks toggle defaults off");
        tui.app.select_id("ih1-p1-hexagon");
        tui.mode = Mode::Render;
        let off = canvas_bgs(&mut tui);
        key(&mut tui, KeyCode::Char('m'));
        assert!(tui.tile_marks, "'m' turns the tile-marks toggle on");
        assert_eq!(
            canvas_bgs(&mut tui),
            off,
            "the canvas ignores the marks (documented deviation: no raster arm)"
        );
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains("m:tile-marks"), "status must show the on flag: {text}");
        key(&mut tui, KeyCode::Char('m'));
        assert!(!tui.tile_marks, "'m' toggles back off");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(!text.contains("m:tile-marks"), "off flag adds no status segment: {text}");
    }

    #[test]
    fn prototile_insets_toggle_key_and_status() {
        // D4 TUI exposure: 'i' toggles the flag and its status fragment.
        // The canvas deliberately never consumes the insets (per-cell
        // palette model — see the field docs), pinned here so the raster
        // can never silently change under this key.
        let mut tui = fresh_tui();
        assert!(!tui.prototile_insets, "the prototile-insets toggle defaults off");
        tui.app.select_id("chair");
        tui.mode = Mode::Render;
        let off = canvas_bgs(&mut tui);
        key(&mut tui, KeyCode::Char('i'));
        assert!(tui.prototile_insets, "'i' turns the prototile-insets toggle on");
        assert_eq!(
            canvas_bgs(&mut tui),
            off,
            "the canvas ignores the insets (documented deviation: no raster arm)"
        );
        let mut term = Terminal::new(TestBackend::new(120, 40)).unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains("i:prototile-insets"), "status must show the on flag: {text}");
        key(&mut tui, KeyCode::Char('i'));
        assert!(!tui.prototile_insets, "'i' toggles back off");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(!text.contains("i:prototile-insets"), "off flag adds no status segment: {text}");
    }

    #[test]
    fn twin256_for_selects_the_active_ramp() {
        let tui = fresh_tui();
        for mode in ColorMode::ALL {
            let twin = tui.twin256_for(mode);
            assert_eq!(
                twin.len(),
                paint::palette_for(mode).len(),
                "{mode:?}: the twin must follow its ramp"
            );
            for &i in twin {
                assert!(
                    i < raster::OUTLINE,
                    "{mode:?}: twin index {i} collides with a raster sentinel"
                );
            }
        }
    }

    #[test]
    fn render_canvas_applies_the_aperiodic_toggles() {
        // Hat card: `o` paints accent outline cells; `f` moves the
        // reflected H1 hats' fill colors. Untagged square: both on is the
        // same canvas, cell for cell.
        let mut tui = fresh_tui();
        tui.app.select_id("hat");
        tui.mode = Mode::Render;
        let off = canvas_bgs(&mut tui);
        tui.large_tile_outline = true;
        let on_o = canvas_bgs(&mut tui);
        assert_ne!(off, on_o, "the hat canvas must show the outline");
        let accent = Some(Color::Indexed(tui.outline256));
        assert!(on_o.contains(&accent), "accent outline cells must be painted");
        assert!(
            !off.contains(&accent),
            "the accent index must appear only with the flag on"
        );
        tui.large_tile_outline = false;
        tui.highlight_reflected = true;
        let on_f = canvas_bgs(&mut tui);
        assert_ne!(off, on_f, "the hat canvas must highlight its reflected H1 hats");
        assert!(!on_f.contains(&accent), "f alone must not outline");

        tui.large_tile_outline = true;
        tui.app.select_id("square");
        let sq_on = canvas_bgs(&mut tui);
        tui.highlight_reflected = false;
        tui.large_tile_outline = false;
        let sq_off = canvas_bgs(&mut tui);
        assert_eq!(sq_on, sq_off, "untagged, unreflected canvas: both toggles are no-ops");
    }

    // ---- EXPERIMENTAL pane ------------------------------------------

    #[test]
    fn experimental_tab_listing_pins_the_curated_surface() {
        // The pane's own listing pin: 19 curated entries — the
        // 2026-12-02 pane-surgery roster (the penrose flagship plus
        // the six flag-free AH θ-field postings; the armchair and hat
        // three-machinery triples and the girih-qp prototype-1 posting
        // were removed by the surgery ruling; pane 4 → 1 → 7) plus the
        // 2026-12-03 pass B's five ah-check/ah-hsq postings
        // (pane 7 → 12) plus the 2026-12-03 pass C's six AHO
        // extended-ray octagon postings (pane 12 → 18) plus the
        // 2026-12-11 zellij posting of the finite Moroccan card
        // (pane 18 → 19).
        // Deliberately separate
        // from the built-ins census: the registry keeps its 12 tabs
        // and 383 memberships (see
        // registry_tabs_classify_every_tiling_once — the pane pin and
        // the membership census are distinct surfaces).
        let ids: Vec<&str> = crate::experimental::entries()
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(
            ids.len(),
            19,
            "the post-surgery pane roster (pass B: 7 → 12, pass C: 12 → 18, zellij: 18 → 19)"
        );
        assert_eq!(ids[0], "exp-penrose-motif22e-orbits");
        assert_eq!(*ids.last().unwrap(), "exp-zellij-star8-saft-patch");
        let tui = fresh_tui();
        assert_eq!(tui.tabs.len(), 12, "the pane is not a registry tab");
        assert!(!tui.exp_tab, "the pane starts closed");
    }

    #[test]
    fn experimental_tab_bar_shows_the_marked_tab() {
        // Requirement: the EXPERIMENTAL marking is visible in the tab
        // title, next to the twelve registry tabs' counts.
        let mut term = Terminal::new(TestBackend::new(246, 30)).unwrap();
        let mut tui = Tui::new();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        let row0 = text.lines().next().unwrap();
        assert!(
            row0.contains("EXPERIMENTAL PANE (19)"),
            "tab bar must show the marked EXPERIMENTAL PANE tab: {row0}"
        );
        // The twelve registry labels keep their place ahead of it; the
        // M254 staging tab is a registry tab, so its title is the plain
        // category label, never the all-caps pane marking.
        assert!(row0.contains("Uniform (12)"), "registry tabs intact: {row0}");
        assert!(row0.contains("Nonperiodic (25)"), "registry tabs intact: {row0}");
        assert!(
            row0.contains("Experimental (15)"),
            "the staging registry tab must sit before the pane: {row0}"
        );
        let exp_tab_at = row0.find("Experimental (15)").unwrap();
        let pane_at = row0.find("EXPERIMENTAL PANE (19)").unwrap();
        assert!(
            exp_tab_at < pane_at,
            "Experimental (registry) precedes EXPERIMENTAL PANE (pane): {row0}"
        );
    }

    #[test]
    fn experimental_pane_lists_and_details_entries() {
        let mut term = Terminal::new(TestBackend::new(120, 30)).unwrap();
        let mut tui = fresh_tui();
        tui.tab_idx = tui.tabs.len() - 1; // Nonperiodic
        key(&mut tui, KeyCode::Tab); // → the pane
        assert!(tui.exp_tab);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(text.contains("EXPERIMENTAL"), "pane title missing: {text}");
        assert!(
            text.contains("exp-penrose-motif22e-orbits"),
            "first entry id missing: {text}"
        );
        assert!(text.contains("[EXP]"), "entry markers missing: {text}");
        // The detail card carries the config command, provenance and
        // the honest origin line (the creative contribution).
        assert!(
            text.contains("base tiling: penrose"),
            "detail base tiling missing: {text}"
        );
        assert!(
            text.contains("--motif 22e"),
            "detail export flags missing: {text}"
        );
        assert!(
            text.contains("exp-pairs"),
            "detail provenance missing: {text}"
        );
        assert!(text.contains("origin:"), "detail origin line missing: {text}");
        assert!(
            text.contains("Kaplan"),
            "detail origin must name the inherited machinery: {text}"
        );
        assert!(text.contains("experimental"), "detail status missing: {text}");
        // The cursor moves to the second entry.
        key(&mut tui, KeyCode::Down);
        assert_eq!(tui.exp_cursor, 1);
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("exp-ah-col-20-80"),
            "second entry must become the detail card: {text}"
        );
    }

    #[test]
    fn experimental_enter_renders_base_walks_entries_esc_returns_to_pane() {
        let mut term = Terminal::new(TestBackend::new(100, 30)).unwrap();
        let mut tui = fresh_tui();
        tui.exp_tab = true;
        term.draw(|f| render(f, &mut tui)).unwrap();
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.exp_render, Some(0));
        assert_eq!(
            tui.app.tiling().id(),
            crate::experimental::entries()[0].tiling,
            "enter renders the entry's base tiling"
        );
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains(&format!(
                "EXPERIMENTAL {}",
                crate::experimental::entries()[0].id
            )),
            "the render status must mark the experimental entry: {text}"
        );
        // ←/→ walk the entry list (never the registry tab).
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.exp_render, Some(1));
        assert_eq!(tui.exp_cursor, 1);
        assert_eq!(tui.app.tiling().id(), crate::experimental::entries()[1].tiling);
        // Esc returns to the pane, cursor following the walk.
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.mode, Mode::Browse);
        assert!(tui.exp_tab, "esc returns to the EXPERIMENTAL pane");
        assert_eq!(tui.exp_cursor, 1, "the pane cursor follows the walk");
        assert_eq!(tui.exp_render, None, "the walk state clears on exit");
    }

    /// The pane render fix — the pane parser and the CLI's
    /// `parse_export` agree on EVERY entry, field for field: the pane
    /// application consumes the same vocabulary the export runs, so a
    /// future flag can never silently diverge (the pane parser refuses
    /// unknown tokens; this test fails loudly instead).
    #[test]
    fn pane_flags_pane_parser_matches_parse_export_per_entry() {
        for e in crate::experimental::entries() {
            let toks = tess_core::experimental::export_args(e);
            let a = crate::parse_export(&toks)
                .unwrap_or_else(|err| panic!("{}: export parse must accept its own entry: {err}", e.id));
            let pf = tess_core::experimental::parse_pane_flags(e.flags)
                .unwrap_or_else(|err| panic!("{}: pane parse must accept its own entry: {err}", e.id));
            assert_eq!(pf.strapwork, a.strapwork, "{}: strapwork", e.id);
            assert_eq!(pf.decoration, a.decoration, "{}: decoration", e.id);
            assert_eq!(pf.medallion_weave, a.medallion_weave, "{}: medallion-weave", e.id);
            assert_eq!(pf.motif, a.motif, "{}: motif", e.id);
            assert_eq!(
                pf.interstitial_weave.is_some(),
                a.interstitial_weave.is_some(),
                "{}: interstitial-weave",
                e.id
            );
            assert_eq!(pf.construction_lines, a.construction_lines, "{}: construction-lines", e.id);
            match &pf.construction_classes {
                None => assert_eq!(
                    a.construction_classes,
                    tess_core::construction::DEFAULT_CLASSES.to_vec(),
                    "{}: absent --construction-classes resolves to the default set",
                    e.id
                ),
                Some(c) => assert_eq!(c, &a.construction_classes, "{}: construction-classes", e.id),
            }
            for (name, l, r) in [
                ("symmetry-overlay", pf.symmetry_overlay, a.symmetry_overlay),
                ("vertex-orbits", pf.vertex_orbits, a.vertex_orbits),
                ("dual-overlay", pf.dual_overlay, a.dual_overlay),
                ("highlight-reflected", pf.highlight_reflected, a.highlight_reflected),
                ("large-tile-outline", pf.large_tile_outline, a.large_tile_outline),
                ("tile-marks", pf.tile_marks, a.tile_marks),
                ("prototile-insets", pf.prototile_insets, a.prototile_insets),
                ("strapwork-bands", pf.strapwork_bands, a.strapwork_bands),
            ] {
                assert_eq!(l, r, "{}: {}", e.id, name);
            }
            assert_eq!(pf.palette, a.palette, "{}: palette", e.id);
            // The `--param` overrides (the 2026-12-06 consolidation):
            // the pane parser and the CLI collect the SAME raw
            // (id, value) pairs in the SAME order (the repeatable
            // arm) — field-for-field agreement on every entry.
            assert_eq!(pf.params, a.params, "{}: param", e.id);
            // The θ-freedom pair is pinned field-for-field: absent on
            // every entry (the θ-search posting that carried the
            // engine's winning coordinates was removed by the 2026-12-02
            // user evaluation ruling; the field pin stays so a future
            // posting that does is matched against the CLI exactly).
            assert_eq!(pf.two_point_theta, a.two_point_theta, "{}: two-point-theta", e.id);
            assert_eq!(pf.two_point_delta, a.two_point_delta, "{}: two-point-delta", e.id);
            // The view-only export surface stays out of the entry
            // table (no --mirror / --center / deform / supertile /
            // motif-offset flags posted — the pane parser would refuse
            // them, and this pin names them if one ever lands).
            assert!(!a.mirror, "{}: mirror", e.id);
            assert!(!a.highlight_supertiles, "{}: highlight-supertiles", e.id);
            assert!(a.deform.is_none(), "{}: deform", e.id);
            assert!(a.center.is_none(), "{}: center", e.id);
            assert!(a.motif_offset.is_none(), "{}: motif-offset", e.id);
        }
    }

    /// The pane render fix — TUI flag application: opening a pane
    /// entry applies the canvas-carried toggles (the aperiodic pair —
    /// the ONLY flags the raster honors), the status line shows them,
    /// walking re-applies the NEXT entry's flags, Escape clears
    /// (never leaking into a registry render), and the detail card
    /// captions the split per entry (marks/insets/bands stay UNSET
    /// here — the raster draws nothing for them; they are captioned
    /// export-only). The 2026-12-02 roster carries NO aperiodic-pair
    /// or fused-weave entry (the hat triple and the girih-qp
    /// prototype left in the surgery), so the status-line and
    /// fused-weave caption laws run through test-only fixtures via
    /// the SAME `apply_exp_flags` / `pane_caption_lines` paths the
    /// pane uses — never posted entries.
    #[test]
    fn pane_open_applies_flags_and_clears_on_exit() {
        let id_pos = |s: &str| {
            crate::experimental::entries()
                .iter()
                .position(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        // (200×60: the detail card's text region is the pane height
        // minus the thumbnail half — 30 rows clips the wrapped
        // origin/note before the caption lines; 60 shows the whole
        // card. Width 200 puts the render-status aperiodic segment
        // inside the truncation window too.)
        let mut term = Terminal::new(TestBackend::new(200, 60)).unwrap();
        let mut tui = fresh_tui();
        tui.exp_tab = true;
        tui.exp_cursor = id_pos("exp-penrose-motif22e-orbits");
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.exp_render, Some(0));
        // The 2026-12-02 roster carries no aperiodic-pair entry: the
        // penrose entry's motif/orbits/angle are export-only on the
        // TUI raster, so the canvas state stays at the bare defaults.
        assert!(
            !tui.highlight_reflected && !tui.large_tile_outline,
            "the penrose entry carries no aperiodic pair"
        );
        assert!(
            !tui.tile_marks && !tui.prototile_insets,
            "marks/insets stay UNSET: the raster draws nothing for them (captioned instead)"
        );
        // Walk → the next AH entry (exp-ah-col-20-80): since the
        // 2026-12-15 wave-2 consolidation it carries --param overrides
        // on its merged carrier, but params are app-parameter state,
        // never canvas toggles — the canvas stays on the base tiling.
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.exp_render, Some(id_pos("exp-ah-col-20-80")));
        assert!(
            !tui.highlight_reflected && !tui.large_tile_outline,
            "the redirected entry applies no aperiodic state"
        );
        assert!(!tui.tile_marks && !tui.prototile_insets);
        // Walk the rest of the roster to the LAST entry
        // (exp-zellij-star8-saft-patch): the canvas state never
        // changes (the three wave-2 redirected entries carry --param
        // overrides only — never canvas toggles).
        for _ in 0..17 {
            key(&mut tui, KeyCode::Right);
        }
        assert_eq!(
            tui.exp_render,
            Some(id_pos("exp-zellij-star8-saft-patch"))
        );
        assert!(!tui.highlight_reflected && !tui.large_tile_outline);
        assert!(!tui.tile_marks && !tui.prototile_insets);
        // A final Right wraps to the FIRST entry (penrose): still no
        // aperiodic state — no roster entry carries the pair.
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.exp_render, Some(id_pos("exp-penrose-motif22e-orbits")));
        assert!(!tui.highlight_reflected && !tui.large_tile_outline);
        assert!(!tui.tile_marks);
        // The aperiodic pair's raster law (the hat triple left the
        // pane in the 2026-12-02 surgery): applied PROGRAMMATICALLY
        // through the same `apply_exp_flags` mapping the pane-open
        // path uses — the status line names both toggles.
        let aperiodic_fix = crate::experimental::ExpEntry {
            id: "exp-test-aperiodic-fixture",
            title: "test fixture",
            tiling: "hat",
            flags: "--highlight-reflected --large-tile-outline",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: crate::experimental::EXPERIMENTAL_STATUS,
        };
        tui.apply_exp_flags(&aperiodic_fix);
        assert!(tui.highlight_reflected, "the fixture's hl flag applies");
        assert!(tui.large_tile_outline, "the fixture's lto flag applies");
        assert!(
            !tui.tile_marks && !tui.prototile_insets,
            "marks/insets stay UNSET on the TUI raster"
        );
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("f:reflect-hl") && text.contains("o:large-outline"),
            "the status line shows the pane-applied aperiodic pair: {text}"
        );
        // Escape (the real exit path): the derived state clears.
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.exp_render, None);
        assert!(!tui.highlight_reflected && !tui.large_tile_outline);
        // The pane detail card carries the per-entry caption split.
        tui.exp_cursor = id_pos("exp-penrose-motif22e-orbits");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("canvas: base tiling only"),
            "the TUI raster carries nothing for the motif entry: {text}"
        );
        let line = text
            .lines()
            .find(|l| l.contains("export-only here:"))
            .unwrap_or_else(|| panic!("the motif entry must caption an export-only line: {text}"));
        for needle in ["motif 22e", "vertex-orbits", "strapwork 60°"] {
            assert!(
                line.contains(needle),
                "the motif entry's export-only line must name {needle:?}: {line}"
            );
        }
        // A flag-free AH entry captions "base tiling only" with NO
        // export-only remainder: the θ-field is the card's own
        // stored configuration, so nothing stays export-only.
        tui.exp_cursor = id_pos("exp-ah-col-35-60");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("canvas: base tiling only"),
            "the flag-free entry captions the base tiling only: {text}"
        );
        assert!(
            !text.contains("export-only here:"),
            "a flag-free entry has no export-only remainder: {text}"
        );
        // The wave-2 repointed entry (exp-ah-col-20-80 → carrier
        // ah-col-35-60 at --param theta_k_a=20 theta_k_b=80): the
        // overrides are canvas-live on both surfaces, so the caption
        // names them as applied — never export-only.
        tui.exp_cursor = id_pos("exp-ah-col-20-80");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("canvas: + param theta_k_a=20, param theta_k_b=80"),
            "the repointed entry captions its applied --param overrides: {text}"
        );
        assert!(
            !text.contains("export-only here:"),
            "the --param overrides are canvas-live, nothing export-only: {text}"
        );
        // Fused-weave caption coverage: the last entry that carried
        // the fused-weave pair (exp-girih-qp-interleave) left the
        // pane in the 2026-12-02 surgery; the caption law stays
        // covered directly through `pane_caption_lines` with a
        // test-only flag string, never a posted entry.
        let (applied, omitted) = tess_core::experimental::pane_caption_lines(
            "--strapwork 54 --medallion-weave --interstitial-weave star:75",
            tess_core::experimental::PaneSurface::Tui,
        );
        assert_eq!(
            applied, "canvas: base tiling only",
            "the TUI raster draws none of the fused-weave set"
        );
        let line = omitted.expect("the fused-weave set must caption an export-only line");
        for needle in ["strapwork 54°", "medallion-weave", "interstitial-weave star:75"] {
            assert!(
                line.contains(needle),
                "the fused-weave caption must name {needle:?}: {line}"
            );
        }
    }

    /// The 2026-12-06 parametric consolidation on the TUI: opening a
    /// redirected pane entry (exp-ah-oct-70 → carrier ah-oct-25 with
    /// `--param theta=70`) lands the override on the LIVE App — the
    /// open order select → flags → params — walking re-applies the
    /// next entry's overrides, the render status line captions a named
    /// failure (the pane detail card is hidden while Render is open),
    /// and Escape clears the caption (never leaking into a registry
    /// render).
    #[test]
    fn pane_open_applies_entry_params_to_app() {
        let id_pos = |s: &str| {
            crate::experimental::entries()
                .iter()
                .position(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        let theta = |tui: &Tui| {
            tui.app
                .param_value(tess_core::params::ParamId::new("theta"))
        };
        let mut tui = fresh_tui();
        tui.exp_tab = true;
        // exp-ah-oct-70: the carrier ah-oct-25 at --param theta=70.
        tui.exp_cursor = id_pos("exp-ah-oct-70");
        key(&mut tui, KeyCode::Enter);
        assert_eq!(tui.mode, Mode::Render);
        assert_eq!(tui.exp_render, Some(id_pos("exp-ah-oct-70")));
        assert_eq!(
            tui.app.selected_id(),
            "ah-oct-25",
            "the parametric carrier is the selection"
        );
        assert_eq!(
            theta(&tui),
            Some(tess_core::params::ParamValue::Float(70.0)),
            "the --param theta=70 override lands on the live App"
        );
        assert_eq!(tui.exp_param_err, None, "a valid override never captions an error");
        // Walk to the NEXT entry (exp-ah-oct-80): the same carrier,
        // the override moves to theta=80 (the walk re-applies, the
        // open order holds).
        key(&mut tui, KeyCode::Right);
        assert_eq!(tui.exp_render, Some(id_pos("exp-ah-oct-80")));
        assert_eq!(
            theta(&tui),
            Some(tess_core::params::ParamValue::Float(80.0)),
            "the walk re-applies the next entry's override"
        );
        // The failure path (test-only fixture — the live table carries
        // valid ids only): an unknown param id on the carrier captions
        // the NAMED error, and the render status line carries it (the
        // pane detail card is hidden while Render is open).
        let bad_fix = crate::experimental::ExpEntry {
            id: "exp-test-bad-param",
            title: "test fixture",
            tiling: "ah-oct-25",
            flags: "--param theta_nope=1",
            provenance: "test fixture",
            origin: "test fixture",
            note: "test fixture",
            status: crate::experimental::EXPERIMENTAL_STATUS,
        };
        tui.select_id_synced(bad_fix.tiling);
        tui.apply_exp_flags(&bad_fix);
        tui.exp_param_err =
            crate::experimental::apply_pane_params(&mut tui.app, bad_fix.flags).err();
        let err = tui
            .exp_param_err
            .clone()
            .expect("the unknown id captions a named error");
        assert!(err.contains("unknown parameter 'theta_nope'"), "{err}");
        assert!(err.contains("ah-oct-25"), "the error names the carrier: {err}");
        let mut term = Terminal::new(TestBackend::new(200, 60)).unwrap();
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("param error: unknown parameter 'theta_nope'"),
            "the render status line captions the param failure: {text}"
        );
        // Escape (the real exit path): the caption clears — the
        // derived state never leaks into a registry render.
        key(&mut tui, KeyCode::Esc);
        assert_eq!(tui.exp_param_err, None);
        assert_eq!(tui.exp_render, None);
        // The pane detail card carries the same caption while the pane
        // is open (Browse): the cursor sits on the errored entry.
        tui.exp_param_err = Some(err);
        tui.exp_cursor = id_pos("exp-ah-oct-70");
        term.draw(|f| render(f, &mut tui)).unwrap();
        let text = buffer_text(&term);
        assert!(
            text.contains("param error: unknown parameter 'theta_nope'"),
            "the pane detail card captions the param failure: {text}"
        );
    }

    /// The pane thumbnail's param flow: the entry's `--param` overrides
    /// resolve against the carrier's specs ([`pane_params`]), and the
    /// thumb cache key carries them — an override never collides with
    /// a default-keyed thumb entry (the card-grid thumbs keep the
    /// plain defaults; only the pane detail renders the overrides).
    #[test]
    fn pane_thumb_params_flow_to_cache_key() {
        // PERF (M312, test-only): M304 shared registry, not a fresh build.
        let registry = crate::export_registry();
        let carrier = registry.get("ah-oct-25").expect("carrier registered");
        // The overrides resolve against the carrier's self-describing
        // specs (the same kind-aware resolution as the canvas path).
        let pp = crate::experimental::pane_params(carrier, "--param theta=70")
            .expect("the posted override resolves");
        assert_eq!(
            pp.get(tess_core::params::ParamId::new("theta")),
            Some(tess_core::params::ParamValue::Float(70.0)),
            "theta=70 overrides the carrier default"
        );
        // The cache key component carries the override — the thumb
        // key law (`id|params|mode|wxh`) never collides with the
        // default-keyed entry.
        let default_params = ParamSet::default_for(carrier.params());
        let key_pp = thumb::params_key(carrier.params(), &pp);
        let key_def = thumb::params_key(carrier.params(), &default_params);
        assert_ne!(key_pp, key_def, "an override never collides with a default key");
        assert!(key_pp.contains("theta=70"), "the override rides the key: {key_pp}");
        assert!(key_def.contains("theta=25"), "the carrier default is 25: {key_def}");
        // A malformed flag string is a NAMED error (the thumbnail path
        // falls back to defaults on it; the open path captions it).
        let err = crate::experimental::pane_params(carrier, "--param theta_nope=1")
            .unwrap_err();
        assert!(err.contains("unknown parameter 'theta_nope'"), "{err}");
    }

    #[test]
    fn experimental_entries_export_smoke() {
        // Gate 7: every seeded entry renders through the real export
        // path — exit-Ok and a non-trivial SVG. Modest 400×300 view:
        // the reviewed surface is the flag set, not the capture size
        // (the cited reports own the measurement-size pins; the
        // gallery holds full-size reference renders).
        let tmp = std::env::temp_dir()
            .join(format!("tess_tui_exp_smoke_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).expect("temp dir");
        for e in crate::experimental::entries() {
            let path = tmp.join(format!("{}.svg", e.id));
            let mut args = crate::experimental::export_args(e);
            args.extend(
                [
                    "--width",
                    "400",
                    "--height",
                    "300",
                    "--out",
                    path.to_str().expect("utf-8 temp path"),
                ]
                .map(str::to_string),
            );
            crate::export(&args)
                .unwrap_or_else(|err| panic!("entry {} export failed: {err}", e.id));
            let bytes = std::fs::read(&path)
                .unwrap_or_else(|_| panic!("entry {} wrote no SVG", e.id));
            assert!(
                bytes.len() > 1000,
                "entry {} SVG suspiciously small: {} B",
                e.id,
                bytes.len()
            );
            assert!(
                bytes.starts_with(b"<svg"),
                "entry {} is not an SVG document",
                e.id
            );
            let _ = std::fs::remove_file(&path);
        }
        let _ = std::fs::remove_dir(&tmp);
    }
}
