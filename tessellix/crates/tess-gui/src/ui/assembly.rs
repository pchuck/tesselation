use std::collections::HashMap;

use tess_core::paint;
use tess_core::params::{ParamKind, ParamSet, ParamValue};
use tess_core::tiling::Tiling;
use tess_core::view::ColorMode;

use super::{ExpCache, GuiApp, GuiMode, Meta, RenderCache, RenderFlags, RenderJob, RenderKey, ToggleCaps};
use super::layout_fingerprint;
use tess_core::svg::line_bbox_endpoints;
use super::cards::*;
use super::layout::*;
use super::preview::*;
use super::search::*;
use super::text::*;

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
    pub(super) fn seed_registry() -> tess_core::Registry {
        tess_core::Registry::new().register(tess_tilings::families::uniform::square::spec())
    }

    /// The shared construction: everything except the tab list. The
    /// caller supplies the registry — `new()` hands the full registry,
    /// `new_lazy()` a one-card seed. The `App` (selected tiling, the
    /// zoom label's 100% baseline) and the full field set are built
    /// here; the tab list is filled by [`GuiApp::apply_tabs`] —
    /// synchronously by [`GuiApp::new`], by the worker thread on
    /// [`GuiApp::new_lazy`]'s poll.
    pub(super) fn new_unloaded(registry: tess_core::Registry) -> Self {
        let app = tess_core::App::new(registry, 60.0);
        // The zoom label's 100% baseline: the construction zoom (the
        // render bar has no other record of "default zoom").
        let zoom_default = app.viewport.zoom;
        let selected = app.selected_id().to_string();
        Self {
            app,
            mode: GuiMode::Browse,
            left_pane_open: true,
            meta: None,
            render_cache: None,
            render_cache_misses: 0,
            render_tx: None,
            render_rx: None,
            render_requested: None,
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
            toggle_rects: Vec::new(),
            render_bar_rect: None,
            render_left_rect: None,
            color_mode_combo_rect: None,
            param_widgets: Vec::new(),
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
    pub(super) fn apply_tabs(&mut self, tabs: Vec<tess_core::Tab>) {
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
    pub(super) fn start_tab_load(&mut self, wake: &egui::Context) {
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
    pub(super) fn poll_async_work(&mut self, ctx: &egui::Context) {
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
                    // A render worker started against the seed registry
                    // holds the WRONG registry clone: stop it; the next
                    // canvas pass starts a fresh worker with the loaded one.
                    self.stop_render_worker();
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
        // Async canvas results (the render worker): install every landed
        // result for the currently selected card as the canvas cache; the
        // worker wakes the UI thread after sending, so this poll runs in
        // the very next frame.
        if let Some(rx) = self.render_rx.take() {
            loop {
                match rx.try_recv() {
                    Ok(cache) => self.apply_render_result(cache),
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        self.render_rx = Some(rx);
                        break;
                    }
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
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
    pub(super) fn params_fingerprint(&self) -> String {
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
    /// which every generator covers quickly (aperiodic patches grow
    /// from the origin) — so a refresh never kicks off view-sized
    /// generation, and panning the view never touches this path.
    ///
    /// Slider-drag fast path (async render): when the canvas cache already
    /// belongs to the current card, its freshest result carries the exact
    /// same symmetry/periodic metadata the tiny probe would derive — read
    /// it from the cache for free. While the parameters lag the cache (a
    /// param-change render is pending), keep the last metadata for this
    /// card rather than re-running the probe on every slider tick (the
    /// IH cards' probe alone measured 15–170 ms in debug builds). Only a
    /// selection change (or a first look with no cache for the card) pays
    /// the one-off probe.
    pub(super) fn metadata(&mut self) -> &Meta {
        let id = self.app.selected_id().to_string();
        let fp = self.params_fingerprint();
        let key = format!("{id}{fp}");
        if self.meta.as_ref().is_none_or(|m| m.key != key) {
            let cache_for_id = self.render_cache.as_ref().filter(|c| c.key.id == id);
            if let Some(c) = cache_for_id {
                if c.key.params == fp {
                    self.meta = Some(Meta {
                        key,
                        id,
                        symmetry: c.result.symmetry,
                        periodic: c.result.periodic,
                    });
                } else if self.meta.as_ref().is_none_or(|m| m.id != id) {
                    // No metadata for this card yet: one-off probe.
                    let r = self.app.result_region(tess_core::BBox::new(
                        tess_core::Vec2::new(-0.5, -0.5),
                        tess_core::Vec2::new(0.5, 0.5),
                    ));
                    self.meta = Some(Meta {
                        key,
                        id,
                        symmetry: r.symmetry,
                        periodic: r.periodic,
                    });
                }
                // Otherwise: keep this card's prior meta while the canvas
                // worker computes the pending parameters.
            } else {
                // Selection changed / no canvas cache for this card: the
                // one-off probe (the historical path).
                let r = self.app.result_region(tess_core::BBox::new(
                    tess_core::Vec2::new(-0.5, -0.5),
                    tess_core::Vec2::new(0.5, 0.5),
                ));
                self.meta = Some(Meta {
                    key,
                    id,
                    symmetry: r.symmetry,
                    periodic: r.periodic,
                });
            }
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
        // Browse carries its own lightweight title strip. Render's
        // single-row navigation strip (with the About button in its
        // left cluster) replaces the old titlebar so the identifier is
        // never painted twice; the window title already names the app,
        // so no redundant "tessellix" heading is painted here.
        if self.mode == GuiMode::Browse {
            egui::TopBottomPanel::top("titlebar").show(ctx, |ui| {
                ui.horizontal(|ui| {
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
        }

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
    pub(super) fn draw_about(&mut self, ctx: &egui::Context) {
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
    pub(super) fn release_tab_focus(ctx: &egui::Context) {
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
    pub(super) fn move_exp_cursor(&mut self, step: i32) {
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
    pub(super) fn walk_tab_band(&mut self, delta: i32) {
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
    pub(super) fn open_exp_entry(&mut self) {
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
        self.left_pane_open = true;
    }

    /// Apply the entry's flags to the live render state (the pane
    /// render fix — pane-open overrides the bare `select_id_synced`
    /// defaults, which reset params to `default_for`): the
    /// canvas-carried flags set their toggles, and the bands twin's
    /// contact angle + palette come from the entry's `--strapwork` /
    /// `--palette`. A parse failure applies nothing (the toggles reset
    /// to off — the base tiling renders) and the detail card captions
    /// the whole entry — never a silent subset.
    pub(super) fn apply_exp_flags(&mut self, e: &tess_core::experimental::ExpEntry) {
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
    pub(super) fn clear_exp_flags(&mut self) {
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
    pub(super) fn pane_keys(&mut self, ctx: &egui::Context) {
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
    pub(super) fn draw_experimental_pane(&mut self, ctx: &egui::Context) {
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
    pub(super) fn draw_browse(&mut self, ctx: &egui::Context) {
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
    pub(super) fn set_card_target_w(&mut self, w: f32) {
        self.set_card_target_w_impl(w.clamp(CARD_W_MIN, CARD_W_MAX));
    }

    /// Column-stepping path: the target IS the column geometry
    /// (`avail/cols`, [`card_target_for_cols`]), which legitimately
    /// leaves `[CARD_W_MIN, CARD_W_MAX]` on either side — few huge
    /// cards or many small ones are the point of a column step. The
    /// wheel path keeps the clamp; this one only prunes.
    pub(super) fn set_card_target_w_exact(&mut self, w: f32) {
        self.set_card_target_w_impl(w);
    }

    pub(super) fn set_card_target_w_impl(&mut self, w: f32) {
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
    pub(super) fn step_card_columns(&mut self, delta: i32) {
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
    /// Render left-margin drop-down, the Browse preview band). Sets the preview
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
    pub(super) fn set_preview_mode(&mut self, m: Option<ColorMode>) {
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
    pub(super) fn card_preview_mode(&self, tiling: &dyn tess_core::tiling::Tiling) -> ColorMode {
        self.preview_mode.unwrap_or_else(|| tiling.default_color_mode())
    }

    /// `App::select_id` plus the preview-override re-application:
    /// `select_id` resets `app.color_mode` to the newly selected
    /// tiling's default (the shared tess-core behavior), but an
    /// explicit mode choice made in either selector is meant to
    /// survive card navigation, so while an override is set the canvas
    /// returns to it. With no override the historical per-tiling
    /// default behavior is untouched.
    pub(super) fn select_id_synced(&mut self, id: &str) {
        self.app.select_id(id);
        if let Some(m) = self.preview_mode {
            self.app.color_mode = m;
        }
    }

    /// The classification record for the currently selected tiling —
    /// the detail view reads it from the selected card (the registry
    /// snapshot Browse renders and the detail panel both carry the
    /// same record, never a placeholder).
    pub(super) fn selected_class(&self) -> tess_core::TilingClass {
        self.selected_card().map(|c| c.class).unwrap_or(tess_core::TilingClass::EMPTY)
    }

    /// The full browse card for the currently selected tiling, or
    /// `None` when nothing is selected (empty tab). `CardMeta` is
    /// `Copy`, so the caller owns a value and no borrow of `self.tabs`
    /// survives the call.
    pub(super) fn selected_card(&self) -> Option<tess_core::CardMeta> {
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
    pub(super) fn step_depth(&mut self, dir: i32) -> bool {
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

    /// Gap between an inline subtitle label and its value (a compact
    /// space, not egui's default 8 px widget spacing).
    const DETAIL_INLINE_GAP: f32 = 4.0;

    /// Section header in the Render left margin: bold and slightly
    /// larger than body text (2026-12-26 readability ruling).
    fn section_header(ui: &mut egui::Ui, text: &str) {
        ui.label(
            egui::RichText::new(text)
                .strong()
                .size(Self::SECTION_HEADER_SIZE),
        );
    }

    /// One `name: value` row of the Set Details section. The label is
    /// bold; when the whole pair fits on one line inside the available
    /// width it paints inline (`wallpaper group: p4m`), otherwise the
    /// value drops to its own line below the label.
    fn detail_kv(ui: &mut egui::Ui, label: &str, value: &str) {
        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let measure = |text: &str| -> f32 {
            ui.fonts(|f| {
                f.layout(
                    text.to_owned(),
                    font_id.clone(),
                    egui::Color32::PLACEHOLDER,
                    f32::INFINITY,
                )
                .size()
                .x
            })
        };
        let fits_inline =
            measure(label) + Self::DETAIL_INLINE_GAP + measure(value) <= ui.available_width();
        if fits_inline {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = Self::DETAIL_INLINE_GAP;
                ui.label(egui::RichText::new(label).strong());
                ui.label(value);
            });
        } else {
            ui.label(egui::RichText::new(label).strong());
            ui.label(value);
        }
    }

    /// The set details block, anchored in the Render left control pane
    /// above the bottom `About` button (shown with the pane itself via
    /// the top-bar `Left Pane` toggle; no new `RenderKey`). The symmetry readout sits
    /// at the top of the section, then the card metadata. Per the
    /// 2026-12-26 readability ruling: section headers are bold and
    /// slightly larger than body text, the subtitle labels are bold,
    /// and a label/value pair paints on ONE line when both fit in the
    /// available width (e.g. `wallpaper group: p4m`), otherwise the
    /// value drops onto its own line below the label.
    ///
    /// * symmetry readout — wallpaper group, lattice kind, basis
    ///   vectors (when periodic), notes (when declared); cached per
    ///   tiling + parameter values through a tiny fixed probe region.
    /// * PART 1 — prototile count + tile-set summary from the
    ///   selected tiling's classification record (vertex config
    ///   included; `"not declared"` for a missing field).
    /// * PART 2 — source/year (only when declared) and the per-tiling
    ///   doc path.
    /// * PART 3 — parameter-count reference when params are declared.
    /// * F3 — Islamic family cards only: the library section key
    ///   derived by [`tess_core::browse::islamic_section_key`] and the
    ///   θK/δ contact angle (only when declared).
    pub(super) fn draw_detail_view(&mut self, ui: &mut egui::Ui) {
        Self::section_header(ui, "Set Details");

        // === symmetry readout (same cached metadata source). ===
        let meta_lines: Vec<(String, String)> = {
            let m = self.metadata();
            let mut lines = Vec::new();
            lines.push(("wallpaper group:".to_string(), m.symmetry.group.to_string()));
            lines.push(("lattice:".to_string(), m.symmetry.lattice.to_string()));
            if let Some([l1, l2]) = m.periodic {
                lines.push((
                    "basis:".to_string(),
                    format!("({:.2},{:.2}) ({:.2},{:.2})", l1.x, l1.y, l2.x, l2.y),
                ));
            }
            if let Some(n) = m.symmetry.notes {
                lines.push(("notes:".to_string(), n.to_string()));
            }
            lines
        };
        for (k, v) in &meta_lines {
            Self::detail_kv(ui, k, v);
        }
        ui.separator();

        let class = self.selected_class();
        let id = self.app.selected_id().to_string();

        // === PART 1 — prototiles + tile-set summary. ===
        Self::detail_kv(
            ui,
            "prototiles:",
            &class
                .prototiles
                .map(|n| n.to_string())
                .unwrap_or_else(|| "not declared".to_string()),
        );
        Self::detail_kv(ui, "tile set:", class.tile_set.unwrap_or("not declared"));
        Self::detail_kv(ui, "vertex config:", class.vertex_config.unwrap_or("not declared"));

        // === PART 2 — source/year + per-tiling doc path. ===
        if let Some(source) = class.source {
            let year = class.year.map(|y| format!(" ({y})")).unwrap_or_default();
            Self::detail_kv(ui, "source:", &format!("{source}{year}"));
        }
        Self::detail_kv(ui, "doc:", &tiling_doc_path(&id));

        // === PART 3 — parameter-count reference. ===
        let n_params = self.app.tiling().params().len();
        if n_params > 0 {
            Self::detail_kv(ui, "parameters:", &format!("{n_params} declared"));
        }

        // === F3 — Islamic parameters (Islamic family cards only). ===
        if class.in_family(tess_core::classify::FAMILY_ISLAMIC) {
            ui.separator();
            if let Some(card) = self.selected_card() {
                let label = tess_core::browse::islamic_section_key(&card);
                Self::detail_kv(ui, "islamic family:", &format!("{label} · {ISLAMIC_FAMILY_DOC}"));
            }
            if let Some(contact) = class.contact_angle {
                Self::detail_kv(ui, "θK/δ:", contact);
            }
        }
    }

    /// The Browse preview band's color-mode row: `default` (follow
    /// each tiling's own preview mode) plus the same eleven options as
    /// the Render drop-down, through the shared
    /// [`mode_selector_row`]. Records every option's rect for the
    /// headless click test (the `card_rects` precedent).
    pub(super) fn draw_preview_mode_row(&mut self, ui: &mut egui::Ui) {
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

    /// Render mode: Escape/arrow handling, the single-row top
    /// navigation strip (left: back / prev / next / zoom cluster
    /// `−`/label/`+` / Left Pane toggle; centered bold set identifier),
    /// the left control pane when open (parameters, display toggles,
    /// color-mode drop-down, view center, Reset section, bottom-anchored
    /// Set Details, and the About button at the pane bottom), and the
    /// canvas filling the remaining space (the whole window below the
    /// top strip when the left pane is toggled off).
    pub(super) fn draw_render(&mut self, ctx: &egui::Context) {
        // Diagnostics are refreshed every pass (the pane can be hidden).
        self.toggle_rects.clear();
        self.render_left_rect = None;
        self.center_set_rect = None;
        self.color_mode_combo_rect = None;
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
            let bar_rect = ui.max_rect();
            self.render_bar_rect = Some(bar_rect);
            let mut cluster_right = bar_rect.min.x;
            ui.horizontal(|ui| {
                // Left cluster: back, prev/next, zoom cluster, Left Pane
                // toggle. Physical zoom cluster (wheel/pinch don't arrive
                // on every desktop): −/+ step around the canvas center,
                // the percentage label doubles as zoom-reset.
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
                ui.separator();
                if ui.button("−").clicked() {
                    self.zoom_by_step(-1);
                }
                if ui
                    .button(self.zoom_label())
                    .on_hover_text("reset zoom to 100%")
                    .clicked()
                {
                    self.zoom_reset();
                }
                if ui.button("+").clicked() {
                    self.zoom_by_step(1);
                }
                ui.separator();
                let pane_label = if self.left_pane_open {
                    "Left Pane ▾"
                } else {
                    "Left Pane ▴"
                };
                if ui.button(pane_label).clicked() {
                    self.left_pane_open = !self.left_pane_open;
                }
                cluster_right = ui.min_rect().max.x;
            });

            // The bold set identifier is painted truly centered on the
            // window (the right-hand reset moved into the left pane's
            // Reset section below View), shifted right only when a
            // long name would collide with the left navigation cluster.
            let visuals = ui.visuals();
            let mut job = egui::text::LayoutJob::default();
            let name_fmt = egui::TextFormat {
                font_id: egui::FontId::proportional(16.0),
                color: visuals.strong_text_color(),
                ..Default::default()
            };
            job.append(self.app.tiling().name(), 0.0, name_fmt.clone());
            // The honest no-status-line adjustment: a pane-opened render
            // marks itself yellow beside the bold identifier, and a named
            // `--param` error rides the marker (this bar is the GUI's
            // status line — the pane's detail card is hidden while the
            // render is open): a named param error is never a silent
            // subset.
            if let Some(i) = self.exp_render {
                if let Some(e) = tess_core::experimental::entries().get(i) {
                    job.append(
                        &format!("  [EXPERIMENTAL {}]", e.id),
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::proportional(14.0),
                            color: egui::Color32::from_rgb(255, 200, 60),
                            ..Default::default()
                        },
                    );
                    if let Some(err) = &self.exp_param_err {
                        job.append(
                            &format!("  param error: {err}"),
                            0.0,
                            egui::TextFormat {
                                font_id: egui::FontId::proportional(14.0),
                                color: egui::Color32::from_rgb(230, 80, 80),
                                ..Default::default()
                            },
                        );
                    }
                }
            }
            let galley = ui.fonts(|f| f.layout_job(job));
            let size = galley.size();
            let clear_x = cluster_right + 8.0;
            let mut x = bar_rect.center().x - size.x / 2.0;
            if x < clear_x {
                x = clear_x;
            }
            let right_limit = bar_rect.max.x - 8.0 - size.x;
            if x > right_limit {
                x = right_limit.max(clear_x);
            }
            let y = bar_rect.center().y - size.y / 2.0;
            ui.painter().galley(egui::pos2(x, y), galley, visuals.text_color());
        });

        // The left control pane (visible unless toggled off by the
        // top-bar `Left Pane` control): configurable controls fill the
        // upper scrollable part, Set Details is anchored above the
        // bottom edge, and the About button sits at the very bottom.
        if self.left_pane_open {
            egui::SidePanel::left("render_controls")
                .resizable(false)
                .exact_width(Self::RENDER_LEFT_PANEL_W)
                .show(ctx, |ui| {
                    self.render_left_rect = Some(ui.max_rect());
                    // About pinned at the bottom edge of the left pane
                    // (non-focusable: mouse-only, never enters the focus
                    // chain ahead of the keyboard guard).
                    egui::TopBottomPanel::bottom("render_left_about")
                        .resizable(false)
                        .show_inside(ui, |ui| {
                            if ui
                                .add(egui::Button::new("About").sense(egui::Sense {
                                    click: true,
                                    drag: false,
                                    focusable: false,
                                }))
                                .clicked()
                            {
                                self.about_open = !self.about_open;
                            }
                        });
                    egui::TopBottomPanel::bottom("render_left_details")
                        .resizable(false)
                        .show_inside(ui, |ui| {
                            self.draw_detail_view(ui);
                        });
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            self.draw_render_controls(ui);
                        });
                });
        }

        self.draw_canvas(ctx);
    }

    /// Width of the left control margin in the Render view.
    pub(super) const RENDER_LEFT_PANEL_W: f32 = 252.0;

    /// Size of the Render margin section headers (body text is 14;
    /// slightly larger and bold per the 2026-12-26 readability ruling).
    pub(super) const SECTION_HEADER_SIZE: f32 = 16.0;

    /// The left control pane's content: tiling parameters (scale /
    /// rotation and θ/angle sliders when the card declares them, plus
    /// the substitution-depth stepper), the capability-gated display
    /// toggles (strapwork bands and the other overlays), the color-mode
    /// drop-down, the G2a view-center field, and the Reset section
    /// (returns the viewport pan/zoom, every declared parameter, the
    /// color mode, the display toggles and the center field to their
    /// defaults).
    pub(super) fn draw_render_controls(&mut self, ui: &mut egui::Ui) {
        self.draw_params(ui);
        self.draw_depth_stepper(ui);
        ui.separator();
        self.draw_render_toggles(ui);
        ui.separator();
        Self::section_header(ui, "Color mode");
        self.draw_color_mode_dropdown(ui);
        ui.separator();
        Self::section_header(ui, "View");
        // G2a — the GUI twin of the export's `--center`: a user-specified
        // viewport center next to the canvas (the drag-pan and `Reset All`
        // stay as they are; this is the THIRD center writer and the only
        // user-SPECIFIED one). Both commit paths land in
        // [`GuiApp::apply_center_input`] — a direct `viewport.center`
        // assignment, never `reset_view`, `select_id` or the
        // `default_view_center` hook (the M220 invariant).
        ui.horizontal(|ui| {
            let center_field = ui.add(
                egui::TextEdit::singleline(&mut self.center_input)
                    .hint_text("center X,Y")
                    .id(center_input_id())
                    .desired_width(100.0),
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
        });
        ui.separator();
        Self::section_header(ui, "Reset");
        if ui
            .button("Reset All")
            .on_hover_text(
                "reset everything on this card to defaults: pan and zoom, \
                 every parameter (scale, rotation, θ/angle, substitution depth, ...), \
                 color mode, display toggles, and the center field",
            )
            .clicked()
        {
            self.reset_all();
        }
    }

    /// The substitution-depth stepper for tilings declaring a depth-kind
    /// param ([`DEPTH_PARAM_ID`]) — same `step_by` + `set_param_value`
    /// funnel `draw_params` uses (the stepper is not a parallel control).
    /// Rendered beside the parameter editors in the left margin.
    pub(super) fn draw_depth_stepper(&mut self, ui: &mut egui::Ui) {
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
    }

    /// The capability-gated display toggles in the left control margin:
    /// each checkbox is emitted ONLY when its honest capability is true
    /// for the current selection ([`GuiApp::current_caps`] /
    /// [`ToggleCaps`]) — an inert card shows no silent no-op checkbox.
    /// Strapwork bands leads; the remaining overlays follow in the
    /// historical order. Every emitted rect is recorded for the headless
    /// visibility-matrix and placement tests.
    pub(super) fn draw_render_toggles(&mut self, ui: &mut egui::Ui) {
        let Some(caps) = self.current_caps().copied() else {
            return;
        };
        if !caps.any() {
            return;
        }
        if caps.strapwork_bands {
            let resp = ui
                .checkbox(&mut self.strapwork_bands, "strapwork bands")
                .on_hover_text(
                    "Islamic strapwork mode: draw the wall map's strands as thick \
                     ribbons — crossings are censused and woven in both regimes \
                     (the plan splits walls at interior crossings first): full \
                     interlace (over/under breaks) where the map weaves, flat \
                     capped bands where no break exists, the verdict annotated \
                     on-canvas — the canvas twin of \
                     --strapwork-bands (same DecorationPlan model as the SVG). The \
                     base tiling stays visible between the bands. Non-islamic cards \
                     surface an honest canvas error instead of painting. Shown only \
                     for islamic-family cards.",
                );
            self.toggle_rects
                .push(("strapwork bands".to_string(), resp.rect));
        }
        if caps.large_tile_outline {
            let resp = ui
                .checkbox(&mut self.large_tile_outline, "large-tile outline")
                .on_hover_text(
                    "Outline the large tiles of an aperiodic family card \
                     (all hats / all spectres / the turtle prototile) in orange — \
                     the canvas twin of --large-tile-outline. Shown only when the \
                     card emits outlined tiles (Hat / Spectre / Turtle).",
                );
            self.toggle_rects
                .push(("large-tile outline".to_string(), resp.rect));
        }
        if caps.highlight_reflected {
            let resp = ui
                .checkbox(&mut self.highlight_reflected, "highlight reflected")
                .on_hover_text(
                    "Fill reflected (mirror-image) tiles in a lightened accent of \
                     their own mode color — the canvas twin of --highlight-reflected. \
                     Shown only when the card emits reflected copies (the hat today).",
                );
            self.toggle_rects
                .push(("highlight reflected".to_string(), resp.rect));
        }
        if caps.tile_marks {
            let resp = ui
                .checkbox(&mut self.tile_marks, "tile marks")
                .on_hover_text(
                    "Dot the isohedral (IH) cards with their copies map: an aspect-class \
                     glyph per copy plus an arrow per edge naming the copy across it — \
                     the canvas twin of --tile-marks (same identity model as the SVG). \
                     Shown only when the card's tile_marks hook places marks.",
                );
            self.toggle_rects.push(("tile marks".to_string(), resp.rect));
        }
        if caps.prototile_insets {
            let resp = ui
                .checkbox(&mut self.prototile_insets, "prototile insets")
                .on_hover_text(
                    "Inside each parent tile of the shaped Nonperiodic cards, draw \
                     the substitution children's outlines at child scale in violet — \
                     the canvas twin of --prototile-insets (same dissection model \
                     as the SVG). Shown only when the card's prototile_insets hook \
                     places children.",
                );
            self.toggle_rects
                .push(("prototile insets".to_string(), resp.rect));
        }
    }

    /// The Render color-mode drop-down (left margin): the eleven
    /// [`ColorMode::ALL`] options in a combo box, selected by the live
    /// canvas mode. Picking one drives the same [`set_preview_mode`]
    /// funnel as the Browse preview row (canvas recolor + preview
    /// override in lockstep). Records the combo rect for the headless
    /// layout test.
    pub(super) fn draw_color_mode_dropdown(&mut self, ui: &mut egui::Ui) {
        let before = self.app.color_mode;
        let mut picked = before;
        let resp = egui::ComboBox::from_id_salt("render_color_mode")
            .selected_text(before.label())
            // Height fits all eleven modes without scrolling (the
            // default 200 px combo height clipped the last option).
            .height(300.0)
            .show_ui(ui, |ui| {
                for m in ColorMode::ALL {
                    ui.selectable_value(&mut picked, m, m.label());
                }
            });
        self.color_mode_combo_rect = Some(resp.response.rect);
        if picked != before {
            self.set_preview_mode(Some(picked));
        }
    }

    /// The full-width tab band: one selectable label per category in
    /// `TilingCategory::ALL` order with the card count (the match
    /// count while a search is active), then the search field, all in
    /// one wrapping row.
    pub(super) fn draw_tab_row(&mut self, ui: &mut egui::Ui) {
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
    pub(super) fn walk_render(&mut self, step: i32) {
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
    pub(super) fn search_jump(&mut self) {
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
    /// canvas beside the left control margin), with the left-margin
    /// Set Details section re-expanded — the
    /// TUI's `open_render` (cursor kept in sync so `Esc` returns to
    /// this card).
    pub(super) fn select_card(&mut self, id: &str) {
        self.select_id_synced(id);
        self.tab_selected[self.active_tab] = Some(id.to_string());
        // A registry-opened render is never pane-owned: Esc from here
        // lands on the grid, and Left/Right walk the tab, not the
        // entry list. Any flag-derived pane state clears with it.
        self.exp_render = None;
        self.clear_exp_flags();
        self.mode = GuiMode::Render;
        self.left_pane_open = true;
    }

    /// Switch the active tab, restoring that tab's remembered card
    /// (per-tab selection memory; the canvas shows it on the next
    /// entry to Render).
    pub(super) fn select_tab(&mut self, idx: usize) {
        if idx == self.active_tab {
            return;
        }
        self.restore_tab(idx);
    }

    /// The restoration half of [`GuiApp::select_tab`] without the
    /// same-index early return: make `idx` the active tab and restore its
    /// remembered card. Used by the pane exits (band click, Tab wrap),
    /// where the index can be unchanged while the selection is not.
    pub(super) fn restore_tab(&mut self, idx: usize) {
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
    pub(super) fn browse_filtered_ids(&self) -> Vec<&'static str> {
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
    pub(super) fn browse_cursor_index(&self) -> Option<usize> {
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
    pub(super) fn browse_walk(&mut self, step: i32) {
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
    pub(super) fn browse_open(&mut self) {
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
    pub(super) fn browse_keys(&mut self, ctx: &egui::Context) {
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
    pub(super) fn draw_card_grid(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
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
    pub(super) fn draw_card(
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
    pub(super) fn card_texture(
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
    pub(super) fn card_texture_async(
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
    pub(super) fn start_preview_pool(&mut self, ctx: &egui::Context) {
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
    pub(super) fn preview_texture(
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
    pub(super) fn preview_texture_with_params(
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
    pub(super) fn zoom_by_step(&mut self, dir: i32) {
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
    /// 100%); the center is untouched (Reset All re-centers too).
    pub(super) fn zoom_reset(&mut self) {
        if self.zoom_default > 0.0 {
            self.app.viewport.zoom = self.zoom_default;
        }
    }

    /// Reset everything on the selected card to defaults — the left
    /// pane's **Reset → Reset All** button: viewport center (the tiling's
    /// `default_view_center` hook or origin, via [`App::reset_view`])
    /// and zoom (the construction baseline), every declared parameter
    /// (scale, rotation, θ/angle, substitution depth, ...; the live
    /// param set is overwritten with `default_for` values), the color
    /// mode (clearing any preview override through
    /// [`GuiApp::set_preview_mode`] so canvas and previews return to
    /// the tiling's default), all flag-derived display toggles and
    /// pane-carried render state ([`GuiApp::clear_exp_flags`]), and the
    /// typed center field text.
    pub(super) fn reset_all(&mut self) {
        self.app.reset_view();
        self.zoom_reset();
        let specs: &'static [tess_core::params::ParamSpec] = self.app.tiling().params();
        for spec in specs {
            self.app.set_param_value(spec.id, spec.default_value());
        }
        self.set_preview_mode(None);
        self.clear_exp_flags();
        self.center_input.clear();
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
    pub(super) fn apply_center_input(&mut self) {
        if let Some((x, y)) = parse_center_input(&self.center_input) {
            self.app.viewport.center = tess_core::Vec2::new(x, y);
        }
    }

    /// The zoom label shown between the −/+ buttons — the current zoom
    /// as a percentage of the construction baseline. Doubles as the
    /// reset button.
    pub(super) fn zoom_label(&self) -> String {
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
    pub(super) fn cache_key(&self, w: u32, h: u32) -> RenderKey {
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

    /// Snapshot the render-time display flags that determine the canvas
    /// cache content. Paint-time toggles (`highlight_reflected`,
    /// `large_tile_outline`, `tile_marks`, `prototile_insets`) are
    /// deliberately absent — they are read live every frame and never
    /// regenerate geometry.
    fn render_flags(&self) -> RenderFlags {
        RenderFlags {
            decoration: self.decoration,
            medallion_weave: self.medallion_weave,
            interstitial_weave: self.interstitial_weave.clone(),
            motif: self.motif.clone(),
            construction_lines: self.construction_lines,
            construction_classes: self.construction_classes.clone(),
            symmetry_overlay: self.symmetry_overlay,
            vertex_orbits: self.vertex_orbits,
            dual_overlay: self.dual_overlay,
            strapwork: self.strapwork,
            strapwork_bands: self.strapwork_bands,
        }
    }

    /// Start the production canvas-generation worker (one coalescing
    /// thread — latest request wins). Same shape as the preview pool: job
    /// `Sender` held by the UI thread, results funneled over a channel the
    /// UI polls in-frame, and each worker's `ctx` clone calls
    /// `request_repaint` after sending so the event-driven loop wakes for
    /// the result. The worker holds a `Registry` clone (shared
    /// `Arc<dyn Tiling>` cards, cheap). Dropping `render_tx` disconnects
    /// its receiver and exits the thread.
    pub(super) fn start_render_worker(&mut self, ctx: &egui::Context) {
        let (job_tx, job_rx) = std::sync::mpsc::channel::<RenderJob>();
        let (res_tx, res_rx) = std::sync::mpsc::channel::<RenderCache>();
        let registry = self.app.registry().clone();
        let wake = ctx.clone();
        std::thread::Builder::new()
            .name("tess-render".into())
            .spawn(move || {
                while let Ok(mut job) = job_rx.recv() {
                    'compute: loop {
                        // Coalesce: skip straight to the newest queued job
                        // before generating (latest-wins — rapid slider drags
                        // never build a backlog).
                        loop {
                            match job_rx.try_recv() {
                                Ok(newer) => job = newer,
                                Err(
                                    std::sync::mpsc::TryRecvError::Empty
                                    | std::sync::mpsc::TryRecvError::Disconnected,
                                ) => break,
                            }
                        }
                        let cache = Self::build_render_cache(&registry, &job);
                        // A request that arrived during generation
                        // supersedes this result: drop it and compute the
                        // newest instead of painting a stale intermediate.
                        match job_rx.try_recv() {
                            Ok(newer) => {
                                job = newer;
                                continue 'compute;
                            }
                            Err(std::sync::mpsc::TryRecvError::Empty) => {
                                if res_tx.send(cache).is_err() {
                                    break 'compute;
                                }
                                wake.request_repaint();
                                break 'compute;
                            }
                            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                                if res_tx.send(cache).is_ok() {
                                    wake.request_repaint();
                                }
                                break;
                            }
                        }
                    }
                }
            })
            .expect("render worker spawn");
        self.render_tx = Some(job_tx);
        self.render_rx = Some(res_rx);
    }

    /// Stop the canvas-generation worker and forget any pending request
    /// (dropping the receiver ignores an in-flight result). Called at the
    /// lazy registry swap — the worker holds the seed registry clone.
    pub(super) fn stop_render_worker(&mut self) {
        self.render_tx = None;
        self.render_rx = None;
        self.render_requested = None;
    }

    /// Build one full canvas cache entry for `job` against `registry`:
    /// generation, capability detection, experimental passes, strapwork
    /// plan, and the per-tile triangulation. Pure (no UI state), so the
    /// production worker and the synchronous test path run the same code.
    pub(super) fn build_render_cache(
        registry: &tess_core::Registry,
        job: &RenderJob,
    ) -> RenderCache {
        let (result, caps, exp, strapwork) = match registry.get(&job.key.id) {
            Some(tiling) => {
                let result =
                    tiling.generate(&job.params, &tess_core::Query { region: job.region });
                let caps = Self::capabilities(
                    tiling,
                    &job.params,
                    &result,
                    &job.key.id,
                );
                let exp = Self::compute_exp(
                    &result,
                    tiling,
                    &job.params,
                    &job.key.id,
                    &job.region,
                    &job.flags,
                );
                let strapwork = if job.flags.strapwork_bands
                    && job.flags.decoration.is_none()
                {
                    Some(Self::compute_strapwork_plan(
                        &result,
                        &job.key.id,
                        &job.region,
                        tiling,
                        &job.params,
                    ))
                } else {
                    None
                };
                (result, caps, exp, strapwork)
            }
            None => (
                tess_core::TilingResult {
                    tiles: Vec::new(),
                    symmetry: tess_core::symmetry::SymmetryMeta::new(
                        tess_core::symmetry::WallpaperGroup::P1,
                        tess_core::symmetry::LatticeKind::None,
                    ),
                    periodic: None,
                    message: Some("unknown tiling"),
                },
                ToggleCaps::default(),
                None,
                None,
            ),
        };
        let tile_tris = Self::triangulate_tiles(&result.tiles);
        RenderCache {
            key: job.key.clone(),
            result,
            params: job.params.clone(),
            tile_tris,
            strapwork,
            exp,
            caps,
        }
    }

    /// Per-tile ear-clipped triangulation index triples, aligned with
    /// `tiles`, computed once alongside generation. The cache key is the
    /// same `(proto, vertex-count, layout fingerprint)` triple the canvas
    /// historically built per frame: a triangulation transfers between two
    /// copies of a prototile only when their vertex lists are directly
    /// similar with index correspondence i↔i. The layout fingerprint
    /// handles cyclic shifts, mirrors, and the concave classes; the first
    /// two components separate 3-vertex boundary triangles from 4-vertex
    /// rhombi on penrose (reusing the wrong one overfills / crashes).
    fn triangulate_tiles(tiles: &[tess_core::Tile]) -> Vec<Vec<[u32; 3]>> {
        let mut cache: HashMap<(u8, usize, u64), Vec<[u32; 3]>> = HashMap::new();
        tiles
            .iter()
            .map(|tile| {
                let pts = &tile.poly.pts;
                if pts.len() < 3 {
                    return Vec::new();
                }
                cache
                    .entry((tile.proto, pts.len(), layout_fingerprint(pts)))
                    .or_insert_with(|| tile.poly.triangulate())
                    .clone()
            })
            .collect()
    }

    /// Install a canvas result sent by the render worker. Results for a
    /// card the user already left are dropped; a selection/params change
    /// resets any stale overlay toggle whose capability is false on the
    /// new result (the same contract as the synchronous path, including
    /// the strapwork-bands key repair).
    pub(super) fn apply_render_result(&mut self, cache: RenderCache) {
        if cache.key.id != self.app.selected_id() {
            return;
        }
        let job_key = cache.key.clone();
        let selection_or_params_changed = self.render_cache.as_ref().map_or(true, |c| {
            c.key.id != cache.key.id || c.key.params != cache.key.params
        });
        let mut cache = cache;
        if selection_or_params_changed {
            let caps = cache.caps;
            if !caps.strapwork_bands {
                self.strapwork_bands = false;
                cache.strapwork = None;
            }
            if !caps.large_tile_outline {
                self.large_tile_outline = false;
            }
            if !caps.highlight_reflected {
                self.highlight_reflected = false;
            }
            if !caps.tile_marks {
                self.tile_marks = false;
            }
            if !caps.prototile_insets {
                self.prototile_insets = false;
            }
            cache.key.strapwork_bands = self.strapwork_bands;
        }
        if self.render_requested.as_ref() == Some(&job_key) {
            self.render_requested = None;
        }
        self.render_cache = Some(cache);
        self.render_cache_misses += 1;
    }

    /// The experimental render state — the fused wall map (or the
    /// named refusal), the symmetry overlay, the vertex orbits, the
    /// decoration plan (or the named refusal), and the dual tiles (or
    /// the named refusal) — computed once per regeneration, mirroring
    /// the CLI export's dispatch in `crates/tess-tui/src/main.rs`
    /// (the authoritative flag→API map) one-for-one. `None` when no
    /// experimental flag is on — the canvas stays byte-identical.
    pub(super) fn compute_exp(
        result: &tess_core::TilingResult,
        tiling: &dyn tess_core::Tiling,
        params: &ParamSet,
        tiling_id: &str,
        region: &tess_core::BBox,
        flags: &RenderFlags,
    ) -> Option<ExpCache> {
        // The full set of flags that drive the experimental passes.
        let any = flags.decoration.is_some()
            || flags.medallion_weave
            || flags.interstitial_weave.is_some()
            || flags.motif.is_some()
            || flags.construction_lines
            || flags.symmetry_overlay
            || flags.vertex_orbits
            || flags.dual_overlay
            || flags.strapwork.is_some();
        if !any {
            return None;
        }
        let tiles = &result.tiles;
        // ── The fused wall map dispatch (main.rs 1290-1460, order:
        // construction → interstitial → motif → medallion-weave →
        // plain delta; δ-free construction first by design). ──
        // The construction arm is keyed off the FLAG (not the angle):
        // `--strapwork` is consumed by the caption law / decoration
        // parse-law and is filtered to `None` while construction is on
        // (the map is δ-free).
        let walls: Result<tess_tilings::medallion::weave::FusedWeave, String> =
            if flags.construction_lines {
                // The δ-free construction render (islamic expansion,
                // phase 2): the medallion chord layer as full supporting
                // lines, class-filtered. Non-carrier cards are a named
                // refusal — never a silent no-op. The all-empty
                // class-set refusal is the silent-no-op the census
                // found: a class set entirely off the carrier's
                // arrangement would render a blank page with exit 0.
                let classes = flags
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
            } else if let Some(raw) = &flags.interstitial_weave {
                // Declared interstitial secondary (islamic expansion,
                // phase 1): the card's chosen interstice figure fused into
                // the same medallion layer as the primary record. The
                // raw token is validated upstream by `parse_pane_flags`;
                // a non-carrier card is a named refusal.
                let delta = match flags.strapwork {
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
            } else if let Some(motif) = &flags.motif {
                // The §22e motif layer: a tiling that carries no row for
                // the motif is a named refusal (never a silent fall-back).
                let delta = match flags.strapwork {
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
            } else if flags.medallion_weave {
                let delta = match flags.strapwork {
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
            } else if let Some(delta) = flags.strapwork {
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
            flags.decoration.map(|style| {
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
        let overlay = if flags.symmetry_overlay {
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
        let orbits: Option<Vec<tess_core::svg::VertexOrbit>> = if flags.vertex_orbits {
            Some(tess_core::svg::vertex_orbits(tiles))
        } else {
            None
        };
        // The centered dual pair: the primal tiles + the centroid dual,
        // painted as a second mesh pass with the walls once on top. Built
        // only when decoration is NOT active — the CLI's decoration arm
        // never touches the dual (decoration wins), so the canvas skips
        // the (expensive) dual generation there too.
        let dual: Option<Result<Vec<tess_core::Tile>, String>> = if flags.dual_overlay
            && flags.decoration.is_none()
        {
            Some(Self::compute_dual(tiling_id, region, params))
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
    pub(super) fn compute_dual(
        tiling_id: &str,
        region: &tess_core::BBox,
        params: &ParamSet,
    ) -> Result<Vec<tess_core::Tile>, String> {
        let card = tess_tilings::dual::dual_primal_for(tiling_id).ok_or_else(|| {
            format!(
                "card '{tiling_id}' is not dualizable: --dual-overlay renders a card + its centroid dual, available for the 31 LatticeTiling cards (the Laves, dual-and-regular set — see `tess-tui list`) and all 81 isohedral cards; non-lattice cards (aperiodic, girih, hankin, non-lattice wallpaper families) carry no centroid dual"
            )
        })?;
        let dual_tiling = tess_tilings::dual::dual(&card, params).ok_or_else(|| {
            format!(
                "card '{tiling_id}': centroid dual is degenerate (no dual cells); refusing to emit a partial overlay"
            )
        })?;
        let dual_result = dual_tiling.generate(
            params,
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
    /// `strapwork_bands` toggle, strapwork-bands v5): scoped to
    /// islamic-family cards through the same `tess_tilings::families::
    /// classify_into` the CLI's `--strapwork-bands` uses; the strand
    /// source is the displayed tiling's OWN base polygon edges
    /// ([`tess_core::strapwork::edge_walls`] — every unique edge of the
    /// cached rendered tiles, shared edges deduped; the user's round-4
    /// ruling: the straps follow the base polygons, NOT a derived
    /// contact wall map), and planned through the BANDS entry
    /// [`tess_core::strapwork::plan_decoration_bands`] (bands v6): thick
    /// ribbons along the edge strands, the regime from the WEAVE CENSUS —
    /// crossings are censused and woven in BOTH regimes (v6 D1: the plan
    /// splits the walls at interior proper crossings first, so every
    /// pass-through becomes a map vertex): full interlace where the map
    /// weaves (over/under breaks at the X
    /// pass-throughs), flat bands where no break exists (honestly annotated
    /// via [`tess_core::strapwork::edge_bands_annotation`]) — NOT the
    /// face mosaic of the Fill style. The v4 ruling drops the
    /// fused-wall-map / δ coupling for bands entirely: the contact angle
    /// does not drive this plan (δ still drives the wall-map arms — the
    /// construction render, the fused weaves, the decoration render —
    /// through `strapwork`/`strapwork_delta_deg` state, untouched). The
    /// band width is the base-edge default
    /// [`tess_core::strapwork::bands_default_band_w`] (BAND_EDGE_RATIO
    /// 0.16 × the EDGE map's mean base-edge length — the base tiling's
    /// own edge scale, so dense patterns get proportionally narrower
    /// ribbons). The base tiling stays visible between the bands
    /// — the canvas keeps its base layer underneath and paints the bands
    /// on top. Every refusal is honest: a non-islamic card, a built-in
    /// strapwork card (user ruling 2026-12-17 — the card draws its own
    /// interlace as emitted ink tiles), or an invalid band width fails
    /// with a user-facing string — never a silent
    /// fallback. The plan is the pre-flight verdict: it rides the cached
    /// plan (computed once per regeneration, keyed by the toggle), and
    /// the canvas annotates the verdict in place — no per-frame recompute.
    pub(super) fn compute_strapwork_plan(
        result: &tess_core::TilingResult,
        tiling_id: &str,
        region: &tess_core::BBox,
        tiling: &dyn tess_core::Tiling,
        params: &tess_core::params::ParamSet,
    ) -> std::result::Result<tess_core::strapwork::DecorationPlan, String> {
        let islamic = tess_tilings::islamic_scope(tiling_id);
        if !islamic {
            return Err(
                "strapwork-bands is scoped to islamic substrates; this tiling is not an islamic card"
                    .to_string(),
            );
        }
        // The built-in strapwork cards (user ruling 2026-12-17): the card
        // draws its own interlace as emitted ink tiles, so the bands render
        // would only clutter the built-in drawing. Defense in depth — the
        // caps law already withholds the toggle on these cards, but a
        // lingering toggle state (e.g. a stale cache key) must never render
        // bands there either.
        if tess_tilings::families::has_builtin_strapwork(tiling_id) {
            return Err(
                "--strapwork-bands is not available on this card: it draws its own built-in strapwork (emitted ink tiles)"
                    .to_string(),
            );
        }
        // Round-7 canonical plan: periodic cards plan from the canonical
        // pattern graph (torus census for verdict/width/classes) with the
        // view's local clipped geometry; non-periodic cards fall back to
        // the region-local plan with the same hairline inset the CLI arm
        // feeds (region.padding(-1e-9)).
        tess_core::strapwork::plan_decoration_bands_for_tiling(
            tiling,
            params,
            result,
            region,
            None,
        )
        .map_err(|e| e.to_string())
    }

    /// The honest overlay capabilities for the CURRENT selection, from
    /// the cached result. `Some` while the cache belongs to the selected
    /// card: a parameter-only change keeps the cached caps (the capability
    /// booleans are derived from the freshly generated tiles and refresh
    /// when the new result lands — a slider drag must never flicker the
    /// toggle row off between frames). A selection change withholds the
    /// row until the new card's result is cached, so the previous card's
    /// capabilities can never leak onto a card that cannot honor them.
    /// Derived from the freshly regenerated result by
    /// [`GuiApp::capabilities`] — no new trait API (E3).
    pub(super) fn current_caps(&self) -> Option<&ToggleCaps> {
        let cache = self.render_cache.as_ref()?;
        if cache.key.id == self.app.selected_id() {
            Some(&cache.caps)
        } else {
            None
        }
    }

    /// The honest capability booleans for a freshly regenerated result —
    /// the zero-new-API detection (E3): islamic classification for
    /// strapwork bands, the `svg::large_tile_outlined` per-tile law for
    /// the outline, observed `Tile.reflected` flags for the reflection
    /// highlight, and the non-emptiness of the existing `tile_marks` /
    /// `prototile_insets` hooks over this very result. Computed once per
    /// regeneration (inside the render job — on a worker thread for the
    /// async path) and stored on [`RenderCache`], so visibility never
    /// pays a per-frame hook cost.
    pub(super) fn capabilities(
        tiling: &dyn tess_core::Tiling,
        params: &ParamSet,
        result: &tess_core::TilingResult,
        tiling_id: &str,
    ) -> ToggleCaps {
        ToggleCaps {
            strapwork_bands: tess_tilings::islamic_scope(tiling_id)
                // The built-in strapwork cards (user ruling 2026-12-17)
                // draw their own interlace as emitted ink tiles — the
                // toggle must not appear on their panes at all.
                && !tess_tilings::families::has_builtin_strapwork(tiling_id),
            large_tile_outline: result.tiles.iter().any(tess_core::svg::large_tile_outlined),
            highlight_reflected: result.tiles.iter().any(|t| t.reflected),
            tile_marks: !tiling.tile_marks(&result.tiles, params).is_empty(),
            prototile_insets: !tiling.prototile_insets(&result.tiles, params).is_empty(),
        }
    }

    /// Whether the cached canvas result is stale for `key` (never seen,
    /// or any component differs). A cheap field-wise comparison — the
    /// whole point of the cache is that this, not the generator, decides
    /// whether a frame regenerates.
    pub(super) fn should_regen(&self, key: &RenderKey) -> bool {
        self.render_cache.as_ref().map(|c| &c.key) != Some(key)
    }

    pub(super) fn draw_canvas(&mut self, ctx: &egui::Context) {
        // No central-panel frame margin: the canvas fills the area the
        // top strip and left control margin leave, right to the window
        // edge (the draw paints its own background over the whole rect,
        // so the default panel padding would only waste render space).
        let (painter, response, rect) = egui::CentralPanel::default()
            .frame(egui::Frame::none())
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
        let mut key = self.cache_key(w, h);
        // A selection change invalidates the canvas immediately while the
        // new card's result is pending on the worker: never paint the
        // previous card's tiles under the new card's controls.
        if self
            .render_cache
            .as_ref()
            .is_some_and(|c| c.key.id != key.id)
        {
            self.render_cache = None;
        }
        if self.should_regen(&key) {
            // Production: off-thread canvas regeneration. One coalescing
            // worker takes the latest [`RenderJob`] — slider drags coalesce
            // latest-wins, so the UI thread never blocks on generation and
            // never builds a backlog (see [`GuiApp::start_render_worker`]).
            // Test builds (and an app whose worker could not start) fall
            // through to the synchronous path below so the headless cache
            // tests keep their exact regeneration contract.
            if !cfg!(test) && self.render_tx.is_none() {
                self.start_render_worker(ctx);
            }
            if self.render_tx.is_some() && self.render_requested.as_ref() != Some(&key) {
                let job = RenderJob {
                    key: key.clone(),
                    params: self.app.params().clone(),
                    region: self.app.viewport.world_bbox(w, h),
                    flags: self.render_flags(),
                };
                let sent = self
                    .render_tx
                    .as_ref()
                    .is_some_and(|tx| tx.send(job).is_ok());
                if sent {
                    self.render_requested = Some(key.clone());
                } else {
                    // Worker died: clean up and fall through to the
                    // synchronous path this frame rather than stalling.
                    self.stop_render_worker();
                }
            }
            if self.render_tx.is_none() {
                // Selection/params change: the stale-toggle reset trigger (a
                // toggle that was live on the previous card must not survive
                // into a card whose capability is false — never hidden stale
                // state). A paint-time toggle flip alone is NOT a trigger:
                // it does not change `id`/`params`, so the direct-state
                // refusal paths (non-islamic bands, non-manifold map
                // refusals) keep their honest responses unchanged.
                let selection_or_params_changed = self.render_cache.as_ref().map_or(true, |c| {
                    c.key.id != key.id || c.key.params != key.params
                });
                let result = self.app.result(w, h);
                self.render_cache_misses += 1;
                // The experimental passes: the fused wall map, the symmetry
                // overlay, the vertex orbits, the decoration plan, and the
                // dual tiles — computed once per regeneration (the wall map
                // + `plan_decoration` is expensive — never a per-frame
                // recompute) and stored on the cache entry. `None` when no
                // experimental flag is on — the canvas stays byte-identical.
                let tiling_id = self.app.selected_id().to_string();
                let params = self.app.params().clone();
                let flags = self.render_flags();
                // Honest capability detection from the freshly regenerated
                // result (zero new trait API — E3). Cached on the entry so
                // the left control margin reads one stored record; a
                // regeneration refreshes it by construction (same key).
                let caps = Self::capabilities(
                    self.app.tiling(),
                    &params,
                    &result,
                    &tiling_id,
                );
                if selection_or_params_changed {
                    // Reset every stale overlay toggle whose capability is
                    // false on the new tiling/params. `strapwork_bands` is
                    // the expensive keyed toggle, so the key is repaired to
                    // match (the reset itself is not a regeneration trigger).
                    if !caps.strapwork_bands {
                        self.strapwork_bands = false;
                    }
                    if !caps.large_tile_outline {
                        self.large_tile_outline = false;
                    }
                    if !caps.highlight_reflected {
                        self.highlight_reflected = false;
                    }
                    if !caps.tile_marks {
                        self.tile_marks = false;
                    }
                    if !caps.prototile_insets {
                        self.prototile_insets = false;
                    }
                    key.strapwork_bands = self.strapwork_bands;
                }
                let region = self.app.viewport.world_bbox(w, h);
                let exp = Self::compute_exp(
                    &result,
                    self.app.tiling(),
                    &params,
                    &tiling_id,
                    &region,
                    &flags,
                );
                // M245 strapwork-bands (v4): the decoration plan is computed
                // once per regeneration and stored on the cache entry, keyed
                // by the toggle. The strand source is the base polygon edges
                // of the cached rendered tiles (the v4 ruling — no fused
                // wall map, no δ coupling; δ still drives the wall-map arms
                // through `exp`). Decoration and bands are mutually exclusive
                // (the CLI refuses the combo), so bands is not computed when
                // the decoration arm is active.
                let strapwork = if self.strapwork_bands && self.decoration.is_none() {
                    Some(Self::compute_strapwork_plan(
                        &result,
                        &tiling_id,
                        &region,
                        self.app.tiling(),
                        &params,
                    ))
                } else {
                    None
                };
                let tile_tris = Self::triangulate_tiles(&result.tiles);
                self.render_cache = Some(RenderCache {
                    key,
                    result,
                    params,
                    tile_tris,
                    strapwork,
                    exp,
                    caps,
                });
            }
        }
        // Stale-frame and first-frame guard: with off-thread regeneration
        // the cache can be absent on the very first production frame (or
        // carry the previous selection's result while the new job runs).
        // A stale cache paints as a stale preview; with no cache at all,
        // paint the paper background and wait for the worker wake-up.
        let Some(cache) = self.render_cache.as_ref() else {
            let (ar, ag, ab) = paint::rgb(paint::BACKGROUND);
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(ar, ag, ab));
            return;
        };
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
            // Trim-exposure patches (bandsplit stage 3): bottom-layer
            // band ink — painted UNDER every band fill (the decoration
            // arm never palette-selects: fixed ochre, like the fills).
            // Strict plans carry none (the strict paths never trim).
            for (poly, _cls) in &plan.trim_patches {
                if poly.len() < 3
                    || poly.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                {
                    continue;
                }
                let color = egui::Color32::from_rgb(wr, wg, wb);
                let screen: Vec<egui::Pos2> = poly.iter().map(|p| to_screen(*p)).collect();
                let tris = tess_core::Polygon::new(poly.clone()).triangulate();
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
        // The per-tile triangulation rides the cached result
        // (`cache.tile_tris`, built once alongside generation with the
        // (proto, vertex-count, layout-fingerprint) cache — see
        // [`GuiApp::triangulate_tiles`]), so a repaint never re-fingerprints
        // or re-triangulates the primal tiles. The dual pass below still
        // builds its own per-frame map over the cached dual set. (egui's
        // `convex_polygon` fans the fill from vertex 0, which overfills
        // concave tiles such as the star-cross 16-gons; the mesh fill +
        // line-loop outline below is concave-safe.)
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
        for (tile_idx, tile) in result.tiles.iter().enumerate() {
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
            let tris: std::borrow::Cow<'_, [[u32; 3]]> = match cache.tile_tris.get(tile_idx) {
                Some(v) if !v.is_empty() || pts.len() < 3 => {
                    std::borrow::Cow::Borrowed(v.as_slice())
                }
                _ => std::borrow::Cow::Owned(tile.poly.triangulate()),
            };
            let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
            for p in &screen {
                mesh.colored_vertex(*p, color);
            }
            for t in tris.iter() {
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
                    let mut dual_tri_cache: std::collections::HashMap<
                        (u8, usize, u64),
                        Vec<[u32; 3]>,
                    > = std::collections::HashMap::new();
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
                        let tris = dual_tri_cache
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
            // The hook must read the parameter set that belongs to these
            // cached tiles (a stale preview while a newer value is pending
            // still carries the tiles it was generated with).
            let marks = match self.app.registry().get(&cache.key.id) {
                Some(tiling) => tiling.tile_marks(&result.tiles, &cache.params),
                None => Vec::new(),
            };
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
            let insets = match self.app.registry().get(&cache.key.id) {
                Some(tiling) => tiling.prototile_insets(&result.tiles, &cache.params),
                None => Vec::new(),
            };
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
        // slab-clipped to the region (via the shared `tess_core::svg::
        // line_bbox_endpoints` — literally the function the SVG export
        // calls), glides → dashed cyan lines (3:2 dash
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
                    // total_cmp (M2 residual float-sort sweep): identical
                    // ordering to the old partial_cmp().unwrap() chain on
                    // finite inputs (parity pinned by
                    // `overlay_comparators_total_cmp_parity` in tests.rs);
                    // strictly total, so a stray NaN can no longer panic.
                    centers.sort_by(|a, b| {
                        a.point
                            .x
                            .total_cmp(&b.point.x)
                            .then_with(|| a.point.y.total_cmp(&b.point.y))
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
                    // total_cmp — see the centers comparator above.
                    mirrors.sort_by(|a, b| {
                        let sa = a.point.dot(tess_core::Vec2::new(-a.direction.y, a.direction.x));
                        let sb = b.point.dot(tess_core::Vec2::new(-b.direction.y, b.direction.x));
                        a.direction
                            .x
                            .total_cmp(&b.direction.x)
                            .then_with(|| a.direction.y.total_cmp(&b.direction.y))
                            .then_with(|| sa.total_cmp(&sb))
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
                    // total_cmp — see the centers comparator above.
                    glides.sort_by(|a, b| {
                        let sa = a.point.dot(tess_core::Vec2::new(-a.direction.y, a.direction.x));
                        let sb = b.point.dot(tess_core::Vec2::new(-b.direction.y, b.direction.x));
                        a.direction
                            .x
                            .total_cmp(&b.direction.x)
                            .then_with(|| a.direction.y.total_cmp(&b.direction.y))
                            .then_with(|| sa.total_cmp(&sb))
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
        // M245 strapwork bands (the `strapwork_bands` toggle), bands v5:
        // the canvas twin of the TUI's `--strapwork-bands` mode — THICK
        // RIBBONS along the BASE POLYGON EDGES of the displayed tiling
        // (the v4 ruling: the straps follow the base polygons, not a
        // derived contact wall map), not the face mosaic of the Fill
        // style. Layers, bottom-up OVER the base tiling (which stays
        // visible between the bands): band fills coloured by strand
        // class through the SHARED law `svg::band_paint_rgb_mode` under
        // the pane-set palette (`strapwork_palette`: classic — the common
        // single-weave map is one class, the uniform ochre W85 strap;
        // invert swaps the two arms; mono-ochre flattens) AND the color
        // selector (`app.color_mode`: under `gray`/`pattern-gray` the
        // named strap tones read by their Rec.709 luma — the straps
        // obey the mode selector like every other surface; every other
        // mode is byte-identical to the palette-only reading); side
        // lines in the border tone; interlace break quads cut to paper,
        // the over strand repainted across the break with its side lines
        // redrawn.
        // Closed strands' band rings are triangulated as quad strips
        // between the paired offset feet, so the ring's hole is a TRUE
        // hole — the base tiling shows through it (the canvas equivalent
        // of the SVG export's even-odd rule; a paper repaint would hide
        // the base there). The honest verdict annotation
        // (`edge_bands_annotation`: "edge bands (base polygon edges) —
        // interlace | flat (no woven crossings), N strands · N woven
        // crossings · N flush joins · N caps", plus the polar-fallback
        // rider when a contradictory crossing component fell back) rides
        // top-left.
        // A non-islamic card or an invalid band width surfaces an honest
        // centered error in the `result.message` style instead of
        // painting — never a silent fallback. Off adds no shape at all
        // (byte-identical canvas).
        if self.strapwork_bands && !self.dual_overlay {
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
                    let (pr, pg, pb) = paint::rgb(paint::BACKGROUND);
                    let (br2, bg2, bb2) = paint::rgb(paint::BORDER);
                    let line_w_px = plan.line_w * zoom as f64;
                    let band_paint = self.strapwork_palette.face_paint();
                    // Trim-exposure patches (bandsplit stage 3):
                    // bottom-layer band ink in the trimmed strand's
                    // class — painted UNDER every band fill, so a host's
                    // ink always wins where the host overlaps the slab
                    // (no colour seam); only the genuinely exposed slab
                    // region shows. Ear-clipped like every other simple
                    // polygon on the canvas.
                    for (poly, cls) in &plan.trim_patches {
                        if poly.len() < 3
                            || poly.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                        {
                            continue;
                        }
                        let (r, g, b) = tess_core::svg::band_paint_rgb_mode(
                            band_paint,
                            *cls,
                            (pr, pg, pb),
                            self.app.color_mode,
                        );
                        let color = egui::Color32::from_rgb(r, g, b);
                        let screen: Vec<egui::Pos2> = poly.iter().map(|p| to_screen(*p)).collect();
                        let tris = tess_core::Polygon::new(poly.clone()).triangulate();
                        let mut mesh = egui::Mesh::with_texture(egui::TextureId::default());
                        for p in &screen {
                            mesh.colored_vertex(*p, color);
                        }
                        for t in tris {
                            mesh.add_triangle(t[0], t[1], t[2]);
                        }
                        painter.add(egui::Shape::Mesh(mesh));
                    }
                    // Band fills: class-coloured ribbons. Closed strands
                    // carry (outer, hole) rings whose vertices are PAIRED
                    // (offset_pts pairs the feet; bevel joins push 2/2):
                    // the annulus is triangulated as a quad strip between
                    // the paired rings, so the hole is a true hole — the
                    // base tiling shows through it. Open strands carry the
                    // single ring (offset feet joined): ear-clipped like
                    // every other simple polygon on the canvas.
                    for (bi, (outer, hole)) in plan.band_fills.iter().enumerate() {
                        let finite = |ring: &[tess_core::Vec2]| {
                            ring.len() >= 3
                                && !ring.iter().any(|p| !p.x.is_finite() || !p.y.is_finite())
                        };
                        let cls = plan.band_classes.get(bi).copied().unwrap_or(0);
                        let (r, g, b) = tess_core::svg::band_paint_rgb_mode(
                            band_paint,
                            cls,
                            (pr, pg, pb),
                            self.app.color_mode,
                        );
                        let color = egui::Color32::from_rgb(r, g, b);
                        match hole {
                            Some(ho) if finite(outer) && finite(ho) && ho.len() == outer.len() => {
                                // Quad strip: vertices = outer‖hole, one
                                // quad (o_k, o_k1, h_k1, h_k) per station
                                // pair (rings close by index wrap).
                                let n = outer.len();
                                let mut verts: Vec<egui::Pos2> =
                                    outer.iter().map(|p| to_screen(*p)).collect();
                                verts.extend(ho.iter().map(|p| to_screen(*p)));
                                let mut mesh =
                                    egui::Mesh::with_texture(egui::TextureId::default());
                                for p in &verts {
                                    mesh.colored_vertex(*p, color);
                                }
                                for k in 0..n {
                                    let i1 = (k + 1) % n;
                                    let (j, j1) = (n + k, n + i1);
                                    mesh.add_triangle(k as u32, i1 as u32, j1 as u32);
                                    mesh.add_triangle(k as u32, j1 as u32, j as u32);
                                }
                                painter.add(egui::Shape::Mesh(mesh));
                            }
                            _ if finite(outer) => {
                                // Regularized open fills carry extra
                                // subtractive holes (DecorationPlan::
                                // band_holes): triangulate outer-minus-
                                // holes by slab slicing so the holes show
                                // the base tiling through (the SVG even-odd
                                // twin). Fills without extra holes keep
                                // the simple-ring ear-clipper.
                                let extra_holes = plan
                                    .band_holes
                                    .get(bi)
                                    .filter(|hs| {
                                        !hs.is_empty() && hs.iter().all(|h| finite(h))
                                    });
                                if let Some(holes) = extra_holes {
                                    let tris =
                                        tess_core::triangulate_with_holes(outer, holes);
                                    let mut mesh =
                                        egui::Mesh::with_texture(egui::TextureId::default());
                                    let mut next = 0u32;
                                    for t in tris {
                                        mesh.colored_vertex(to_screen(t[0]), color);
                                        mesh.colored_vertex(to_screen(t[1]), color);
                                        mesh.colored_vertex(to_screen(t[2]), color);
                                        mesh.add_triangle(next, next + 1, next + 2);
                                        next += 3;
                                    }
                                    painter.add(egui::Shape::Mesh(mesh));
                                } else {
                                    let screen: Vec<egui::Pos2> =
                                        outer.iter().map(|p| to_screen(*p)).collect();
                                    let tris =
                                        tess_core::Polygon::new(outer.clone()).triangulate();
                                    let mut mesh =
                                        egui::Mesh::with_texture(egui::TextureId::default());
                                    for p in &screen {
                                        mesh.colored_vertex(*p, color);
                                    }
                                    for t in tris {
                                        mesh.add_triangle(t[0], t[1], t[2]);
                                    }
                                    painter.add(egui::Shape::Mesh(mesh));
                                }
                            }
                            _ => {}
                        }
                    }
                    // Side lines of every band (round caps/joins are
                    // egui's default path stroke), border tone.
                    let side_stroke =
                        egui::Stroke::new(line_w_px as f32, egui::Color32::from_rgb(br2, bg2, bb2));
                    for (ring, closed) in &plan.side_lines {
                        if ring.len() < 2
                            || ring
                                .iter()
                                .any(|p| !p.x.is_finite() || !p.y.is_finite())
                        {
                            continue;
                        }
                        let screen: Vec<egui::Pos2> =
                            ring.iter().map(|p| to_screen(*p)).collect();
                        if *closed {
                            painter.add(egui::Shape::closed_line(screen, side_stroke));
                        } else {
                            painter.add(egui::Shape::line(screen, side_stroke));
                        }
                    }
                    // Interlace: paper-coloured breaks cut into the
                    // under strand (the SVG twin's paper gap)…
                    let paper_color = egui::Color32::from_rgb(pr, pg, pb);
                    for quad in &plan.break_quads {
                        if quad.len() < 3
                            || quad
                                .iter()
                                .any(|p| !p.x.is_finite() || !p.y.is_finite())
                        {
                            continue;
                        }
                        let screen: Vec<egui::Pos2> =
                            quad.iter().map(|p| to_screen(*p)).collect();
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
                    // …then the over strand repainted across the break
                    // with ITS class colour (parallel to break_patch)…
                    for (pi, patch) in plan.break_patch.iter().enumerate() {
                        if patch.len() < 3
                            || patch
                                .iter()
                                .any(|p| !p.x.is_finite() || !p.y.is_finite())
                        {
                            continue;
                        }
                        let cls = plan.patch_classes.get(pi).copied().unwrap_or(0);
                        let (r, g, b) = tess_core::svg::band_paint_rgb_mode(
                            band_paint,
                            cls,
                            (pr, pg, pb),
                            self.app.color_mode,
                        );
                        let color = egui::Color32::from_rgb(r, g, b);
                        let screen: Vec<egui::Pos2> =
                            patch.iter().map(|p| to_screen(*p)).collect();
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
                    // …and its side lines redrawn, so the over band
                    // reads continuous.
                    for segs in &plan.over_lines {
                        for (a, b) in segs {
                            if !a.x.is_finite() || !a.y.is_finite() || !b.x.is_finite() || !b.y.is_finite()
                            {
                                continue;
                            }
                            painter.add(egui::Shape::line(
                                vec![to_screen(*a), to_screen(*b)],
                                side_stroke,
                            ));
                        }
                    }
                    // The honest verdict annotation (D4, v5): the
                    // source-tagged edge-bands note — the same string
                    // the TUI stderr note carries (the SVG comment keeps
                    // the regime-only `bands_annotation` channel). Reads
                    // the cached plan: no recompute.
                    if let Some(note) = tess_core::strapwork::edge_bands_annotation(plan) {
                        painter.text(
                            rect.left_top() + egui::vec2(8.0, 8.0),
                            egui::Align2::LEFT_TOP,
                            note,
                            egui::FontId::proportional(11.0),
                            egui::Color32::from_rgb(150, 150, 150),
                        );
                    }
                }
            }
          }
        }
    }

    /// Whether a Float param is one of the editable Hankin θ angles —
    /// the nine ids of the five `AhParamCard`s (`theta`, `theta_k`,
    /// `theta_a`, `theta_b`, `theta_k_hex`, `theta_k_sq`,
    /// `theta_k_island`, `theta_k_ring`; every one starts with `theta`).
    fn is_theta_param(id: &str) -> bool {
        id.starts_with("theta")
    }

    /// The slider envelope for a θ Float param. Declared [`ParamSpec`]
    /// bounds by default; the one measured tightening: `ah-hsq-60-60`'s
    /// `theta_k_hex` closes ≤70° and refuses ≥75° (measured 2026-12-07
    /// on the full 5° grid), so the UI constrains to the closing
    /// envelope while the registry ParamSpec stays untouched.
    fn theta_slider_bounds(card: &str, id: &str, min: f64, max: f64) -> (f64, f64) {
        if card == "ah-hsq-60-60" && id == "theta_k_hex" {
            (min, 70.0)
        } else {
            (min, max)
        }
    }

    /// The honest hover note for a θ slider — the measured operating
    /// facts beside the editable bound (sliders show the value; this
    /// explains where the closure gate refuses).
    fn theta_hover(id: &str) -> &'static str {
        match id {
            "theta" => {
                "θe (engine field angle): the whole 25..85° ladder closes (measured \
                 2026-12-07, incl. off-grid probes); 86..90° refuse through the closure gate."
            }
            "theta_k" => {
                "θK (Kaplan contact angle): 70..80° closes through the engine's \
                 interior gate k=3 (engine θe = 90° − θK)."
            }
            "theta_a" | "theta_b" => {
                "Per-class engine field angle within the card's declared slider \
                 envelope. The octagon-grid cards declare the user-confirmed \
                 envelope of their 1°-measured closing corridors (2026-12-16 \
                 narrowing: both octagon-grid cards, columns and checkerboard, \
                 48..57 × 68..72 — 44/50 pairs close, the 6 interior refusers \
                 answer with the named message); the \
                 girih-decagon checkerboard declares 20..85° at 1° and its \
                 corridor is a measurement inside the square. Out-of-bounds \
                 requests clamp to the bounds; interior refusers answer with \
                 the named honest message."
            }
            "theta_k_hex" => {
                "θK_hex closes ≤70° and refuses ≥75° (measured 2026-12-07, 5° grid); \
                 this slider is constrained to the measured closing envelope — the \
                 registry ParamSpec bound stays 0..90°."
            }
            "theta_k_sq" => {
                "θK_sq does not bind the closure gate; the hexagon angle decides whether \
                 a pair closes."
            }
            "theta_k_island" | "theta_k_ring" => {
                "Island/ring Kaplan contact angles: every pair on the full 5° grid \
                 (361 pairs, measured 2026-12-07) closes — this card never reaches the \
                 refusal path."
            }
            _ => "Hankin θ angle (deg) — editable within the declared envelope; the \
                  closure gate answers honestly when a value is refused.",
        }
    }

    pub(super) fn draw_params(&mut self, ui: &mut egui::Ui) {
        // θ-slider diagnostics: refreshed every pass so tests see exactly
        // the widgets this card emitted.
        self.param_widgets.clear();
        Self::section_header(ui, "Parameters");
        let specs = self.app.tiling().params();
        if specs.is_empty() {
            ui.label("(none)");
            return;
        }
        let card = self.app.selected_id().to_string();
        for spec in specs {
            let cur = self
                .app
                .param_value(spec.id)
                .unwrap_or_else(|| spec.default_value());
            let id = spec.id.as_str();
            let next = ui
                .horizontal(|ui| {
                    ui.label(spec.label);
                    match spec.kind {
                        // θ Float params render as SLIDERS (the five
                        // AhParamCards' adjustable set), with the declared
                        // ParamSpec bounds/step (or the measured tightening
                        // for `ah-hsq-60-60` θK_hex) and an honest hover
                        // note. Sliders always show their value.
                        ParamKind::Float { min, max, step, .. }
                            if Self::is_theta_param(id) =>
                        {
                            let mut f = cur.as_f64().unwrap_or(0.0);
                            let (smin, smax) = Self::theta_slider_bounds(&card, id, min, max);
                            let changed = ui
                                .add(
                                    egui::Slider::new(&mut f, smin..=smax)
                                        .step_by(step)
                                        .show_value(true),
                                )
                                .on_hover_text(Self::theta_hover(id))
                                .changed();
                            self.param_widgets.push((
                                id.to_string(),
                                "slider",
                                smin,
                                smax,
                                step,
                            ));
                            changed.then_some(ParamValue::Float(f))
                        }
                        // Non-θ Float stays on DragValue (no broad UI churn).
                        ParamKind::Float { min, max, step, .. } => {
                            let mut f = cur.as_f64().unwrap_or(0.0);
                            let changed = ui
                                .add(egui::DragValue::new(&mut f).range(min..=max).speed(step))
                                .changed();
                            self.param_widgets.push((
                                id.to_string(),
                                "dragvalue",
                                min,
                                max,
                                step,
                            ));
                            changed.then_some(ParamValue::Float(f))
                        }
                        ParamKind::Angle { min, max, step, .. } => {
                            let mut f = cur.as_f64().unwrap_or(0.0);
                            let changed = ui
                                .add(egui::DragValue::new(&mut f).range(min..=max).speed(step))
                                .changed();
                            self.param_widgets.push((
                                id.to_string(),
                                "dragvalue",
                                min,
                                max,
                                step,
                            ));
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
                            self.param_widgets.push((
                                id.to_string(),
                                "dragvalue",
                                min as f64,
                                max as f64,
                                step as f64,
                            ));
                            changed.then_some(ParamValue::Int(i))
                        }
                        ParamKind::Bool { default } => {
                            let mut b = cur.as_bool().unwrap_or(default);
                            let changed = ui.checkbox(&mut b, "").changed();
                            self.param_widgets
                                .push((id.to_string(), "checkbox", 0.0, 0.0, 0.0));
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
