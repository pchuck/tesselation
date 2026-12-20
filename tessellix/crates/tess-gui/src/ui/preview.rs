use tess_core::paint;
use tess_core::params::{ParamSet, ParamSpec};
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

/// The params the card preview actually renders with: the tiling
/// defaults, except for `glb-binary-n7`, whose preview is pinned to
/// depth 3 (the single source lives on the tiling:
/// `glb_binary_n7::preview_params`). Everything else (probe, window
/// derivation, all other tilings) renders exactly as before.
pub(super) fn preview_params(default_params: &ParamSet, tiling_id: &str) -> ParamSet {
    tess_tilings::families::quasiperiodic::glb_binary_n7::preview_params(
        default_params,
        tiling_id,
    )
}

/// The params-string of the values the card preview actually renders
/// with — the cache key's params component. Delegates to the shared
/// `tess_core::params::params_key` (declaration-order `id=value`,
/// comma-joined), carrying the overridden value for `glb-binary-n7`.
pub(super) fn preview_params_str(specs: &[ParamSpec], params: &ParamSet) -> String {
    tess_core::params::params_key(specs, params)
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
    let (result, window) =
        tess_core::app::preview_render(tiling, &params, &preview_params, aspect);
    // Ramp selection: the ONE shared law — `tess_core::previews::
    // ramp_for_mode`, the single delegation to `paint::palette_for`
    // (review R4). The former inline 7-arm match here was a second
    // copy of that table; the store path below maps through the same
    // function, so live and store previews cannot drift onto different
    // ramps. `Single`(→`Proto` fallback)/`Pattern`/`Proto`/`Shape`
    // fall back to the shared rainbow `PALETTE` inside `palette_for`.
    let ramp: &[u32] = tess_core::previews::ramp_for_mode(mode);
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
/// [`preview_image`] — both paths read the ONE shared law
/// `tess_core::previews::ramp_for_mode` (review R4: the single
/// delegation to `paint::palette_for`).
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

#[cfg(test)]
mod tests {
    use super::*;
    use tess_core::params::{ParamId, ParamValue};
    use tess_tilings::families::quasiperiodic::glb_binary_n7::{DEPTH_ID, PREVIEW_DEPTH};

    /// Both wrappers delegate to the single authoritative sources in
    /// tess-tilings / tess-core; behavior is identical to the former
    /// local copies.
    #[test]
    fn preview_params_wrapper_pins_only_glb_binary_n7() {
        let specs = [
            ParamSpec::float(ParamId::new("scale"), "scale", 0.1, 50.0, 0.05, 2.75),
            ParamSpec::int(DEPTH_ID, "depth", 0, 5, 1, 0),
        ];
        let base = ParamSet::default_for(&specs);
        let pinned = preview_params(&base, "glb-binary-n7");
        assert_eq!(pinned.get(DEPTH_ID), Some(ParamValue::Int(PREVIEW_DEPTH)));
        assert_eq!(pinned.get(DEPTH_ID), Some(ParamValue::Int(3)));
        assert_eq!(pinned.get(ParamId::new("scale")), base.get(ParamId::new("scale")));
        // Raw depth 0 and 4 both pin to 3 for glb-binary-n7.
        let mut raw4 = base.clone();
        raw4.set(DEPTH_ID, ParamValue::Int(4));
        assert_eq!(preview_params(&raw4, "glb-binary-n7").get(DEPTH_ID), Some(ParamValue::Int(3)));
        // Any other id passes its params through unchanged.
        assert_eq!(preview_params(&base, "square").get(DEPTH_ID), Some(ParamValue::Int(0)));
        assert_eq!(preview_params(&raw4, "square").get(DEPTH_ID), Some(ParamValue::Int(4)));
    }

    #[test]
    fn preview_params_str_wrapper_uses_shared_core_key() {
        let specs = [
            ParamSpec::float(ParamId::new("scale"), "scale", 0.1, 50.0, 0.05, 1.0),
            ParamSpec::angle(ParamId::new("rotation"), "rotation (deg)", 0.0, 360.0, 5.0, 0.0),
            ParamSpec::float(ParamId::new("star_radius"), "star radius", 0.1, 1.0, 0.05, 0.5),
        ];
        let defaults = ParamSet::default_for(&specs);
        assert_eq!(preview_params_str(&specs, &defaults), "scale=1,rotation=0°,star_radius=0.50");
        assert_eq!(
            preview_params_str(&specs, &defaults),
            tess_core::params::params_key(&specs, &defaults)
        );
        assert_eq!(preview_params_str(&[], &ParamSet::EMPTY), "");
    }

    /// Review R4: the live and store preview paths map class indices
    /// through ONE ramp law. A minimal two-class probe tiling (period
    /// 1, so the preview window law is ±1.3 at aspect 1) is rendered
    /// canonically into a temp store, and BOTH paths run for every
    /// mode: each image's fill colors are a subset of the mode's own
    /// ramp (`previews::ramp_for_mode` — the single `paint::palette_for`
    /// delegation), and the two fill sets are identical. The store
    /// downscale is an exact 1:1 class transfer at this size/aspect
    /// (canonical ±2.6 → law ±1.3 at 240²), so the pin is non-vacuous:
    /// a second ramp table on either path would show up as off-ramp or
    /// divergent colors.
    #[test]
    fn store_and_live_paths_paint_one_ramp_law() {
        struct ProbeTiling;
        impl tess_core::tiling::Tiling for ProbeTiling {
            fn id(&self) -> &'static str {
                "r4-probe"
            }
            fn name(&self) -> &'static str {
                "R4 probe"
            }
            fn description(&self) -> &'static str {
                "two-class ramp fixture"
            }
            fn category(&self) -> tess_core::category::TilingCategory {
                tess_core::category::TilingCategory::Wallpaper
            }
            fn params(&self) -> &'static [ParamSpec] {
                &[]
            }
            fn generate(
                &self,
                _: &ParamSet,
                _: &tess_core::tiling::Query,
            ) -> tess_core::tiling::TilingResult {
                let sq = |proto: u8, seed: u32, x0: f64, y0: f64| tess_core::tiling::Tile {
                    family: tess_core::tiling::FamilyTag::None,
                    reflected: false,
                    proto,
                    seed,
                    level: 0,
                    poly: tess_core::geometry::Polygon::from_slice(&[
                        tess_core::Vec2::new(x0, y0),
                        tess_core::Vec2::new(x0 + 1.0, y0),
                        tess_core::Vec2::new(x0 + 1.0, y0 + 1.0),
                        tess_core::Vec2::new(x0, y0 + 1.0),
                    ]),
                };
                tess_core::tiling::TilingResult {
                    tiles: vec![
                        sq(0, 0, -1.0, -1.0),
                        sq(1, 1, 0.0, -1.0),
                        sq(0, 2, -1.0, 0.0),
                        sq(1, 3, 0.0, 0.0),
                    ],
                    symmetry: tess_core::symmetry::SymmetryMeta::new(
                        tess_core::symmetry::WallpaperGroup::P4m,
                        tess_core::symmetry::LatticeKind::Square,
                    ),
                    periodic: Some([
                        tess_core::Vec2::new(1.0, 0.0),
                        tess_core::Vec2::new(0.0, 1.0),
                    ]),
                    message: None,
                }
            }
        }

        let registry = tess_core::Registry::new().register(ProbeTiling);
        let dir = std::env::temp_dir().join(format!("tess-gui-r4-ramp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp store dir");
        let store = tess_core::previews::PreviewStore::at_dir(&dir);
        let params = ParamSet::default_for(&[]);
        let params_str = preview_params_str(&[], &params);
        let (br, bgr, bb) = paint::rgb(paint::BORDER);
        let (ar, ag, ab) = paint::rgb(paint::BACKGROUND);
        let border = egui::Color32::from_rgb(br, bgr, bb);
        let bg = egui::Color32::from_rgb(ar, ag, ab);
        let fills = |img: &egui::ColorImage| -> std::collections::HashSet<[u8; 3]> {
            img.pixels
                .iter()
                .filter(|p| **p != border && **p != bg)
                .map(|p| [p.r(), p.g(), p.b()])
                .collect()
        };
        for mode in ColorMode::ALL {
            let render =
                tess_core::previews::render_canonical(&ProbeTiling, &params, &params, mode);
            store
                .store_render("r4-probe", &params_str, mode, &render)
                .expect("store_render");
            let from_store =
                preview_image_from_store(&store, "r4-probe", &params_str, mode, 240, 240)
                    .expect("the stored row must serve at aspect 1.0");
            let live = preview_image(&registry, "r4-probe", mode, 240, 240);
            let ramp: std::collections::HashSet<[u8; 3]> =
                tess_core::previews::ramp_for_mode(mode)
                    .iter()
                    .map(|&c| {
                        let (r, g, b) = paint::rgb(c);
                        [r, g, b]
                    })
                    .collect();
            let s = fills(&from_store);
            let l = fills(&live);
            assert!(
                !s.is_empty() && !l.is_empty(),
                "{mode:?}: both paths must paint fill colors"
            );
            assert!(s.is_subset(&ramp), "{mode:?}: the store path painted off-ramp colors");
            assert!(l.is_subset(&ramp), "{mode:?}: the live path painted off-ramp colors");
            assert_eq!(
                s, l,
                "{mode:?}: the store and live paths must paint one ramp law"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
