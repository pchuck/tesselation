use tess_core::paint;
use tess_core::params::{ParamSet, ParamSpec, ParamValue};
use tess_core::view::ColorMode;

/// Card-preview cache key: (id, params-string, effective preview mode,
/// size). The mode is part of the key so a preview-band mode change
/// regenerates the textures (the old keys simply miss; the stale ones
/// are dropped in [`GuiApp::set_preview_mode`]). The size stays the
/// last segment — [`GuiApp::set_card_target_w_impl`] prunes on its
/// `|WxH` suffix.
pub(super) fn card_key(id: &str, params: &str, mode: ColorMode, w: u32, h: u32) -> String {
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
pub(super) fn preview_params(default_params: &ParamSet, tiling_id: &str) -> ParamSet {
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
pub(super) fn preview_params_str(specs: &[ParamSpec], params: &ParamSet) -> String {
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
pub(super) const PREVIEW_WORKERS: usize = 8;

/// One preview job in the worker pool's queue. The key is the exact
/// [`card_key`] — `(id, params, effective preview mode, size)` — so it
/// carries everything the pipeline needs, and the invalidation
/// invariant rides on it: a job whose key is no longer in
/// [`GuiApp::in_flight`] when it arrives (invalidated by a mode or
/// size change after the send) is dropped, never uploaded, and the
/// card re-enqueues under the fresh key on its next visible pass.
pub(super) struct PreviewJob {
    pub(super) key: String,
    pub(super) id: &'static str,
    pub(super) mode: ColorMode,
    pub(super) w: u32,
    pub(super) h: u32,
    /// The effective params string (the L2 store's key component — the
    /// same declaration-order format `tess-tui warm` stores under, via
    /// the M279 `params_segment` law). Carried on the job so the worker
    /// can try the L2 disk store before any live generation (F2 phase 2).
    pub(super) params_str: String,
}

/// The preview pixel pipeline, shared by the synchronous path
/// ([`GuiApp::preview_texture`]) and the worker pool: ±10-unit probe
/// → preview window → shrink-retry → ramp → raster → `ColorImage`.
/// Pure tess-core work — no egui `Context` — so it runs on any thread:
/// the synchronous path loads the resulting image in-frame, the
/// workers send it over the pool channel and [`GuiApp::poll_async_work`]
/// uploads it in-frame. The `glb-binary-n7` depth pin rides in via
/// [`preview_params`], exactly as in the synchronous path.
pub(super) fn preview_image(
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
pub(super) fn preview_image_with_params(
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
pub(super) fn preview_image_from_store(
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
pub(super) fn run_preview_job(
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
/// The EXPERIMENTAL pane's preview raster size (px). Deliberately
/// distinct from every card-grid size: the preview's cache key embeds
/// the exact pixel size ([`card_key`]), so the pane never re-uses a
/// card-grid texture — and the pane rasterizes exactly ONE preview
/// while its panel is visible (the heavy decorated configs stay
/// export-only, never grid-rendered).
pub(super) const EXP_PREVIEW_W: u32 = 480;
pub(super) const EXP_PREVIEW_H: u32 = 360;
