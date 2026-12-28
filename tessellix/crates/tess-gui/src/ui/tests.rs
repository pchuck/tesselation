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


    use std::collections::HashMap;
    use std::sync::OnceLock;

    use super::layout_fingerprint;
    use super::STRAPWORK_BANDS_GUI_DELTA_DEG;

    /// Process-wide test registry fixture (review R3): the full
    /// registry is expensive to build in debug (~47 s wall measured),
    /// so every consumer shares one instance built on first use.
    /// `Registry` is `Clone` over `Arc<dyn Tiling>` — a clone is a
    /// cheap shallow copy, never a rebuild.
    static SHARED_REGISTRY: OnceLock<tess_core::Registry> = OnceLock::new();

    fn shared_registry() -> &'static tess_core::Registry {
        SHARED_REGISTRY.get_or_init(tess_tilings::registry)
    }

    /// Shared, process-wide browse-tabs fixture: built once per test
    /// binary and reused by every test that needs the browser model.
    /// The tabs are pure (registry + classification, no test state),
    /// so sharing is behavior-identical to each test rebuilding them
    /// (the expensive ~10 s `browse_tabs_with` copy).
    static SHARED_TABS: OnceLock<Vec<tess_core::Tab>> = OnceLock::new();

    fn shared_tabs() -> &'static Vec<tess_core::Tab> {
        SHARED_TABS.get_or_init(|| {
            tess_core::browse_tabs_with(
                shared_registry(),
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
        fresh_gui_with(shared_registry().clone())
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
            left_pane_open: true,
            meta: None,
            render_cache: None,
            render_cache_misses: 0,
            render_tx: None,
            render_rx: None,
            render_requested: None,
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
            toggle_rects: Vec::new(),
            render_bar_rect: None,
            render_left_rect: None,
            color_mode_combo_rect: None,
            param_widgets: Vec::new(),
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
        let mut app = tess_core::App::new(shared_registry().clone(), 60.0);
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
        let mut app = tess_core::App::new(shared_registry().clone(), 60.0);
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
        let mut app = tess_core::App::new(shared_registry().clone(), 60.0);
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
        let registry = shared_registry().clone();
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
        // The degenerate zero budget: no room, no text (the shared
        // core's documented rule — the historical local copy
        // underflow-panicked here).
        assert_eq!(super::truncate_text("abc", 0), "");
        // The en dash in the Ammann–Beenker name: no byte-slice panic.
        let s = "Ammann–Beenker tiling";
        assert_eq!(super::truncate_text(s, 6), "Amman…");
        assert_eq!(super::truncate_text(s, s.chars().count()), s);
    }

    /// REVIEW R5 cross-UI consistency (GUI side): every wrapper in
    /// `ui::search` / `ui::text` must return exactly the shared
    /// [`tess_core::text`] result on the same fixtures — a long wrapped
    /// name over 2×per_line, a Unicode name, the degenerate budgets,
    /// and the search fields. The TUI-side pin
    /// (`text_helpers_match_shared_core` in tess-tui) proves the TUI
    /// wrappers agree with the same shared functions, so the two front
    /// ends now provably render identical browse text (search filtering,
    /// truncation, and the converged two-line title with BOTH lines ≤
    /// per_line — the GUI's old 2×per_line second-line budget was the
    /// drifted outlier).
    #[test]
    fn cross_ui_text_helpers_agree_with_shared_core() {
        // Titles: fitting names, the over-2×budget wrapped name, word
        // boundaries, hard cuts, Unicode char-safety, zero budget.
        for (name, per_line) in [
            ("Penrose P3", 24usize),
            ("golden rhomboid triangle inflation hierarchy p3 family", 12),
            ("quasiperiodic penrose tiling", 16),
            ("supercalifragilistic expialidocious", 8),
            ("Ammann–Beenker 花 inflation 🜁 tiling", 16),
            ("anything", 0),
        ] {
            assert_eq!(
                super::title_lines(name, per_line),
                tess_core::text::title_lines(name, per_line),
                "title_lines must agree on ({name:?}, {per_line})"
            );
            // The convergence rule, pinned on this side too: both
            // lines hold ≤ per_line, so the TUI's render matches.
            let lines = super::title_lines(name, per_line);
            assert!(lines[0].chars().count() <= per_line, "line 1 over budget: {name:?}");
            assert!(lines[1].chars().count() <= per_line, "line 2 over budget: {name:?}");
            assert_eq!(lines.len(), 2, "the canonical split is always [String; 2]");
        }
        // Truncation: budgets incl. the degenerate zero and
        // char-safety on non-ASCII.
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
                super::truncate_text(s, max),
                tess_core::text::truncate_text(s, max),
                "truncate_text must agree on ({s:?}, {max})"
            );
        }
        // Search: the same predicate the TUI filters with.
        let card = tess_core::CardMeta {
            id: "penrose",
            name: "Penrose P3",
            description: "Aperiodic Robinson-triangle tilings",
            category: tess_core::TilingCategory::Quasiperiodic,
            group: None,
            lattice: None,
            notes: None,
            params: 0,
            class: tess_core::TilingClass::EMPTY,
        };
        for q in ["", "   ", "PENROSE", "robinson", "P3", "zzz-no-match"] {
            assert_eq!(
                super::search_matches(&card, q),
                tess_core::text::search_matches(&card, q),
                "search_matches must agree on {q:?}"
            );
        }
        assert!(super::search_matches(&card, "  PENROSE  "), "trim + case rules survive");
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
        let registry = shared_registry().clone();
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
        let registry = shared_registry().clone();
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
        let registry = shared_registry().clone();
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
    /// pinned to 310, so a registry change fails loudly right here.
    #[test]
    fn card_generation_sweep_covers_full_registry() {
        let registry = shared_registry().clone();
        let ids: Vec<&'static str> = registry.iter().map(|t| t.id()).collect();
        assert_eq!(
            ids.len(),
            310,
            "sweep must enumerate the full registry — {} ids, expected 310",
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

    /// The Reset section's Reset All button action: restores everything on
    /// the selected card to defaults — pan (the tiling's
    /// `default_view_center` hook or origin) and zoom (construction
    /// baseline), every declared parameter (scale/rotation, θ/angle,
    /// substitution depth, ...), the color mode (clearing the preview
    /// override), all display toggles + flag-derived render state, and
    /// the typed center field text.
    #[test]
    fn reset_all_restores_view_params_color_and_toggles_to_defaults() {
        use tess_core::params::{ParamId, ParamValue};
        use tess_core::view::ColorMode;

        let mut gui = fresh_gui();
        // Square: the shared similarity params (scale + rotation).
        gui.select_card("square");
        let default_color = gui.app.tiling().default_color_mode();
        let scale = ParamId::new("scale");
        let rotation = ParamId::new("rotation");
        gui.app.set_param_value(scale, ParamValue::Float(2.5));
        gui.app.set_param_value(rotation, ParamValue::Angle(35.0));
        gui.app.viewport.center = tess_core::Vec2::new(4.0, -3.0);
        gui.app.viewport.zoom = 123.0;
        gui.set_preview_mode(Some(ColorMode::Gray));
        gui.highlight_reflected = true;
        gui.large_tile_outline = true;
        gui.tile_marks = true;
        gui.prototile_insets = true;
        gui.strapwork_bands = true;
        gui.strapwork_delta_deg = 0.0;
        gui.strapwork_palette = tess_core::svg::Palette::Invert;
        gui.dual_overlay = true;
        gui.center_input = "4,-3".to_string();
        assert_eq!(gui.app.param_value(scale), Some(ParamValue::Float(2.5)));
        assert_eq!(gui.app.param_value(rotation), Some(ParamValue::Angle(35.0)));
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::new(4.0, -3.0));
        assert_eq!(gui.app.viewport.zoom, 123.0);
        assert_eq!(gui.preview_mode, Some(ColorMode::Gray));
        assert_eq!(gui.app.color_mode, ColorMode::Gray);

        gui.reset_all();
        assert_eq!(
            gui.app.viewport.center,
            gui.app
                .tiling()
                .default_view_center()
                .map(|(x, y)| tess_core::Vec2::new(x, y))
                .unwrap_or(tess_core::Vec2::ZERO),
            "Reset All re-centers the viewport through the default_view_center hook"
        );
        assert_eq!(gui.app.viewport.zoom, 60.0, "Reset All restores the construction zoom");
        assert_eq!(gui.zoom_label(), "100%");
        assert_eq!(gui.app.param_value(scale), Some(ParamValue::Float(1.0)));
        assert_eq!(gui.app.param_value(rotation), Some(ParamValue::Angle(0.0)));
        assert_eq!(gui.preview_mode, None, "the preview override clears");
        assert_eq!(gui.app.color_mode, default_color, "color mode returns to the card default");
        assert!(!gui.highlight_reflected);
        assert!(!gui.large_tile_outline);
        assert!(!gui.tile_marks);
        assert!(!gui.prototile_insets);
        assert!(!gui.strapwork_bands);
        assert_eq!(gui.strapwork_delta_deg, super::STRAPWORK_BANDS_GUI_DELTA_DEG);
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        assert!(!gui.dual_overlay);
        assert!(gui.center_input.is_empty(), "the typed center field clears");
        assert_eq!(gui.mode, super::GuiMode::Render, "Reset All stays in Render");
        assert_eq!(gui.app.selected_id(), "square", "Reset All keeps the selected card");

        // Set-specific params: ah-oct-25 declares θ (`theta`, default
        // 25°) — Reset All returns it to the default and resets every
        // other declared param of the card too.
        gui.select_card("ah-oct-25");
        let default_color = gui.app.tiling().default_color_mode();
        let theta = ParamId::new("theta");
        let specs: &'static [tess_core::params::ParamSpec] = gui.app.tiling().params();
        let theta_spec = specs
            .iter()
            .find(|s| s.id == theta)
            .expect("ah-oct-25 declares the theta parameter");
        let theta_default = theta_spec.default_value();
        gui.app.set_param_value(theta, ParamValue::Float(60.0));
        for spec in specs {
            let stepped = spec.step_by(spec.default_value(), 1);
            gui.app.set_param_value(spec.id, stepped);
        }
        assert_ne!(
            gui.app.param_value(theta),
            Some(theta_default),
            "theta moved off its default before Reset All"
        );
        gui.app.viewport.center = tess_core::Vec2::new(-2.0, 5.0);
        gui.app.viewport.zoom = 90.0;
        gui.set_preview_mode(Some(ColorMode::Gray));
        gui.strapwork_bands = true;
        gui.center_input = "-2,5".to_string();
        gui.reset_all();
        for spec in specs {
            assert_eq!(
                gui.app.param_value(spec.id),
                Some(spec.default_value()),
                "param {} returns to its default after Reset All",
                spec.id
            );
        }
        assert_eq!(
            gui.app.param_value(theta),
            Some(theta_default),
            "theta snaps back to the card default (25° on ah-oct-25)"
        );
        assert_eq!(gui.app.viewport.zoom, 60.0);
        assert_eq!(gui.app.viewport.center, tess_core::Vec2::ZERO);
        assert_eq!(gui.app.color_mode, default_color);
        assert_eq!(gui.preview_mode, None);
        assert!(!gui.strapwork_bands);
        assert!(gui.center_input.is_empty());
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
        assert!(gui.left_pane_open);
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
    /// mode (bands v5): off → byte-identical shape list; on, the bands
    /// ride the displayed tiling's OWN BASE POLYGON EDGES (the edge graph
    /// — δ-free): the v5 WEAVE CENSUS decides the arms. On the zellige
    /// VCVC filler patch (genuine X pass-throughs in the edge graph) →
    /// interlace: band-fill meshes + break quads + over patches +
    /// over lines (strand-class tones under classic — ochre / lapis / bone
    /// arms), border side lines, and the honest source-tagged verdict
    /// annotation ("edge bands (base polygon edges) — interlace, …"),
    /// purely appended after the base canvas; on the point-contact band
    /// card (girih-shesh-band — its tiles meet at points with the edges
    /// continuing straight: the contacts are tangential, zero woven
    /// crossings) → flat bands with the stubs' T-ends trimmed flush under
    /// their hosts; a non-islamic card → one honest centered error text,
    /// zero band shapes; a built-in strapwork card (user ruling
    /// 2026-12-17) → the toggle never appears and the plan refuses.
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
        // The plan's drawable geometry, straight from the plan (the
        // cross-renderer count authority): one shape per band fill
        // (strip or simple ring), side line, break quad, patch and
        // over-line segment that passes the same finiteness guards the
        // canvas arm applies.
        let drawable = |plan: &tess_core::strapwork::DecorationPlan| -> (usize, usize, usize, usize, usize, usize) {
            let finite = |ring: &[tess_core::Vec2], min: usize| {
                ring.len() >= min && ring.iter().all(|p| p.x.is_finite() && p.y.is_finite())
            };
            let bands = plan
                .band_fills
                .iter()
                .filter(|(o, h)| match h {
                    Some(ho) => finite(o, 3) && finite(ho, 3) && ho.len() == o.len(),
                    None => finite(o, 3),
                })
                .count();
            let sides = plan.side_lines.iter().filter(|(r, _)| finite(r, 2)).count();
            let quads = plan.break_quads.iter().filter(|q| finite(q, 3)).count();
            let patches = plan.break_patch.iter().filter(|p| finite(p, 3)).count();
            // Trim-exposure patches (bands v7 stage 3): bottom-layer ink
            // the canvas paints under every band fill when a trimmed
            // slab would otherwise expose paper.
            let trims = plan
                .trim_patches
                .iter()
                .filter(|(p, _)| finite(p, 3))
                .count();
            let over: usize = plan
                .over_lines
                .iter()
                .map(|segs| {
                    segs.iter()
                        .filter(|(a, b)| {
                            a.x.is_finite() && a.y.is_finite() && b.x.is_finite() && b.y.is_finite()
                        })
                        .count()
                })
                .sum();
            (bands, sides, quads, patches, over, trims)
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

        let mut gui = super::GuiApp::new();
        assert!(!gui.strapwork_bands, "the toggle defaults off");

        // The zellige VCVC filler patch at the rich view (800×600 @30
        // → ±13.33×±10 world at scale 1.0 — the v5 weave census finds 16
        // genuine X pass-throughs over 3 strands in the edge graph →
        // INTERLACE: 3 surviving strands, 16 woven crossings, 0 flush
        // joins, 0 caps — the patch card's strands leave no open stub
        // ends): the plan rides the BASE EDGES of the cached rendered
        // tiles — δ-free (the old `strapwork_delta_deg` pin does not
        // enter the plan at all; the field stays as pane-carried
        // wall-map state, tested below). (The former carrier here was
        // girih-star-cross — a built-in strapwork card since the
        // 2026-12-17 ruling; the built-in refusal is pinned below.)
        gui.app.select_id("zellij-vcvc-filler-patch");
        gui.app.reset_view(); // islamic cards carry no center override → origin
        gui.app.set_param_value(
            tess_core::params::ParamId::new("scale"),
            tess_core::params::ParamValue::Float(1.0),
        );
        gui.app.viewport.zoom = 30.0;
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
            .expect("the bands path renders the composite card");
        assert_eq!(
            plan.bands,
            Some(tess_core::strapwork::BandsMode::Interlace),
            "the patch card's edge graph weaves: the v5 census finds genuine X pass-throughs"
        );
        assert!(
            plan.faces.is_empty(),
            "bands paint no faces — the base tiling stays visible between them"
        );
        assert_eq!(
            plan.break_quads.len(),
            19,
            "one paper break quad per woven crossing (bands v7: the \
             vertex-split weaves the card's three self-contact X's too — \
             16 pre-split crossings + 3 synthesized)"
        );
        assert_eq!(
            plan.break_patch.len(),
            plan.break_quads.len(),
            "one over-strand patch per woven crossing"
        );
        assert_eq!(
            plan.bands_flush, 4,
            "the split sub-strand ends trim flush (bands v7 stage 2)"
        );
        assert_eq!(
            plan.bands_caps, 0,
            "no open stub end survives to cap"
        );
        let (want_bands, want_sides, want_quads, want_patches, want_over, want_trims) = drawable(plan);
        assert_eq!(want_bands, 7, "one band fill per surviving strand (the \
             three split contacts turn 3 strands into 7 sub-strands)");
        assert_eq!(
            want_trims, 0,
            "zero trim-exposure patches at the narrower base-edge default width (bands v8): \
             no trimmed slab exposes paper under the slimmer ribbon"
        );
        assert!(want_bands > 0, "the patch card's view must place bands");

        assert_eq!(
            on.len(),
            off.len() + want_bands + want_sides + want_quads + want_patches + want_over
                + want_trims + 1,
            "every bands layer (trim patches, fills, side lines, breaks, \
             patches, over lines) plus the verdict annotation, purely appended"
        );
        assert_eq!(
            &on[..off.len()],
            &off[..],
            "nothing before the bands changes"
        );

        // The colour law: band fills and over patches are vertex-coloured
        // through the SHARED `band_paint_rgb` law under classic — the named
        // arms only (ochre / lapis / bone by strand class); the interlace
        // break quads cut to the paper tone (the canvas background — the
        // over/under illusion's stand-in for the SVG even-odd rule). Side
        // lines are stroke shapes. No face colours, no fabricated tones.
        let (wr, wg, wb) = super::paint::rgb(tess_core::svg::DECOR_BAND);
        let ochre = egui::Color32::from_rgb(wr, wg, wb);
        let (ar, ag, ab) = super::paint::rgb(tess_core::svg::DECOR_FACE_A);
        let lapis = egui::Color32::from_rgb(ar, ag, ab);
        let (br, bg, bb) = super::paint::rgb(tess_core::svg::DECOR_FACE_B);
        let bone = egui::Color32::from_rgb(br, bg, bb);
        let (ppr, ppg, ppb) = super::paint::rgb(super::paint::BACKGROUND);
        let paper = egui::Color32::from_rgb(ppr, ppg, ppb);
        let mut n_mesh = 0usize;
        let mut n_lines = 0usize;
        let mut n_text = 0usize;
        for s in &on[off.len()..] {
            match s {
                egui::Shape::Mesh(mesh) => {
                    assert!(!mesh.indices.is_empty(), "each bands mesh carries triangles");
                    n_mesh += 1;
                    for v in &mesh.vertices {
                        assert!(
                            v.color == ochre
                                || v.color == lapis
                                || v.color == bone
                                || v.color == paper,
                            "bands vertex carries a non-band colour {:?}",
                            v.color
                        );
                    }
                }
                egui::Shape::Text(_) => n_text += 1,
                _ => n_lines += 1,
            }
        }
        assert_eq!(
            n_mesh,
            want_bands + want_quads + want_patches + want_trims,
            "trim patches + band fills + break quads + patches"
        );
        assert_eq!(n_lines, want_sides + want_over, "side + over lines");
        assert_eq!(n_text, 1, "exactly the verdict annotation");
        let note = text_of(on.last().unwrap()).expect("the last appended shape is the annotation");
        assert_eq!(
            note,
            "edge bands (base polygon edges) — interlace, 7 strands · 19 woven crossings · 4 flush joins · 0 caps",
            "the annotation is the honest source-tagged verdict: {note:?}"
        );

        // Off again: the canvas is byte-identical to the first off state
        // (the pure-append law, in both directions).
        gui.strapwork_bands = false;
        let off2 = pass(&mut gui);
        assert_eq!(off2, off, "toggling off restores the byte-identical canvas");

        // The point-contact band card: girih-shesh-band's tiles meet at
        // points with their edges continuing straight — the contacts are
        // tangential, so the weave census finds zero woven crossings →
        // FLAT. The round-7 canonical plan (torus census, region-invariant)
        // supplies the design verdict/counts for this periodic card: the
        // canonical per-cell census is 1 strand, 0 woven crossings, 2 flush
        // joins, 0 caps (the local clipped geometry still paints the band
        // fills + side lines; its local strand count no longer drives the
        // annotation).
        gui.app.select_id("girih-shesh-band");
        gui.app.reset_view();
        gui.app.viewport.zoom = 120.0; // the point-contact card's own view
        let sc_off = pass(&mut gui);
        gui.strapwork_bands = true;
        let sc_on = pass(&mut gui);
        let sc_plan = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("the shesh-band on-state cache carries the plan")
            .as_ref()
            .expect("the bands path renders the band card");
        assert_eq!(
            sc_plan.bands,
            Some(tess_core::strapwork::BandsMode::Flat),
            "the point-contact card's edge graph has no woven crossings: flat bands"
        );
        assert!(
            sc_plan.break_quads.is_empty() && sc_plan.break_patch.is_empty(),
            "zero woven crossings — no breaks"
        );
        assert_eq!(
            sc_plan.bands_flush, 2,
            "canonical per-cell census: 2 flush joins (round-7 torus census)"
        );
        assert_eq!(
            sc_plan.bands_caps, 0,
            "no open stub end survives to cap"
        );
        let (sc_bands, sc_sides, sc_quads, sc_patches, sc_over, sc_trims) = drawable(sc_plan);
        assert!(sc_bands > 0, "the shesh-band view must place bands");
        assert_eq!(
            sc_on.len(),
            sc_off.len() + sc_bands + sc_sides + sc_quads + sc_patches + sc_over
                + sc_trims + 1,
            "flat bands + the honest annotation, purely appended"
        );
        assert_eq!(
            &sc_on[..sc_off.len()],
            &sc_off[..],
            "the base canvas is untouched on the flat path"
        );
        let sc_note = text_of(sc_on.last().unwrap())
            .expect("the last appended shape is the verdict annotation");
        assert_eq!(
            sc_note,
            "edge bands (base polygon edges) — flat (no woven crossings), 1 strands · 0 woven crossings · 2 flush joins · 0 caps",
            "the annotation is the canonical per-cell census (round-7 torus \
             census; region-invariant): {sc_note:?}"
        );

        // Non-islamic card: the scope refusal is named, and nothing is
        // painted (no silent fallback).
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

        // Built-in strapwork card (user ruling 2026-12-17): girih-star-
        // cross draws its own interlace as emitted ink tiles — the caps
        // law withholds the toggle (pinned in the visibility-matrix test),
        // and the two defense layers fire: (1) the stale-toggle reset
        // clears a bands toggle carried over from the previous card on the
        // selection change — the canvas renders the base tiling, zero band
        // shapes; (2) a DIRECT-state bands toggle (set without a selection
        // change, the lingering-state corner) is refused by the plan guard
        // — the named refusal text, zero band shapes.
        gui.app.select_id("girih-star-cross");
        gui.app.reset_view();
        // (the toggle carries over from the square section above, still on)
        let builtin_reset = pass(&mut gui);
        assert!(
            !gui.strapwork_bands,
            "the stale-toggle reset clears the bands toggle on the built-in card"
        );
        gui.strapwork_bands = true;
        let builtin_on = pass(&mut gui);
        assert_eq!(
            builtin_on.len(),
            builtin_reset.len() + 1,
            "the direct-state refusal adds exactly one text shape"
        );
        assert_eq!(
            &builtin_on[..builtin_reset.len()],
            &builtin_reset[..],
            "the base canvas is untouched on the built-in refusal path"
        );
        let err = text_of(builtin_on.last().unwrap()).expect("the appended shape is the refusal text");
        assert!(
            err.contains("built-in strapwork"),
            "the refusal names the ruling: {err:?}"
        );
    }

    /// The color-selector bugfix pin on the canvas twin: under
    /// `gray`/`pattern-gray` the strap tones obey the mode selector —
    /// every mesh vertex the bands arm appends carries a neutral luma
    /// gray (the classic arms' grays: ochre → 145, lapis → 77, bone →
    /// 214) or the paper tone the break quads cut to; no hue survives
    /// the selector. The off/on diff isolates the bands layers (the
    /// pure-append law of the shape-list test above), and the expected
    /// tones are derived through the SAME shared law the canvas
    /// consumes (`svg::gray_tone`), so the pin covers the law and its
    /// wiring together.
    #[test]
    fn canvas_strapwork_bands_gray_modes_obey_the_color_selector() {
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
        gui.app.select_id("zellij-vcvc-filler-patch");
        gui.app.reset_view(); // islamic cards carry no center override → origin
        gui.app.set_param_value(
            tess_core::params::ParamId::new("scale"),
            tess_core::params::ParamValue::Float(1.0),
        );
        gui.app.viewport.zoom = 30.0;

        // The expected neutral luma grays of the classic arms' named
        // tones (ochre → 145, lapis → 77, bone → 214).
        let gray_of = |c: u32| {
            let (r, g, b) = tess_core::svg::gray_tone(super::paint::rgb(c));
            egui::Color32::from_rgb(r, g, b)
        };
        let gray_ochre = gray_of(tess_core::svg::DECOR_BAND);
        let gray_lapis = gray_of(tess_core::svg::DECOR_FACE_A);
        let gray_bone = gray_of(tess_core::svg::DECOR_FACE_B);
        let (ppr, ppg, ppb) = super::paint::rgb(super::paint::BACKGROUND);
        let paper = egui::Color32::from_rgb(ppr, ppg, ppb);

        for mode in [
            tess_core::view::ColorMode::Gray,
            tess_core::view::ColorMode::PatternGray,
        ] {
            gui.app.color_mode = mode;
            gui.strapwork_bands = false;
            let off = pass(&mut gui);
            gui.strapwork_bands = true;
            let on = pass(&mut gui);
            assert!(
                on.len() > off.len(),
                "{mode:?}: the bands arm appends shapes"
            );
            let mut n_mesh = 0usize;
            for s in &on[off.len()..] {
                match s {
                    egui::Shape::Mesh(mesh) => {
                        for v in &mesh.vertices {
                            assert!(
                                v.color == gray_ochre
                                    || v.color == gray_lapis
                                    || v.color == gray_bone
                                    || v.color == paper,
                                "{mode:?}: bands vertex carries a non-gray tone {:?}",
                                v.color
                            );
                        }
                        n_mesh += 1;
                    }
                    _ => {}
                }
            }
            assert!(n_mesh > 0, "{mode:?}: the bands arm paints meshes");
        }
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
        // Walk → the next AH entry (exp-ah-col-20-80): since the
        // 2026-12-15 wave-2 consolidation this entry rides the
        // parametric carrier with --param theta_k_a/b overrides, but
        // params live in the app's parameter state, NOT the canvas
        // toggles — the penrose-derived state (motif, vertex-orbits,
        // wall-map angle) drops back to the base tiling only.
        pane_out(&mut gui, &ectx, screen, vec![key_ev(egui::Key::ArrowRight, egui::Modifiers::NONE)]);
        assert_eq!(gui.exp_render, Some(id_pos("exp-ah-col-20-80")));
        assert!(
            gui.motif.is_none(),
            "the entry drops the motif arm's state"
        );
        assert!(!gui.vertex_orbits, "the entry drops vertex-orbits");
        assert_eq!(gui.strapwork, None, "the entry drops the wall-map angle");
        assert_eq!(gui.strapwork_delta_deg, STRAPWORK_BANDS_GUI_DELTA_DEG);
        assert_eq!(gui.strapwork_palette, tess_core::svg::Palette::Classic);
        assert!(!gui.highlight_reflected && !gui.large_tile_outline);
        assert!(!gui.medallion_weave && gui.interstitial_weave.is_none());
        assert!(gui.decoration.is_none() && !gui.construction_lines);
        assert!(!gui.tile_marks && !gui.prototile_insets && !gui.strapwork_bands);
        // Walk the rest of the roster (seventeen more
        // steps, through to the LAST entry,
        // exp-zellij-star8-saft-patch): the
        // canvas stays on the base tiling the whole way — no entry
        // re-applies a derived canvas state (the three wave-2
        // redirected entries carry --param overrides only, which live
        // in the app's parameter state, never the canvas toggles).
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
        // The weave set at δ=75: the angle is RECORDED as the pane-carried
        // wall-map angle record (bands v5: the bands twin no longer
        // consumes δ — the field stays as the record), but bands stays
        // off — the set's render is a weave export, and the canvas must
        // not misrepresent it.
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

    /// The bands twin's palette parameterization and δ-INDEPENDENCE
    /// (bands v5): the pane-carried angle no longer reaches the bands
    /// plan — δ still enters the RenderKey (a δ change re-keys the cache,
    /// one regeneration) but the plan is IDENTICAL (the edge bands ride
    /// the base polygon edges, not a δ wall map). The palette re-roles the
    /// BAND colours at paint time (no re-plan — same cached DecorationPlan,
    /// swapped vertex colours under the `band_paint_rgb` strand-class
    /// law: class 0 ↔ class 1 arms exchange, higher classes stay bone,
    /// the arm total is conserved — vertices move, none are invented).
    #[test]
    fn bands_twin_is_delta_free_and_repaints_at_pane_palette() {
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
        let (lr, lg, lb) = super::paint::rgb(tess_core::svg::DECOR_FACE_A);
        let (or_, og, ob) = super::paint::rgb(tess_core::svg::DECOR_BAND);
        let lapis = egui::Color32::from_rgb(lr, lg, lb);
        let ochre = egui::Color32::from_rgb(or_, og, ob);

        // The zellige VCVC filler patch in the tight window: the bands
        // path PLANS it (never refuses — the regime is interlace vs flat,
        // derived from the gates on the EDGE graph, not a δ wall map).
        // (The former carrier here was girih-star-cross — a built-in
        // strapwork card since the 2026-12-17 ruling.)
        let mut gui = super::GuiApp::new();
        gui.app.select_id("zellij-vcvc-filler-patch");
        gui.app.reset_view();
        gui.app.set_param_value(
            tess_core::params::ParamId::new("scale"),
            tess_core::params::ParamValue::Float(2.0),
        );
        gui.app.viewport.zoom = 120.0;
        let off = pass(&mut gui);
        let misses_off = gui.render_cache_misses;

        // Bands on: the appended tail is the BANDS layer (pure-append law,
        // proven by the shape-list test).
        gui.strapwork_bands = true;
        let on60 = pass(&mut gui);
        assert_eq!(gui.render_cache_misses, misses_off + 1, "the toggle plans");
        let plan_60 = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("the bands path plans the edge graph")
            .as_ref()
            .expect("plan ok")
            .clone();
        // The plan carries a verdict and its classes are painted through
        // the law; the class census itself is plan-derived (the edge map's
        // strand systems — crossing components — rank the classes).
        assert!(
            plan_60.bands.is_some(),
            "the edge plan carries a bands verdict"
        );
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
        let (br, bg, bb) = super::paint::rgb(tess_core::svg::DECOR_FACE_B);
        let bone = egui::Color32::from_rgb(br, bg, bb);
        let n_ochre_classic = count_color(&on60, ochre);
        let n_lapis_classic = count_color(&on60, lapis);
        let n_bone_classic = count_color(&on60, bone);
        assert!(
            n_ochre_classic > 0,
            "classic: the class-0 arm always paints the ochre strap"
        );

        // Palette-only change (the pane-open state for --palette
        // invert): paint-time role swap at the SAME cached plan — no
        // re-plan. The law exchanges the class-0 ↔ class-1 arms (bone
        // stays bone): the arm total is conserved — vertices MOVE from
        // ochre to lapis (class 0) and lapis to ochre (class 1), the
        // count never changes.
        gui.strapwork_palette = tess_core::svg::Palette::Invert;
        let painted = pass(&mut gui);
        assert_eq!(
            gui.render_cache_misses,
            misses_off + 1,
            "palette is a paint-time role swap: the cache holds"
        );
        let n_lapis_invert = count_color(&painted, lapis);
        let n_ochre_invert = count_color(&painted, ochre);
        let n_bone_invert = count_color(&painted, bone);
        assert_eq!(
            n_ochre_invert + n_lapis_invert,
            n_ochre_classic + n_lapis_classic,
            "invert: the arm total is conserved — the swap moves vertices, never invents them"
        );
        assert!(
            n_lapis_invert > n_lapis_classic,
            "invert: the class-0 arm (ochre, non-empty) re-roles to lapis"
        );
        assert_eq!(n_bone_invert, n_bone_classic, "invert: bone is fixed");

        // δ = 75 (the pane-open state for a --strapwork 75 entry): the
        // key changes → exactly one regeneration — but the PLAN IS THE
        // SAME (the v4 ruling: the bands ride the base polygon edges; δ
        // drives only the wall-map arms, never the bands plan).
        gui.strapwork_palette = tess_core::svg::Palette::Classic;
        gui.strapwork_delta_deg = 75.0;
        let on75 = pass(&mut gui);
        assert_eq!(
            gui.render_cache_misses,
            misses_off + 2,
            "δ enters the RenderKey: one regeneration (harmless, order-stable)"
        );
        let plan_75 = gui
            .render_cache
            .as_ref()
            .unwrap()
            .strapwork
            .as_ref()
            .expect("the bands path plans 75 too (it never refuses a map)")
            .as_ref()
            .expect("plan ok")
            .clone();
        assert_eq!(
            plan_60, plan_75,
            "the bands plan is δ-FREE: 60° and 75° plan the identical edge map"
        );
        assert_eq!(
            on75, on60,
            "the repaint is identical too (classic palette restored, same geometry)"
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
        let params = gui.app.params().clone();
        gui.render_cache =
            Some(super::RenderCache {
                key: key.clone(),
                result,
                params,
                tile_tris: Vec::new(),
                strapwork: None,
                caps: super::ToggleCaps::default(),
                exp: None,
            });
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
    /// Render drop-down through the shared `mode_selector_row`
    /// (whose render-style variant, without `include_default`, pins eleven).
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

    /// The first painted text format whose galley text is exactly `want`
    /// (font size and resolved color — strong text carries
    /// `visuals.strong_text_color()`, plain text the placeholder that
    /// resolves to the normal text color). Walks shapes like
    /// [`painted_text`].
    fn galley_format(out: &egui::FullOutput, want: &str) -> Option<egui::TextFormat> {
        fn walk(shape: &egui::Shape, want: &str) -> Option<egui::TextFormat> {
            match shape {
                egui::Shape::Text(ts) if ts.galley.text() == want => ts
                    .galley
                    .job
                    .sections
                    .first()
                    .map(|s| s.format.clone()),
                egui::Shape::Vec(inner) => inner.iter().find_map(|s| walk(s, want)),
                _ => None,
            }
        }
        out.shapes.iter().find_map(|cs| walk(&cs.shape, want))
    }

    #[test]
    fn detail_view_paints_part1_and_part2_for_known_card() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("square");
        let ectx = egui::Context::default();
        let out = detail_view_pass(&mut gui, &ectx, screen, None);
        let text = painted_text(&out.shapes).join("\n");
        assert!(
            text.contains("prototiles:\nnot declared"),
            "square missing prototiles label/value lines: {text:?}"
        );
        assert!(
            text.contains("tile set:\nnot declared"),
            "square missing tile-set label/value lines: {text:?}"
        );
        assert!(
            text.contains("vertex config:\n4⁴"),
            "square missing vertex config label/value lines: {text:?}"
        );
        assert!(
            text.contains("doc:\ndocs/tilings/square.md"),
            "doc label/value missing: {text:?}"
        );
        assert!(
            text.contains("wallpaper group:\np4m") && text.contains("lattice:\nsquare"),
            "square missing symmetry readout label/value lines: {text:?}"
        );
        assert!(
            text.contains("parameters:\n2 declared"),
            "square missing parameter-count label/value lines: {text:?}"
        );
        // 2026-12-26 readability ruling: headers bold + slightly larger,
        // subtitle labels bold, and a label/value pair shares one line
        // when the pair fits (square's `wallpaper group: p4m`).
        let header = galley_format(&out, "Set Details").expect("Set Details format");
        let strong = header.color;
        assert!(header.font_id.size > 14.0, "Set Details header larger than body: {:?}", header.font_id);
        assert_eq!(header.font_id.size, 16.0, "section header size");
        for subtitle in [
            "wallpaper group:",
            "lattice:",
            "prototiles:",
            "tile set:",
            "vertex config:",
            "doc:",
            "parameters:",
        ] {
            let fmt = galley_format(&out, subtitle)
                .unwrap_or_else(|| panic!("missing subtitle format {subtitle:?}"));
            assert_eq!(fmt.color, strong, "subtitle {subtitle:?} must be bold (strong color)");
            assert!(fmt.font_id.size < header.font_id.size, "subtitle {subtitle:?} stays body-size");
        }
        let value = galley_format(&out, "p4m").expect("p4m value format");
        assert_ne!(value.color, strong, "detail value must stay normal (not bold)");
        let label_rect = galley_rect(&out, "wallpaper group:").expect("wallpaper group label rect");
        let value_rect = galley_rect(&out, "p4m").expect("p4m value rect");
        assert!(
            value_rect.min.y <= label_rect.max.y && label_rect.min.y <= value_rect.max.y,
            "wallpaper group: p4m must share one line when space allows: {label_rect:?} {value_rect:?}"
        );
        assert!(
            value_rect.min.x >= label_rect.max.x - 0.5,
            "inline value sits to the right of its label: {label_rect:?} {value_rect:?}"
        );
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
        assert!(
            text.contains("prototiles:\n3"),
            "girih-decagon-patch missing prototiles label/value: {text:?}"
        );
        assert!(
            text.contains("tile set:\ngirih decagon + bow-tie closed-cluster infill"),
            "girih-decagon-patch missing tile-set label/value: {text:?}"
        );
        assert!(
            text.contains("source:\nLu & Steinhardt (2007)"),
            "source/year label/value lines wrong: {text:?}"
        );
        assert!(
            text.contains("doc:\ndocs/tilings/girih-decagon-patch.md"),
            "doc path label/value missing: {text:?}"
        );
        assert!(
            text.contains("islamic family:\n§2 — Girih tiles · docs/families/islamic.md"),
            "F3 section label/value lines missing: {text:?}"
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
            text.contains("parameters:\n3 declared"),
            "glb-binary-n7 (3 params) missing the PART 3 label/value lines: {text:?}"
        );
        assert!(
            !text.contains("edit in the left margin"),
            "PART 3 no longer references the editors inline: {text:?}"
        );
        assert!(
            !text.contains("substitution depth"),
            "the depth stepper moved to the left control margin: {text:?}"
        );
    }

    /// One headless egui pass of the left control margin's production
    /// content (`draw_render_controls`: parameters + depth stepper,
    /// display toggles, color-mode drop-down, view center), optionally
    /// injecting a primary-button click (hovered first).
    fn controls_pass(
        gui: &mut super::GuiApp,
        ectx: &egui::Context,
        screen: egui::Rect,
        click_at: Option<egui::Pos2>,
    ) -> egui::FullOutput {
        let events = click_at.map(click_at_events).unwrap_or_default();
        let input = egui::RawInput {
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        ectx.run(input, |ectx| {
            egui::CentralPanel::default().show(ectx, |ui| gui.draw_render_controls(ui));
        })
    }

    fn controls_text(gui: &mut super::GuiApp, screen: egui::Rect) -> String {
        let ectx = egui::Context::default();
        let out = controls_pass(gui, &ectx, screen, None);
        painted_text(&out.shapes).join("\n")
    }

    #[test]
    fn left_controls_depth_stepper_click_advances_param_via_shared_funnel() {
        use tess_tilings::families::quasiperiodic::glb_binary_n7::DEPTH_ID;
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("glb-binary-n7");
        let ectx = egui::Context::default();
        // Pass 1: paint and locate the "+" button galley.
        let out = controls_pass(&mut gui, &ectx, screen, None);
        assert_eq!(
            gui.app.param_value(DEPTH_ID).and_then(|v| v.as_i64()),
            Some(0),
            "glb-binary-n7 depth default must be 0"
        );
        let plus = galley_rect(&out, "+").expect("+ button galley painted");
        // Pass 2: a real headless click on "+".
        controls_pass(&mut gui, &ectx, screen, Some(plus.center()));
        assert_eq!(
            gui.app.param_value(DEPTH_ID).and_then(|v| v.as_i64()),
            Some(1),
            "+ click must advance the depth by one (shared step_by + set_param_value funnel)"
        );
    }

    #[test]
    fn left_controls_depth_stepper_present_for_golden_bee() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("golden-bee");
        let controls = controls_text(&mut gui, screen);
        assert!(
            controls.contains("substitution depth"),
            "golden-bee missing depth stepper in left controls: {controls:?}"
        );
        let detail = detail_view_text(&mut gui, screen);
        assert!(
            detail.contains("parameters:\n3 declared"),
            "golden-bee missing PART 3 label/value lines: {detail:?}"
        );
    }

    #[test]
    fn detail_view_f3_block_shows_contact_angle_for_pic_4_8_8() {
        let screen = detail_screen();
        let mut gui = fresh_gui();
        gui.select_card("pic-4-8-8");
        let text = detail_view_text(&mut gui, screen);
        assert!(
            text.contains("θK/δ:\nθK 45°"),
            "pic-4-8-8 missing contact-angle label/value lines: {text:?}"
        );
        assert!(
            text.contains("islamic family:\n§3 — Hankin constructions"),
            "pic-4-8-8 missing section label/value lines: {text:?}"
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
            text.contains("islamic family:\n§1 — Classic compositions"),
            "hexagram missing section label/value lines: {text:?}"
        );
        assert!(text.contains("docs/families/islamic.md"), "family doc cross-link missing: {text:?}");
        assert!(!text.contains("θK/δ:"), "hexagram declares no contact angle; got a placeholder: {text:?}");
    }

    #[test]
    fn islamic_section_keys_partition_the_registry() {
        // The tess-core derivation must partition the live islamic-family
        // cards exactly — the full 69-card family across the five
        // sections (classic 11 / girih 9 / hankin 40 / najm 5 / andritz
        // 4), and the 55 primary-Islamic cards on the Islamic tab across
        // the four on-tab sections (classic 6 / girih 6 / hankin 38 /
        // najm 5). Live-registry counterpart of the tess-core fixture
        // tests; the label the F3 block prints can never drift from the
        // section the browse grid sorts under. The 2026-12-15 wave-2
        // consolidation removed 13 θ-field cards (all §3 Hankin) into
        // eight parametric carriers + two conversions.
        let app = tess_core::App::new(shared_registry().clone(), 60.0);
        let ids: Vec<&'static str> = app.registry().iter().map(|t| t.id()).collect();
        let islamic: Vec<&'static str> = ids
            .iter()
            .copied()
            .filter(|id| tess_tilings::islamic_scope(id))
            .collect();
        assert_eq!(islamic.len(), 85, "expected 85 islamic-family tilings");

        // Full-family partition over the live browse model: every
        // Islamic-family card, wherever its primary tab is (the 30
        // off-tab members sit under Quasiperiodic / Nonperiodic /
        // Experimental — the two spaced cards ah-oct-sp-* are
        // Experimental-primary since the CARD-11 landing, the
        // trihexagonal rosette since its landing, and the sixteen M436
        // gap-grid cards, pending user evaluation).
        let tabs = shared_tabs();
        let islamic_cards: Vec<&tess_core::CardMeta> = tabs
            .iter()
            .flat_map(|t| t.cards.iter())
            .filter(|c| c.class.in_family(tess_core::classify::FAMILY_ISLAMIC))
            .collect();
        assert_eq!(islamic_cards.len(), 85, "the browse model carries all 85 islamic cards");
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
        assert_eq!(counts.get("§1 — Classic compositions"), Some(&11), "§1 must hold 11 ids");
        assert_eq!(counts.get("§2 — Girih tiles"), Some(&9), "§2 must hold 9 ids");
        assert_eq!(counts.get("§3 — Hankin constructions"), Some(&56), "§3 must hold 56 ids");
        assert_eq!(counts.get("§4 — Najm templates"), Some(&5), "§4 must hold 5 ids");
        assert_eq!(counts.get("Andritz σ-frame walks"), Some(&4), "Andritz must hold 4 ids");
        assert_eq!(counts.values().sum::<usize>(), 85, "full family partitions to 85");

        // On-tab partition over the Islamic tab alone: the 30 off-tab
        // family members (incl. rosette-transform-penrose, the two
        // spaced cards ah-oct-sp-*, primary Experimental since the M254
        // re-home / CARD-11 landing, the trihexagonal rosette, the
        // sixteen M436 gap-grid cards, and the three finite patches —
        // this zellij patch, the VCVC filler patch and the
        // girih-isfahan-portal — primary Nonperiodic) drop out, and the
        // Andritz section has no on-tab member.
        let isl = tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Islamic)
            .expect("Islamic tab exists");
        assert_eq!(isl.cards.len(), 55, "the Islamic tab holds the 55 primary-Islamic cards");
        let mut on_counts: std::collections::BTreeMap<&'static str, usize> = std::collections::BTreeMap::new();
        for c in &isl.cards {
            *on_counts.entry(tess_core::section_key(tess_core::TilingCategory::Islamic, c)).or_insert(0) += 1;
        }
        assert_eq!(on_counts.get("§1 — Classic compositions"), Some(&6), "on-tab §1");
        assert_eq!(on_counts.get("§2 — Girih tiles"), Some(&6), "on-tab §2");
        assert_eq!(on_counts.get("§3 — Hankin constructions"), Some(&38), "on-tab §3");
        assert_eq!(on_counts.get("§4 — Najm templates"), Some(&5), "on-tab §4");
        assert_eq!(on_counts.len(), 4, "on-tab has exactly four sections (Andritz is off-tab only)");
        assert_eq!(on_counts.values().sum::<usize>(), 55, "on-tab partitions to 55");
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
            detail.contains("source:\nLu & Steinhardt (2007)"),
            "detail view must still paint the source label/value lines: {detail:?}"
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
        assert!(gui.left_pane_open, "opening re-expands the left pane, like a click");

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
        // (M220: only App::new and Reset All re-seed; select_id never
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
        click_at_events(pos)
    }

    fn click_at_events(pos: egui::Pos2) -> Vec<egui::Event> {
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


    // -----------------------------------------------------------------
    // Render-pane overlay visibility, stale-toggle reset, left-margin
    // placement (2026-12-25 Render reorg: controls and the bottom-anchored
    // Set Details section moved to the left margin, single-row navigation
    // top strip, no bottom strip), and the compound Hankin θ sliders
    // (2026-12-12 render-pane fix). All
    // headless and programmatic: the emitted widget rects and the
    // `param_widgets` diagnostics are the evidence, never a visual
    // screenshot.
    // -----------------------------------------------------------------

    /// The overlay labels emitted by the left control margin, in
    /// declaration order — after TWO passes: pass 1 regenerates the
    /// canvas (caps land on the cache), pass 2 reads them into the
    /// margin (`current_caps` withholds the stale-cache frame).
    fn emitted_toggles(gui: &mut super::GuiApp, screen: egui::Rect) -> Vec<String> {
        pane_out(gui, &egui::Context::default(), screen, Vec::new());
        pane_out(gui, &egui::Context::default(), screen, Vec::new());
        gui.toggle_rects.iter().map(|(label, _)| label.clone()).collect()
    }

    /// Visibility matrix: each toggle is emitted only when its honest
    /// capability is true for the selection — square hides all five,
    /// hat shows reflected + outline, an IH card shows marks, a reptile
    /// shows insets, an islamic card shows bands. The cached
    /// [`super::ToggleCaps`] booleans are asserted beside the emitted
    /// rects (the capability record and the UI agree).
    #[test]
    fn render_toggles_visibility_matrix_is_capability_honest() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        let labels_sorted = |labels: Vec<String>| {
            let mut v = labels;
            v.sort();
            v
        };
        let want = |labels: &[&str]| {
            let mut v: Vec<String> = labels.iter().map(|s| s.to_string()).collect();
            v.sort();
            v
        };

        // Periodic square: all five inert — no toggles in the left margin, no checkbox.
        gui.select_card("square");
        let got = emitted_toggles(&mut gui, screen);
        assert!(got.is_empty(), "square must hide every overlay toggle: {got:?}");
        let caps = gui.current_caps().expect("square caps cached after two passes");
        assert!(
            !caps.any(),
            "square has no overlay capability: {caps:?}"
        );
        assert!(
            !caps.strapwork_bands
                && !caps.large_tile_outline
                && !caps.highlight_reflected
                && !caps.tile_marks
                && !caps.prototile_insets,
            "square capability matrix must be all-false: {caps:?}"
        );

        // Hat: reflected highlight + large-tile outline only.
        gui.select_card("hat");
        let got = emitted_toggles(&mut gui, screen);
        assert_eq!(
            labels_sorted(got),
            want(&["highlight reflected", "large-tile outline"]),
            "hat shows exactly the reflected/outline pair"
        );
        let caps = gui.current_caps().unwrap();
        assert!(
            caps.highlight_reflected && caps.large_tile_outline,
            "hat emits reflected copies and outlined tiles"
        );
        assert!(
            !caps.strapwork_bands && !caps.tile_marks && !caps.prototile_insets,
            "hat has no bands/marks/insets: {caps:?}"
        );

        // Isohedral card: tile marks only.
        gui.select_card("ih1-p1-hexagon");
        assert_eq!(
            labels_sorted(emitted_toggles(&mut gui, screen)),
            want(&["tile marks"]),
            "an IH card shows only tile marks"
        );
        let caps = gui.current_caps().unwrap();
        assert!(caps.tile_marks && !caps.prototile_insets && !caps.strapwork_bands);
        assert!(!caps.large_tile_outline && !caps.highlight_reflected);

        // Reptile dissection: prototile insets only.
        gui.select_card("chair");
        assert_eq!(
            labels_sorted(emitted_toggles(&mut gui, screen)),
            want(&["prototile insets"]),
            "a reptile dissection card shows only prototile insets"
        );
        let caps = gui.current_caps().unwrap();
        assert!(caps.prototile_insets && !caps.tile_marks && !caps.strapwork_bands);

        // Islamic card: strapwork bands only (hexagram is ever-clean, so
        // the toggle paints instead of refusing; the built-in strapwork
        // cards are refused below — user ruling 2026-12-17).
        gui.select_card("hexagram");
        assert_eq!(
            labels_sorted(emitted_toggles(&mut gui, screen)),
            want(&["strapwork bands"]),
            "an islamic card shows only strapwork bands"
        );
        let caps = gui.current_caps().unwrap();
        assert!(
            caps.strapwork_bands
                && !caps.large_tile_outline
                && !caps.highlight_reflected
                && !caps.tile_marks
                && !caps.prototile_insets,
            "hexagram capability matrix: {caps:?}"
        );

        // Built-in strapwork card (user ruling 2026-12-17): girih-star-
        // cross draws its own interlace as emitted ink tiles — the caps
        // law withholds the bands toggle entirely (the card has no other
        // overlay capability, so no toggle is emitted at all).
        gui.select_card("girih-star-cross");
        let got = emitted_toggles(&mut gui, screen);
        assert!(got.is_empty(), "a built-in strapwork card hides every overlay toggle: {got:?}");
        let caps = gui.current_caps().expect("star-cross caps cached after two passes");
        assert!(
            !caps.strapwork_bands,
            "the built-in card's caps law never offers the bands toggle: {caps:?}"
        );
    }

    /// Stale-toggle reset: the reflected/outline flags set on the hat are
    /// cleared when the selection moves to the square — the regeneration
    /// detects the new result's capabilities and resets the stale fields,
    /// so no hidden state survives into a card that cannot honor it (and
    /// the left-margin toggles disappear with it).
    #[test]
    fn switching_from_hat_to_square_resets_stale_overlay_toggles() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("hat");
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        assert!(gui.current_caps().unwrap().highlight_reflected);
        assert!(gui.current_caps().unwrap().large_tile_outline);

        // The user turns both overlays on (paint-time toggles: no key
        // change, so the hat cache stays valid).
        gui.highlight_reflected = true;
        gui.large_tile_outline = true;

        // Selection change WITHOUT the pane-exit clear (`select_card`
        // would drop the flags for its own reasons): the regeneration's
        // capability detection is what must reset them.
        gui.select_id_synced("square");
        assert_eq!(gui.mode, super::GuiMode::Render);
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        assert!(
            !gui.highlight_reflected,
            "square cannot honor reflected flags: the stale toggle resets"
        );
        assert!(
            !gui.large_tile_outline,
            "square cannot honor large-tile outlines: the stale toggle resets"
        );
        let caps = gui.current_caps().expect("square caps cached after regeneration");
        assert!(!caps.any(), "square capability matrix is all-false: {caps:?}");

        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        assert!(
            gui.toggle_rects.is_empty(),
            "no overlay checkbox is emitted on the square: {:?}",
            gui.toggle_rects
        );
    }

    /// Flicker pin (async render): a parameter-only edit re-keys the canvas,
    /// but the toggle row is gated by card identity (`current_caps`), so the
    /// edit frame must still emit the card's toggles — the old contract
    /// withheld them for exactly the frames where params differed from the
    /// cached result, making the checkboxes blink during a slider drag
    /// (user bug report 2026-12-28).
    #[test]
    fn param_change_keeps_toggle_row_visible_on_the_edit_frame() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("ih1-p1-hexagon");
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        assert!(
            gui.toggle_rects.iter().any(|(l, _)| l == "tile marks"),
            "IH card emits its tile-marks toggle once cached: {:?}",
            gui.toggle_rects
        );
        let id = tess_core::params::ParamId::new("ih1-p1");
        let cur = gui
            .app
            .param_value(id)
            .and_then(|v| v.as_f64())
            .expect("ih1-p1 has a live default");
        gui.app
            .set_param_value(id, tess_core::params::ParamValue::Float(cur + 0.02));
        // One pass: draw_render lays out the left margin BEFORE draw_canvas
        // regenerates — this is the frame that used to lose the row.
        pane_out(&mut gui, &egui::Context::default(), screen, Vec::new());
        assert!(
            gui.toggle_rects.iter().any(|(l, _)| l == "tile marks"),
            "param edit frame must keep the toggle row (no flicker): {:?}",
            gui.toggle_rects
        );
    }

    /// Async render worker smoke test (the production path): with a
    /// worker started, the first canvas pass submits the job and leaves
    /// the cache empty (no synchronous generation), and the landed result
    /// installs the cache through `poll_async_work` with the exact key.
    #[test]
    fn async_render_worker_installs_result_off_the_ui_thread() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("square");
        gui.start_render_worker(&ctx);
        pane_out(&mut gui, &ctx, screen, Vec::new());
        assert!(
            gui.render_cache.is_none(),
            "async miss must not generate synchronously"
        );
        assert_eq!(gui.render_cache_misses, 0);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while gui.render_cache.is_none() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
            gui.poll_async_work(&ctx);
        }
        let cache = gui.render_cache.as_ref().expect("worker result installed");
        assert_eq!(cache.key.id, "square");
        assert_eq!(cache.key.params, gui.params_fingerprint());
        assert_eq!(
            format!("{:?}", cache.params),
            format!("{:?}", gui.app.params()),
            "the cache carries the exact parameter set it was generated with"
        );
        assert_eq!(cache.tile_tris.len(), cache.result.tiles.len());
        assert!(cache.tile_tris.iter().all(|t| t.is_empty() || t.len() >= 1));
        assert_eq!(gui.render_cache_misses, 1, "one installed regeneration");
        assert!(gui.render_requested.is_none(), "landed job clears the request");
    }

    /// Layout reorg pins: the top margin is ONE navigation row ordered
    /// `← back`, prev/next, zoom `−`/label/`+`, `Left Pane` toggle,
    /// centered bold identifier (no redundant titlebar or `tessellix`
    /// heading and no reset — it moved into the left pane's Reset
    /// section below View); the left pane holds the configurable
    /// controls, Reset, Set Details, and the `About` button at its
    /// bottom; the canvas spans the remaining area to the window edges
    /// (no bottom strip).
    #[test]
    fn render_controls_live_in_left_margin_below_top_navigation() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("hat");
        // One context across both passes: the first measures the
        // bottom-anchored About/details panels, the second paints
        // their full content.
        let ectx = egui::Context::default();
        pane_out(&mut gui, &ectx, screen, Vec::new());
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let bar = gui.render_bar_rect.expect("top navigation strip rect recorded");
        let left = gui.render_left_rect.expect("left control margin rect recorded");
        assert!(
            left.min.y >= bar.max.y - 0.5,
            "left margin ({left:?}) starts below the top strip ({bar:?})"
        );
        assert!(
            left.min.x <= bar.min.x + 0.5,
            "left margin sits at the window's left edge: left={left:?} bar={bar:?}"
        );
        let canvas = gui.canvas_rect.expect("canvas rect recorded");
        assert!(
            left.max.x <= canvas.min.x + 1.0,
            "canvas ({canvas:?}) begins at/right of the left margin ({left:?})"
        );
        assert!(
            canvas.max.y >= screen.max.y - 1.0,
            "no bottom strip remains: canvas reaches the window bottom ({canvas:?})"
        );
        assert!(
            canvas.max.x >= screen.max.x - 1.0,
            "no right gutter: canvas reaches the window's right edge ({canvas:?})"
        );
        let center = gui.center_set_rect.expect("center-set button rect recorded");
        let combo = gui.color_mode_combo_rect.expect("color-mode drop-down rect recorded");
        let reset_rect = galley_rect(&out, "Reset All")
            .expect("Reset All button painted in the left pane");
        for (label, rect) in [
            ("view center set button", center),
            ("color-mode drop-down", combo),
            ("Reset All button", reset_rect),
        ]
        .into_iter()
        .chain(gui.toggle_rects.iter().map(|(l, r)| (l.as_str(), *r)))
        {
            assert!(
                rect.min.x >= left.min.x - 0.5 && rect.max.x <= left.max.x + 0.5,
                "{label} {rect:?} must live inside the left margin {left:?}"
            );
            assert!(
                rect.min.y >= bar.max.y - 0.5,
                "{label} {rect:?} must not sit in the top navigation strip {bar:?}"
            );
        }
        assert_eq!(gui.toggle_rects.len(), 2, "hat emits its two overlays");
        // The two checkboxes stack vertically in the left margin.
        let a = gui.toggle_rects[0].1;
        let b = gui.toggle_rects[1].1;
        assert!(
            a.max.y <= b.min.y + 0.5 || b.max.y <= a.min.y + 0.5,
            "left-margin checkboxes stack one per row: {a:?} {b:?}"
        );

        let text = painted_text(&out.shapes).join("\n");
        let rects = painted_text_rects(&out.shapes);
        let texts = painted_text(&out.shapes);
        // 2026-12-26 readability ruling: all four left-margin section
        // headers paint bold at 16 px (body 14); subtitle labels bold;
        // label/value pairs inline when space allows and wrap below
        // otherwise.
        let strong = galley_format(&out, "Set Details")
            .expect("Set Details header format")
            .color;
        for header in ["Parameters", "Color mode", "View", "Reset", "Set Details"] {
            let fmt = galley_format(&out, header)
                .unwrap_or_else(|| panic!("missing header format {header:?}"));
            assert_eq!(fmt.color, strong, "header {header:?} must be bold (strong color)");
            assert_eq!(fmt.font_id.size, 16.0, "header {header:?} must be 16 px (body 14)");
        }
        for subtitle in ["wallpaper group:", "lattice:", "notes:", "prototiles:", "tile set:", "vertex config:"] {
            let fmt = galley_format(&out, subtitle)
                .unwrap_or_else(|| panic!("missing subtitle format {subtitle:?}"));
            assert_eq!(fmt.color, strong, "subtitle {subtitle:?} must be bold");
            assert!(fmt.font_id.size < 16.0, "subtitle {subtitle:?} stays body-size");
        }
        let p1 = galley_format(&out, "p1").expect("p1 value format");
        assert_ne!(p1.color, strong, "detail value must stay normal (not bold)");
        let group_label = galley_rect(&out, "wallpaper group:").expect("group label rect");
        let group_value = galley_rect(&out, "p1").expect("p1 value rect");
        assert!(
            group_value.min.y <= group_label.max.y && group_label.min.y <= group_value.max.y,
            "wallpaper group: p1 must share one line in the 252 px margin: {group_label:?} {group_value:?}"
        );
        assert!(
            group_value.min.x >= group_label.max.x - 0.5,
            "inline value sits right of its label: {group_label:?} {group_value:?}"
        );
        let notes_label = galley_rect(&out, "notes:").expect("notes label rect");
        let notes_value = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.starts_with("aperiodic;"))
            .map(|(r, _)| *r)
            .expect("notes value rect");
        assert!(
            notes_value.min.y >= notes_label.max.y - 0.5,
            "a value with no room drops below its label: notes {notes_label:?} vs {notes_value:?}"
        );
        // Top row labels: back, prev/next, zoom cluster, Left Pane
        // toggle; About and reset moved out of the top bar into the
        // left pane. Parameters and Color mode stay in the left pane.
        for needle in [
            "← back", "◀", "▶", "−", "100%", "+", "Left Pane ▾",
            "Parameters", "Color mode", "Reset", "Reset All",
        ] {
            assert!(text.contains(needle), "render pass missing {needle:?}: {text:?}");
        }
        assert!(
            !text.contains("tessellix"),
            "redundant tessellix heading still painted: {text:?}"
        );
        assert!(
            !text.contains("params ▾") && !text.contains("params ▴"),
            "the old params toggle must be renamed Left Pane: {text:?}"
        );
        // The old About button left the top bar and now anchors the
        // bottom edge of the left pane.
        let about_rect = galley_rect(&out, "About").expect("About button painted");
        let param_val_rect = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == "2 declared")
            .map(|(r, _)| *r)
            .expect("parameter-count value painted");
        assert!(
            about_rect.min.x >= left.min.x - 0.5 && about_rect.max.x <= left.max.x + 0.5,
            "About must live inside the left pane: {about_rect:?} vs {left:?}"
        );
        assert!(
            about_rect.min.y >= bar.max.y - 0.5 && about_rect.min.y > param_val_rect.max.y,
            "About moves below the top strip and below Set Details: {about_rect:?} {param_val_rect:?}"
        );
        assert!(
            left.max.y - about_rect.max.y < 30.0,
            "About is anchored at the bottom of the left pane: {about_rect:?} vs {left:?}"
        );
        // Top-bar ordering, left to right: back, prev/next, zoom −/%/+,
        // Left Pane toggle, tiling identifier (no reset in the top bar).
        let top_centers: Vec<(&str, f32)> = [
            "← back", "◀", "▶", "−", "100%", "+", "Left Pane ▾",
        ]
        .iter()
        .map(|label| (*label, galley_rect(&out, label).unwrap_or_else(|| panic!("missing top-bar galley {label:?}")).center().x))
        .collect();
        for pair in top_centers.windows(2) {
            assert!(
                pair[0].1 < pair[1].1,
                "top-bar order wrong: {:?} should sit left of {:?}",
                pair[0],
                pair[1]
            );
        }
        // The set identifier paints EXACTLY once (no duplicate titlebar).
        let name = gui.app.tiling().name();
        let n_name = texts.iter().filter(|t| t.as_str() == name).count();
        assert_eq!(n_name, 1, "set identifier painted {n_name} times: {texts:?}");
        let name_rect = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == name)
            .map(|(r, _)| *r)
            .expect("identifier painted");
        assert!(
            name_rect.min.y >= bar.min.y - 0.5 && name_rect.max.y <= bar.max.y + 0.5,
            "identifier sits in the top strip: {name_rect:?} vs {bar:?}"
        );
        assert!(
            (name_rect.center().x - screen.center().x).abs() < 140.0,
            "identifier is centered between the navigation clusters: {:?} vs screen {:?}",
            name_rect.center().x,
            screen.center().x
        );
        let pane_toggle = galley_rect(&out, "Left Pane ▾").expect("Left Pane toggle rect");
        assert!(
            pane_toggle.center().x < name_rect.center().x,
            "tiling identifier sits after the Left Pane toggle: {pane_toggle:?} {name_rect:?}"
        );
        // Reset lives in the left pane below the View section: the
        // reset button is below the View center controls, above Set
        // Details, and clear of the top strip.
        let view_header = galley_rect(&out, "View").expect("View header rect");
        let reset_header = galley_rect(&out, "Reset").expect("Reset header rect");
        assert!(
            reset_header.min.y > view_header.min.y,
            "Reset section sits below View: {reset_header:?} {view_header:?}"
        );
        assert!(
            reset_rect.min.y > center.max.y,
            "reset button sits below the View section: {reset_rect:?} {center:?}"
        );
        assert!(
            reset_rect.min.x >= left.min.x - 0.5 && reset_rect.max.x <= left.max.x + 0.5,
            "reset button lives inside the left pane: {reset_rect:?} {left:?}"
        );
        assert!(
            reset_rect.min.y >= bar.max.y - 0.5,
            "reset button is no longer in the top strip: {reset_rect:?} {bar:?}"
        );

        // Set Details lives in the left margin, anchored at its bottom,
        // with label/value lines separate.
        let heading = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == "Set Details")
            .map(|(r, _)| *r)
            .expect("Set Details heading painted");
        assert!(
            heading.min.x >= left.min.x - 0.5 && heading.max.x <= left.max.x + 0.5,
            "Set Details heading {heading:?} must live inside the left margin {left:?}"
        );
        assert!(
            heading.min.y > center.max.y,
            "Set Details sits below the controls: heading {heading:?}, center {center:?}"
        );
        assert!(
            heading.min.y > reset_rect.max.y,
            "Set Details sits below the Reset section: heading {heading:?}, reset {reset_rect:?}"
        );
        for (needle, label, value) in [
            ("wallpaper group:", "wallpaper group:", "p1"),
            ("prototiles:", "prototiles:", "1"),
            ("vertex config:", "vertex config:", "not declared"),
        ] {
            assert!(
                text.contains(&format!("{label}\n{value}")),
                "missing separate label/value lines {needle:?}: {text:?}"
            );
        }
        let group_rect = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == "wallpaper group:")
            .map(|(r, _)| *r)
            .expect("symmetry label painted");
        assert!(
            group_rect.min.x >= left.min.x - 0.5 && group_rect.max.x <= left.max.x + 0.5,
            "symmetry readout must live inside the left margin: {group_rect:?}"
        );
        // Set Details sits above the bottom-anchored About button.
        assert!(
            param_val_rect.max.y < about_rect.min.y,
            "Set Details sits above the bottom-anchored About button: {param_val_rect:?} {about_rect:?}"
        );
    }

    /// The top-bar `Left Pane` toggle shows/hides the WHOLE left pane
    /// (controls, Set Details, About); when hidden the canvas expands to
    /// fill the window below the top strip, and the toggle remains in the
    /// top bar to bring it back.
    #[test]
    fn left_pane_toggle_hides_and_shows_the_left_sidebar() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("square");
        let ectx = egui::Context::default();
        // Two warm passes: the first measures the nested bottom panels,
        // the second paints their full content.
        let _ = pane_out(&mut gui, &ectx, screen, Vec::new());
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let text = painted_text(&out.shapes).join("\n");
        assert!(gui.left_pane_open, "left pane starts open on Render entry");
        for needle in [
            "Set Details", "wallpaper group:", "Parameters", "Color mode",
            "View", "About",
        ] {
            assert!(text.contains(needle), "open left pane missing {needle:?}: {text:?}");
        }
        let open_canvas = gui.canvas_rect.expect("open canvas rect");
        assert!(
            open_canvas.min.x >= super::GuiApp::RENDER_LEFT_PANEL_W - 1.0,
            "open left pane pushes the canvas right: {open_canvas:?}"
        );
        let toggle = galley_rect(&out, "Left Pane ▾").expect("top-bar Left Pane toggle painted");
        let _ = pane_out(&mut gui, &ectx, screen, click_at(toggle.center()));
        assert!(!gui.left_pane_open, "Left Pane click hides the pane");
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let text = painted_text(&out.shapes).join("\n");
        for needle in [
            "Set Details", "wallpaper group:", "Parameters", "Color mode",
            "View", "About", "Left Pane ▾",
        ] {
            assert!(!text.contains(needle), "hidden left pane still painted {needle:?}: {text:?}");
        }
        assert!(gui.render_left_rect.is_none(), "hidden pane records no left rect");
        let hidden_canvas = gui.canvas_rect.expect("hidden-pane canvas rect");
        assert!(
            hidden_canvas.min.x <= 0.5,
            "hidden pane lets the canvas reach the window's left edge: {hidden_canvas:?}"
        );
        assert!(
            hidden_canvas.max.x >= screen.max.x - 1.0 && hidden_canvas.max.y >= screen.max.y - 1.0,
            "hidden pane canvas fills to the window edges: {hidden_canvas:?}"
        );
        assert!(
            hidden_canvas.width() > open_canvas.width() + 200.0,
            "hidden pane gives the tiling the pane's space: {hidden_canvas:?} vs {open_canvas:?}"
        );
        let reopen = galley_rect(&out, "Left Pane ▴").expect("Left Pane toggle relabelled when hidden");
        let _ = pane_out(&mut gui, &ectx, screen, click_at(reopen.center()));
        assert!(gui.left_pane_open, "Left Pane click reopens the pane");
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let text = painted_text(&out.shapes).join("\n");
        for needle in ["Set Details", "vertex config:", "Parameters", "About"] {
            assert!(text.contains(needle), "reopened pane missing {needle:?}: {text:?}");
        }
        let reopened_canvas = gui.canvas_rect.expect("reopened canvas rect");
        assert!(
            reopened_canvas.min.x >= super::GuiApp::RENDER_LEFT_PANEL_W - 1.0,
            "reopened pane pushes the canvas right again: {reopened_canvas:?}"
        );
    }

    /// The Render color-mode drop-down: the combo trigger shows the live
    /// mode, opens the eleven-mode popup, and picking a mode drives the
    /// shared `set_preview_mode` funnel (canvas mode + preview override).
    #[test]
    fn color_mode_dropdown_picks_mode_through_shared_funnel() {
        use tess_core::view::ColorMode;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1200.0, 700.0));
        let mut gui = fresh_gui();
        gui.select_card("square");
        let ectx = egui::Context::default();
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let current = gui.app.color_mode;
        let text = painted_text(&out.shapes).join("\n");
        assert!(
            text.contains(current.label()),
            "combo trigger must show the live mode {:?}: {text:?}",
            current.label()
        );
        let combo = gui.color_mode_combo_rect.expect("color-mode combo rect recorded");
        // Open the popup (click hovers + presses + releases in one pass).
        let _ = pane_out(&mut gui, &ectx, screen, click_at(combo.center()));
        // Read the open popup's option galleys.
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let texts = painted_text(&out.shapes);
        let rects = painted_text_rects(&out.shapes);
        for m in ColorMode::ALL {
            assert!(
                texts.iter().any(|t| t == m.label()),
                "open drop-down missing mode {:?}: {texts:?}",
                m.label()
            );
        }
        let target = ColorMode::Role;
        let option = rects
            .iter()
            .zip(texts.iter())
            .find(|(_, t)| t.as_str() == target.label())
            .map(|(r, _)| *r)
            .expect("target mode option painted");
        pane_out(&mut gui, &ectx, screen, click_at(option.center()));
        assert_eq!(gui.app.color_mode, target, "dropdown click sets the canvas mode");
        assert_eq!(gui.preview_mode, Some(target), "dropdown click sets the preview override");
        // The closed trigger now shows the selected mode.
        let out = pane_out(&mut gui, &ectx, screen, Vec::new());
        let text = painted_text(&out.shapes).join("\n");
        assert!(
            text.contains(target.label()),
            "combo trigger must show the picked mode {:?}: {text:?}",
            target.label()
        );
    }

    /// The compound Hankin θ sliders: every adjustable-θ `AhParamCard`
    /// renders its θ Float params as `egui::Slider` at the declared
    /// ParamSpec envelope (or the measured tightening for
    /// `ah-hsq-60-60` θK_hex: closes ≤70°, refuses ≥75°), with the
    /// declared step. Non-θ Float/Angle/Int params stay on DragValue
    /// (square pinned as the generic-case witness). Sliders show their
    /// value (`show_value(true)`), proven by the painted numeric galley.
    #[test]
    fn theta_params_render_as_sliders_with_honest_bounds() {
        fn params_pass(gui: &mut super::GuiApp, screen: egui::Rect) -> egui::FullOutput {
            let ectx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            };
            ectx.run(input, |ectx| {
                egui::CentralPanel::default().show(ectx, |ui| gui.draw_params(ui));
            })
        }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
        let mut gui = fresh_gui();
        // (card, param id, tightened/declared min, max, step)
        let cases = [
            ("ah-oct-25", "theta", 25.0, 85.0, 5.0),
            ("ah-oct-k70", "theta_k", 70.0, 80.0, 10.0),
            // 2026-12-16 narrowing: both octagon-grid cards' declared
            // envelopes ARE their 1°-measured closing corridors (user
            // directive; the user re-checked the checkerboard range,
            // which matches the columns card).
            ("ah-oct-col-50-70", "theta_a", 48.0, 57.0, 1.0),
            ("ah-oct-col-50-70", "theta_b", 68.0, 72.0, 1.0),
            ("ah-oct-50-70", "theta_a", 48.0, 57.0, 1.0),
            ("ah-oct-50-70", "theta_b", 68.0, 72.0, 1.0),
            ("ah-hsq-60-60", "theta_k_hex", 0.0, 70.0, 5.0),
            ("ah-hsq-60-60", "theta_k_sq", 0.0, 90.0, 5.0),
            ("ah-check-45-60", "theta_k_island", 0.0, 90.0, 5.0),
            ("ah-check-45-60", "theta_k_ring", 0.0, 90.0, 5.0),
        ];
        for (card, id, min, max, step) in cases {
            gui.select_id_synced(card);
            params_pass(&mut gui, screen);
            let row = gui
                .param_widgets
                .iter()
                .find(|(pid, _, _, _, _)| pid == id)
                .unwrap_or_else(|| panic!("{card}: θ param {id} not rendered"));
            assert_eq!(row.1, "slider", "{card}: {id} must render as a slider");
            assert_eq!(row.2, min, "{card}: {id} slider min");
            assert_eq!(row.3, max, "{card}: {id} slider max");
            assert_eq!(row.4, step, "{card}: {id} slider step");
        }

        // θK_hex tightening is UI-only: the registry ParamSpec stays 0..90.
        gui.select_id_synced("ah-hsq-60-60");
        let spec = gui
            .app
            .tiling()
            .params()
            .iter()
            .find(|s| s.id.as_str() == "theta_k_hex")
            .expect("the registry ParamSpec exists");
        match spec.kind {
            tess_core::params::ParamKind::Float { min, max, .. } => {
                assert_eq!(
                    (min, max),
                    (0.0, 90.0),
                    "the registry ParamSpec must stay untouched (0..90); the slider UI \
                     alone carries the measured closing envelope ≤70°"
                );
            }
            _ => panic!("theta_k_hex must stay a Float ParamSpec"),
        }

        // Slider value visibility: the default ah-oct-25 θ is 25; the
        // painted galley set carries the numeric value.
        gui.select_id_synced("ah-oct-25");
        let out = params_pass(&mut gui, screen);
        let text = painted_text(&out.shapes).join("\n");
        assert!(
            text.contains("25"),
            "the θ slider must paint its value (expected 25): {text:?}"
        );

        // Generic case untouched: square's non-θ Float/Angle params stay
        // DragValues (no broad UI churn).
        gui.select_id_synced("square");
        params_pass(&mut gui, screen);
        let widgets = &gui.param_widgets;
        assert!(
            widgets.iter().any(|(id, kind, _, _, _)| id == "scale" && *kind == "dragvalue"),
            "square's scale Float must stay a DragValue: {widgets:?}"
        );
        assert!(
            widgets.iter().any(|(id, kind, _, _, _)| id == "rotation" && *kind == "dragvalue"),
            "square's rotation Angle must stay a DragValue: {widgets:?}"
        );
    }

    /// M2 residual float-sort sweep — comparator-equivalence battery.
    /// The three canvas overlay comparators in `assembly.rs` (rotation
    /// centers, mirrors, glides) moved from `partial_cmp(...).unwrap()`
    /// chains to `total_cmp` chains. On finite samples WITHOUT signed
    /// zeros the two laws produce identical sort orders (asserted for
    /// both comparator shapes below). The only intentional refinements,
    /// pinned separately at the end: (a) a stray NaN no longer panics —
    /// `total_cmp` is a total order — and (b) ±0.0 is now ordered
    /// (-0.0 < +0.0) instead of "equal", making the sort deterministic
    /// where the old chain relied on sort stability.
    #[test]
    fn overlay_comparators_total_cmp_parity() {
        // Deterministic LCG samples in [-4, 4); never produces ±0.0
        // (x*8 - 4 rounds +0.0, never -0.0), and finite by construction.
        let mut state: u64 = 0x2545F4914F6CDD1D;
        let mut next = move || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64) * 8.0 - 4.0
        };

        // Shape 1 — rotation centers: (x, y, fold), matching the
        // assembly.rs `centers.sort_by` chain.
        let centers: Vec<(f64, f64, u8)> = (0..400)
            .map(|_| (next(), next(), 2 + (next().abs() * 5.0) as u8 % 5))
            .collect();
        let legacy_centers = {
            let mut v = centers.clone();
            v.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .unwrap()
                    .then_with(|| a.1.partial_cmp(&b.1).unwrap())
                    .then_with(|| a.2.cmp(&b.2))
            });
            v
        };
        let total_centers = {
            let mut v = centers.clone();
            v.sort_by(|a, b| {
                a.0
                    .total_cmp(&b.0)
                    .then_with(|| a.1.total_cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
            });
            v
        };
        assert_eq!(
            legacy_centers, total_centers,
            "centers comparator: legacy vs total_cmp orders must match"
        );

        // Shape 2 — mirrors/glides: (dir.x, dir.y, offset-scalar), the
        // shared `sort_by` chain both use (sa/sb precomputed dots).
        let lines: Vec<(f64, f64, f64)> = (0..400).map(|_| (next(), next(), next())).collect();
        let legacy_lines = {
            let mut v = lines.clone();
            v.sort_by(|a, b| {
                a.0.partial_cmp(&b.0)
                    .unwrap()
                    .then_with(|| a.1.partial_cmp(&b.1).unwrap())
                    .then_with(|| a.2.partial_cmp(&b.2).unwrap())
            });
            v
        };
        let total_lines = {
            let mut v = lines.clone();
            v.sort_by(|a, b| {
                a.0
                    .total_cmp(&b.0)
                    .then_with(|| a.1.total_cmp(&b.1))
                    .then_with(|| a.2.total_cmp(&b.2))
            });
            v
        };
        assert_eq!(
            legacy_lines, total_lines,
            "mirrors/glides comparator: legacy vs total_cmp orders must match"
        );

        // Intentional refinements (NOT parity — documented behaviour):
        // (a) NaN: legacy chain would panic on unwrap; total order does not.
        let mut v = [1.0f64, f64::NAN, 0.5, -2.0];
        v.sort_by(|a, b| a.total_cmp(b));
        assert!(v[0] == -2.0 && v[3].is_nan(), "NaN must sort last, no panic");
        // (b) ±0: partial_cmp says Equal; total_cmp refines to -0.0 < +0.0.
        assert_eq!(0.0f64.partial_cmp(&-0.0f64), Some(std::cmp::Ordering::Equal));
        assert_eq!(
            (-0.0f64).total_cmp(&0.0f64),
            std::cmp::Ordering::Less
        );
    }
