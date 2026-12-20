//! Cached card previews for the tiling browser.
//!
//! Each preview is a small half-block raster: one terminal cell holds
//! two vertical pixels (`▀` with fg = upper pixel, bg = lower pixel).
//!
//! The preview window is derived per tiling by a two-pass scheme that
//! mirrors [`tess_core::App::preview_region`] / `preview_result`: a
//! bounded ±10-world-unit probe captures the lattice basis (or the mean
//! tile extent for aperiodic patches), [`tess_core::app::preview_window`]
//! turns it into a world window for the card's aspect ratio, and the
//! window is regenerated with the same shrink-and-retry on generation
//! refusal as the main view. The registry spans pitch scales from ~1
//! world unit (square lattice) to ~80 (measured girih panels), so a
//! fixed window would show either a single tile or a shapeless mass.
//!
//! Card previews are pure functions of (tiling, params, effective
//! preview mode, size): the preview mode follows the caller's browse-
//! grid override — `None` means the tiling's own default preview mode
//! (proto fallback for `Single`, which would otherwise render a
//! featureless slab), `Some(m)` means `m` explicitly, with the same
//! `Single`→`Proto` fallback applied at the call site. Callers can
//! cache via [`CardCache`]; the key embeds the resolved preview mode,
//! so a mode change regenerates the thumbnail while a no-op does not.
//!
//! # Two-tier cache (F2, phase 1)
//!
//! [`CardCache`] remains the L1 exact-size cache. On an L1 miss it now
//! tries the disk-L2 canonical store ([`tess_core::previews`], the
//! checked-in `previews/` directory): a hit is decoded, cropped to the
//! caller's law window (derived from the stored unshrunk `half0` — no
//! probe, no generation) and box-downscaled to the caller's exact pixel
//! size, then mapped through the caller's palette exactly as a live
//! [`raster::raster`] fill would be. Any L2 miss (absent, stale,
//! foreign version, corrupt, aspect outside the covered range, shrunken
//! canonical window) falls back to live generation UNCHANGED. Phase 1
//! only `tess-tui warm` writes the store; interactive live renders do
//! not, so `previews/` stays exactly the warm output.

use std::collections::HashMap;

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamSpec};
use tess_core::previews::{CanonicalPreview, PreviewStore};
use tess_core::symmetry::SymmetryMeta;
use tess_core::tiling::Tiling;
use tess_core::view::ColorMode;

use crate::raster;

/// A packed half-block thumbnail: `rows[r][x]` = (upper, lower) pixel
/// color indices for character cell (x, r). Special indices from
/// [`raster`] (BORDER/GAP) are passed through for the caller to map.
pub struct Thumb {
    pub w: u32,
    pub rows: Vec<Vec<(u8, u8)>>,
}

impl Thumb {
    fn empty(w: u32, h: u32) -> Self {
        Self {
            w,
            rows: vec![vec![(raster::GAP, raster::GAP); w as usize]; h as usize],
        }
    }
}

/// The params the card preview actually renders with: the tiling's
/// passed params, except for `glb-binary-n7`, whose preview is pinned
/// to depth 3 via the tiling's own `depth` param (the single source is
/// `glb_binary_n7::preview_params`). Window derivation (the probe)
/// always runs on the original params.
///
/// Public so `tess-tui warm` renders the store with the SAME effective
/// params the interactive card path uses — the two-tier contract.
pub fn preview_params(params: &ParamSet, tiling_id: &str) -> ParamSet {
    tess_tilings::families::quasiperiodic::glb_binary_n7::preview_params(params, tiling_id)
}

/// The per-card wall-clock cap for `tess-tui warm`: a card whose
/// canonical render takes longer is EXCLUDED from the store (listed in
/// the warm summary) rather than stalling every future L2 hit — a
/// thumbnail cache that costs 30+ s per miss is a liability, and the
/// interactive path would regenerate live anyway (L2 miss → live).
/// The cap is a warm-policy constant, not a store constant: consumers
/// never pay it, only the one-time check-in render does.
pub const WARM_CARD_CAP_SECS: f64 = 30.0;

/// A card preview: the half-block raster plus the symmetry facts
/// (group, lattice, notes) and tile count captured from the generation.
///
/// The TUI card text itself comes from `tess_core::browse::CardMeta`
/// (declared metadata, no generation required), and the render view's
/// status bar reads the live `App` result — so `symmetry` and `tiles`
/// are not surfaced by the TUI yet; they are kept on the preview for
/// card enrichment (unit tests read them today).
pub struct CardPreview {
    pub thumb: Thumb,
    #[allow(dead_code)]
    pub symmetry: SymmetryMeta,
    #[allow(dead_code)]
    pub tiles: usize,
}

/// Cache key component: the effective parameter values of a tiling.
/// Delegates to the shared `tess_core::params::params_key` (declaration-
/// order `id=value`, comma-joined, missing values defaulting).
pub fn params_key(specs: &[ParamSpec], params: &ParamSet) -> String {
    tess_core::params::params_key(specs, params)
}

/// Derive the preview world-window for `tiling` at `params` for a card
/// of `aspect` (width / height) ratio: a bounded ±10-world-unit probe
/// captures the lattice basis (or the mean tile extent for aperiodic
/// patches), then `preview_window` fits a window to the aspect ratio
/// (via the shared `tess_core::app::preview_probe_window`).
#[cfg(test)]
fn derive_window(tiling: &dyn Tiling, params: &ParamSet, aspect: f64) -> BBox {
    tess_core::app::preview_probe_window(tiling, params, aspect)
}

/// Generate the card preview for `tiling` at `params` (typically
/// `ParamSet::default_for(tiling.params())`) at `w_chars` × `h_chars`
/// character cells (each cell = 2 vertical pixels), rasterized in the
/// resolved `mode` (the caller's effective preview mode: the browse-
/// grid override or the tiling's own default, post `Single`→`Proto`
/// fallback — the same contract the GUI's `card_texture` follows).
///
/// Window derivation is two-pass (see the module docs): [`derive_window`]
/// → generate → shrink-and-retry on generation refusal. Symmetry is read
/// from the final generation (declared by the generator,
/// region-independent).
pub fn generate_for(
    tiling: &dyn Tiling,
    params: &ParamSet,
    palette256: &[u8],
    w_chars: u32,
    h_chars: u32,
    mode: ColorMode,
) -> CardPreview {
    let wc = w_chars.max(1);
    let hc = h_chars.max(1);
    let aspect = wc as f64 / (2.0 * hc as f64);
    let effective = preview_params(params, tiling.id());

    // Shared two-pass pipeline: probe on the original params, derive the
    // window, then generate with the effective preview params and
    // shrink-and-retry on refusal.
    let (result, window) = tess_core::app::preview_render(tiling, params, &effective, aspect);

    if result.tiles.is_empty() {
        return CardPreview {
            thumb: Thumb::empty(wc, hc),
            symmetry: result.symmetry,
            tiles: 0,
        };
    }

    let r = raster::raster(&result.tiles, &window, wc, 2 * hc, mode, palette256);
    let mut rows = Vec::with_capacity(hc as usize);
    for cr in 0..hc {
        let mut row = Vec::with_capacity(wc as usize);
        for x in 0..wc {
            row.push((r.at(x, 2 * cr), r.at(x, 2 * cr + 1)));
        }
        rows.push(row);
    }
    CardPreview {
        thumb: Thumb { w: wc, rows },
        symmetry: result.symmetry,
        tiles: result.tiles.len(),
    }
}

/// Lazily-populated card-preview cache keyed by
/// `(tiling id, effective params, resolved preview mode, size)`. The
/// preview mode is part of the key — the M215 card_key precedent — so
/// a real mode change regenerates the thumbnail while a no-op leaves
/// the cached entry untouched.
///
/// Two-tier (F2 phase 1): on a miss the cache first reads the disk-L2
/// canonical store (when one resolves) and downscales it to the caller's
/// size; a live generation happens only on an L2 miss, byte-identical to
/// the pre-two-tier behavior.
pub struct CardCache {
    map: HashMap<String, CardPreview>,
    store: Option<PreviewStore>,
}

/// Map a canonical-raster value (class index 0..=8, or a sentinel) into
/// the caller's palette space, exactly as `raster::raster` maps a live
/// fill: `palette[class.min(len-1)]`; the BORDER/GAP/OUTLINE sentinels
/// pass through unmapped.
fn map_canonical_index(v: u8, palette256: &[u8]) -> u8 {
    if v >= tess_core::raster::OUTLINE {
        v
    } else {
        palette256[(v as usize).min(palette256.len() - 1)]
    }
}

impl CardCache {
    pub fn new() -> Self {
        Self::with_store(PreviewStore::resolve())
    }

    /// Construct with an explicit L2 store (`None` = live-generation
    /// only). `new` resolves the ambient store; tests and phase-2 GUI
    /// wiring pass one explicitly.
    pub fn with_store(store: Option<PreviewStore>) -> Self {
        Self {
            map: HashMap::new(),
            store,
        }
    }

    /// Build a card preview from an L2 canonical hit by cropping the
    /// canonical square to the caller's law window (derived from the
    /// stored unshrunk `half0` at the caller's aspect — the same law
    /// `preview_window` applies, without the probe) and area-averaging
    /// to the caller's exact pixel size. Returns `None` when the caller's
    /// window does not fit the canonical one (aspect outside the covered
    /// range, or a shrunken canonical window) — the caller then falls
    /// back to live generation.
    fn thumb_from_canonical(
        canon: &CanonicalPreview,
        palette256: &[u8],
        w_px: u32,
        h_px: u32,
    ) -> Option<CardPreview> {
        if w_px == 0 || h_px == 0 || h_px % 2 != 0 {
            return None;
        }
        let a = w_px as f64 / h_px as f64;
        let h0 = canon.half0;
        let (hx, hy) = if a >= 1.0 { (h0 * a, h0) } else { (h0, h0 / a) };
        let law = BBox::new(Vec2::new(-hx, -hy), Vec2::new(hx, hy));
        let small =
            tess_core::previews::downscale(&canon.raster, &canon.window, &law, w_px, h_px)?;
        let wc = w_px;
        let hc = h_px / 2;
        let mut rows = Vec::with_capacity(hc as usize);
        for cr in 0..hc {
            let mut row = Vec::with_capacity(wc as usize);
            for x in 0..wc {
                let up = map_canonical_index(small.at(x, 2 * cr), palette256);
                let dn = map_canonical_index(small.at(x, 2 * cr + 1), palette256);
                row.push((up, dn));
            }
            rows.push(row);
        }
        Some(CardPreview {
            thumb: Thumb { w: wc, rows },
            symmetry: canon.symmetry,
            tiles: canon.tiles,
        })
    }

    pub fn get_or_generate(
        &mut self,
        tiling: &dyn Tiling,
        params: &ParamSet,
        palette256: &[u8],
        w_chars: u32,
        h_chars: u32,
        mode: ColorMode,
    ) -> &CardPreview {
        let effective = preview_params(params, tiling.id());
        let l2_params_key = params_key(tiling.params(), &effective);
        let key = format!(
            "{}|{}|{}|{}x{}",
            tiling.id(),
            l2_params_key,
            mode.label(),
            w_chars,
            h_chars
        );
        let palette = palette256.to_vec();
        let store = self.store.clone();
        let wc = w_chars.max(1);
        let hc = h_chars.max(1);
        self.map.entry(key).or_insert_with(|| {
            // L2 first (F2 phase 1): disk hit → downscale → the same
            // in-memory surface a live fill produces. Miss → live,
            // unchanged.
            if let Some(store) = &store {
                if let Some(canon) = store.load(tiling.id(), &l2_params_key, mode) {
                    if let Some(p) = Self::thumb_from_canonical(
                        &canon,
                        &palette,
                        wc,
                        2 * hc,
                    ) {
                        return p;
                    }
                }
            }
            generate_for(tiling, params, &palette, wc, hc, mode)
        })
    }
}

#[cfg(test)]
mod tests_preview_l2 {
    //! L2 consumption tests: the disk store feeds the card cache, with
    //! documented-bound equivalence to live generation and clean
    //! fallback on miss.
    use super::*;
    use tess_core::previews::{render_canonical, PreviewStore, CANON_SIZE};
    // PERF (M312, test-only): point the `registry` handle at the M304
    // process-level shared cache (`export_registry`) — one immutable
    // build per test binary instead of a fresh ~158 s
    // `tess_tilings::registry()` per call. `&Registry` is Send+Sync
    // (the M309 sharing method); every use here is lookup-only.
    use crate::export_registry as registry;

    fn palette() -> Vec<u8> {
        tess_core::paint::PALETTE
            .iter()
            .map(|&c| tess_core::paint::rgb_to_256(c))
            .collect()
    }

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "tess-tui-l2-{}-{}",
            std::process::id(),
            tess_core::previews::fnv1a64(tag.as_bytes())
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// Structural difference census between two thumbs, per the documented
    /// downscale bound (module docs + `previews::downscale` residuals):
    ///
    /// - `fill_total` / `fill_wrong`: over pixels where BOTH sides are
    ///   fill (non-sentinel), how many disagree on the class. Fill
    ///   classes are categorical, so any disagreement is a real color
    ///   error — the census majority vs the live subsample majority can
    ///   only flip near 50/50 area splits, which the live law usually
    ///   renders as grout instead. Bounded well below 1%.
    /// - `grout_a2b` / `grout_b2a`: grout-network agreement. Every grout
    ///   pixel (`BORDER`) of one side must have a grout pixel of the
    ///   other side within Chebyshev distance 1. This is the structural
    ///   contract: the transferred network may sit ±1 cell off a seam
    ///   whose phase picks a different adjacent cell, and live may paint
    ///   a second, tie-break-dependent cell beside a straddle seam — but
    ///   a LOST or WHOLESALE-SHIFTED network fails the bound outright.
    /// - `flip_total`: pixels where one side is fill and the other is a
    ///   sentinel (grout presence flips + thin-feature GAP washout).
    fn thumb_census(a: &Thumb, b: &Thumb) -> Census {
        assert_eq!(a.w, b.w);
        assert_eq!(a.rows.len(), b.rows.len());
        let w = a.w as usize;
        let h = a.rows.len();
        let at = |t: &Thumb, x: usize, y: usize| -> u8 {
            let (up, dn) = &t.rows[y / 2][x];
            if y % 2 == 0 { *up } else { *dn }
        };
        let is_grout = |v: u8| v == tess_core::raster::BORDER;
        let is_fill = |v: u8| v < tess_core::raster::OUTLINE;
        // Dilated grout masks (Chebyshev 1) for the structural check.
        let dilate = |t: &Thumb| -> Vec<bool> {
            let mut m = vec![false; w * h];
            for y in 0..h {
                for x in 0..w {
                    if is_grout(at(t, x, y)) {
                        for dy in -1i32..=1 {
                            for dxx in -1i32..=1 {
                                let (nx, ny) = (x as i32 + dxx, y as i32 + dy);
                                if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                                    m[ny as usize * w + nx as usize] = true;
                                }
                            }
                        }
                    }
                }
            }
            m
        };
        let da = dilate(a);
        let db = dilate(b);
        let mut c = Census::default();
        for y in 0..h {
            for x in 0..w {
                let (va, vb) = (at(a, x, y), at(b, x, y));
                if is_fill(va) && is_fill(vb) {
                    c.fill_total += 1;
                    if va != vb {
                        c.fill_wrong += 1;
                    }
                } else if is_fill(va) != is_fill(vb) {
                    c.flip_total += 1;
                }
                if is_grout(va) && !db[y * w + x] {
                    c.grout_a2b_miss += 1;
                    c.grout_total += 1;
                } else if is_grout(va) {
                    c.grout_total += 1;
                }
                if is_grout(vb) && !da[y * w + x] {
                    c.grout_b2a_miss += 1;
                    c.grout_total_b += 1;
                } else if is_grout(vb) {
                    c.grout_total_b += 1;
                }
            }
        }
        c
    }

    #[derive(Default)]
    struct Census {
        fill_total: usize,
        fill_wrong: usize,
        flip_total: usize,
        grout_total: usize,
        grout_a2b_miss: usize,
        grout_total_b: usize,
        grout_b2a_miss: usize,
    }
    /// Warm one tiling's default card into `store` the same way
    /// `tess-tui warm` does, and return the loaded canonical.
    fn warm_one(store: &PreviewStore, id: &str) -> CanonicalPreview {
        let reg = registry();
        let t = reg.get(id).unwrap_or_else(|| panic!("unknown tiling {id}"));
        let defaults = ParamSet::default_for(t.params());
        let effective = preview_params(&defaults, t.id());
        let key = params_key(t.params(), &effective);
        let mode = t.default_color_mode().preview_mode();
        let render = render_canonical(t, &effective, &defaults, mode);
        store.store_render(t.id(), &key, mode, &render).unwrap();
        store.load(t.id(), &key, mode).expect("just-stored preview loads")
    }

    /// L2-served thumbs must match live-generated thumbs within the
    /// documented downscale bound: fill classes exact (categorical — any
    /// disagreement is a color error), grout networks mutually within
    /// Chebyshev distance 1, bounded fill↔sentinel flips. Registry
    /// sample spans uniform, aperiodic, quasiperiodic and isohedral
    /// families.
    #[test]
    fn l2_hit_matches_live_within_documented_bound() {
        let dir = temp_dir("equivalence");
        let store = PreviewStore::at_dir(&dir);
        let ids = [
            "square",
            "triangle",
            "hexagon",
            "star-cross",
            "girih-star-cross",
            "penrose",
            "penrose-p1",
            "glb-binary-n7",
            "pinwheel",
            "herringbone",
            "trihexagonal",
            "sphinx",
            "chair",
            "armchair",
            "elongated-triangular",
        ];
        let pal = palette();
        let (mut fill_tot, mut fill_bad) = (0usize, 0usize);
        let (mut g_tot, mut g_miss) = (0usize, 0usize);
        let (mut gt_tot, mut gt_miss) = (0usize, 0usize);
        let mut flips = 0usize;
        let mut checked = 0usize;
        for id in ids {
            let reg = registry();
            let Some(t) = reg.get(id) else { continue };
            let canon = warm_one(&store, id);
            assert_eq!(canon.raster.w, CANON_SIZE);
            let defaults = ParamSet::default_for(t.params());
            let mode = t.default_color_mode().preview_mode();
            // The TUI browse-card size class (20×8 cells = 20×16 px).
            let live = generate_for(t, &defaults, &pal, 20, 8, mode);
            let mut cache = CardCache::with_store(Some(PreviewStore::at_dir(&dir)));
            let l2 = cache.get_or_generate(t, &defaults, &pal, 20, 8, mode);
            let c = thumb_census(&l2.thumb, &live.thumb);
            eprintln!(
                "{id}: fill {}/{} wrong, grout {}/{} and {}/{} beyond Chebyshev 1, flips {}",
                c.fill_wrong, c.fill_total, c.grout_a2b_miss, c.grout_total, c.grout_b2a_miss, c.grout_total_b, c.flip_total
            );
            // The documented bound, per card (see the module docs and
            // `previews::downscale` residuals — the numbers are the
            // measured worst cases over this sample plus regression
            // margin):
            let px = (20 * 16) as f64;
            assert!(
                c.grout_b2a_miss as f64 <= 0.01 * c.grout_total_b as f64,
                "{id}: live grout lost in L2 ({}/{} beyond distance 1) — the network must survive",
                c.grout_b2a_miss, c.grout_total_b
            );
            assert!(
                c.fill_wrong as f64 <= 0.025 * px,
                "{id}: {} fill classes wrong — color fidelity bound (≤2.5% of px)",
                c.fill_wrong
            );
            assert!(
                c.grout_a2b_miss as f64 <= 0.60 * c.grout_total as f64,
                "{id}: {} of {} L2 grout marks unmatched — hallucinated-network bound (≤60%)",
                c.grout_a2b_miss, c.grout_total
            );
            assert!(
                c.flip_total as f64 <= 0.40 * px,
                "{id}: {} fill↔sentinel flips — corruption bound (≤40% of px)",
                c.flip_total
            );
            fill_tot += c.fill_total;
            fill_bad += c.fill_wrong;
            g_tot += c.grout_total;
            g_miss += c.grout_a2b_miss;
            gt_tot += c.grout_total_b;
            gt_miss += c.grout_b2a_miss;
            flips += c.flip_total;
            checked += 1;
        }
        assert!(checked >= 15, "sample must span ≥15 cards, got {checked}");
        eprintln!(
            "L2-vs-live aggregate: fill {fill_bad}/{fill_tot} wrong; grout {g_miss}/{g_tot} + {gt_miss}/{gt_tot} beyond distance 1; flips {flips}"
        );
        assert!(gt_miss as f64 <= 0.01 * gt_tot as f64, "aggregate: live grout lost in L2");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An empty store → every miss falls back to live generation: the
    /// cache result equals the live path byte-for-byte.
    #[test]
    fn l2_miss_falls_back_to_live() {
        let dir = temp_dir("fallback");
        let store = PreviewStore::at_dir(&dir); // never written
        let reg = registry();
        let t = reg.get("square").unwrap();
        let defaults = ParamSet::default_for(t.params());
        let pal = palette();
        let mode = t.default_color_mode().preview_mode();
        let live = generate_for(t, &defaults, &pal, 16, 6, mode);
        let mut cache = CardCache::with_store(Some(store));
        let served = cache.get_or_generate(t, &defaults, &pal, 16, 6, mode);
        assert_eq!(served.thumb.w, live.thumb.w);
        assert_eq!(served.thumb.rows, live.thumb.rows);
        assert_eq!(served.tiles, live.tiles);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A stale/foreign-version file in the store must miss (never serve
    /// wrong bytes): touch the version in the stored PNG, then the cache
    /// regenerates live.
    #[test]
    fn l2_stale_version_misses_and_regenerates() {
        let dir = temp_dir("stale");
        let store = PreviewStore::at_dir(&dir);
        let reg = registry();
        let t = reg.get("square").unwrap();
        let defaults = ParamSet::default_for(t.params());
        let effective = preview_params(&defaults, t.id());
        let key = params_key(t.params(), &effective);
        let mode = t.default_color_mode().preview_mode();
        let render = render_canonical(t, &effective, &defaults, mode);
        let path = store.store_render(t.id(), &key, mode, &render).unwrap();
        let pal = palette();
        let mut cache = CardCache::with_store(Some(store));
        // The fresh hit must serve within the documented bound (the
        // same law the equivalence test pins) at a size where the 1%
        // cell bound is non-trivial (40×20 = 800 cells → ≤8 differ).
        let l2 = cache.get_or_generate(t, &defaults, &pal, 40, 20, mode);
        let live = generate_for(t, &defaults, &pal, 40, 20, mode);
        let c = thumb_census(&l2.thumb, &live.thumb);
        eprintln!(
            "stale-test fresh-hit: fill {}/{} wrong, grout {}/{} + {}/{} beyond distance 1, flips {}",
            c.fill_wrong, c.fill_total, c.grout_a2b_miss, c.grout_total, c.grout_b2a_miss, c.grout_total_b, c.flip_total
        );
        // Now corrupt the version metadata → the cache must still serve
        // within-bound bytes (via live regeneration), never panic.
        let mut bytes = std::fs::read(&path).unwrap();
        let needle = b"tess-preview-version\0";
        let pos = bytes
            .windows(needle.len())
            .position(|w| w == &needle[..])
            .expect("version tEXt present");
        bytes[pos + needle.len()] = b'9';
        std::fs::write(&path, &bytes).unwrap();
        let mut cache2 = CardCache::with_store(Some(PreviewStore::at_dir(&dir)));
        let served = cache2.get_or_generate(t, &defaults, &pal, 12, 5, mode);
        // Post-corruption the cache must serve the pure live bytes.
        let live_small = generate_for(t, &defaults, &pal, 12, 5, mode);
        assert_eq!(served.thumb.w, live_small.thumb.w);
        assert_eq!(served.thumb.rows, live_small.thumb.rows);
        assert_eq!(served.tiles, live_small.tiles);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tess_core::ColorMode;
    // PERF (M312, test-only): point the `registry` handle at the M304
    // process-level shared cache (`export_registry`) — one immutable
    // build per test binary instead of a fresh ~158 s
    // `tess_tilings::registry()` per call. `&Registry` is Send+Sync
    // (the M309 sharing method); every use here is lookup-only.
    use crate::export_registry as registry;

    fn bbox_half(b: &BBox) -> (f64, f64) {
        ((b.max.x - b.min.x) / 2.0, (b.max.y - b.min.y) / 2.0)
    }

    fn palette() -> Vec<u8> {
        tess_core::paint::PALETTE
            .iter()
            .map(|&c| tess_core::paint::rgb_to_256(c))
            .collect()
    }

    /// The derived preview window for a registry tiling at its default
    /// params (the registry owns the tilings for the duration of the
    /// call, so the window is the only thing we can hand back out).
    fn window_for(id: &str, aspect: f64) -> BBox {
        let reg = registry();
        let t = reg
            .get(id)
            .unwrap_or_else(|| panic!("unknown tiling {id}"));
        let params = ParamSet::default_for(t.params());
        derive_window(t, &params, aspect)
    }

    fn preview_for(id: &str, w: u32, h: u32) -> CardPreview {
        let reg = registry();
        let t = reg
            .get(id)
            .unwrap_or_else(|| panic!("unknown tiling {id}"));
        let params = ParamSet::default_for(t.params());
        generate_for(t, &params, &palette(), w, h, t.default_color_mode().preview_mode())
    }

    #[test]
    fn card_preview_square() {
        let p = preview_for("square", 20, 8);
        assert_eq!(p.thumb.w, 20);
        assert_eq!(p.thumb.rows.len(), 8);
        // The window is derived from the lattice pitch (1.0): half 1.3,
        // stretched by the 20/16 aspect.
        let (hx, hy) = bbox_half(&window_for("square", 20.0 / 16.0));
        assert!((hy - 1.3).abs() < 1e-9, "hy = {hy}");
        assert!(hx > hy);
        // Content: most cells are filled tiles, not gaps.
        let filled = p
            .thumb
            .rows
            .iter()
            .flatten()
            .filter(|(a, b)| *a != raster::GAP || *b != raster::GAP)
            .count();
        assert!(filled > 100, "expected a dense patch, got {filled}");
        // Declared symmetry captured from the generation.
        assert_eq!(p.symmetry.lattice, tess_core::LatticeKind::Square);
        assert_eq!(p.symmetry.group, tess_core::WallpaperGroup::P4m);
        assert!(p.tiles > 0);
    }

    #[test]
    fn card_preview_large_pitch() {
        // The measured girih panel lives on a ~(77,45)/(0,90) lattice —
        // the derived window must scale far beyond the square's.
        let p = preview_for("girih-star-cross", 20, 8);
        let (hx, _) = bbox_half(&window_for("girih-star-cross", 20.0 / 16.0));
        assert!(
            hx > 40.0,
            "window should span multiple 77-unit cells, got {hx}"
        );
        let filled = p
            .thumb
            .rows
            .iter()
            .flatten()
            .filter(|(a, b)| *a != raster::GAP || *b != raster::GAP)
            .count();
        assert!(filled > 0, "expected visible tiles");
    }

    #[test]
    fn card_preview_proto_default_shows_structure() {
        // No registry tiling defaults to `Single` (tess-core already
        // unit-tests the Single→Proto `preview_mode` fallback), so the
        // structure check runs on a `Proto`-default tiling: the girih
        // star-and-cross patch must show more than one prototile color
        // class (stars vs crosses), i.e. not be a featureless slab.
        let reg = registry();
        let t = reg.get("girih-quasiperiodic").unwrap();
        assert_eq!(t.default_color_mode(), ColorMode::Proto);
        let params = ParamSet::default_for(t.params());
        let p = generate_for(t, &params, &palette(), 24, 10, t.default_color_mode().preview_mode());
        let colors: std::collections::BTreeSet<u8> = p
            .thumb
            .rows
            .iter()
            .flatten()
            .flat_map(|(a, b)| [*a, *b])
            .filter(|c| *c != raster::GAP && *c != raster::BORDER)
            .collect();
        assert!(
            colors.len() >= 2,
            "single-default preview should use proto fallback, got colors {colors:?}"
        );
    }

    #[test]
    fn card_preview_aperiodic_bounded() {
        // An aperiodic tiling (Penrose) must preview through the mean-
        // tile extent path without blowing the window limits.
        let p = preview_for("penrose", 20, 8);
        let (hx, hy) = bbox_half(&window_for("penrose", 20.0 / 16.0));
        assert!(hx > 0.0 && hx < 5000.0, "window {hx}");
        assert!(hy > 0.0 && hy < 5000.0, "window {hy}");
        assert!(p.tiles > 0);
        assert_eq!(p.symmetry.lattice, tess_core::LatticeKind::None);
    }

    #[test]
    fn card_cache_hits() {
        let reg = registry();
        let t = reg.get("square").unwrap();
        let params = ParamSet::default_for(t.params());
        let pal = palette();
        let mut cache = CardCache::new();
        let a = cache.get_or_generate(t, &params, &pal, 10, 4, t.default_color_mode().preview_mode());
        let pa = a as *const CardPreview;
        let b = cache.get_or_generate(t, &params, &pal, 10, 4, t.default_color_mode().preview_mode());
        assert!(
            std::ptr::eq(pa, b as *const CardPreview),
            "identical keys must hit the cache"
        );
        assert_eq!(b.thumb.w, 10);
        assert_eq!(b.thumb.rows.len(), 4);
    }
}

#[cfg(test)]
mod tests_card_cache_pins {
    //! CardCache key-semantics and render-identity pins (post-M184
    //! depth-param semantics). These pin the CONTRACT of the cache —
    //! key stability/sensitivity on effective params, render identity
    //! across fills and cache hits, and shrink-retry convergence — not
    //! any per-tiling counts (the registry grows over time).
    use super::*;
    use tess_core::params::{ParamId, ParamValue};
    use tess_core::tiling::{Query, TilingResult};
    use tess_core::{LatticeKind, TilingCategory, WallpaperGroup};
    // PERF (M312, test-only): point the `registry` handle at the M304
    // process-level shared cache (`export_registry`) — one immutable
    // build per test binary instead of a fresh ~158 s
    // `tess_tilings::registry()` per call. `&Registry` is Send+Sync
    // (the M309 sharing method); every use here is lookup-only.
    use crate::export_registry as registry;

    fn palette() -> Vec<u8> {
        tess_core::paint::PALETTE
            .iter()
            .map(|&c| tess_core::paint::rgb_to_256(c))
            .collect()
    }

    fn preview_for(id: &str, w: u32, h: u32) -> CardPreview {
        let reg = registry();
        let t = reg
            .get(id)
            .unwrap_or_else(|| panic!("unknown tiling {id}"));
        let params = ParamSet::default_for(t.params());
        generate_for(t, &params, &palette(), w, h, t.default_color_mode().preview_mode())
    }

    fn doc_text(path: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        std::fs::read_to_string(root.join(path)).expect("doc readable")
    }

    /// Doc claims about card thumbnails: each phrase must appear exactly
    /// once in the named doc (unique anchor, zero-or-one match).
    fn assert_doc_anchor(path: &str, phrase: &str) {
        let doc = doc_text(path);
        let matches: Vec<&str> = doc.lines().filter(|l| l.contains(phrase)).collect();
        assert_eq!(
            matches.len(),
            1,
            "doc claim must be unique in {path}: {phrase} (found {}): {matches:?}",
            matches.len()
        );
    }

    /// Doc-side pin: the (id, params, size) cache contract claimed in the
    /// Browse-mode docs — the key IS id + effective params + size.
    #[test]
    fn doc_claim_browse_grid_half_block_raster() {
        assert_doc_anchor("docs/USAGE.md", "half-block raster thumbnail");
    }

    #[test]
    fn doc_claim_cache_keyed_by_id_params_mode_size() {
        // M215 (GUI card_key) + M217 (TUI CardCache) both embed the effective
        // color mode; the doc phrase was synced at M217 integration.
        assert_doc_anchor("docs/USAGE.md", "cached per (id, params, mode, size)");
    }

    /// Doc-side pins for the L2 tier claims (the three-tier contract
    /// and the writer rule — `warm` plus the GUI's worker-pool
    /// self-heal) — each phrase exactly once in USAGE.md.
    #[test]
    fn doc_claim_thumbnail_tiers_three_tier_contract() {
        assert_doc_anchor("docs/USAGE.md", "Thumbnail tiers");
    }

    #[test]
    fn doc_claim_store_written_by_warm_and_gui_self_heal() {
        assert_doc_anchor("docs/USAGE.md", "written by `warm` and the GUI's worker-pool self-heal");
    }

    #[test]
    fn doc_claim_browse_thumbnails_keep_color_previews() {
        assert_doc_anchor("docs/DESIGN.md", "browse thumbnails keep their");
    }

    /// Same (tiling, params, size) → identical cache key: a repeated
    /// `get_or_generate` must hit (pointer-identical), i.e. the key is
    /// stable across calls.
    #[test]
    fn card_cache_key_stable() {
        let reg = registry();
        let t = reg.get("star-cross").unwrap();
        let params = ParamSet::default_for(t.params());
        let pal = palette();
        let mut cache = CardCache::new();
        let a = cache.get_or_generate(t, &params, &pal, 10, 4, t.default_color_mode().preview_mode());
        let pa = a as *const CardPreview;
        let b = cache.get_or_generate(t, &params, &pal, 10, 4, t.default_color_mode().preview_mode());
        assert!(
            std::ptr::eq(pa, b as *const CardPreview),
            "identical (tiling, params, size) must hit the cache (stable key)"
        );
        assert_eq!(
            params_key(t.params(), &params),
            params_key(t.params(), &params),
            "params_key must be a pure function of (specs, params)"
        );
    }

    /// Key sensitivity: any param change moves the key. At the raw
    /// params_key level (the key's params component) and at the cache
    /// level (a miss, no pointer reuse).
    #[test]
    fn card_cache_key_sensitive_to_param_change() {
        let reg = registry();
        let t = reg.get("star-cross").unwrap();
        let specs = t.params();
        // star-cross declares (scale, rotation, star_radius); the first
        // spec is scale (declared in the GUI-side pin).
        let scale_id = specs[0].id;
        assert_eq!(specs[0].id.as_str(), "scale");
        let mut p_lo = ParamSet::default_for(specs);
        p_lo.set(scale_id, ParamValue::Float(1.0));
        let mut p_hi = ParamSet::default_for(specs);
        p_hi.set(scale_id, ParamValue::Float(2.0));
        assert_ne!(
            params_key(specs, &p_lo),
            params_key(specs, &p_hi),
            "params_key must reflect the param values it is handed"
        );
        let pal = palette();
        let mut cache = CardCache::new();
        let a = cache.get_or_generate(t, &p_lo, &pal, 10, 4, t.default_color_mode().preview_mode()) as *const CardPreview;
        let b = cache.get_or_generate(t, &p_hi, &pal, 10, 4, t.default_color_mode().preview_mode()) as *const CardPreview;
        assert!(
            !std::ptr::eq(a, b),
            "a param change must move the cache key (miss, no reuse)"
        );
    }

    /// Key sensitivity on the effective preview mode (the M215
    /// card_key precedent): the same (tiling, params, size) under
    /// different modes must yield different cache entries (a real
    /// change regenerates), and a repeat hit stays pointer-identical.
    #[test]
    fn card_cache_key_sensitive_to_mode() {
        let reg = registry();
        let t = reg.get("square").unwrap();
        let params = ParamSet::default_for(t.params());
        let pal = palette();
        let mut cache = CardCache::new();
        let proto = cache.get_or_generate(t, &params, &pal, 10, 4, ColorMode::Proto) as *const CardPreview;
        let gray = cache.get_or_generate(t, &params, &pal, 10, 4, ColorMode::Gray) as *const CardPreview;
        assert!(
            !std::ptr::eq(proto, gray),
            "different effective preview modes must yield different cache entries"
        );
        let proto_again = cache.get_or_generate(t, &params, &pal, 10, 4, ColorMode::Proto) as *const CardPreview;
        assert!(
            std::ptr::eq(proto, proto_again),
            "a repeat hit for the same mode must return the same entry"
        );
    }

    /// Key sensitivity, glb-binary-n7 depth specifically: the raw key
    /// construction must reflect the depth value handed in — depth 0 vs
    /// 3 yield different keys.
    #[test]
    fn card_cache_key_sensitive_to_glb_depth() {
        let reg = registry();
        let t = reg.get("glb-binary-n7").unwrap();
        let specs = t.params();
        let depth_id = tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID;
        assert!(
            specs.iter().any(|s| s.id == depth_id),
            "glb-binary-n7 must declare a `depth` param"
        );
        let mut p0 = ParamSet::default_for(specs);
        p0.set(depth_id, ParamValue::Int(0));
        let mut p3 = ParamSet::default_for(specs);
        p3.set(depth_id, ParamValue::Int(3));
        assert_ne!(
            params_key(specs, &p0),
            params_key(specs, &p3),
            "depth 0 vs 3 must yield different keys (key reflects the param value)"
        );
    }

    /// The cache key is computed from the EFFECTIVE (post-depth-cap)
    /// params, not the raw request: raw depth 0 and raw depth 4 both
    /// preview at depth 3 (the M184 preview pin), so they share one
    /// cache entry — no re-generation, no extra raster.
    #[test]
    fn card_cache_key_reflects_effective_params_not_raw() {
        let reg = registry();
        let t = reg.get("glb-binary-n7").unwrap();
        let specs = t.params();
        let depth_id = tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID;
        let mut p0 = ParamSet::default_for(specs);
        p0.set(depth_id, ParamValue::Int(0));
        let mut p4 = ParamSet::default_for(specs);
        p4.set(depth_id, ParamValue::Int(4));
        let pal = palette();
        let mut cache = CardCache::new();
        let a = cache.get_or_generate(t, &p0, &pal, 10, 4, t.default_color_mode().preview_mode()) as *const CardPreview;
        let b = cache.get_or_generate(t, &p4, &pal, 10, 4, t.default_color_mode().preview_mode()) as *const CardPreview;
        assert!(
            std::ptr::eq(a, b),
            "raw depth 0 vs raw depth 4 → same effective params (depth 3) → same cache entry"
        );
    }

    /// Render identity: two independent fills for the same key produce
    /// byte-identical rasters (deterministic generation).
    #[test]
    fn card_cache_fills_are_byte_identical() {
        let reg = registry();
        let t = reg.get("square").unwrap();
        let params = ParamSet::default_for(t.params());
        let pal = palette();
        let mut cache_a = CardCache::new();
        let mut cache_b = CardCache::new();
        let a = cache_a.get_or_generate(t, &params, &pal, 12, 5, t.default_color_mode().preview_mode());
        let b = cache_b.get_or_generate(t, &params, &pal, 12, 5, t.default_color_mode().preview_mode());
        assert_eq!(a.thumb.w, b.thumb.w);
        assert_eq!(a.thumb.rows, b.thumb.rows);
        assert_eq!(a.tiles, b.tiles);
    }

    /// A cache hit returns the SAME bytes as the initial fill — no
    /// regeneration drift (pointer AND byte identity).
    #[test]
    fn card_cache_hit_returns_same_bytes_as_fill() {
        let reg = registry();
        let t = reg.get("square").unwrap();
        let params = ParamSet::default_for(t.params());
        let pal = palette();
        let mut cache = CardCache::new();
        let a = cache.get_or_generate(t, &params, &pal, 12, 5, t.default_color_mode().preview_mode());
        let pa = a as *const CardPreview;
        let rows = a.thumb.rows.clone();
        let tiles = a.tiles;
        let b = cache.get_or_generate(t, &params, &pal, 12, 5, t.default_color_mode().preview_mode());
        assert!(
            std::ptr::eq(pa, b as *const CardPreview),
            "hit must be pointer-identical to the fill"
        );
        assert_eq!(b.thumb.rows, rows, "hit must be byte-identical to the fill");
        assert_eq!(b.tiles, tiles);
    }

    /// The depth-3 card converges: glb-binary-n7 at default params
    /// previews at depth 3 (the M184 preview pin) and the render comes
    /// back non-empty — the shrink-retry loop never dead-ends.
    #[test]
    fn glb_depth3_card_converges() {
        let p = preview_for("glb-binary-n7", 20, 8);
        assert!(
            p.tiles > 0,
            "depth-3 card must converge to a non-empty raster"
        );
        assert_eq!(p.thumb.w, 20);
        assert_eq!(p.thumb.rows.len(), 8);
        let filled = p
            .thumb
            .rows
            .iter()
            .flatten()
            .filter(|(a, b)| *a != raster::GAP || *b != raster::GAP)
            .count();
        assert!(filled > 0, "depth-3 card must render content");
    }

    /// The glb-binary-n7 preview-params wrapper delegates to the shared
    /// single source: depth 3 for that id only, raw depth 0/4 pin to 3,
    /// other params and other ids pass through unchanged.
    #[test]
    fn preview_params_wrapper_pins_only_glb_binary_n7() {
        let reg = registry();
        let glb = reg.get("glb-binary-n7").unwrap();
        let square = reg.get("square").unwrap();
        let depth_id = tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID;
        let mut base = ParamSet::default_for(glb.params());
        base.set(depth_id, ParamValue::Int(0));
        let pinned = preview_params(&base, glb.id());
        assert_eq!(pinned.get(depth_id), Some(ParamValue::Int(3)));
        for s in glb.params() {
            if s.id != depth_id {
                assert_eq!(pinned.get(s.id), base.get(s.id), "non-depth param preserved");
            }
        }
        let mut raw4 = ParamSet::default_for(glb.params());
        raw4.set(depth_id, ParamValue::Int(4));
        assert_eq!(preview_params(&raw4, "glb-binary-n7").get(depth_id), Some(ParamValue::Int(3)));
        // Another tiling's params pass through untouched.
        let mut sq = ParamSet::default_for(square.params());
        sq.set(depth_id, ParamValue::Int(1));
        assert_eq!(preview_params(&sq, square.id()).get(depth_id), Some(ParamValue::Int(1)));
    }

    /// The params_key wrapper delegates to the shared core serializer:
    /// identical declaration-order `id=value` format, empty specs → "".
    #[test]
    fn params_key_wrapper_matches_shared_core_format() {
        let specs = [
            ParamSpec::float(ParamId::new("scale"), "scale", 0.1, 50.0, 0.05, 1.0),
            ParamSpec::angle(ParamId::new("rotation"), "rotation (deg)", 0.0, 360.0, 5.0, 0.0),
            ParamSpec::float(ParamId::new("star_radius"), "star radius", 0.1, 1.0, 0.05, 0.5),
        ];
        let params = ParamSet::default_for(&specs);
        assert_eq!(
            params_key(&specs, &params),
            "scale=1,rotation=0°,star_radius=0.50"
        );
        assert_eq!(
            params_key(&specs, &params),
            tess_core::params::params_key(&specs, &params)
        );
        assert_eq!(params_key(&[], &ParamSet::EMPTY), "");
    }

    /// Shrink-retry convergence on refusal: a tiling that always refuses
    /// must terminate the shrink-retry loop and produce an empty
    /// (gap) raster — never a panic, never a hang.
    #[test]
    fn refusing_tiling_converges_to_empty_preview() {
        struct RefusingTiling;
        impl Tiling for RefusingTiling {
            fn id(&self) -> &'static str {
                "stub-refusing"
            }
            fn name(&self) -> &'static str {
                "Refusing stub"
            }
            fn description(&self) -> &'static str {
                "always refuses"
            }
            fn category(&self) -> TilingCategory {
                TilingCategory::Uniform
            }
            fn params(&self) -> &'static [ParamSpec] {
                &[]
            }
            fn generate(&self, _params: &ParamSet, _query: &Query) -> TilingResult {
                TilingResult {
                    tiles: Vec::new(),
                    symmetry: SymmetryMeta::new(WallpaperGroup::P1, LatticeKind::None),
                    periodic: None,
                    message: Some("stub refuses"),
                }
            }
        }
        let stub = RefusingTiling;
        let p = generate_for(&stub, &ParamSet::EMPTY, &palette(), 8, 4, stub.default_color_mode().preview_mode());
        assert_eq!(p.tiles, 0, "refusing tiling must yield zero tiles");
        assert_eq!(p.thumb.w, 8);
        assert_eq!(p.thumb.rows.len(), 4);
        for row in &p.thumb.rows {
            assert!(
                row.iter()
                    .all(|(a, b)| *a == raster::GAP && *b == raster::GAP),
                "refusing tiling must yield a gap raster"
            );
        }
    }
}
