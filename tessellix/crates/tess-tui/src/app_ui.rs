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
    /// xterm-256 index tables, slot-indexed by [`ColorMode::slot`]
    /// (review R4): one quantized ramp per canonical mode —
    /// `paint::palette_for(mode)` through [`paint::rgb_to_256`] —
    /// built once by [`palette256_tables`]. Selection at every raster
    /// call is the slot lookup [`Tui::palette256_for`], never a
    /// per-mode match.
    palette256: [Vec<u8>; ColorMode::ALL.len()],
    /// Highlight twin per canonical slot (same slot indexing as
    /// `palette256`): [`paint::reflected_palette_256`] of the slot's
    /// ramp. The `f` toggle passes the twin for the active ramp to
    /// [`raster::raster_aperiodic`], which paints reflected tiles
    /// through it.
    twin256: [Vec<u8>; ColorMode::ALL.len()],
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

/// The xterm-256 ramp tables, slot-indexed by [`ColorMode::slot`]
/// (review R4): per canonical mode, the mode's own ramp
/// (`paint::palette_for` — the core's single mode → ramp source)
/// quantized through [`paint::rgb_to_256`], plus its highlight twin
/// ([`paint::reflected_palette_256`] of the same ramp). Single
/// construction source for `Tui::new` and the test fixture; the raster
/// call sites select through [`Tui::palette256_for`] /
/// [`Tui::twin256_for`], never a per-mode match.
fn palette256_tables() -> ([Vec<u8>; ColorMode::ALL.len()], [Vec<u8>; ColorMode::ALL.len()]) {
    let palette256 = std::array::from_fn(|i| {
        paint::palette_for(ColorMode::ALL[i])
            .iter()
            .map(|&c| paint::rgb_to_256(c))
            .collect()
    });
    let twin256 = std::array::from_fn(|i| {
        paint::reflected_palette_256(paint::palette_for(ColorMode::ALL[i]))
    });
    (palette256, twin256)
}

impl Tui {
    fn new() -> Self {
        let registry = tess_tilings::registry();
        // The classification table (tess-tilings::classification)
        // supplies each card's declared schema and drives the declared
        // tab sort orders (pentagon types, 2-uniform configurations,
        // Laves ranks, wallpaper crystal systems).
        let tabs = browse::browse_tabs_with(&registry, tess_tilings::classification);
        // One construction source for the slot-indexed ramp tables
        // (review R4): the same helper the test fixture uses, so a
        // mode can never gain a hand-maintained quantization arm.
        let (palette256, twin256) = palette256_tables();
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

    /// The xterm-256 ramp for `mode` — the mode's own quantized
    /// palette table, selected by [`ColorMode::slot`] (review R4: one
    /// slot lookup, no per-mode match). The single selection source
    /// for every raster call site. Takes the table (not `&self`) so
    /// call sites borrow only the `palette256` field — the thumb cache
    /// keeps its mutable borrow of `tui.thumbs` alongside.
    fn palette256_for(tables: &[Vec<u8>; ColorMode::ALL.len()], mode: ColorMode) -> &[u8] {
        &tables[mode.slot()]
    }

    /// The highlight twin of the ramp selected for `mode` — the same
    /// slot lookup as [`Tui::palette256_for`] over the twin table
    /// (review R4: the twin table is slot-indexed by the canonical
    /// mode order, so the two selectors can never disagree about which
    /// ramp a mode owns).
    fn twin256_for(tables: &[Vec<u8>; ColorMode::ALL.len()], mode: ColorMode) -> &[u8] {
        &tables[mode.slot()]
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
    // Ramp selection: the one slot-indexed law (review R4) —
    // `Tui::palette256_for`, backed by the `palette256_tables`
    // construction. The fixed rainbow-only palette was the same
    // mode-blind hazard 2 the GUI browse path had — every non-rainbow
    // mode rendered rainbow thumbnails.
    let palette256: &[u8] = Tui::palette256_for(&tui.palette256, mode);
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
    let palette256: &[u8] = Tui::palette256_for(&tui.palette256, mode);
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
            let palette256: &[u8] = Tui::palette256_for(&tui.palette256, tui.app.color_mode);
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
                tui.highlight_reflected.then(|| Tui::twin256_for(&tui.twin256, tui.app.color_mode)),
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
mod tests;
