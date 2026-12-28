//! Built-in tiling generators for tessellix.
//!
//! # Adding a new tiling
//!
//! Tilings live in families (`crate::families`) — the unit of parallel
//! work. To add a tiling to an existing family, create the tiling
//! module, declare it in the family file, and add ONE `TILINGS` table
//! row there — id, culling label, constructor: the family's single
//! registration source. `register` iterates the table, the family
//! census derives its expected ids from column 0, and the culling
//! entries derive from the label column (the islamic family additionally
//! pins its `LATTICE_ORDER` roster); plus the `classification` arm and
//! the family census count (review X1). There is no `register` slice,
//! no census `IDS` list and no hand-written `lattice_tilings()` body to
//! edit. The registry-wide census sync surface is orchestrator-owned,
//! NOT part of the family edit: the [`census`] constants, the lib.rs
//! census/guard pins, the TUI/GUI test totals, the pinned integration
//! tests and the README/INDEX/TAXONOMY prose. See `families/mod.rs` and
//! `docs/briefs/` for the fleet protocol.
//!
//! New families are orchestrator edits: a module under `families/`, one
//! line in `families::chain`, one in `families::classify_into`, one
//! feature in `Cargo.toml`, one re-export group below.
//!
//! # Features
//!
//! The eleven family features (`uniform` … `isohedral`, all default-on)
//! gate the tiling families. The CLI-research engines — the `sweep` and
//! `theta_search` modules — sit behind the NON-default `research` feature
//! (review 2026-12-12 T-2(c)/E9): the default lib binary and the
//! default lib-test lane are generators-only, and engine work validates
//! with `cargo test -p tess-tilings --features research ...`. tess-tui
//! enables `research` explicitly for its `theta`/`explore` CLI; the
//! `tests/engine_output_contract.rs` pins compile only with
//! `research` + `uniform` + `islamic`.

pub mod lattice;

/// The registry census — the ONE hand-pinned source for the
/// registry-wide membership counts (built-ins, tab memberships, per-tab
/// sizes, per-tiling doc files) that the lib.rs test pins quote.
pub mod census;

/// Phase-A δ-validity envelope (diss. §3.4.1): the closed contact angles
/// for each registered strapwork substrate.
pub mod envelope;

pub use envelope::envelope_for;

/// The per-tiling classification table (always compiled — it is data,
/// not a family).
pub mod classify;

/// The 24h δ/θ sweep: deterministic scoring over host tilings.
/// Consumes the registry + envelope machinery; renders via tess-core.
/// CLI-research engine (review 2026-12-12 T-2(c)/E9): compiled only
/// with the non-default `research` feature, so the default lib binary
/// and default lib-test lane stay generators-only.
#[cfg(feature = "research")]
pub mod sweep;

/// The 24e underdetermined-θ search: deterministic ranked search over
/// documented freedom sets (consumes [`sweep`] machinery — same
/// non-default `research` gate, review 2026-12-12 T-2(c)/E9).
#[cfg(feature = "research")]
pub mod theta_search;

pub use classify::{classification, islamic_scope};

/// Shared test-only helpers (T-6): the SVG-finiteness predicate and the
/// isometry-preservation check that were duplicated verbatim across the
/// decoration batteries and the pentagon symmetry batteries.
#[cfg(test)]
pub(crate) mod testkit;

mod fields;
// M8 (FIELDS-AUDIT rec #2): the shared /64 girih field adapter — the
// single implementation of the Q(2cos(π/10)) /64 convention consumed by
// girih_qc / girih_decagon_patch (i64, islamic feature) and girih_infer /
// hostgirih (i128, search heights past the certified i64 range,
// quasiperiodic feature).
//
// M369 (STATUS-AUDIT-4 lane hygiene): gate the adapter by its consumer
// features. M367 declared it unconditionally, so a build with neither
// feature enabled carried nine dead-code warnings (the adapter, its
// `GirihCoeff` trait and its kadd/ksub/kmul/kmul_raw/kval64 items) —
// while default and single-feature lanes were clean.
#[cfg(any(feature = "islamic", feature = "quasiperiodic"))]
mod girih_field;
pub mod medallion;
// M86/M93: Taylor-Socolar and Jeandel-Rao deliberately carry no per-tiling
// feature gate (pre-refactor, the former was ungated despite a non-default
// `socolar` feature existing, and the latter had no feature at all). They
// remain unconditional members of the default-on `aperiodic` family.

/// Registry of all enabled built-in tilings.
pub mod families;

// Root re-exports: the pre-refactor `crate::<module>` paths keep working
// for moved code; new code should use `crate::families::<family>::<module>`.
// These are static — a new tiling does not add a line here.
#[cfg(feature = "uniform")]
pub use families::uniform::{square, hexagon, triangle, archimedean};
#[cfg(feature = "quasiperiodic")]
pub use families::quasiperiodic::{ammann_beenker, ammann_beenker_tri, shield, stampfli, golden_bee, golden_triangle, fractalizing, penrose, penrose_p1, penrose_p2, penrose_pentagon};
#[cfg(feature = "arrangements")]
pub use families::arrangements::{pinwheel, pythagorean, windmill};
#[cfg(feature = "pentagons")]
pub use families::pentagons::{pentagon1, pentagon2, pentagon3, pentagon7, pentagon8, pentagon6, pentagon9, pentagon10, pentagon11, pentagon12, pentagon13, pentagon14, pentagon15, hirschhorn, sugimoto_decagonal};
#[cfg(feature = "laves")]
pub use families::laves::{cairo, laves};
#[cfg(feature = "kuniform")]
pub use families::kuniform::{kuniform, dual};
#[cfg(feature = "reptiles")]
pub use families::reptiles::{armchair, chair, sphinx, p_pentomino};
#[cfg(feature = "aperiodic")]
pub use families::aperiodic::{hat, turtle, spectre, taylor_socolar, jr_aperiodic};
#[cfg(feature = "pavers")]
pub use families::pavers::{basketweave, herringbone, running_bond, stepped_hexominoes, trapezoid_courses, glide_hexagon_strips, shifted_trapezoid_courses, wavy_courses, chiral_cut_honeycomb, split_triangle_grid, alcove_cut_grid, stack_bond, herringbone_45, basketweave_3};
#[cfg(feature = "islamic")]
pub use families::islamic::{hexagram, zellige, girih, girih_qc, girih_sc, girih_w85, pic_4_8_8, pic_3_6_3_6, pic_3_12_12, hankin, hankin_4_8_8, hankin_4_6_12, hankin_4_8_8_rosette_transform, hankin_hex, hankin_3_12_12, hankin_square_two_point, hankin_3_6_3_6, hankin_3_4_6_4, hankin_3_3_3_4_4, hankin_3_3_4_3_4, khatam_girih, najm, rosette_transform};

// ---------------------------------------------------------------------------
// Registry composition. The eleven families register in chain order
// (`families::chain`); within a tab, cards appear in family-chain order
// and then in the family's registration order. Adding a tiling to an
// existing family never edits this file.
// ---------------------------------------------------------------------------

pub fn registry() -> tess_core::Registry {
    families::chain(tess_core::Registry::new())
}

#[cfg(test)]
mod tests {
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};
    use tess_core::tiling::{Query, Tiling};

    /// T-2.1: the process-shared test registry. Building the full
    /// registry in debug is expensive (review T-2: the two
    /// registry-wide guards each exceeded 60 s rebuilding it,
    /// concurrently contending); every in-crate guard that only
    /// *reads* the registry now shares one instance built on first
    /// use. `Registry` is `Sync` (its tiles are `Send + Sync` — the
    /// `Tiling` supertrait bound at tess-core `tiling.rs`), so it can
    /// live in a static; the stale "not `Sync`" note in
    /// `interstitial_secondary_battery::card` is corrected there.
    /// Production `registry()` semantics are untouched — this is
    /// test-only plumbing.
    static TEST_REGISTRY: std::sync::OnceLock<tess_core::Registry> =
        std::sync::OnceLock::new();

    pub(crate) fn test_registry() -> &'static tess_core::Registry {
        TEST_REGISTRY.get_or_init(crate::registry)
    }

    // T-9: the check_* helpers + Rng below are consumed by the family test
    // modules, which are feature-gated — in partial builds with no family
    // feature enabled they have no consumers. The allow keeps subset
    // builds warning-free (same convention as `families::classify_into`'s
    // unused-`id` allow); under default features every helper is used.
    /// Deterministic xorshift64 rng, shared by the test modules in this
    /// crate (`crate::tests::Rng`).
    #[allow(dead_code)]
    pub(crate) struct Rng(pub(crate) u64);
    #[allow(dead_code)]
    impl Rng {
        pub(crate) fn new(seed: u64) -> Self {
            Self(seed)
        }
        pub(crate) fn f64(&mut self) -> f64 {
            let mut v = self.0;
            v ^= v << 13;
            v ^= v >> 7;
            v ^= v << 17;
            self.0 = v;
            (v >> 11) as f64 * (1.0 / 9007199254740992.0)
        }
    }

    /// Verify a tiling exactly covers `region`: every sample point is in at
    /// least one tile, and the total clipped area matches the region area
    /// (catches both gaps and overlaps).
    ///
    /// # Cost: O(samples × tiles)
    ///
    /// The 40×40 grid plus the 400 random sample points each scan every
    /// generated tile, so the runtime is the product of the sample count
    /// (fixed here) and the tile count in `region`. Keep battery regions to
    /// a few hundred tiles: to widen coverage, *shift* the region to a new
    /// patch, do not enlarge it. A region dense enough to make one battery
    /// take minutes fails with a bare "gap at …" and no hint why — the
    /// classic geometry-test trap this note exists to prevent.
    #[allow(dead_code)] // T-9: see the group comment above.
    pub fn check_coverage(t: &dyn Tiling, name: &str, params: &ParamSet, region: BBox) {
        let r = t.generate(params, &Query { region });
        assert!(
            r.message.is_none(),
            "{name}: {msg}",
            msg = r.message.unwrap()
        );
        assert!(!r.tiles.is_empty(), "{name}: no tiles generated");

        // Culling: every tile intersects the region.
        for tile in &r.tiles {
            assert!(
                tile.poly.aabb().padding(1e-9).intersects(region),
                "{name}: tile outside region: {:?}",
                tile.poly.aabb()
            );
        }

        let sz = region.size();
        for gy in 0..40 {
            for gx in 0..40 {
                let p = region.min
                    + Vec2::new(
                        sz.x * (gx as f64 + 0.5) / 40.0,
                        sz.y * (gy as f64 + 0.5) / 40.0,
                    );
                let n = r.tiles.iter().filter(|t| t.poly.contains(p)).count();
                assert!(n >= 1, "{name}: gap at {p}");
            }
        }
        let mut rng = Rng::new(0x9E37_79B9_7F4A_7C15);
        for _ in 0..400 {
            let p = region.min + Vec2::new(rng.f64() * sz.x, rng.f64() * sz.y);
            let n = r.tiles.iter().filter(|t| t.poly.contains(p)).count();
            assert!(n >= 1, "{name}: gap at {p}");
        }

        let mut area = 0.0;
        for tile in &r.tiles {
            if let Some(c) = tile.poly.clipped_to(&region) {
                area += c.area();
            }
        }
        let ra = region.area();
        assert!(
            (area - ra).abs() <= 1e-6 * ra,
            "{name}: area mismatch (tiles {area} vs region {ra})"
        );
    }

    /// Verify generation is deterministic (geometry, prototile class, and
    /// pattern seed must all be identical).
    #[allow(dead_code)] // T-9: see the group comment above.
    pub fn check_deterministic(t: &dyn Tiling, name: &str, params: &ParamSet, region: BBox) {
        let q = Query { region };
        let a = t.generate(params, &q);
        let b = t.generate(params, &q);
        assert_eq!(a.tiles.len(), b.tiles.len(), "{name}: tile count differs");
        for (ta, tb) in a.tiles.iter().zip(b.tiles.iter()) {
            assert_eq!(ta.poly.pts, tb.poly.pts, "{name}: tile geometry differs");
            assert_eq!(ta.proto, tb.proto, "{name}: tile proto differs");
            assert_eq!(ta.seed, tb.seed, "{name}: tile seed differs");
        }
    }

    /// The standard `covers_region` check at default parameters.
    #[allow(dead_code)] // T-9: see the group comment above.
    pub(crate) fn check_covers(t: &dyn Tiling, name: &str, region: BBox) {
        let p = ParamSet::default_for(t.params());
        check_coverage(t, name, &p, region);
    }

    /// The standard `rotated_scaled` check (coverage must survive a
    /// non-axis-aligned scale + rotation).
    #[allow(dead_code)] // T-9: see the group comment above.
    pub(crate) fn check_rotated(
        t: &dyn Tiling,
        name: &str,
        region: BBox,
        scale: f64,
        rotation: f64,
    ) {
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(scale));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(rotation));
        check_coverage(t, name, &p, region);
    }

    /// The standard `deterministic` check at default parameters.
    #[allow(dead_code)] // T-9: see the group comment above.
    pub(crate) fn check_det(t: &dyn Tiling, name: &str, region: BBox) {
        let p = ParamSet::default_for(t.params());
        check_deterministic(t, name, &p, region);
    }

    /// The declared-category grouping both UIs render, via the shared
    /// [`tess_core::browse_tabs`] model: one tab per category in
    /// canonical [`TilingCategory::ALL`] order, each tiling in its
    /// primary tab plus every tab from its
    /// [`Tiling::secondary_categories`]. The per-tab census pins today's
    /// taxonomy — extend it when adding a tiling (and the README's
    /// count; the doc-sync guards `readme_matches_registry`,
    /// `family_docs_match_registrations` and `tiling_docs_match_registry`
    /// below fail the suite if the docs are not updated).
    #[test]
    fn registry_groups_are_complete_and_canonically_ordered() {
        let r = test_registry();
        let tabs = tess_core::browse_tabs(&r);

        // Exactly one tab per category, in canonical ALL order.
        assert_eq!(tabs.len(), tess_core::TilingCategory::ALL.len());
        for (tab, c) in tabs.iter().zip(tess_core::TilingCategory::ALL.iter()) {
            assert_eq!(tab.category, *c, "tabs follow TilingCategory::ALL order");
        }

        // Completeness: every tiling in its primary tab, every declared
        // secondary present, nothing else.
        let memberships: usize = tabs.iter().map(|t| t.cards.len()).sum();
        for t in r.iter() {
            let primary = tabs.iter().find(|tab| tab.category == t.category()).unwrap();
            assert!(
                primary.card_index_of(t.id()).is_some(),
                "primary tab missing {}",
                t.id()
            );
            for sec in t.secondary_categories() {
                let tab = tabs.iter().find(|tab| tab.category == *sec).unwrap();
                assert!(
                    tab.card_index_of(t.id()).is_some(),
                    "secondary tab {} missing {}",
                    sec,
                    t.id()
                );
            }
        }
        let expected_memberships: usize =
            r.len() + r.iter().map(|t| t.secondary_categories().len()).sum::<usize>();
        assert_eq!(memberships, expected_memberships, "membership census");

// Census of today's taxonomy (M127+M128+M129+M131+M132+M133+M134+M135+M136+M138+M140+M141+M142+M143+M144+M145+M146+M147+M148+M149+M150+M151+M152+M153+M154+M155+M156+M157+M158+M159+M160+M161+M162+M163; 
// M164 = 22g decoration styles, M165 = 22d parquet deformations, M167 = 24a medallion interface, M168 = taylor-socolar plane-filling CHT presentation, M169 = 24c (n,c)-monster medallion catalog, M170 = 24h PIC explorer (sweep module + explore CLI, no registry change), M171 = 24c extension — (9,c)-monster records via the rotated odd-n family (no registry change) — all no census movement; 
// M172 = 24d instance 1 — dodecagon-hexagram-honeycomb composition (Islamic 34 -> 35, built-ins 163 -> 164), M173 = Ammann A4 rectilinear chair set (Quasiperiodic 16 -> 17, built-ins 164 -> 165); 
// M174 = 24b hole-inference engine sprint 1 (medallion layer only, no registry change), M175 = 24h exact-pin follow-up #2 — canonical 3.12.12 motif assignment (sweep theta-axis fix, no registry change); 
// M176 = 24h exact-pin follow-up #3 — hankin-4-8-8 θ-axis host verified canonical (sweep pins + docs, no registry change), M177 = 24e underdetermined-θ search (theta_search.rs — deterministic ranked search over documented freedom sets, byte-deterministic leaderboard/v1, no registry change); 
// M166 = CAP tiling, Aperiodic 11 -> 12); 
// M180 = 24b hole-inference engine sprint 2 (girih_infer.rs — Plain-level generalization, medallion layer only, no registry change); 
// M182 = odd-n cyclotomic K-layers — Field::K11 + Field::K13 fields.rs blocks (certified constants, RED towers, ISO brackets, 0-bisection batteries; 
// option-C I192 endpoint certification; 
// sign-engine envelope erratum + peak-bit wrap guard; 
// no registry change); 
// M184 = per-tiling depth param on glb-binary-n7 (retires the e01fc76 scale override, closes the TUI-thumb depth-4 gap; 
// depth 0 = budget rule byte-identical, 1..=5 pinned; 
// no registry change); 
// M186 = Ammann A3 non-edge-to-edge substitution (Quasiperiodic 17 -> 18, built-ins 165 -> 166); 
// M187 = 24c odd-n monster rungs — rotodd.rs Core/Nq genericization over D (K9/K11/K13 two-level coordinates, n9 slimmed byte-identical) + seven (n,c) catalog rows at n=11/13 with 14 mandate batteries, 0 bisections, no registry change; 
// M190 = user-review text/relabel batch — wallpaper-note cleanup, nonperiodic substitution vocabulary + Monotile/aperiodic_status dropped from the five limit-periodic substitution cards, pinwheel recategorized Aperiodic -> Nonperiodic (Aperiodic tab 12 -> 11, Nonperiodic 11 -> 12, built-ins 166 unchanged); 
// M191 = IH27/IH29 reclassified as isohedral variants — Pentagon Types secondary memberships dropped (Pentagon tab 17 -> 15, memberships 187 -> 185, extra secondaries 21 -> 19, built-ins 166 unchanged), cards renamed IH27 (pgg)/IH29 (p4g) with the deliberate-deformation variant wording; 
// M192 = three mechanical coloring modes — Shape (polygon vertex-class), Role (islamic shape-role from seed, warm ramp), Metatile (hat H/T/P/F cluster buckets + CAP proto fallback), mode count 5 -> 8, both decision sites synced, RenderKey recolor invariant held, existing modes byte-identical, registry unchanged); 
// M193 = tab display renames — Arrangements -> Bonds & dissections, Laves (Catalan duals) -> Duals & variants (label() strings only, enum variants unchanged, no export coupling, counts unchanged); 
// M194 = isohedral card-text restructure — incidence symbol surfaced as the card identifier segment on all five IH cards (name + vertex symbol + IHn incidence symbol), Tactile credit moved to the family doc's Data-attribution paragraph (About panel deferred), summary-line facts (dual/isohedral-degree/monotile/cell content/source) preserved in docs, no clamp or census change); 
// M195 = Jeandel-Rao Wang tiles redrawn as 4 corner-to-centre triangles per square, each colored by its outer edge's Wang label (D5, fast tier, production; 
// edge labels from the in-module TILES table, seams byte-identical, 40k partition pins x4 re-derived live, registry unchanged); 
// M196 = Orientation coloring mode — 4 undirected-axis buckets (0/45/90/135) via edge-length-weighted dominant axis, basketweave/herringbone vs herringbone-45 separation pinned, mode count 8 -> 9, both decision sites synced, RenderKey invariant held, registry unchanged); 
// M197 = user-review math/correctness batch A (strong tier, production) — A2 Rice dates + pgg/pg pins, A3 the last three 2-uniform face-centroid duals kuniform-dual-n7/n6/n17 (Laves 33 -> 36, built-ins 166 -> 169, memberships 185 -> 188), A4 star-and-cross {8/3} octagram discriminator pin, A5 golden-rhomboid point_order dropped, A8 pregnant-chair cover_box cull bug fixed (2*sqrt(3)^r -> 2*sqrt(3)^(r+1), 32-region sweep 23 -> 0, regression pinned), A9 n16 dual subscript restored, A11 chirality labels corrected, A12 girih-decagon-patch Islamic -> Nonperiodic (Islamic 30 -> 29, Nonperiodic 12 -> 13), A1/A6/A7/A10 verified-as-was with clarifications); 
// M198 = user-review text batch — E10 herringbone-45 card gains the same-tiling-rotated-45° note (both entries kept, cross-referenced docs) + E4 Ammann-Beenker cut-project glyph R⁴→R² replaced with font-safe "R4 plus R2" (two arms + tui attr-lines pin + classify.rs doc comment; 
// registry unchanged); 
// M199 = tess-gui About panel (F4 tail) — H key + About button toggling a non-modal overlay with app version, Kaplan/Tactile + Jeandel-Rao data attributions, docs pointer; 
// headless toggle test; 
// Bonner deliberately excluded (comments-only, not rendered content); 
// M200 = user-review text batch — E6 pentagon card titles "Type 4 · Cairo" / "Type 5 · Floret" (registry name changes, ids and census unchanged; 
// doc H1s + laves.md/TAXONOMY.md quotes synced by the orchestrator) + E12 stack-bond seed_pattern Uniform -> Rows (row-parity fill matching running bond's sibling convention; 
// registry unchanged); 
// M201 = color mode 10 Level — substitution-hierarchy coloring via a real Tile.level:u8 field populated at engine emission (36 threaded + 39 neutral construction sites across 31 engines; 
// golden bee/triangle per-tile lineage exponents; 
// LEVEL_PALETTE 9-entry byte-pinned ramp cycling 8 hierarchy steps; 
// core 98 -> 102; 
// mode count 9 -> 10, registry unchanged, RenderKey invariant held); 
// M202 = user-review text batch — E13 quasiperiodic card line-2 fit (method + inflation factor + prototile count kept in the window, other segments dropped from the 11 over-window arms; 
// tui line-2 pin re-derived; 
// documented exceptions queued: golden-rhomboid name-echo needs browse.rs, girih-14-fold 39 chars, 5 islamic.rs cards) + E14 Hirschhorn framing root-caused as SCALE not offset (tiling is C6-centered; 
// HIRSCHHORN_PARAMS default 2.5, central rosette ~25% -> ~66% of gui half-height; 
// svg export scale forced 1.0 untouched; 
// registry unchanged); 
// M203 = user-review text batch — E8 uniform-tab vertex-config notation (regulars retitled Square grid (4⁴)/Triangular (3⁶)/Hexagonal (6³), Archimedean compacted 4.8²/3.12²/3⁴.6/3³.4² in names + classification vertex_configs so the summary skip-logic stays coherent, elongated-triangular gets the no-standard-Wythoff-operation isosnub-quadrille note — {3,6}:e rejected: no Schläfli symbol, non-Wythoffian; 
// square line-2 pin re-derived; 
// browse.rs:183 doc-comment echo example synced by the orchestrator) + E11 pavers color-fill notes (basketweave/herringbone color by orientation class -> M196 buckets {0,2}; 
// running/stack bond color by row parity SeedPattern::Rows — M200 cited on stack bond; 
// M198 blockquote precedent in docs; 
// registry unchanged); 
// M204 = user-review batch — E7 tail: IH27/IH29 wavy-edge deliberate-deformation notes (cards + family doc + per-tiling docs; 
// base-edge-straight sub-note on IH29) and IH1 all-white root-caused as mathematics (p1 action NA=1, single aspect, seed=0 everywhere — fake variation refused by the tier; 
// honest uniformity note added to the card + per-tiling doc by the orchestrator) + E13 exceptions: girih-14-fold 39 -> 22 chars (b-definition parenthetical dropped from line2 only) and 5 islamic arms source/year segments dropped, residuals closed by the orchestrator's method abbreviations sigma-frame walk substitution -> σ-frame walk (4 arms) and Darb-i Imam substitution -> Darb-i Imam (girih-quasiperiodic only; 
// full terms kept in descriptions + docs); 
// E5 also carried in this landing commit (fast #1d's edits were swept in by a worktree mix-up — content verified green on the landing tree by the full M204 insurance suite, recorded here by the orchestrator): Duals & variants title scheme — cairo/floret retitled Type 4 · Cairo (V3.3.4.3.4) / Type 5 · Floret (V3.3.3.3.6) and all 20 machine duals to the 2-uniform dual (V-config) pattern with ₁/₂ pair-distinguishers kept and bare configs normalized to authoritative V-face-configs so the browse.rs line-2 skip-logic fires, n9/n2 shortened to 2-unif dual to fit; 
// all 22 titles measured ≤35c programmatically; 
// docs H1 syncs + laves.md table quote + cairo line-2 pin re-derived; 
// 3 regulars / 5 IH secondaries / 6 conforming primaries untouched; 
// TAXONOMY Cairo-merge quote synced; 
// registry unchanged); 
// M205 = user-review C3 supertile highlight toggle (export-side: render_svg_with_walls_highlight splits the outline pass into a level-0 base group + a level>0 heavy group at SUPERTILE_STROKE_FACTOR 2.0, heavy painted last so it wins shared edges; 
// render_svg_with_walls keeps its signature and delegates with false so the sweep.rs call sites stay untouched; 
// tess-tui --highlight-supertiles flag default off with a named conflict error against --decoration; 
// off-state byte-identity pinned by a golden full-string test + flat-tiling CLI e2e, on-state structure proven by parsed SVG per-group d-set census; 
// gui wiring deferred — draw_canvas's fixed 1.0-stroke loop documented as the missing two-group split; 
// core 102 -> 108, tui 83 -> 85, tilings +2 integration tests; 
// registry unchanged); 
// M206 = medallion third layer — record geometry fused into the strapwork wall map per docs/medallion-third-layer-design.md (walls_layered(extra) + fuse_layers: SegKey BTreeMap 1e-6 grid dedup + exact bbox-cell candidate index replacing the naive O(n^2) at 1043 s -> 7 s byte-identical; 
// tess-core never names a medallion record — the layer crosses as f64 Walls + two opaque labels, F7 held; 
// M172 instance wiring: seeds {0,1} suppressed rims 333, raw chords 2628 = dodecagon {12/4} midpoint chords (rosette_m56) + hexagram {6/2} tip triangles (hexagram_62), analyticity exact 120-degree subtension len = r*sqrt(3), class lengths sqrt(3)/2*{1, cos15°}; 
// A2 exact segment-multiset fusion on 4.8.8@45 and 3.12.12@60; 
// all four decoration styles gate on the fused network with pinned counts; 
// --medallion-weave flag requires --strapwork, mutually exclusive with --deform, off-state byte-identity pinned unit + real CLI cmp; 
// honest documented deviations: design §7 A3 single-delta closure false for the generic composition (named pinned failure at both classic angles) and §7 A1 closure needs §10 nested medallions (truth pinned, named error semantically correct); 
// core +3 integration (108 lib unchanged; 
// +15 tests total incl. 12 tess-tilings integration); 
// registry unchanged); 
// M207 = user-review E9 batch — within-tab orderings via browse.rs id-free stable sorts (Arrangements paver-bond-first 2-bucket sort — within-bucket order stays registry-stable, the serialized stack-before-running target unachievable id-free, documented; 
// Quasiperiodic fold-order buckets 4 | 5/10 | 7 | 14 | 12 | 8 | others; 
// Nonperiodic omino/chair -> iamond/triangular -> rest; 
// Aperiodic einstein -> CAP -> strongly-aperiodic sections; 
// 5 new tui order guards) + Aperiodic->Nonperiodic MOVE (the 5 M190-relabeled substitution cards domino/half-hex/period-doubling/thue-morse/period-tripling, Aperiodic 11 -> 6, Nonperiodic 13 -> 18, built-ins 169 memberships 188 unchanged; 
// README prose re-pinned + families/mod.rs chain-order claim softened by the orchestrator) + E13 golden-rhomboid line-2 RESOLVED (browse.rs description_fragment: word-boundary ellipsis fallback at both segs-empty sites — the name echoes every schema segment so the old fallback mid-word-cut at 40 chars; 
// period-tripling/hexagram/kuniform-n1 fallbacks improve identically; 
// no pins quoted fallback output; 
// registry movement); 
// M208 = user-review C6 mirror-image toggle (export-side --mirror: render_svg_core(tiles, bbox, mode, walls, highlight_supertiles, mirror) reflects every polygon vertex + wall endpoint x -> 2*cx - x about the frame center BEFORE path stringification — no SVG transform attribute, same fills/outline groups/z-order/preamble/y-flip; 
// off-state byte-identity pinned; 
// on-state proven by per-vertex/per-line reflection census; 
// chiral-card census corrected by the tier: among uniforms only snub-trihexagonal declares chirality (p6) — snub-square is explicitly achiral (p4g has mirror axes); 
// named --decoration conflict, composes with strapwork/deform/medallion-weave/highlight-supertiles; 
// core +7 unit, tui +5, tilings +5 integration; 
// USAGE gap deferred (doc-pin tests hardcoded) — next docs pass; 
// registry unchanged); 
// M209 = docs USAGE sync + F-bucket ROADMAP additions (USAGE.md export-table rows for --highlight-supertiles and --mirror — the two flags the M205/M208 landings deferred; 
// --medallion-weave was already documented by M206's own landing; 
// tess-tui usage_export_flag_set_matches_code pin extended with anchors + expected tokens + parse cases + mutual-exclusion assertions against --decoration, usage_export_defaults_match_doc pins both default-off, test count held at 95 by in-place assertions; 
// ROADMAP gains the App review backlog section recording F1 detail view / F2 islamic strapwork mode / F3 islamic params to detail view / F4 isohedral 81 + topology grouping at the review's next docs landing; 
// orchestrator docs landing, no code change; 
// registry unchanged); 
// M210 = user-review E15+E16 batch (fast tier) — E15 frame fill: golden-bee D_PRESENT 5 -> 8 + DEPTH_ID per-tiling depth param (M184 pattern — depth 0 = byte-identical view-anchored auto rule pinned, 1..=17 pinned, out-of-range named refusal; 
// UI window coverage 0.2592 -> 0.9125 at 97 tiles, round fixed point 148->112->113, patch_nested_view_bit_identical 8..=16, default_view_fills_pane rewritten UI >= 0.85 + patch-contains-window + CLI 256 tiles) and golden-triangle same shape (UI 0.1360 -> 0.5000, 94 tiles; 
// INTRINSIC CEILING documented — the unit triangle's area is exactly half its 1x√τ AABB, hypotenuse through the origin center, pinned >= 0.45) with honest STOPs on golden-rhomboid (intrinsic 60° wedge with the vertex at the default origin, UI 0.1958; 
// recenter/scale rejected by the tier as pin-breaking/self-canceling — flagged for the M202-E14-precedent recenter follow-up) and wis-12-fold (fixed 26-tile depth-1 patch, rules do not compose at depth >= 2, UI 0.1194; 
// no depth exists) + E16 fractalizing hierarchy note (card description + docs/tilings/fractalizing-3-12-12.md Hierarchy visibility section — zoom reveals the hierarchy via successive substitution levels, Level mode shows per-view depth uniformity; 
// grep pin card_note_states_zoom_hierarchy_and_level_mode_uniformity; 
// no VIEW_BUDGET pins exist for these tilings, lib.rs census-pin module untouched); 
// tilings lib tests:: 1394 -> 1401 (+7 depth/note tests); 
// registry unchanged); 
// M211 = §22e Stage-2 items 1+2 (strong tier, no STOPs) — Field::K16 (fields.rs +224 additive: K16 = Q(b), b = 2cos(pi/8), minpoly x^4 − 4x^2 + 2, degree-4 BIQUADRATIC Q ⊂ Q(√2) ⊂ Q(b), Galois V₄ — NOT the degree-8 Q(2cos(pi/16)); 
// elements [i64;4] in 1,b,b²,b³; 
// frame trig needs no extension layer — √2 = b²−2 and √(2−√2) = b³−3b both in-field; 
// certified constants MK16/RED16 (mul-fold associativity battery)/ISO16 (bracket to 2^-26, lo²>2 monotone branch)/B (N=2)/SQRT2 ((b²−2)²=2 exact, N=4)/DD (d² = 4−b² = 2−√2, N(d)=2, b·d=√2, b²+d²=4); 
// sign engine = existing interval-Horner + bisection reused, no biquadratic wall — the M178 n9 mixed-sign erratum does not arise; 
// b⁻¹ = (4b−b³)/2 pinned ∉ Z[b]) + the (16,3) monster record (medallion/monster/n16.rs new: mid-edge axis ρ = √2/2 = (b²−2)/2, pin = EXACT WINDOW MIDPOINT — 2ρ = lo+hi identically, unique among catalog pins; 
// eAB=[7,8,9]/eBA=[0,1,15], 2 transversal crossings at t=s=1/2, P = M₆−M₂, d=8 ⇒ {16/8} figure, cos²=0 coincident exits (the {12/6} precedent, θ=90°); 
// Kq16 wrapper gcd-reduced num/den + adjugate inverse with det = norm; 
// battery exact: verify_pair 4 window probes, {n/d} schema, M163 standalone-Star cross-check, M164 finite/in-field/canonical; 
// AB substrate re-derived exactly in-field — overlap (9−16b−5b²+6b³)/2 = 0.108325753, union (7−16b−11b²+10b³)/2 = 1.482973186, lens 10 = 2c+4 vertices, |B−A|² = 2−√2, displacement direction 112.5° ∝ (−d/2, b/2); 
// catalog row ("(16,3)",16,3,8), catalog test len 16 with the documented band exception (n=16 carries c=3 only); 
// deferrals: Stage-2 items 3+4 (decoration plumbing + CLI) spec'd against the LANDED M206 fused-network machinery, monster motif figure-only, remaining (16,c) rungs c∈[2,6] realized by the axis-pin census, vertex-tangency octagon variant comment-only (c_strict=0, never a record); 
// no registry change); 
// M212 = E15 tail honest-stop documentation (docs-only, fast tier + orchestrator records; 
// no code change; 
// registry unchanged) — Presentation sections added to docs/tilings/golden-rhomboid.md + wis-12-fold.md documenting the intrinsic framing limits (rhomboid: 60° wedge {y ≥ 0, y ≤ √3·x} with the default view anchored at the wedge vertex; 
// wis: fixed 26-tile depth-1 patch, rules do not compose at depth ≥ 2), the measured coverage invariance under scale AND rotation (rhomboid 0.1958 across scales 1.0/3.5/0.3/20.0 and rotations −30°/−45°; 
// wis 0.1161 across scales, 0.1125 at 20.0 — correcting M210's quoted 0.1194, same 26 tiles, sampling difference, qualitative conclusion unchanged), and the verified mechanism statement (all pins referencing both tilings are patch-geometry-derived — a view-center recenter would NOT break pins; 
// the blocker is that no allowed file consumes a per-tiling default-view-center constant: the Tiling trait has no center hook, preview_window is origin-centered, viewports start at zero), with the deferred follow-up named (Tiling::default_view_center() hook threaded into preview_window/Viewport::new — queued behind the C2 + colormode landings; 
// needs tess-core + both UIs in one landing); 
// M213 = user-review C2 dual-overlay export (fast tier; 
// registry unchanged, built-ins 169, memberships 188) — svg.rs render_svg_core body extracted into private helpers (svg_scaffold/svg_body/svg_walls/svg_close) so the plain render is byte-identical BY CONSTRUCTION (golden equality test) + new pub render_svg_dual_overlay(primal, dual, bbox, mode, walls, highlight, mirror): two named groups <g id="primal"> then <g id="dual"> (dual on top), shared scaffolding, walls emitted once after both groups, mirror/highlight compose per-group; 
// dual.rs dual_primal_for(card_id) -> Option<LatticeTiling> additive card→primal lookup covering exactly the 31 dualizable Duals-&-variants cards (8 Laves-family + 20 machine duals + 3 self-dual regulars) with None for the 5 IhTiling-based IH secondaries (ih1/ih6/ih7/ih27/ih29 — dual() cannot run on non-LatticeTiling); 
// tess-tui --dual-overlay flag default off with named refusals (non-dualizable card class, degenerate dual, --decoration conflict, --medallion-weave reject), --mirror/--highlight-supertiles compose per-group, self-dual square emits a stderr note (never an error) and still renders both groups, success line gains the +N dual count; 
// M209 usage pins extended (flag set + defaults + --decoration exclusion); 
// USAGE.md --dual-overlay row; 
// tests: off-state CLI byte-identity + library equality, on-state two-group census with per-group fill/path counts == tile counts (kuniform-dual-p6m machine dual, tetrakis-square Laves, hexagon regular), ih27 named-refusal e2e (no partial SVG written), mirror composition census, self-dual note; 
// core 115 -> 116, tui 95 -> 101; 
// registry unchanged); 
// M214 = D3 islamic reorg phases 1+2 (fast tier; 
// registry unchanged, built-ins 169, memberships 188, per-tab vec unchanged) — docs/families/islamic.md catalog re-grouped into the review's four sections IN ORDER (classic compositions 5: star-cross/hexagram/khatam-girih/dodecagon-hexagram-honeycomb/girih-w85; 
// girih tiles 8: girih-shesh-band + girih-star-cross + the 4 girih prototiles bowtie/decagon/pentagon/rhombus + the two Darb-i Imam cards girih-quasiperiodic/girih-decagon-patch kept as their 3-col table; 
// Hankin constructions 15; 
// najm templates 3) with the 4 Andritz σ-frame-walk cards kept at the tail under their own heading + one line noting they are substitution-frame walks outside the four sections; 
// catalog ROW text byte-identical (0 diffs across all 35 rows, verified against a pre-edit backup; 
// H1s/metadata/Implemented-heading/Per-tiling-documents list untouched); 
// families/islamic.rs register() slice reordered to MATCH the doc section order (STEP-0 verified: browse.rs has NO Islamic sort arm — section_key() returns "" for non-Wallpaper tabs and the GUI ui.rs mirrors that, so within-tab display order = register order); 
// contentful moves: girih-shesh-band (was strapwork-grouped) + the 4 girih prototiles (were at the tail after najm) into the contiguous girih block, najm pair re-ordered per the recon; 
// same 35 call targets verified by multiset comparison; 
// NO new section_key field (deliberately deferred — the Laves-split memo recommends the section-key HEADER mechanism as a separate additive decision), no sub-family split, no cross-family moves, lattice_tilings()/IDS/classification arms untouched; 
// guards green: family_docs_match_registrations, tiling_docs_match_registry, family_census_matches, readme_matches_registry, registry_groups_are_complete_and_canonically_ordered, tui 101 (Islamic 29 primary pin), gui 41); 
// M215 = USER-REPORTED Shape-mode classification fix + Browse preview color-mode selector (strong tier; 
// registry unchanged, built-ins 169, memberships 188, mode count 10) — ITEM 1 root cause: paint::shape_class was min(n-3,7) PURE VERTEX COUNT (both decision sites paint::tile_rgb + raster::color_index route through it) so every quad painted one tone — pre-edit registry census found 42 COLLAPSED tilings (ammann-beenker square+45°-rhombus same tone — the user's report, penrose-pentagon 4->1, glb-binary-n7 3->1, alcove-cut-grid 3->1, girih-14-fold 7->3, girih-star-cross 536->8); 
// fix: paint::shape_signature(poly) — canonical representative of the polygon's SIMILARITY CLASS (dedupe + iterative collinear mid-side merge at 1e-9 cross-tol so herringbone_45-style split-side dominoes merge with plain ones; 
// reflex-aware interior angles via signed turn × winding from signed area; 
// edge lengths normalized by the POST-MERGE maximum — subdivision-invariant, a raw-mean mis-split monohedral pentagon-14 into 3 classes; 
// 1e-6 quantize; 
// lexicographic min over all 2n dihedral traversals — invariant to rotation/translation/scale/MIRROR/vertex order) folded into the 8 palette slots by a constraint-solved 48-weight SHAPE_SLOT_WEIGHTS vector (walkSAT against the registry's 332 co-occurrence pairs — generic hashing PROVABLY insufficient: FNV-1a collided in 45 tilings, splitmix64 in 19, star-cross among them) — 0 collisions across all 168 injectable tilings, girih-star-cross (536 genuine similarity classes from per-instance girih straps) catalogued as the sole over-capacity exception (all 8 tones); 
// 42/42 fixed — color-class count == distinct geometric class count pinned on EVERY tiling (new tess-tilings/tests/shape_separation.rs, 4 tests: real-geometry AB square-vs-rhombus split, rotate/scale/mirror invariance on real tiles, full-registry injectivity sweep with the closed over-capacity list, the exact 42-entry (id, old, new) COLLAPSED table); 
// M192 invariant held — the 9 other modes byte-identical across all 169 built-ins (per-tiling FNV of tile_rgb sequences AND raster pixel buffers, pre vs post, 0 diffs); 
// ITEM 2 preview-tab exposure: GuiApp.preview_mode: Option<ColorMode> override (None = per-tiling default = historical behavior) with ONE funnel set_preview_mode driving app.color_mode in lockstep (Browse<->Render bidirectional sync) and clearing the card-texture cache on real changes; 
// both selectors draw through one shared mode_selector_row (the Browse variant adds a default reset label — 11-vs-10 options pinned); 
// all GUI selection paths funnel through select_id_synced (explicit override re-applied after select_id); 
// card_key gains the effective mode (id|params|mode|WxH, the |WxH suffix kept for size pruning); 
// canvas RenderKey deliberately UNCHANGED (the existing canvas_cache pin confirms mode-only changes keep it identical — recolor is live at paint time); 
// 4 new headless GUI tests including real egui click injection (press+release on recorded rects driving shape->role->default with canvas-mode assertions); 
// TUI gap CONFIRMED report-only (tess-tui thumb.rs:156 pins grid thumbnails to default_color_mode().preview_mode() — mirror-the-GUI-band follow-up queued for when main.rs frees); 
// stale view.rs Shape doc-comment updated by the orchestrator (strong flagged it a forbidden surface); 
// core 116 -> 122 (live gate count — the tier's report said 121; 
// the gate census is authoritative), gui 41 -> 45, tui 101 unchanged, tilings +4 integration (shape_separation); 
// registry unchanged); 
// M216 = user-review C5 wallpaper symmetry overlay (worker tier; 
// registry unchanged, built-ins 169, memberships 188) — commit d91a593 REBASED onto the M215 tip by the worker (11 conflict hunks: svg.rs ×5 keeping the C2 helper era — svg_scaffold/svg_body/svg_walls/svg_close — and main.rs ×6 keeping all three existing export flags' arms) then picked as 261f689; 
// tess-core/src/symmetry/overlay.rs NEW (1107 lines): derive_overlay(tiles, group, periodic, region) -> SymmetryOverlay{cell, centers, mirrors, glides, scale} — coset-rep authority contract (only the interior rep certified; 
// lattice translates drawn without re-certification; 
// a candidate is a true site iff its whole coset is), certification requires >= 4 tested sites in a non-collinear star, glide drawn only where the pure-mirror test fails; 
// svg.rs pub render_svg_with_walls_overlay(tiles, bbox, mode, walls, highlight_supertiles, mirror, overlay: Option<&SymmetryOverlay>) threading the M213 helper era, overlay appended as <g data-symmetry-overlay="true"> after the walls with 4 accent consts (OVERLAY_CELL_GOLD 0xFFC107, OVERLAY_ROT_ROSE 0xF43F5E, OVERLAY_MIRROR_GREEN 0x10B981, OVERLAY_GLIDE_CYAN 0x22D3EE); 
// legacy render_svg_with_walls_highlight + _mirrored keep their exact 5-param signatures and delegate with (mirror, None) — the M205 byte-identity contract pinned; 
// the old private render_svg_core retired; 
// tess-tui --symmetry-overlay flag (default off) with named x--decoration conflict; 
// aperiodic = byte-for-byte no-op, p1 = cell-only; 
// export dispatch collapsed to ONE arm calling the new entry (the old separate --mirror arm retired — mirror now composes through the overlay entry); 
// deliberate design: NO --dual-overlay x --symmetry-overlay named conflict (the overlay is not a parameter of the dual entry — the --medallion-weave precedent, named limitations only where flags actually compose); 
// USAGE.md --symmetry-overlay row + M209 usage pins extended in place (expected token set 18, parse case, 4-flag xdecoration loop, defaults block); 
// tests: overlay certification battery in-crate + wallpaper_overlay_export integration battery (invariants + certification), the two pre-existing C5 TUI tests green against the merged code; 
// core 122 -> 130, tui 101 -> 103, gui 45, tilings +2 integration; 
// registry unchanged); 
// M217 = TUI browse-grid preview-mode selector (fast tier; 
// registry unchanged, built-ins 169, memberships 188, mode count 10) — commit c3364b9 (2 files thumb.rs + app_ui.rs, +315/-43), picked cleanly as 1dc7925; 
// closes the TUI half of the M215 preview-tab request (thumb.rs:156 pinned grid thumbs to default_color_mode().preview_mode() with no selector): Tui-local Option<ColorMode> preview_mode override (None = per-tiling default = historical behavior), keybindings c = cycle (starts from the effective resolved mode) + d = reset in BOTH Browse and Render — search mode unaffected (plain c types into the query, Ctrl+C still quits), main.rs untouched (dispatch fully in app_ui.rs handle_key); 
// SYNCED funnel verdict: Tui::set_preview_mode drives the override AND app.color_mode in lockstep (the M215 GUI single-funnel pattern transplanted — grid state and canvas can never disagree), select_id_synced wrapper re-applies the override after select_id's mode reset (open_render + walk), Esc back to Browse keeps it; 
// CardCache key gains the resolved mode ({id}|{params_key}|{mode.label()}|{w}x{h}) — real change regenerates lazily, no-op is a pointer-identical hit, no cache clearing, dirty set only on a real override change; 
// status bars surface the affordance (Browse: c/d preview-mode + mode {label} while overridden; 
// Render: c/d color cycle/reset); 
// tests: 5 new app_ui pins (browse_cycle_key_sets_override_and_dirties, browse_reset_key_clears_override_and_is_noop_when_already_default, cycle_from_raw_override_resumes_at_the_next_mode, override_survives_open_render_and_walk, render_keys_share_the_grid_funnel_and_stay_in_sync) + thumb card_cache_key_sensitive_to_mode; 
// tui 103 -> 109; 
// USAGE.md GUI-card cache-key phrase synced to (id, params, mode, size) by the orchestrator (stale since M215's card_key change); 
// core 130, gui 45, tilings untouched; 
// registry unchanged); 
// M218 = Laves tab within-tab section headers per memo option (d) (fast tier; 
// registry unchanged, built-ins 169, memberships 188, per-tab vec unchanged) — commit 488f2cb (2 files, +251/-36) picked as 6d381d0; 
// browse.rs section_key extended Wallpaper-only → Wallpaper + Laves (Wallpaper arm byte-identical) with private laves_section_key id-free from DECLARED fields — rank-1 && dual_of: None → "isohedral variants", rank 0/1 otherwise → "self-dual regulars & Catalan duals", rank 2 → "2-uniform duals", no declared rank → no header; 
// DEVIATION from the memo draft recorded: the draft's isohedral: Some(_) predicate would misfile cairo/floret (their isohedral: Some(1) is the k-isohedral CLASS of those Laves primaries) into the IH band — the shipped predicate dual_of: None && laves_rank == Some(1) keys exactly the 5 IH realizations; 
// 3 contiguous runs 11/5/20 confirmed by a real-registry probe + 2 new tests mirroring the Wallpaper section precedents (keys-follow-facts, keys-first-appearance-order, exact 36-card fixture counts 5/11/20); 
// tess-gui ui.rs doc comments ONLY — the render path was already generic over section_key (sectionize), Laves headers render with zero new GUI logic; 
// core 130 → 132, tui untouched-green, gui 45; 
// registry unchanged); 
// M219 = user-review A4 star-cross-8-2 — the classical {8/2} two-square star-and-cross (strong tier; 
// Islamic 35 -> 36, built-ins 169 -> 170, memberships 188 -> 189, per-tab idx6 29 -> 30; 
// NOT a LatticeTiling — direct Tiling impl, no culling-test line needed) — commit dcdca57 (5 files, +766/-6) picked as 0cf3c26; 
// the user decision "implement both" ships the {8/2} classical variant as a NEW sibling card while star-cross {8/3} stays COMPLETELY untouched; 
// geometry: exact Q(√2) stdlib battery over an 8×8 patch / 128 tiles — per-cell area sum − |det| = 0 EXACTLY (star 2−√2, cross √2−1), all 32 prototile edges (√2−1)/2 (edge² = (3−2√2)/4), interior-edge valence 2 (900 interior / 248 patch-boundary, 85 core tiles fully paired), 264 interior vertices all sum 360° with figures 90.90.90.90 (×40) / 90.270 (×64) / 135.225 (×160), 24336 shifted-irrational coverage samples 0 mismatches; 
// ROOT CAUSE resolved: the classical edge-to-edge reading is stars at lattice points at kissing radius ½ + crosses contained in each cell (arms reaching the four cell-edge midpoints) — at R = ½ the tips seal every channel so the complement is exactly the crosses (the suspected single-connected-complement only holds for R < ½); 
// module star_cross_8_2.rs mirrors zellige.rs (p4m/Square, rigid geometry → SIMILARITY_PARAMS only), register line directly after zellige::StarCrossTiling in the M214 classic-compositions order, classification arm star_type "{8/2}" with the explicit measured-ornamental-vs-exact comment; 
// {8/2}-vs-{8/3} DISCRIMINATOR pinned: notch/tip = √(2−√2) = 0.7653668647301796 lying exactly on skip-2 chords (0.07926 off nearest skip-3) vs {8/3}'s 0.5411961001461969; 
// shape_separation COLLAPSED census 42 → 43 — the new card is a genuine old-key collapse, ("star-cross-8-2", 1, 2) row added; 
// docs/tilings/star-cross-8-2.md (guard-format verified) + islamic.md row/link/heading 36; 
// orchestrator re-derived the 7 expected-red count pins (lib.rs registry_groups + metadata tokens, README ×4, INDEX, TAXONOMY, aperiodic.md, app_ui ×3, gui sweep) with the census comment trailing number 169 → 170; 
// tilings lib 1412 → 1419 (+7: 3 standard + star radical pins + cross pins + {8/2} discriminator + side-by-side comparison), core/tui/gui untouched by the feature); 
// M220 = default viewport center hook + golden-rhomboid/wis-12-fold overrides (fast tier; 
// registry unchanged, built-ins 170, memberships 189) — commit aa27f6e (8 files, +534/-6) picked as 6e7bc3f, amended to 5f338ac (the worker's commit message had guessed M216, corrected to the landing number); 
// Tiling::default_view_center() -> Option<(f64, f64)> PROVIDED method (default None) beside default_color_mode in tiling.rs — all pre-hook tilings byte-identical, Viewport::new keeps its zero default, the hook is never read at select_id (user pan/zoom preserved); 
// App::new seeds viewport.center from registry.first().default_view_center(); 
// reset_view re-seeds from self.tiling().default_view_center() (fallback Vec2::ZERO); 
// overrides in own module files ONLY: golden-rhomboid Some((5.14, 3.67)) — preview-scale center along the unbounded 60° wedge (no finite union exists), re-measured honestly 60×60 point-sampled UI coverage 0.1958 → 0.4947 (47 → 113 tiles), main view 0.1958/66 → 0.4475/141; 
// wis-12-fold Some((1.366, 0.00)) — 26-tile patch-union center (re-emission impossible at depth ≥ 2), coverage 0.1161 → 0.1189, all 26 tiles visible, main view stays 0.0467/26 (frame much wider than the patch — stated honestly); 
// tests: exact-value + recentered-frame coverage pins in each tiling's own default_view_center_tests module (incl. union-center verification for wis), integration tests/view_center_hook.rs (registry sweep — every non-overriding tiling keeps None — + headless App-state pins: App::new seeds for both real tilings, origin-centered path for others, reset_view re-seed, select_id preserves pan/zoom), 4 hook tests in tess-core app.rs, gui headless pin gui_app_new_seeds_viewport_from_default_view_center_hook via a fresh_gui_with(registry) variant mirroring fresh_gui(); 
// docs: both M212 Presentation sections re-worded from deferred-follow-up to landed behavior with honestly measured coverage; 
// TUI thumbnails documented as deliberately origin-centered (thumb.rs untouched by design, --center flag semantics unchanged); 
// gui card_texture doc comment notes the deliberate identity-view divergence; 
// counts at tip: core 132 → 136 (+4 hook tests), gui 45 → 46, tilings lib 1419 → 1424 (+5 family-module tests), integration + view_center_hook (5 tests), tui 109 untouched-green; 
// registry unchanged); 
// M221 = TUI half of the Laves section-headers item (fast tier; 
// registry unchanged) — commit 2704016 (app_ui.rs only, +137/-12) picked as b53c776; 
// STEP-0 outcome (a): the TUI grid ALREADY renders section headers generically — plan_grid_rows consumes browse::section_key(tab.category, card) and emits a GridRow::Header row per maximal run of equal non-empty keys (the wallpaper-only catalog note reserved separately), render_card_grid paints them bold; 
// deliverable = CONTRACT PINS + doc comments (file header, GridRow, plan_grid_rows describe Wallpaper + Laves section runs, TUI marked section-key-logic-free): lves_grid_plan_surfaces_tess_core_section_keys (plan-level: Laves header rows == the distinct non-empty section_key values in first-appearance order, card-row integrity, zero Wallpaper catalog-note leak) + grid_paints_laves_cards_and_sections (painted-grid mirror of the Wallpaper precedent: first card name + thumbnails painted, no catalog leak, painted headers across a PgDn scroll-through equal the tess-core keys); 
// HONESTY note: written at base bf19ffa where the Laves keys were still empty (the pin asserted the contract headers == exactly what tess-core reports, zero headers) — at integration (M218 in ancestry) the pins assert the FULL 3-run contract 11/5/20 with zero TUI-side changes; 
// M217 preview-band pins re-derived live and green; 
// tui 109 → 111; 
// registry unchanged); 
// M222 = b2b4-recon hazard verification — raster index-space clamp (fast tier; 
// registry unchanged, built-ins 170, memberships 189) — commit 7e1d78c (3 files, +246/-6) picked as 457e2ff; 
// HAZARD 1 CONFIRMED (real panic, not theoretical): the GUI card path ui.rs card_texture passes the 8-entry identity palette [0..7] while color_index yields up to 8 for Metatile (proto % 9) and Level (1 + (level-1) % 8) — pre-fix panic captured "index out of bounds: the len is 8 but the index is 8" at raster.rs:194; 
// registry-wide 61s probe (temp file, deleted; 
// durable pin kept): 42 tilings produce Metatile index-8 tiles through the exact card pipeline (snub-trihexagonal, snub-square, pentagon-15, kisrhombille, kuniform-n1/n5/n8/n9/n13/n16/n17/n18/n19/n20, kuniform-dual-*, alcove-cut-grid, basketweave-3, khatam-girih, dodecagon-hexagram-honeycomb, girih-w85, girih-star-cross, pic-4-8-8, pic-3-6-3-6, pic-3-12-12, the hankin-* set, najm-63-motifs, hankin-hex-two-point, the hankin rosette/motif/transform cards, golden-bee Level) + golden-bee 1 tile at Level index-8; 
// FIX (raster.rs only): private palette_slot clamp helper class.min(palette.len()-1) routed at all 3 palette-index sites (:194 fast path, :227 foreground claim, :256 majority owner) — valid indices untouched, index 8 degrades deterministically to the last slot (documented degradation, NOT a wrong-color fix); 
// PINS: raster b2b4_hazard_metatile_index_8_clamps_instead_of_panicking + b2b4_hazard_level_index_8_clamps_instead_of_panicking (color_index == 8, raster ok, every pixel 7-or-BORDER, valid index 7 untouched) + tess-tilings integration tests/palette_index_reachability.rs (metatile_index_8_is_reachable_through_the_card_pipeline on snub-square/snub-trihexagonal/kuniform-n9/basketweave-3 + level_index_8_is_reachable_through_the_card_pipeline on golden-bee — small named subset, stable against registry growth); 
// HAZARD 2 CONFIRMED report-only (NOT fixed here — ui.rs production code forbidden in the verification band): ui.rs:1530 final per-pixel lookup hardcoded PALETTE[i] regardless of mode → card textures are mode-blind despite the M215/M217 mode-keyed regeneration (test-executed: card_texture_pixels_are_identical_across_same_index_space_modes — penrose card byte-identical RGBA across Pattern/Role/PatternGray with ≥2 distinct colors so non-vacuous — + contrast card_texture_pixel_bytes_differ_across_classification_modes, Pattern vs Shape differ, proving the drain/comparison live); 
// ROOT FIX routed to the B2+B4 Landing A scope (per-mode ramp selection before the pixel loop mirroring paint::tile_rgb's match; 
// either widen the card palette to 9 entries for Metatile/Level or keep the clamp and document); 
// counts at tip: core 136 → 138 (+2 clamp pins), gui 46 → 48 (+2 evidence pins), tilings integration + palette_index_reachability (2 tests), tui 111 untouched; 
// registry unchanged); 
// M223 = card thumbnails select the mode's own ramp — the b2b4-recon hazard-2 ROOT FIX pulled forward from Landing A into its own correctness landing (fast tier; 
// registry unchanged, built-ins 170, memberships 189, mode count 10) — commit 23f3db7 (2 files ui.rs + app_ui.rs, +129/-25) picked as 2e84adb (base = the M222 tip, clean pick); 
// the M222 ledger's "root fix routed to Landing A" is SUPERSEDED by this landing (Landing A's UI-routing item narrows accordingly); 
// WIDENING DECISION (the M222 open question, now resolved): pass the true mode-specific ramp as an identity Vec<u8> (one entry per ramp slot) instead of letting the M222 palette_slot clamp degrade index-8 tiles to slot 7 — 9-entry ramps (LEVEL_PALETTE, METATILE_PALETTE) now land index-8 tiles on their true slot-8 color; 
// the M222 clamp stays in raster.rs as a harmless safety net, untouched; 
// GUI card_texture (ui.rs): ramp selected ONCE per mode before the pixel loop mirroring paint::tile_rgb's match (the authority — same match shape): Gray/PatternGray/Role/Metatile/Orientation/Level → their ramps, Single/Pattern/Proto/Shape (+ the Single→Proto preview fallback) → the 8-entry rainbow; 
// identity palette passed to raster(), ramp[i] lookup in the loop; 
// CANVAS PATH UNTOUCHED (ui.rs tile_rgb — already mode-correct; 
// canvas_cache pins pass unmodified); 
// TUI parity: the browse-card call site (app_ui.rs get_or_generate) selects palette256 by the same match as the render canvas (the app_ui.rs L1145 authority) — thumb.rs needed NO change (generate_for already takes the palette param); 
// PINS re-derived: gui card_texture_pixels_differ_across_same_index_space_modes (renamed from ..._are_identical_...): pattern != role, pattern != pattern_gray (same seed%8 index space, different ramps), pattern == single (penrose seed == proto), ≥2-distinct non-vacuity kept; 
// contrast pin (Shape vs Pattern) unchanged assertions; 
// card_texture_rekeys_under_preview_mode_override + canvas_cache_* unmodified; 
// TUI new pin browse_card_pixels_differ_across_same_index_space_modes (app_ui.rs tests, card_rows helper, same differ/identical/non-vacuous assertions); 
// counts: gui 48 (pin swap, count unchanged), tui 111 → 112; 
// core 138+3, tilings 1424 untouched-green; 
// registry unchanged); 
// M224 = user-review E14 residual — tess-tui SVG export honors the tiling's declared default scale (fast tier; 
// registry unchanged, built-ins 170, memberships 189) — commit ef30b18 (crates/tess-tui/src/main.rs only, +145/-15) picked as 609915a; 
// RESIDUAL: the GUI has honored declared per-tiling scale defaults since M202 (ParamSet::default_for(specs) at App::new/select_id) but the export path hardcoded scale 1.0 (ExportArgs.scale: f64 default 1.0, SCALE_ID set unconditionally) — every SVG/CLI export of hirschhorn framed wrong (central rosette ~28% of frame height instead of filling it); 
// FIX: ExportArgs.scale: Option<f64> (flag absent = None), export resolution scale = a.scale.unwrap_or_else(|| params.get(SCALE_ID).and_then(as_f64).unwrap_or(1.0)) via the same ParamSet::default_for(specs) path the GUI uses, world_h = 20.0/scale.max(1e-9); 
// PRECEDENCE: explicit --scale > declared default > 1.0 (the 1.0 floor applies only when the tiling declares no SCALE_ID spec); 
// BRIEF-CORRECTION (named, not silently re-pinned): the dispatch brief's hirschhorn-only claim was FALSE — reconstructed live via registry.iter(): exactly FOUR tilings declare non-1.0 SCALE_ID defaults (glb-binary-n7 2.75, golden-bee 3.5, golden-triangle 3.5, hirschhorn 2.5), the fix is uniform over all four and pinned registry-wide; 
// HIRSCHHORN EVIDENCE (parsed SVG): frame 26.67×20.00 world units/440 tiles → 10.67×8.00/16 tiles, rosette central-union height fraction 0.284 → 1.157 (rosette fills the frame); 
// OFF-STATE BYTE-IDENTITY md5-pinned: square/girih-14-fold/wis-12-fold/golden-rhomboid (declared 1.0) exports byte-identical pre/post; 
// the other three declared-scale tilings differ as intended (glb-binary-n7 tile count 11607 → 796 at its declared 2.75); 
// M202 CONTRACT CHANGE NAMED: the M202 "svg export scale forced 1.0 untouched" contract is deliberately changed by this landing; 
// PINS: usage_export_defaults_match_doc re-derived (asserts defaults.scale.is_none() + --scale 2.0 records Some(2.0) verbatim — no longer parses the doc's stale 1.0 cell) + NEW usage_scale_resolution_fallback_matches_doc (registry-wide four-tiling sorted set + live exports: hirschhorn default → 8.0-unit frame; 
// --scale 1.0 → 20.0 explicit-wins; 
// --scale 2.5 byte-identical to default; 
// square declared-1.0 → 20.0 unaffected) + usage_scale_world_units_claim_matches_export untouched-green (square still 20.00-unit frame); 
// USAGE.md --scale row folded by the orchestrator in this ledger commit (declared-scale default, explicit wins, world-units claim retained for declared-1.0 tilings); 
// counts: tui 112 → 113 (+1 pin; 
// the worker's worktree base was the pre-M223 e43179b where it measured 111+1), gui 48 / core 138+3 / tilings 1424 untouched-green; 
// registry unchanged); 
// M225 = user-review E16 remainder (a) — fractalizing-3-12-12 per-tiling depth param (fast tier; 
// registry unchanged, built-ins 170, memberships 189, fractalizing stays ONE card) — commit a05b5b7 (fractalizing.rs only, +267/-3) picked as 7329c18; 
// PARAM: pub DEPTH_ID ParamId + PARAMS [ParamSpec; 
// 3] = scale 1.0 / rotation / depth Int 0..=16 step 1 default 0 appended last (the M184/M210 golden-bee idiom — glb-binary-n7's VIEW_BUDGET untouched, fractalizing has no budget const), params() now returns &PARAMS; 
// generate(): depth ≠ 0 → validate 1..=16 else the named refusal "unsupported depth — must be 0 (auto) or 1..=16" (17 and −1 pinned verbatim) → generate_forced; 
// depth 0 → the unchanged view-anchored auto rule, BYTE-IDENTICAL pinned tile-for-tile (proto + aabb) — DEFAULT STAYS 0 (fractalizing is plane-filling/unbounded, so unlike golden-bee's bounded patch there is no D_PRESENT floor; 
// the auto rule reads as a legitimate user choice); 
// CEILING N=16 = the module's pre-existing STEP_CAP reused (no new constant): level 16 child edge p^-15 ≈ 2.6e-9 plane units (honest float-horizon; 
// the per-view binding constraint is the TILE BUDGET not the spec — at the 4×4 window depths 5-16 exceed MAX_TILES and refuse with the SAME named "too many tiles" pre-guard the auto path uses, never a silent snap); 
// PER-DEPTH COUNTS (programmatic): 4×4 window auto/0/1 = 25 tiles (auto lands on depth-1 at diag 5.66 < SPAN0 6.0), 2 = 117, 3 = 1,389, 4 = 18,085 (≈p² per level), 5+ refusal; 
// 3×3 pin window 21/73/781/10,245; 
// default UI window 187 tiles coverage 1.000 UNCHANGED (default path untouched); 
// TESTS +7: depth_spec_pins_int_appended_last, depth_refusal_names_exact_bounds, depth_zero_is_default_and_pin_changes_output, depth_param_tile_counts_grow_per_level, depth_param_pre_guard_refuses_oversized_pins, depth_param_ui_window_fills_frame, depth_param_nested_view_contains_base_tiles; 
// the M210 grep pin card_note_states_zoom_hierarchy_and_level_mode_uniformity green UNCHANGED (anchor text untouched); 
// level0_seed_is_uniform_3_12_12's lost #[test] attribute restored byte-identical to HEAD (no net semantic change; 
// module 7 → 14 tests); 
// ORCHESTRATOR FOLDS in the ledger cycle: (1) the pre-existing STEP_CAP comment erratum — "p^-16 ~ 7e-9" corrected to ~7.06e-10 (the module's own p^{1−d} formula; 
// worker-flagged, 1-line commit), (2) docs/tilings/fractalizing-3-12-12.md §Hierarchy visibility extended — the hierarchy is now also DIRECTLY selectable via the depth param (pin the level outright instead of zooming to reveal it); 
// counts: tilings lib 1424 → 1431 (+7), tui 113 / gui 48 / core 138+3 untouched-green; 
// registry unchanged); 
// M226 = user-review C1 — 2-uniform export vertex-figure-class orbit dots (--vertex-orbits) (worker tier; 
// registry unchanged, built-ins 170, memberships 189) — commit 47c7c2d (5 files, +1251/-2: tess-core svg/orbits.rs NEW + svg.rs +345 + tess-tui main.rs +214 + USAGE row + tests/vertex_orbits_export.rs NEW) picked as 3b62a9d CLEAN despite M224's main.rs edits in ancestry (disjoint hunks auto-merged); 
// DERIVATION (tess-core, on emitted geometry — the recon's translation-orbits Q5 verdict SUPERSEDED: translation orbits (7 sites on p6m) are not the review's two figure classes; 
// derivation moved to tess-core, no tess-tilings production change): vertex_orbits(&[Tile]) -> Vec<VertexOrbit> — dedup by 1e-6 quantized key (census precedent), one interior wedge per incident tile (interior side from signed area), completeness = wedge spans sum to 2π ± 1e-3 AND no cyclic gap > 1e-3 (boundary/T-junction vertices honestly excluded), figure key = dihedral lex-smallest rotation of side counts (numeric lex before dot-join so 4.6.12 stays canonical), BTreeMap lexicographic orbit order, points (x,y)-sorted; 
// RENDER (svg.rs): ORBIT_A 0xEC4899 pink / ORBIT_B 0xA3E635 lime, new entry render_svg_with_walls_orbits threading the C5 shared helpers, <g data-vertex-orbits="true"> appended AFTER the symmetry overlay, orbits None/Some(&[]) byte-identical to the C5 entry (golden-pinned), mirror reflects each dot, 5 new unit tests; 
// CLI (main.rs): --vertex-orbits default off, NAMED CONFLICTS with --decoration and --dual-overlay (each error names both flags), composes with --mirror/--highlight-supertiles/--symmetry-overlay, works aperiodically (penrose-p1), 2 M209 usage-pin tests extended in place + 2 new per-flag tests, USAGE row folded in the feature commit per C2 precedent; 
// BATTERY: tests/vertex_orbits_export.rs — 20-card Two-Uniform set (family-tag discovery, NOT k==2) with an independent verifier: two classes per card, per-class dot census, positions element-wise at 2e-4 after 1e-3 coarse sort, both accent fills, off/on byte identity, declared vertex_config == derived figures (0 unparseable configs); 
// counts: core 138 → 143 (+5), tui 113 → 115 (+2), tilings lib 1431 unchanged + integration + vertex_orbits_export (20-card battery), gui 48 untouched; 
// registry unchanged); 
// M227 = user-review F1+F3 v1 — Render bottom-panel detail view, four parts + Islamic parameters block (fast tier; 
// registry unchanged, built-ins 170, memberships 189) — commit 75f182e (ui.rs only, +431) picked as de58b1a clean; 
// PART 1 prototiles/tile-set/vertex-config from selected_class() (honest emptiness — "not declared" over invention); 
// PART 2 source/year only when declared (currently girih-decagon-patch only — Lu & Steinhardt 2007) + per-tiling doc path via the single tiling_doc_path helper; 
// PART 3 parameter-count reference (the draw_params sliders remain the only edit surface — no parallel control); 
// PART 4 substitution-depth stepper for depth-kind specs — predicate is_depth_param = ParamKind::Int && id == "depth" (no ParamKind::Depth exists in tess-core), −/+ clicks write through spec.step_by + app.set_param_value — the SAME funnel as draw_params, edge-pinned values return false (grid-snapped/clamped) — composes with the M225 fractalizing DEPTH_ID automatically (named "depth", Int kind); 
// F3 BLOCK (islamic cards only): section label from the static ISLAMIC_SECTION_TABLE (36 ids → §1 Classic 6 / §2 Girih 8 / §3 Hankin 15 / §4 Najm 3 / Andritz 4 — derived from the M214 doc structure, not runtime-parsed) held honest by islamic_section_table_covers_the_registry (partitions the live registry exactly — the D3 reconciliation surface when the doc taxonomy changes); 
// θK/δ verbatim from contact_angle when declared (12 of 36 arms); 
// family-doc CROSS-LINK (never duplicates PART 2); 
// panel always-on inside the existing params panel — no new RenderKey/toggle/state (the recon's verdict honored); 
// PINS +8 (part1/part2 known-card, source+islamic block for girih-decagon-patch, part3 reference, real headless stepper click advancing the depth param via the shared funnel, golden-bee stepper present, pic-4-8-8 θK/δ verbatim, hexagram honest-omission, the registry-covering table pin); 
// E13 follow-up now trivial (one tiling_doc_path edit); 
// counts: gui 48 → 56 (+8), core 143+3 / tui 115 / tilings 1431 untouched-green; 
// registry unchanged); 
// M228 = §22e Stage-2 items 3+4 — 22e motif record layer on ammann-beenker + penrose + --motif CLI (strong tier; 
// registry unchanged, built-ins 170, memberships 189) — commit a8aece7 (7 files, +1057/-12) picked as 7d529bc (base was the pre-M220 5b9e287; 
// ONE conflict resolved by the orchestrator: the M209 usage flag-set pin — HEAD carried --vertex-orbits (M226), the worker side carried --motif, each asserting 19 against its own base; 
// resolved to the UNION (21 flags: 19 base + --vertex-orbits + --motif), the motif anchor row merged from the worker's side, the documented==expected oracle verified by the gates); 
// STOP DECISIONS (all recorded): (1) outline/figure-chords ONLY — the M211 monster-interior-motif deferral honored, record figure() IS the full ornament (AB star_figure(16,8): 8 unit diameters per vertex, double-listed 16 raw pairs; 
// Penrose star_figure(10,2): 10 chords M_i→M_{i+2} = two closed pentagons per vertex); 
// (2) Penrose record = Monster102 ({10/2}, the (10,3) rung — thin-rhomb 144° corners with separation 1/φ on the MID-EDGE axis ρ=(√5−1)/4) NOT Monster104 ((10,2) pins the vertex axis); 
// absorption labels AB = LandingIdentity Monster168 / Penrose = BoundaryInference Monster102; 
// (3) value-bearing --motif NAME with a single value 22e, unknown values refused at parse by name; 
// IMPL: medallion/motif22e.rs NEW (substrate_edge MEASURED not assumed — deviation 1: the Penrose patch edge is region-dependent 0.6305 on [−4,4]², refinement stops by a global scale rule, so the emitter measures and inflates medallions to apothem = edge/2 per diss §3.10.1's inflation law, scale covariance pinned; 
// placed_contacts record frame rotated so contact 0 → +x, the global contact grid 22.5°·k / 36°·k covers both substrates' edge directions; 
// figure_walls per-vertex emitter; 
// ab/penrose extra walls; 
// 7 unit tests); 
// weave.rs MedallionLayerSpec.motif gate field + 3-row table (M172 motif:None; 
// ammann-beenker + penrose rows both suppressed=&[] — virtual vertex-centered medallions; 
// motif_layer_spec/motif_carriers/fused_weave_motif/fused_weave + shared fuse; 
// wiring_with(…, None) for ungated rows only); 
// main.rs parse arm + named value refusal + gate set (--motif requires --strapwork, mutually exclusive with --medallion-weave, refused with --deform and --dual-overlay) + dispatch arm with runtime carrier refusal naming tiling+carriers + doc block; 
// USAGE row folded in the feature commit; 
// DEVIATIONS (empirically corrected): Penrose thin rhombs are SEED 1 not seed 0 as the recon note said (proven by diag² = (3−√5)/2 vs the (5+√5)/2 class, drift 1e-14); 
// determinism: byte-identity-under-permutation replaced by raw-chord-multiset permutation invariance + fused-map identity on the engine's 1e-6 SegKey grid (drift < 1e-12) — chord layers legitimately order-dependent on surviving endpoint bits, documented in fuse_layers; 
// PINS: off-state byte identity (fused_weave == walls on both carriers); 
// AB 16 raw/vertex → dedup 8/vertex, 365 verts pinned, all diameters length e centered on vertices, rhomb diag² = 2±√2·e² (192 rhombi); 
// Penrose 10 chords/vertex = e·sin36° subtending exactly 72° (cos = (√5−1)/4); 
// full chord-coverage span walk of the fused network; 
// fused censuses δ=45 AB (18,136 walls, stats 2624-0-1256-5025, 3880 odd-degree) / δ=36 Penrose (13,606 walls, 354 odd-degree); 
// SVG <line> census == wall count; 
// HONEST GATE TRUTH: fill/interlace/outline-interlace fail NAMED with exact counts at every probed δ — no classic angle closes either fused weave (the M172 documented-blocker shape); 
// CLI e2e: parsed line censuses (Penrose 196,921 vs 23,301 off; 
// AB 45,330 vs 7,304) + all six refusals emit exactly their named errors; 
// counts: tilings lib 1431 → 1438 (+7), integration + medallion_22e (10 tests) + medallion_m172 updated (table 1→3 + motif_carriers pin), tui 115 → 116 (+usage_motif_gates_match_doc), core 143+3 / gui 56 untouched-green; 
// registry unchanged); 
// M229 = user-review E13 — citations move to the detail view (fast tier; 
// registry unchanged, built-ins 170, memberships 189) — commit 257c08d (crates/tess-gui/src/ui.rs only, +244) picked as 39952d4 CLEAN; 
// THE MOVE: card line-2 summaries no longer carry the citation segment — tess-core browse.rs summary_line/attr_lines UNTOUCHED (the segment is still composed there); 
// the GUI strips it at draw time via two module-level helpers: citation_segment(card) recomposes the segment by the SAME rules as summary_line ({source} {year} / {source} / {year}, trimmed, skipped when the name echoes it, None when the card declares no citation) and strip_citation(summary, citation) exact-match filters the " · "-joined segments (the citation is the only segment that can equal that string; 
// an empty result falls back to the description fragment — the treatment an empty summary already gets); 
// draw_card strips before deriving desc; 
// the detail view PART 2 was ALREADY the citation home (M227: source: {source} ({year}) + doc path + F3 block) — all 8 F1+F3 pins stayed green with ZERO re-derivation; 
// SCOPE HONESTY: the About overlay's static attributions (Kaplan/Tactile, Jeandel-Rao) deliberately NOT moved (app-level credits, not per-tiling citations); 
// tess-tui untouched (E13 is the GUI's half — the TUI card line keeps its citation; 
// no TUI detail view exists to move it to); 
// tiling_doc_path unchanged (single call site = detail view PART 2); 
// PINS +7 (citation_segment builds the source+year pair; 
// source-only/year-only/absent; 
// blank-source None; 
// name-echo skip; 
// strip drops ONLY the citation segment; 
// card summary keeps the other segments; 
// headless 3-pass grid pass — girih-decagon-patch paints NO citation on its card while the same gui's detail view still paints source: Lu & Steinhardt (2007)); 
// counts: gui 56 → 63 (+7), core 143+3 / tui 116 / tilings 1438 untouched-green; 
// registry unchanged); 
// M230 = D3 islamic section-key mechanism — the M214-DEFERRED half (worker tier; 
// registry unchanged, built-ins 170, memberships 189) — commit 5aaade8 (crates/tess-core/src/browse.rs + crates/tess-gui/src/ui.rs + crates/tess-tui/src/app_ui.rs, +497/−86) picked as 04864a0 CLEAN; 
// THE MECHANISM: new pub fn islamic_section_key(card: &CardMeta) -> &'static str in tess-core browse.rs — id-free, derived from DECLARED facts: a [p,q]-bracket base_tiling guard runs FIRST (→ §4 najm) over a match on method (girih/Darb-i-Imam → §2 girih tiles; 
// Hankin/Kaplan constructions → §3; 
// "Najm template" → §4; 
// "σ-frame walk" → the Andritz heading; 
// everything else → §1 classic residual, which catches the method-less hexagram); 
// THREADING CHOICE: a card-only entry point, because the M227 F3 block must section all 36 family members incl. the 6 off-tab primaries (a section_key(tab,…) Islamic arm alone would hit the _ => "" fallback for Quasiperiodic/Nonperiodic cards) — section_key gains a TilingCategory::Islamic arm that DELEGATES to it, so grid header and F3 label can never drift (M218 honesty); 
// ui.rs: the static ISLAMIC_SECTION_TABLE (36 rows) + islamic_section_label DELETED, the F3 block calls browse::islamic_section_key through a new selected_card() helper (CardMeta is Copy), print line byte-identical; 
// pin islamic_section_table_covers_the_registry reshaped 1:1 → islamic_section_keys_partition_the_registry (live-registry full-family 6/8/15/3/4 via the derivation + on-tab 6/6/15/3 via the tab walk + browse-model ids == live ids); 
// app_ui.rs pins only: islamic_grid_plan_surfaces_tess_core_section_keys (plan headers == distinct non-empty keys in first-appearance order == the 4 §-labels; 
// mirrors the M221 Laves plan pin); 
// ZERO classification edits (hexagram resolves via the §1 residual — no method string touched) and ZERO render-code changes (plan_grid_rows/sectionize were already generic — M218/M221 machinery); 
// both UIs now draw the four §-headers on the Islamic tab; 
// counts: core 143 → 146 (+3: section_keys_follow_islamic_declared_facts, islamic_family_partition_counts, islamic_section_keys_appear_in_first_appearance_order), tui 116 → 117 (+plan pin), gui 63 unchanged (reshaped pin 1:1), tilings lib 1438 untouched; 
// M231 = Landing A — the B2 Tile family/reflected contract + the per-family palette rule (strong tier; 
// registry unchanged, built-ins 170, memberships 189, mode count 10) — commit 839cc4a (70 files, +923/−113: tess-core tiling.rs/paint.rs/raster.rs/svg.rs + ~60 tess-tilings emit-site files + 3 new census test files; 
// ZERO UI-crate edits — the D3 brief's verification verdict held: M222/M223 already satisfy spec §2.3's routing items) picked onto the M230 tip as 6d725c6 and ORCHESTRATOR-AMENDED AT PICK → 79f6047: mirror_tiles reflected semantics corrected from the worker's set-true to the FLIP (!t.reflected) — a mirror adds one y-axis reflection to each placement per the field's own definition, so the pass must be an involution on the flag (canonical ↔ reflected); 
// set-true is correct only while every input is false, which Landing B's Hat tagging (reflected: h.refl) would break the same day it lands; 
// pin renamed mirror_tiles_forwards_family_and_sets_reflected → mirror_tiles_forwards_family_and_flips_reflected with an added involution case (true→false) + the survival-census comment updated (core re-verified green, check 0 warnings); 
// THE CONTRACT: closed FamilyTag enum (None default, NOT u8 — exhaustive match; 
// doc comment states it is NOT the taxonomy category) with None/Penrose/Andritz/Uniform/TwoUniform/Isohedral/Hat/Turtle/Spectre — the D1 Isohedral fold-in per the B1 memo (1 variant + the instance.rs emit site, byte-identity preserved because no rule arm reads Isohedral yet); 
// Tile gains family + reflected, written EXPLICITLY at all 96 literal sites (60 production + 38 test — no Default derive, M201 level precedent); 
// TAGGED = 44 cards: 4 Penrose + 4 Andritz at emit sites, 11 Uniform + 20 TwoUniform via a category match inside the single lattice.rs emitter (the kuniform duals stay untagged — they live in Laves per the spec's own census note, and Laves is outside the rule's both-tabs scope), 5 Isohedral identity-only; 
// Hat/Turtle/Spectre enum variants exist but their sites stay None/false (Landing B); 
// THE RULE: paint::family_slot as single source of truth consulted by tile_rgb AND raster::color_index (M192 sync), overriding ONLY Pattern/Proto/Role/Metatile for tagged tiles, slots < 8, no new ColorMode (view.rs untouched, ALL stays 10); 
// SLOT TABLES (D7 design decisions, recorded): Uniform polygon-type map triangle→7 square→5 hexagon→3 octagon→1 dodecagon→0 — the D6 union census = 5 ≤ 8, and shape_class ALONE is non-injective (the family tag disambiguates); 
// Penrose keyed (proto, vertex-count) with golden-triangle/gnomon keyed on shape (similarity-identical half-shapes across penrose/penrose_p2 — a test-driven fix), P1 diamond = thin rhomb → one color; 
// Andritz 0→6 1→3 2→2; 
// BYTE-IDENTITY GATE: 1700 cells (170 cards × 10 modes, rgb + raster FNV-1a/64) = 0 violations — changes confined to exactly the 39 rule-bearing cards × 4 identity modes (156 cells); 
// 126 untagged + 5 Isohedral byte-identical in all 10 modes; 
// 9 new census pins in tess-tilings/tests/{family_tag_survival_census,polygon_type_census,per_family_palette_census}.rs (tag survival incl. the exact 44-card list, polygon-type union, per-family functional palette, thin-rhomb cross-card, raster/tile_rgb sync, identity-modes-only); 
// counts at the pick tip: core 146 → 147 (+1 mirror pin), tui 117 / gui 63 / tilings lib 1438 untouched-green (the 9 census tests are integration-side); 
// registry unchanged); 
// M232 = Say-awen 21-fold substitution design — the §23i Tier-2 implementation-ready spec (frontier tier; 
// docs-only — new docs/sayawen-21-substitution-design.md 776 lines picked verbatim from e3b0ce4 + an orchestrator §8.4 census note re-anchoring the base-relative deltas 165→166 / 186→187 to the current 170→171 / 189→190; 
// canonical text-exact: T_{n,k} defs / leg+base replications / boundary convention / KSK criterion naming σ₂₁(T₂₁,₃) / M₂₁ with p₂₁ = −(x²−1)(x³+2x²−x−1)·g₂₁, g₂₁ non-Pisot, μ₂₁ = 1/s₁₀ ≈ 6.69075 / coordinate tables length-algebra-only; 
// interiors DERIVED + spike-certified via the two-family rhomb attachment algebra — 40 attachment geometries per pending edge, apex rule (t%2==0)==(fam==0), 200/200 checks, single-family enumeration proven a half-coverage trap (battery B7); 
// rows: k=1/2/10 exhausted-certified (k=2 → exactly 15 unique dissections, one N, one rhomb fill, 5 boundary-order triples, Stage-C ALL OK ×15), k=9 EXHAUSTIVE NEGATIVE (158,107 nodes, 931 dead ends, 0 solutions — no rhomb-pair dissection exists in the vocabulary, so the vocabulary itself binds), k=3/8 honestly cap-bounded (400,001 nodes, 0 solutions, best fill ≈115.2 / ≈106.0 of 153.772), k=4..7 open at the quantified wall |P₄| > 4·10⁶ (exact pairing d_k = d_{11−k}: (2,9)=78,379 and (3,8)=2,144,466 build, (4,7)/(5,6) do not); 
// inflation σ₂₁: T ↦ μ₂₁·T with count matrix N certified row-wise, exact area closure N·a = μ₂₁²·a in K₂₁; 
// implementation spec at the M181 bar: per-prototile exact tables in Z[γ], engine contract = verbatim M183 §5 transfer + substitution additions, battery B1–B9 incl. the tie-arm unreachability assert citing the p=43 square-class certificate NOT a norm value, registry plan category Nonperiodic (deltas at implementation 170→171 / 189→190), D=8 verdict: ship on the 21-first path (K₂₁ transfers verbatim at D=6; 
// K₁₇ stays at its D=8 NON-QUALIFICATION wall); 
// verification Stage-A 64/64, geometry 16/16, family-algebra 200/200, T-junction replay 0 false positives, Stage-C rebuild ALL OK per certified row; 
// no registry change, no code, built-ins 170 / memberships 189 / mode count 10 unchanged); 
// registry unchanged))); 
// M233 = aperiodic family consumption / Landing B (strong tier; 
// registry unchanged, built-ins 170, memberships 189, mode count 10) — commit 4901c3d (11 files, +2139/−66; 
// hat/turtle/spectre emit-site tagging; 
// paint/raster/svg + tests; 
// survival census; 
// main.rs + app_ui.rs TUI; 
// ui.rs GUI; 
// USAGE +2 rows; 
// picked cleanly onto the D1–D20 corrections tip as 0660eed; 
// tagging: hats reflected:h.refl (the only genuine per-tile source), turtle/spectre reflected:false (FLIP baked into the levels; 
// whole-patch parity depth%2==1 the honest per-view fact), tagged 44 → 47 (APERIODIC hat/turtle/spectre); 
// --highlight-reflected: reflected_accent lighten(+140)/channel injective+disjoint per ramp, OFF byte-identical via tile_color, TUI twin reflected_palette_256 skipping BORDER/GAP/OUTLINE, family_slot gains NO aperiodic arm; 
// --large-tile-outline/-o: one data-large-tile-outline group after the Pass-2/M205 split, 0xFF7A1A at 2× grout, family-keyed — all hats + all spectres + turtle proto-0, empty membership emits nothing, M205 off-state golden green; 
// metatile_class family-keyed bands — Hat 0-3 legacy-equal / Spectre 4-7 / Turtle 8 / Mystic-Sigma companion hat buckets; 
// byte-identity 1698/1700 — exactly the turtle+spectre metatile cells moved, the hat cell legacy-equal by construction (the brief's exactly-3 predated the finalized bands — honest correction recorded); 
// canvas wiring both UIs — TUI f/o keys + status fragment, GUI render-bar checkboxes, thumbnails excluded by design (identity previews, pinned); 
// counts: core 147 → 164 (+17), tui 117 → 124 (+7), gui 63 → 64 (+1), tilings lib 1438 untouched + census integration 1 → 4; 
// flags 21 → 23 (canonical 20 → 22); 
// registry unchanged); 
// M234 = TUI browse status bar: live tab denominator + per-category state-array overflow fix (orchestrator micro; 
// registry unchanged, built-ins 170, memberships 189, mode count 10) — commit 6ae4adc (crates/tess-tui/src/app_ui.rs only; 
// the browse status denominator hardcoded tab {}/10 over 11 tabs — rendered tab 11/10 on the last tab — now tui.tabs.len(); 
// the new pin status_bar_tab_denominator_matches_the_tab_count exposed a crash-class second bug: cursors/scroll were [usize; 
// 10] (ten-category era) while TilingCategory::ALL (tess-core category.rs:80) has 11 entries and the struct contract indexes them by ALL position — the 11th tab (Tab-walk; 
// digit-jump 0 pins index 9) panicked highlighted_card() at cursors[10] during the status render, reachable in the shipping app; 
// both arrays and both init sites (new() + fresh_tui()) now sized from TilingCategory::ALL.len(); 
// tui 124 → 125 (+1 pin); 
// all other crates untouched; 
// flags unchanged 23/22; 
// digit-0-to-index-9 wart recorded in REVIEW.md, not fixed); 
// M235 = isohedral tile marks overlay / C4 (strong tier; 
// registry unchanged, built-ins 170, memberships 189, mode count 10) — commit 6ee7d72 (picked onto the M234 tip as e882d28; 
// 10 files, +1671/−5; 
// new families/isohedral/marks.rs +809 — aspect-class glyphs on the seed-pack aspect index (NA 1/4/3/4/4 for IH1/6/7/27/29) + edge-pair marks from the lifted adj quad + arrow direction from curves, all reads gated on FamilyTag::Isohedral via one helper, seed overload kept, no aspect field on Tile; 
// engine.rs adj lift ONLY, orbit_d gate kept; 
// svg.rs +429 — one data-tile-marks group after svg_walls, group order walls < marks < overlay < orbits, stroke 0.0090 at min side 3; 
// tiling.rs +12 — the shared Tiling::tile_marks hook; 
// main.rs +198 — --tile-marks, expected set 23 → 24 (canonical 22 → 23), USAGE +1 row; 
// app_ui.rs +50 — tile_marks field + m key + status fragment, NO raster arm (per-cell palette model, documented deviation, canvas cell-invariance pinned); 
// ui.rs +142 — render-bar checkbox + shared-hook canvas draw (pure append, deco_d drop-law mirrored); 
// off-state byte-identity vs the base binary: 13/13 default exports sha256-identical to a freshly built 2ba3d0a binary, 10/10 on-state exports strip the group back to the base bytes, None ≡ Some(&[]) ≡ legacy entry pinned through every layer incl. mirror; 
// on-state census: glyphs == tiles and per-edge pairs == tiles on every IH card; 
// reversal ratios match the group laws (0 reversed on p1/p3, both classes on pgg/p4g); 
// pick conflict: app_ui.rs tests region (M234 and C4 both inserted a test before twin256_for) — unioned, both kept; 
// counts: core 164 → 167, tilings lib 1438 → 1443, tui 125 → 128, gui 64 → 65; 
// flags 24/23; 
// registry unchanged); 
// M236 = docs-only micro-fix — USAGE-audit defect fold + stale-comment sweep (commit fec51e0; 
// README export-flag list +10 missing flags, USAGE render-mode key line mirrors the live c/d + f/o/m status string, USAGE GUI render-bar paragraph names the three overlay checkboxes, --scale default cell drops the stale 1.0 clause, TAXONOMY.md per-tab census Islamic 29→30 / Aperiodic 11→6 / Nonperiodic 13→18 — mixed-vintage drift found by the paragraph-sum check 188≠189, all eleven figures now match the registry_groups vec (sum 189), tess-gui/ui.rs:5 ten→eleven category tabs, lib.rs metadata-guard doc comment 169→170; 
// no code paths, no flags, no test deltas; 
// registry unchanged); 
// M237 = ColorMode::Orbit — the 11th color mode / B1 (strong tier; 
// worker commit 9217047 picked onto the M236 tip as 5b01776; 
// 10 files, +598/−33; 
// new tess-tilings/tests/orbit_mode_census.rs, +5 integration — orbit_class(tile) gated on FamilyTag::Isohedral returning the seed/aspect index (Some for IH cards, None otherwise), orbit_index folds via % 4, ORBIT_PALETTE 4-entry ramp (amber/jade/red/indigo), reflected-shade per-channel (3v+2)/4 through the svg mirror path only; 
// the full mode cascade per the B1 brief §5+§5a (ALL.len() 10→11, expected_modes, USAGE --mode row, ramps incl. TUI twin256 7→8 + palette256_orbit, GUI selector, all mode-scoped comments); 
// NO new flag (24/23 unchanged), no Tile field, registry unchanged (built-ins 170, memberships 189, mode count 10→11); 
// off-state FNV battery 10 modes × 170 cards = 0/1700 diffs (worker-session evidence, battery deleted pre-commit); 
// on-state orbit census: distinct orbits == engine NA (1/4/3/4/4 for IH1/6/7/27/29); 
// reflected-shade via mirror_tiles, Rec.709 luma drop ≥ 20; 
// counts: core 167→173, tilings lib 1443, tilings integration 59→64, tui 128, gui 65); 
// M238 = USAGE.md pinned into the tess-tui binary via include_str! / flake-class fix (fast tier; 
// worker commit 716788a picked onto the M237 tip as a8b45c4; 
// 1 file, +8/−11, tess-tui main.rs only — both usage_doc() definitions (cfg(test)-side) now include_str!("../../../docs/USAGE.md") instead of runtime fs::read_to_string — doc and compiled pins share one commit, closing the mid-suite doc/binary race observed once each in the M236 and M237 windows (root cause: .scratch/tui-flake/REPORT.md); 
// rebuild-on-doc-change demonstrated via cargo check --all-targets -p tess-tui — the include registers on the test target only, so bare cargo check under-demonstrates; 
// recorded remainder: thumb.rs doc_text stays a runtime read, safe because the include_str! recompile keeps doc and pins in lockstep; 
// NO flag/mode/census changes — counts identical: tui 128, core 173+3, tilings 1443+64, gui 65; 
// flags 24/23, registry unchanged); 
// M239 = G4+G5+G2a — GUI browse keyboard nav + user-specified viewport center (strong tier; 
// worker commit 1e2bb72 picked onto the M238 tip as a42d3b1; 
// 1 file, +779/−32, tess-gui ui.rs only — browse keyboard model mirroring the TUI handle_key Browse arm: cursor == selection derived from selected_id (no new cursor field), arrows + hjkl walk over the filtered grid with row steps by the recorded column count and rem_euclid wrap, Enter/Space open through the exact click selection funnel, 1-9/0 tab jump (Num1..Num9→0..8, Num0→9 — the TUI 10-digit ceiling on 11 tabs), / search-focus with the paired-Text strip so the field opens empty, everything inside the existing !ctx.wants_keyboard_input() guard with BOTH branches tested; 
// G2a: center X,Y field + set button in the render bar (parse_center_input mirrors the CLI --center shape — split_once comma, trim, finite; 
// junk/non-finite is a silent no-op; 
// apply writes viewport.center directly — never reset_view/select_id/default_view_center, the M220 invariant — and center is in RenderKey so the next pass regenerates exactly once); 
// recorded deviations: H → Shift+H for the About panel (egui keys are case-less — raw-event shift split), render Escape/arrows now guarded behind the same guard (a focused TextEdit locks arrows without consuming them; 
// no pre-existing injector tests — regression-safe), Escape-while-center-field-focused releases focus and exits Render in one press (egui begin_pass convention); 
// 8 new headless key/click-injection tests (two-pass focus injection for the guard-swallow branches); 
// counts: gui 65→73, tui 128, core 173+3, tilings 1443+64 — NO flag change (24/23), no mode change, registry unchanged) M240 = census-literal sweep fix (orchestrator docs micro-landing; 
// 12 stale comment/doc literals from the census-sweep sweep + the append-only M207/M219 narrative completion — lib.rs census anchor block + both in-test pin comments, weave.rs module doc, ui.rs eleven-options/170-tiling comments, README eleven color modes, palette_index_reachability 170 + the 42 annotated as the frozen M222 probe-era figure, medallion design docs keep frozen figures with bracketed live-census date-stamps; 
// registry unchanged 170/189, no count changes) M241 = census-comment clause fix (orchestrator docs micro-landing; 
// dropped the stale "+ 2 untyped PentagonTypes: ih27/ih29" membership-breakdown clause the M240-era sweep follow-up confirmed has no live counterpart — the only PentagonTypes secondaries are the typed M122 pair at laves.rs:542 + cairo.rs:119, ih27/ih29 hold Laves secondaries via the classify.rs laves() helper, and the comment-internal arithmetic 3+5+9+2=19 never included the clause; 
// registry unchanged 170/189, no count changes) M242 = D2 stage-1 IH10 template spike (first np=0 isohedral card wired end-to-end from the banked fit record: empty SHAPE_IDS/DEFAULTS, SPECS = the two shared SIMILARITY_PARAMS views, id ih10-p3-hexagon, P3, Hexagonal lattice, Isohedral primary + Laves secondary, 9 per-card tests + the first np=0 engine-path smoke test; 
// built-ins 170 to 171, memberships 189 to 191, per-tab Isohedral 5 to 6 and Laves 36 to 37 via the secondary, survival 47 to 48; 
// browse fixture scaled to 6 to keep its mirror claim true) M243 = prototile-insets export (app-review D4; 
// the --prototile-insets CLI flag default-off and mutually exclusive with --decoration and --dual-overlay + the TUI i-key status toggle + the SVG insets group appended after the tile-marks group; 
// off-state byte-identity pinned for all 18 Nonperiodic cards, on-state per-card inset census matches hooks for the 14 shaped + 4 degenerate prototile cards; 
// flags 24 to 25; 
// registry unchanged 171/191, per-tab, survival 48, mode count 11 — no census movement) M244 = d2 stage-2: 75 new isohedral cards (ids ih{n}-<group>-<shape>; 
// empty SHAPE_IDS/DEFAULTS per card, SPECS = the two shared SIMILARITY_PARAMS views, Isohedral primary + Laves secondary via the classify.rs laves() helper, the M242 IH10 template applied; 
// per-card tests + the np=0 engine-path smoke test; 
// built-ins 171 to 246, memberships 191 to 341, per-tab Laves 37 to 112 and Isohedral 6 to 81 via the secondary, survival 48 to 123, secondaries 20 to 95, mode count 11 unchanged, flags 25 unchanged; 
// duals PROPOSED-grade — 38 of the dual_of strings PROPOSED, never claimed verified; 
// 248 files, 22 modified + 225 added; 
// the 11 templates without a fitted record IH35/48/60/63/65/70/75/80/87/89/92 stay unshipped) M245 = islamic-scoped strapwork-bands mode (--strapwork-bands flag; 
// default-off, mutually exclusive with --decoration + all nine tiling-render overlay flags; 
// requires --strapwork DEG; 
// scope gate = the classify_into "Islamic" family check — 36 ids, not the tab TilingCategory::Islamic's 27; 
// Fill-pinned 3-tone face paint via FacePaint in render_svg_decorated — class 0 star lapis / class 1 petal ochre / else background charcoal — replacing the two-tone scheme; 
// GUI checkbox twin at fixed δ=60° with honest error text in RenderCache; 
// flags 25 -> 26, registry unchanged 246/341, per-tab, survival 123, secondaries 95, mode count 11 — no census movement; 
// 6 files, +1174/-28; 
// 9 new tests — 4 tess-tui + 1 tess-gui + 4 tess-tilings census mod; 
// off-state byte-identity pinned 6x FNV-1a on the square 1200x1200 canvas; 
// no engine change) M246 = docs micro-landing: the 22e tracker-row refresh (PROPOSED.md Summary row 22 annotated partial — the 22e cell lists the landed substrate M211 K16 field + (16,3) record and M228 motif record layer + --motif CLI with the SURVEY residual set verbatim; 
// ROADMAP.md 22e block: the stale proposed-marker replaced by the same prose-partial parenthetical, 22f/22h markers untouched; 
// the PROPOSED.md fields-layer enabler note date-stamped for the landed K16 half, K20 on demand; 
// registry unchanged 246/341, per-tab, survival 123, secondaries 95, mode count 11, flags 26 — no census movement) M247 = islamic phase-1 — the --interstitial-weave secondary layer (plain:<deg>|star:<deg> TUI export flag, flags 26 to 27 — an operator-CHOSEN secondary on the honeycomb composition card interstice tiles: plain re-fires the PIC primary at the interstice sites, star emits the {6} Hankin star; 
// fused through the existing walls_layered/fuse_layers pipeline (zero fuse-engine change — fused_weave/fuse/wiring_with untouched, off-state byte-identical: cmp-identical SVGs at delta 30/60/90, FNV pins intact); 
// InterstitialSel + interstitial emitter field in weave.rs, interstitial_walls on the honeycomb card, named parse/validation refusals incl. the no-op trap at --strapwork 45, arm_cut lazy-fallback hardening in hankin_motifs.rs; 
// 14 new tests (5 in-lib battery + 6-test integration file + 3 tui): OFF column reproduces the banked U5 fused column cell-for-cell, ON column outline-only at all 9 delta in both columns with 0/36 interlace passes — no interlace claim, Phase-2 gated per the z-order design; 
// registry unchanged 246/341, per-tab, survival 123, secondaries 95, mode count 11 — no census movement) M248 = Kepler Aa five-overlap rosette motif layer (diss 3.10.2 figure-only; 
// new --motif aa VALUE on the penrose carrier, flags stay 27; 
// medallion/motif_aa.rs emits the C5 placement set from a measured substrate edge e: 20 rhomb outlines + 10 through-O guides + 30 figure-only pentacle-ring chords with s = e/phi^3 PROPOSED + 50 (10,2) monster ornament chords = 110 raw walls, permutation-invariant emission; 
// one weave.rs carrier row, single table source via motif_carriers; 
// honest M228 gate inherited: outline passes, fill fails NAMED 380 odd-degree, interlace + outline-interlace fail NAMED 352 open at delta 36, no decoration-closure claim; 
// pentacle existence stays OPEN; 
// PROPOSED constants TODO-pinned pending vector original or >=1200 dpi re-raster; 
// three design arithmetic corrections recorded: obtuse-tip radius sqrt(rho^2+S^2), overlap boundary 0.277947e, monster chord H = e*cos18; 
// 18 new tests, suite 2561 -> 2579 at worker base, 0 warnings; 
// wiring-shape table pins 3->4 mechanical, not census; 
// registry unchanged 246/341, per-tab, survival 123, secondaries 95, mode count 11, flags 27 — no census movement) M249 = palette taxonomy on the strapwork-bands surface (--palette classic|invert|mono-ochre VALUE flag, flags 27 -> 28; 
// classic default byte-identical by construction — off-state cmp+FNV 12/12 at the fold; 
// invert = star/petal arm swap, mono-ochre = flat-strap 3->2 fills; 
// non-classic modes carrier-gated on --strapwork-bands with named refusals, never a silent no-op; 
// night/mono-lapis/bone-bg refused by name — measured-and-banked; 
// the M245 defensive background arm never fires — both face classes non-empty in every band cell, background-only modes unobservable; 
// core closed Palette selector + two FacePaint arms re-combining existing named tones; 
// GUI untouched, selector is a future brief; 
// 7 new tests, suite 2561 -> 2568 at worker base, 0 warnings; 
// registry unchanged 246/341, per-tab, survival 123, secondaries 95, mode count 11 — no census movement) M252 = rosette-transform-penrose (the Kaplan rule-2 rosette transform over the Penrose P3 5-D substrate — diss. Fig. 3.42b, the SURVEY §22 residual; 
// rhomb -> {4,4,8}, acute Robinson -> {4,4,4}, obtuse Robinson -> {3,3,4,4} with golden-section base exits (corner-to-exit = base/phi^2, derived exactly); 
// category Quasiperiodic, classify families [Islamic, Quasiperiodic], islamic family 36 -> 37; 
// non-conformal honesty pinned: the finite 5-D-ball patch leaves boundary Robinson triangles unpaired — T-junctions on rhombus<->triangle seams (572 at [-6,6]^2, degrees to 11), strapwork delta=60 gate fill/interlace refuse NAMED (odd-degree / open wall ends), outline passes, never-clean-60 32 -> 33 kind odd; 
// no declared_symmetry override (quasiperiodic precedent — aperiodic facts on runtime TilingResult.symmetry); 
// SHAPE_SLOT_WEIGHTS re-derived, minimality PROVEN: the card's 7 similarity classes collided on a sixth slot, no fix touching <=6 slots exists (exhaustive <=3, z3 UNSAT 4/5/6), z3 SAT at k=7 (1370 s) — slots 6,8,19,29,32,45,47; 
// pure-Python recheck all 357 constraints nonzero + per-tiling injectivity over 246 + forced pairs separated; 
// triangle+octagon fold to one raw slot, uniform_polygon_slot remap stays; 
// 8 new tests, suite 2579 -> 2587 at worker base, 0 warnings; 
// Fig. 3.42d (Ammann-Beenker 4-D) deliberately not pursued — follow-up; 
// built-ins 246 -> 247, memberships 341 -> 342, per-tab Quasiperiodic 23 -> 24). M253 = experimental tab (the TUI's curated experimental pane — user directive 2026-11-28 "create an 'experimental' tab where new designs are linked for review"; 
// a trailing pseudo-tab over crate::experimental::ENTRIES, 10 curated design configurations each = an existing registered tiling id + the exact shipped export flags + .scratch measurement-report provenance + a one-line unproven note + status experimental; 
// girih-star-cross bands delta=45/75, six honeycomb weave/angle entries, girih-w85 interlace 60, square interlace 45; 
// enter renders the base tiling with the exact export command shown, decorations export-only; 
// the pane's OWN count assert entry_count_and_ids deliberately separate from the built-ins census asserts, the M228/22e lesson; 
// per-entry render-smoke through the real export path; 
// tess-tui ONLY — no registry/category/browse/flag change, registry unchanged 247/342, per-tab, survival 123, secondaries 95, mode count 11, flags 30 — no census movement; 
// 9 new tests, suite 2618 -> 2627 at landing; 
// three base-era literals in the new code corrected at pick: 246->247, 341->342 x2, flags 28->30). M### = dual-overlay isohedral coverage (the --dual-overlay CLI flag now renders the centroid dual of ALL 81 isohedral cards alongside the 31 LatticeTiling duals — DualPrimal lookup over the isohedral family's own TILINGS const table (registration and lookup share one source of truth; 
// the 86-line register body becomes a by-value loop) + per-call orbit-table construction mirrored verbatim from the review spike (.scratch/dual-overlay-review/raw/spike_dual_ih.py + ihengine.py): per-aspect tile transforms, exact Q(√3) corners, 1e6-grid orbit keys matching the lattice duals, area-centroid anchors, CCW faces, guards (degenerate/non-simple/non-positive) -> named None, wrapped in a synthetic LatticeTiling so the two-group render + similarity-view machinery are reused untouched; 
// zero changes outside families/isohedral.rs + families/kuniform/dual.rs + the tess-tui overlay surface; 
// gates: 81/81 default-params census pin (orbit sizes 3..12, worst area identity 2.56e-16, simplicity + CCW + face-config dihedral match), pilot exports ih1 (367,724) / ih27 (676,937) / ih77 (1560,743) at the 400×400 world-20×20 scale-1 rot-0 view (valid only there), on-state goldens byte+FNV pinned, off-state full-registry sweep byte-identical, the 31 lattice dual goldens byte-identical; 
// refusal surface 165 flag-eligible = 112 accept (31+81) + 53 refuse, chair still the named example; 
// registry unchanged 247/342, per-tab, survival 123, secondaries 95, mode count 11, flags 30 — no census movement; 
// +4 tests, suite 2627 -> 2631 at the base lineage). 247 built-ins — 63 before
        // the cairo-collinear merge into cairo-pentagonal (M76) —
        // across the twelve tabs, in TilingCategory::ALL order:
        //   Uniform 11 (8 Archimedean + triangle/square/hexagon),
        //   TwoUniform 20, Laves 112 (28 primary: 8 incl. cairo-pentagonal
        //   + 20 machine-dualized k-uniform duals (M98, M102, M106, M120,
        //   M121, M145, M147, review A3) + 3 regular secondaries + 81 isohedral-type
        //   secondaries), Wallpaper 17 (the group
        //   catalog — one card per represented group; M85 completed it),
        //   PentagonTypes 15, Isohedral 81 (the Kaplan IH instances,
        //   primary since the 2026-11-24 tab chore), Islamic 33,
        //   Arrangements 8, Quasiperiodic 23, Aperiodic 6, Nonperiodic
        //   18 (girih-decagon-patch moved Islamic -> Nonperiodic, review
        //   E17/A12: a finite patch must not render a wallpaper group),
        //   Experimental 1 (the M254 staging tab: rosette-transform-
        //   penrose re-homed from Quasiperiodic, the card's family tag
        //   and module location unchanged).
        // Membership census 345 = 250 primaries + 95 secondaries
        // (3 regular Laves + 81 isohedral->Laves + 9 Wallpaper
        // + 2 typed PentagonTypes: cairo-pentagonal (type 4)
        // and floret-pentagonal (type 5), M122).
        // History: M50 16 Wallpaper under default features -> M55 17
        // (pentagon-15) -> M59 20 (pentagon-9) -> M60 21 (pentagon-11)
        // -> M62 22 (pentagon-12) -> M63 23 (pentagon-10) -> M64 24
        // (pentagon-3) -> M65 25 (pentagon-2) -> M72 26 (pentagon-7)
        // -> M76: the old single Wallpaper bucket (26) is replaced by
        // the 10-tab scheme above -> M77 PentagonTypes 10 -> 11
        // (pentagon-8) -> M74 PentagonTypes 11 -> 12 (pentagon-6)
        // -> M78 Wallpaper 9 -> 10 (stepped-hexominoes, p1)
        // -> M79 Wallpaper 10 -> 11 (trapezoid-courses, pm)
        // -> M80 Wallpaper 11 -> 12 (glide-hexagon-strips, pg)
        // -> M81 Wallpaper 12 -> 13 (shifted-trapezoid-courses, pmg)
        // -> M82 Wallpaper 13 -> 14 (wavy-courses, cm)
        // -> M83 Wallpaper 14 -> 15 (chiral-cut-honeycomb, p3)
        // -> M84 Wallpaper 15 -> 16 (split-triangle-grid, p31m)
        // -> M85 Wallpaper 16 -> 17 (alcove-cut-grid, p3m1 — the last
        // gap; catalog complete) -> M86 Aperiodic 4 -> 5
        // (taylor-socolar) -> M87 TwoUniform 2 -> 3 (kuniform-n18)
// -> M88 (kuniform-n9) -> M89 (kuniform-n8)
        // -> M90 TwoUniform 5 -> 6 (kuniform-n5) -> M91 (kuniform-n1)
// -> M92 (kuniform-n13) -> M93 Aperiodic 5 -> 6 (jeandel-rao)
// -> M94 Islamic 9 -> 12 (hankin-4-8-8-rosette,
        // hankin-4-6-12, hankin-hex-two-point)
        // -> M98 Laves 11 -> 15 (the dual() helper dualizes
        // kuniform-p6m / -n18 / -n9 / -n8; Laves-primary only).
        // -> M96 TwoUniform 8 -> 9 (kuniform-n20, the module's
        // first p6 entry)
        // -> M97 TwoUniform 9 -> 10 (kuniform-n12, the module's
        // first cmm entry)
        // -> M95 TwoUniform 10 -> 11 (kuniform-n19; the frontier
        // solve corrected the group to p6m — mirrors pass torus-exact,
// e = 3 under D6, matching the wiki's (t=3, e=3) exactly)
// -> M99 Islamic 13 -> 14 (hankin-square-two-point, the
        // two-point hankin entry on the square 4.4.4.4 substrate;
// θK = 45°, δ = 0.5, cmm, docs/families/islamic.md §54).
        // -> M99 Islamic 14 -> 15 (hankin-4-8-8-rosette-transform,
        // the rosette transform of the 4.8.8 substrate at θK = 45°,
        // docs/families/islamic.md §55).
        // -> M99 Islamic 15 -> 17 (najm-63-2e-0-3e-ac, najm-44-3e-0-0-a;
        // roadmap item 22b: the najm template generator, diss. §3.6.1,
        // docs/families/islamic.md §56).
        // -> M100 Islamic 17 -> 18 (hankin-3-6-3-6, the hankin
        // inference entry on the trihexagonal 3.6.3.6 substrate;
// θK = 60° — the regular hexagram, docs/families/islamic.md §57).
        // -> M100 Islamic 18 -> 19 (hankin-3-4-6-4, the hankin
        // inference entry on the rhombitrihexagonal 3.4.6.4
        // substrate; θK = 60°, docs/families/islamic.md §58).
// -> M102 Laves 15 -> 19 (the dual() helper dualizes
        // kuniform-n5 / -n1 / -n13 / -n20, k-uniform batch 2;
        // Laves-primary only; provisional numbering, renumbered at
        // integration).
// -> M103 TwoUniform 11 -> 13 (kuniform-n4, the cmm
        // 4⁴;3³.4² form, and kuniform-n14, the pmm 3⁶;3³.4² form;
        // torus-exact t/e vs the wiki parentheticals (2,4)/(3,4),
        // docs/families/kuniform.md §60 — the fork's provisional §61 renumbered
        // by landing order).
// -> M106 Laves 19 -> 22 (the dual() helper dualizes
        // kuniform-pmm / -n12 / -n19, k-uniform batch 3: rectangular,
        // centered-rectangular and hexagonal primals; Laves-primary
        // only; docs/families/kuniform.md §61 — the fork's provisional §64
        // renumbered by landing order).
        // -> M108 TwoUniform 13 -> 15 (kuniform-n3, the cmm
        // 4⁴;3³.4² sibling, and kuniform-n15, the cmm 3⁶;3³.4²
        // sibling; torus-exact t/e vs the wiki parentheticals
        // (3,5)/(4,5), docs/families/kuniform.md §62 — the fork's provisional §61
        // renumbered by landing order).
        // -> M107 Islamic 19 -> 20 (hankin-3-3-3-4-4, the hankin
        // inference entry on the elongated-triangular 3.3.3.4.4
        // substrate; θK = 60°, cmm, docs/families/islamic.md §63 — the fork's
        // provisional §65 renumbered by landing order).
// -> M104 Quasiperiodic 8 -> 9 (golden-bee, the Ammann A2
        // chair as a √φ-inflating irreptile substitution; Vince AMM
        // 121 (2014) / Durand–Shen–Vereshchagin DCG 63 (2020)
        // limit-periodic nuance documented; docs/families/quasiperiodic.md §64 — the
        // fork's provisional §62 renumbered by landing order; landed
        // after M107).
// -> M110 Quasiperiodic 9 -> 10 (fractalizing-3-12-12, Chavey's
        // limit-periodic dodecagon-dense fractalizing family over the
        // uniform 3.12.12 — flower-orbit planes of triangles, squares,
        // hexagons and dodecagons, each level shrunk by 2+sqrt3;
        // docs/families/quasiperiodic.md §65 — the fork's provisional §64 renumbered by
        // landing order; landed after M104).
        // -> M111 Islamic 20 -> 21 (hankin-3-3-4-3-4, the hankin
        // inference entry on the snub-square 3.3.4.3.4 substrate —
        // first chiral substrate; θK = 60°, measured p4g on the
        // centered lattice ⟨(L/2,L/2),(L/2,−L/2)⟩; docs/families/islamic.md §66 —
        // the fork's provisional claim, number free at landing;
        // landed after M110).
        // -> M114 Arrangements 5 -> 6 (stack-bond, the pmm stacked
        // 2:1 domino bond on the rectangular lattice <(2,0),(0,1)>;
        // one split domino per cell).
        // -> M115 Arrangements 6 -> 7 (herringbone-45, the M40 bond in
        // its 45-degree-laid canonical frame, pgg on the rectangular
        // lattice <(0,2*sqrt(2)),(sqrt(2),0)>).
        // -> M116 Arrangements 7 -> 8 (basketweave-3, the triple
        // basketweave paver bond: three horizontal courses plus one
        // vertical course, period 5; pmm on the rectangular lattice
        // <(6,0),(0,5)> — an index-3 superlattice of the true
        // <(2,0),(0,5)>; 15 split dominoes per cell).
        // -> M117 PentagonTypes 14 -> 15 (pentagon-1, the Reinhardt
        // type-1 prototype: two pentagons per hexagonal-metric cell;
        // measured cmm — the prototile is achiral — on the a²=3b²
        // special centered-rectangular lattice).
        // -> M118 TwoUniform 15 -> 16 (kuniform-n2, the p4m
        // 3.12.12;3.4.3.12 form — the 3-4-3-12 tiling: dodecagons
        // kissing flat-edge-to-flat-edge with square+4-triangle fills;
        // torus-exact t/e vs the wiki parentheticals (3,3); the
        // missing-number hunt of the closed 20-list, batch 4).
        // -> M119 TwoUniform 16 -> 17 (kuniform-n16, the p4g
        // 3³.4²;3².4.3.4 form — variant 1 of the 33344-33434 tiling;
        // 4 tile orbits (8+4+4+2 = 18 tiles) / 5 edge orbits measured
        // on the torus, matching the wiki's 4-isohedral/5-isotoxal;
        // measured coset structure: D4, axis mirrors pure, diagonal
        // cosets true glides — p4g).
        // -> M120 Laves 22 -> 23 (kuniform-dual-n2, the face-centroid
        // dual of the 3-4-3-12 tiling: four kites (3.4.3.12 orbit,
        // sides (3+√3)/6 & (2+√3)/√3, area 3/4+5√3/12) plus four
        // isosceles triangles (3.12.12 orbit, base 2+√3, area
        // 1+7√3/12) per cell; areas sum to 7+4√3 = |det|; measured
        // p4m — every group coset mod lattice represented by an
        // operation fixing the primal square center).
        // -> M121 Laves 23 -> 24 (kuniform-dual-n16, the face-centroid
        // "key-lock" dual of the p4g 3³.4²;3².4.3.4 tiling: eight
        // pentagons (3².4.3.4 orbit) plus four pentagons (3³.4² orbit),
        // both classes exactly 1/2+√3/4 — areas sum to 6+3√3 = |det|;
        // measured p4g — 4-fold center ((√3−1)/4, (5+√3)/4), pure axis
        // mirrors through the corner-2 point (−1, 1/2), both diagonal
        // classes true half-period glides, no mirror through the 4-fold
        // center).
        // -> M127 Quasiperiodic 10 -> 11 (golden-triangle, the √(−τ)-
        // inflating right-triangle reptile: legs 1, √τ, hypotenuse τ,
        // altitude cut into two similar children (τ⁻¹, τ^−1/2), both
        // mirror chiralities, Fibonacci λ-inflation λL = L ∪ S,
        // λS = L in exact Q(λ), λ = i√τ; Danzer–van Ophuysen 2000
        // triangle-pair family).
        // -> M128 Nonperiodic 4 -> 5 (armchair, the L-tetromino rep-4
        // substitution: the unique dissection of the scale-2 inflated
        // armchair into four half-side armchairs, one of each
        // orientation; limit-periodic — the depth-g block's only
        // translation period is (2^(g+1), 2^(g+1)); non-edge-to-edge
        // T-junctions at every scale).
        // -> M129 Quasiperiodic 10 -> 11 (ammann-beenker-tri, the
        // Bielefeld "Ammann-Beenker rhomb triangle" variant of the
        // classic A5: the half-square triangles are emitted as their
        // own tile class — 3 prototiles, rhombus + two mirror-image
        // half-squares — instead of being paired into squares; same
        // silver-mean deflation, H = 2P + U hypotenuse parity).
        // -> M162 isohedral family 0 -> 5 (the Kaplan IH instances
        // ih1/ih6/ih7 hexagons on the 6³ net, ih27/ih29 pentagons on
        // the Cairo net; Laves 28 -> 33, PentagonTypes 15 -> 17).
        // -> tab chore (2026-11-24, non-M): the Isohedral tab, the
        // 11th category — the IH instances go primary-Isohedral with
        // Laves / PentagonTypes secondaries; memberships 175 -> 180.
        // -> M163 Islamic 26 -> 29 (hankin-4-8-8-motifs,
        // hankin-hex-motifs, najm-63-motifs — the Kaplan §3.5
        // design-element motif library; per-tile motif assignment;
        // docs/families/islamic.md §67).
        // -> M166 Aperiodic 11 -> 12 (cap — the Baake–Gähler–Sadun
        // cut-and-project tiling, arXiv:2305.05639: the D-map
        // deformation of the hat metatile lineage as a TRUE
        // cut-and-project with shape vector (3φ, 3φ, 1, φ+ξ, 2φ),
        // a φ² left eigenvector of σ̃₁ ⇒ LIDS; exact integer abcd
        // arithmetic, floats only at emission;
        // docs/tilings/cap.md + aperiodic.md).
        // -> M172 Islamic 29 -> 30 (dodecagon-hexagram-honeycomb, the
        // composition family's first instance)
        // -> M173 Quasiperiodic 21 -> 22 (ammann-a4, the rectilinear
        // chair set)
        // -> review A12 Islamic 30 -> 29, Nonperiodic 11 -> 12 (girih-decagon-patch
        //   re-categorised: a finite patch must not render a wallpaper group)
        // -> review A3 Laves 33 -> 36, built-ins 166 -> 169, memberships 185 -> 188
        //   (the last three 2-uniform face-centroid duals: kuniform-dual-n7/n6/n17)
        // -> M207 Aperiodic 11 -> 6, Nonperiodic 13 -> 18 (the five substitution
        //   cards M190 relabeled as non-periodic substitutions of periodically-
        //   tiling tiles: domino, half-hex, period-doubling, Thue–Morse,
        //   period-tripling — move Aperiodic -> Nonperiodic; built-ins/memberships
        //   unchanged at 169 / 188)
        // -> M219 Islamic 29 -> 30, built-ins 169 -> 170, memberships 188 -> 189
        //   (star-cross-8-2, the classical {8/2} two-square star-and-cross, the
        //   new sibling card in the classic-compositions section directly after `star-cross`)
        // -> M242 Isohedral 5 -> 6, Laves 36 -> 37, built-ins 170 -> 171,
        //   memberships 189 -> 191 (ih10-p3-hexagon, the first np=0 isohedral
        //   card — empty shape-parameter set, SPECS = the two shared similarity
        //   views; the Laves tab grows via IH10's Laves secondary)
        // -> M244 stage 2 (2026-11-28): the 75 new isohedral cards
        //   (rows76 minus IH10: ih2..ih93 over the 75 fitted templates)
        //   land on the IH10 template — Isohedral 6 -> 81, Laves 37 -> 112
        //   (every IH card carries its Laves secondary), built-ins 171 ->
        //   246, memberships 191 -> 341; the 11 templates without a fitted
        //   record (IH35/48/60/63/65/70/75/80/87/89/92) stay unshipped.
        // -> M245 islamic strapwork-bands mode (2026-11-28): the --strapwork-bands
        //   CLI flag (default-off; islamic-scoped via the classify_into family
        //   check — 36 ids, not the tab TilingCategory::Islamic's 27; mutually
        //   exclusive with --decoration + all nine tiling-render overlay flags;
        //   requires --strapwork DEG) renders the wall map with 3-tone face paint
        //   (class 0 star lapis / class 1 petal ochre / else background charcoal)
        //   instead of the two-tone scheme; GUI checkbox twin at fixed canonical
        //   δ=60° (RenderCache.strapwork carries the plan); flags 25 -> 26;
        //   registry unchanged (246 built-ins / 341 memberships, per-tab,
        //   survival 123, secondaries 95, mode count 11)
        // -> M247 islamic phase-1 interstitial weave (2026-11-28): the
        //   --interstitial-weave plain:<deg>|star:<deg> TUI export flag
        //   (default-off; flags 26 -> 27) lets the operator CHOOSE a secondary
        //   layer on the honeycomb composition card's interstice tiles — plain
        //   re-fires the PIC primary, star emits the {6} Hankin star; fused
        //   through the existing walls_layered/fuse_layers pipeline (zero
        //   fuse-engine change; off-state byte-identity cmp-verified at
        //   δ 30/60/90); registry unchanged (246 built-ins / 341 memberships,
        //   per-tab, survival 123, secondaries 95, mode count 11)
        // -> M252 (2026-11-29): rosette-transform-penrose — the
        //   SURVEY §22 residual variant (diss. Fig. 3.42b, the Kaplan
        //   rosette transform applied per substrate tile to the Penrose
        //   P3 5-D lattice): Quasiperiodic 23 -> 24, built-ins 246 ->
        //   247, memberships 341 -> 342, islamic family 36 -> 37 (the
        //   card claims the Islamic secondary family via the classify
        //   arm). The transformed patch is non-conformal: the substrate
        //   pairing leaves boundary Robinson triangles whose rosette
        //   faces disagree with adjacent rhombus faces at rhombus
        //   <-> triangle seams (T-junctions, degrees to 11). Strapwork
        //   δ=60 gate: fill + interlace refuse the non-Eulerian wall
        //   map with the honest DecorationError, outline passes.
        // -> M253 (2026-11-29): experimental tab — the TUI's curated
        //   experimental pane (user directive 2026-11-28): a trailing
        //   pseudo-tab over crate::experimental::ENTRIES, 10 design
        //   configurations (registered tiling id + exact export flags
        //   + .scratch provenance + unproven note), tess-tui only —
        //   registry unchanged, no census movement.
        // -> M254 (2026-11-29): rosette-transform-penrose re-homed to
        //   the new 12th category TilingCategory::Experimental (user
        //   ruling 2026-11-29): Quasiperiodic 24 -> 23, Experimental 0
        //   -> 1 (tabs 11 -> 12, ALL-order slot after Nonperiodic),
        //   built-ins 247 and memberships 342 UNCHANGED (a primary-tab
        //   move, not a registration change), survival 123, secondaries
        //   95, mode count 11, flags 30, islamic family 37 all
        //   unchanged; the card's FamilyTag stays None and its module
        //   stays in families/islamic/. The TUI's EXPERIMENTAL pane is
        //   a separate surface and gains NO entry (entry_count_and_ids
        //   stays 10 — the at-M253 state; superseded at M256 when the
        //   pane table moved to tess-core with its own count assert:
        //   4 entries at M256, 7 at M258). Renderer untouched: the
        //   gallery export stays
        //   4,049 faces / 718,170 B / FNV-1a-64 344285b9cb07d87a.
        // -> M257 (2026-11-29, dual-overlay-ih worktree, M-number assigned at pick):
        //   --dual-overlay extends from the 31 LatticeTiling duals to
        //   all 81 isohedral cards (design .scratch/dual-overlay-design/
        //   DESIGN-DUAL-IH.md): kuniform::dual grows the DualPrimal
        //   lookup (Lattice tables + registered ih instances via the
        //   isohedral family's own static table — registration and
        //   lookup share one source of truth) and the pointwise
        //   orbit-table construction — one dual face per primal-vertex
        //   orbit of the card's fundamental cell, exact Q(√3) corners
        //   through the aspect transforms, anchors the area centroids
        //   of the emitted f64 polygons, contributions keyed on the
        //   same 1e6 translation grid as the lattice duals, faces
        //   CCW-sorted around each orbit representative — wrapped in a
        //   synthetic LatticeTiling so the existing two-group overlay
        //   render, lattice generation and similarity-view machinery
        //   are reused untouched (zero changes outside
        //   families/isohedral.rs, families/kuniform/dual.rs and the
        //   TUI's overlay surface). tess-tui only at the call site;
        //   registry unchanged, no census movement (247 built-ins /
        //   342 memberships / per-tab above stand).
        // -> (2026-11-30, strange-stars-812 worktree, M-number assigned at pick):
        //   najm-44-2e-0-3e-ac — the {8,12} strange-star Najm substrate
        //   ([4,4]; 2e, 0, 3e; AC): case-3 AC chord x = 2/(3+√2+√3),
        //   octagons r_A = x/√(2−√2) and dodecagons r_C = x(√6+√2)/2,
        //   plus a NEW hand-pinned concave equilateral hexagon filler
        //   (all edges x, 4×75° + 2×210°) at the m_B = 0 2-fold edge
        //   midpoints; square lattice |det| = 2, p4m, 1 octagon + 1
        //   dodecagon + 2 fillers per cell; vertex figures 135.75.150 ×8
        //   + 210.150 ×4 (SPIKE-812, pinned at 60 digits; the
        //   4-pointed-star first candidate was refuted). Islamic 30 ->
        //   31 (family 37 -> 38), built-ins 247 -> 248, memberships 342
        //   -> 343, NEVER_CLEAN 33 -> 34 (odd).
        // -> (2026-11-30, strange-stars-918 worktree, M-number assigned at pick):
        //   najm-63-3v-0-3e-ac — the {9,18} strange-star Najm substrate
        //   ([6,3]; 3v, 0, 3e; AC): case-B 18-gon at A (vertex on the AB
        //   ray, o_A = v), r_A = 2 sin20°, r_C = b9^2 - 2 (K9-exact; b9
        //   = 2 cos(2π/9)); plus a NEW hand-pinned concave equilateral
        //   octagon filler (all edges x = 4 sin10° sin20°, 4×60° +
        //   2×200° + 2×220°) at the m_B = 0 2-fold edge midpoints
        //   (SPIKE-918, pinned at 60 digits; the naive 680° hexagon filler
        //   was refuted). Hexagonal lattice |det| = 3√3/2, p6m, 1 18-gon +
        //   2 enneagons + 3 octagon fillers per cell; vertex figures
        //   160.140.60 ×12 + 160.200 ×6 + 140.220 ×6 (the a1 18-gon is a
        //   neighbor for closure checks only). Islamic 31 -> 32 (family
        //   38 -> 39), built-ins 248 -> 249, memberships 343 -> 344,
        //   NEVER_CLEAN 34 -> 35 (odd; verified odd at all 9 classic δ
        //   in this run).
        //   AH θ-field landing (2026-12-02, AH-BRIEFS Job 1): Islamic tab
        //   34 -> 38 (family 41 -> 45), built-ins 251 -> 255, memberships
        //   346 -> 350, NEVER_CLEAN 37 -> 41 (four new entries, all named
        //   "odd", measured at 60°: 11160/16600/11120/3480 odd vertices).
        //   ah-oct landing (2026-12-03, ah-oct worktree): Islamic tab
        //   43 -> 46 (family 50 -> 53), built-ins 260 -> 263, memberships
        //   355 -> 358, NEVER_CLEAN 46 -> 49 (odd: 1088/1088/1248 odd
        //   vertices at δ=60 in the ±5 region), lattice 120 -> 123.
        //   ah-oct2 landing (2026-12-03, ah-oct2 worktree): the two
        //   higher uniform registers ah-oct-70/80 and the checkerboard
        //   ah-oct-50-70 — Islamic tab 46 -> 49 (family 53 -> 56),
        //   built-ins 263 -> 266, memberships 358 -> 361, lattice
        //   123 -> 126 (the two requested checkerboards ah-oct-70-80 and
        //   ah-oct-30-70 genuinely refuse to close — see the job report).
        //   engine-rescue landing (2026-12-04): the Kaplan-register
        //   shallow cards ah-oct-k70 (θK 70 = θe 20) and ah-oct-k80
        //   (θK 80 = θe 10), closed through the engine's new
        //   interior-completeness entry — Islamic tab 49 -> 51 (family
        //   56 -> 58), built-ins 266 -> 268, memberships 361 -> 363,
        //   lattice 126 -> 128 (the four Kaplan-complement checkerboards
        //   θe (40,20)/(60,20)/(45,25)/(20,10) stay refused: orbit
        //   census structurally short of |det| at every patch k ≤ 8 —
        //   see the engine-rescue job report).
        //   oct-uniform landing (2026-12-05, oct-build-uniform
        //   worktree): the eight missing uniform registers ah-oct-25/35/
        //   40/50/55/65/75/85 — Islamic tab 51 -> 59 (family 58 -> 66),
        //   built-ins 268 -> 276, memberships 363 -> 371, lattice
        //   128 -> 136. All eight measured CLOSE on the base engine
        //   (oct-sweep battery); hankin.rs untouched.
        //   ah-oct-col landing (2026-12-05, oct-build-col worktree): the
        //   two column-pair cards ah-oct-col-50-70 / ah-oct-col-45-65 —
        //   Islamic tab 59 -> 61 (family 66 -> 68), built-ins
        //   276 -> 278, memberships 371 -> 373, lattice 136 -> 138,
        //   NEVER_CLEAN 62 -> 64 (odd: 2832/2200 odd vertices at δ=60 in
        //   the ±5 region), pmm / Rectangular (probed: axis mirrors +
        //   R180, no diagonals).
        //   card-11-spaced landing (2026-12-05, card-11-spaced worktree):
        //   the two SPACED extended-ray cards ah-oct-sp-cb-50-70 /
        //   ah-oct-sp-tri-50-70-50p0001 — Experimental tab 1 -> 3 (the
        //   cards are Experimental-CATEGORY primary per the M254 mandate,
        //   unproven pending user evaluation; Islamic FAMILY 68 -> 70 via
        //   classify), built-ins 278 -> 280, memberships 373 -> 375,
        //   lattice 138 -> 140, NEVER_CLEAN 64 -> 66 (odd: 1744/1754 odd
        //   vertices at δ=60 in the ±5 region), p4m / Square and
        //   cm / CenteredRectangular — symmetry MEASURED (grid-free
        //   data-driven scan over centroid-pair and half-lattice-shift
        //   isometry candidates, matcher calibrated 16/16; the kit
        //   re-verifies with exact analytic candidates).
        //   dod-rescue landing (2026-12-05): the six interior-gated
        //   dodecagon cards — shallow uniforms ah-dod-5 / ah-dod-b-5
        //   (θe 5), the parity two-class field ah-dod-25-45 /
        //   ah-dod-b-25-45 on ⟨2a₁, a₂−a₁⟩ and the proper-tricolor
        //   three-class field ah-dod-tri-25-45-65 / ah-dod-b-tri-20-30-45
        //   on ⟨3a₁, a₁+a₂⟩, all closing at patch k = 3 through
        //   hankin::build_cells_ray_lines_interior — Islamic tab 51 -> 57
        //   (family 58 -> 64), built-ins 268 -> 274, memberships
        //   363 -> 369, lattice 128 -> 134 (six data-table entries: two
        //   reuse the substrate lattices, four declare the parity and
        //   tricolor supercells), NEVER_CLEAN_60 54 -> 60 (all six refuse
        //   the δ=60 fill with odd-degree vertices, measured per card).
        //   param-consolidation landing (2026-12-07, ah-census
        //   worktree): the 22 θ-field register cards consolidated into
        //   FIVE parametric cards (ah-oct-25 θe 25..85, ah-oct-k70 θK
        //   70..80, ah-oct-col-50-70 θa/θb, ah-hsq-60-60 θK_hex/θK_sq,
        //   ah-check-45-60 θK_island/θK_ring) — 17 ids removed
        //   (ah-oct-30/35/40/45/50/55/60/65/70/75/80/85, ah-oct-k80,
        //   ah-oct-col-45-65, ah-hsq-60-90, ah-check-30-60,
        //   ah-check-20-80), Islamic tab 67 -> 50 (family 76 -> 59),
        //   built-ins 286 -> 269, memberships 381 -> 364, lattice
        //   146 -> 124 (all 22 register entries leave lattice_tilings();
        //   the 5 merged customs are not LatticeTiling), NEVER_CLEAN_60
        //   72 -> 55, docs 286 -> 269. The five retained defaults
        //   reproduce their landed registers byte-identically (family
        //   report); the experimental pane's ten affected postings
        //   ride the same five cards through --param overrides.
        //   ah-dod landing (2026-12-05, dod-build worktree; rebased
        //   onto the post-consolidation tip 2026-12-08): the first
        //   θ-field cards on the two uniform regular-dodecagon
        //   substrates — ah-dod-16/45/72 (truncated-hexagonal 3.12.12)
        //   + ah-dod-b-16/b-45 (great-rhombitrihexagonal 4.6.12),
        //   DOD-ONLY extended-ray policy — Islamic tab 50 -> 55
        //   (family 59 -> 64), built-ins 269 -> 274, memberships
        //   364 -> 369, lattice 124 -> 129, NEVER_CLEAN 55 -> 60
        //   (odd: 1204/648/1068/968/832 odd vertices at δ=60 in the
        //   ±5 region).
        //   AH-DEC landing (2026-12-05, dec-build worktree; rebased onto
        //   the post-dod tip 2026-12-08): the four girih-decagon θ-field
        //   cards ah-dec-20/45/72/85 (extended rays on the 10.6.10
        //   substrate; the flagship ah-dec-72 closes a regular decagon) —
        //   Islamic tab 55 -> 59 (family 64 -> 68), built-ins 274 -> 278,
        //   memberships 369 -> 373, lattice 129 -> 133, NEVER_CLEAN 60 ->
        //   64 (odd: 1425/1265/1040/1478 odd vertices at δ=60 in the ±5
        //   region). The two-angle checkerboard ladder on this substrate
        //   (cb(72,45), cb(45,72), cb(20,72), cb(72,20), cb(85,20)) was
        //   measured refusing at the k = 3 closing patch under the OLD
        //   global-completeness entry — the dec-rescue landing below
        //   rescues all five through the interior entry.
        //   AH-DEC RESCUE landing (2026-12-05, dec-rescue worktree;
        //   rebased onto the post-node-2 tip 2026-12-09): six interior-
        //   gate rescue cards on the girih-decagon substrate — the 2×
        //   supercell checkerboards ah-dec-20-72 / ah-dec-45-72 /
        //   ah-dec-85-20 and the Kaplan-register uniforms ah-dec-k75 /
        //   k80 / k85 (θe 15/10/5). All close at patch k = 3 through
        //   hankin::build_cells_ray_lines_interior (the old global entry's
        //   strandings were rim-layer artifacts). Islamic tab 59 -> 65
        //   (family 68 -> 74), built-ins 278 -> 284, memberships
        //   373 -> 379, lattice 133 -> 139, NEVER_CLEAN 64 -> 70 (all six
        //   named "odd", measured at 60°: 1408/1410/1404 odd vertices at
        //   θe 15/10/5 and 1762/1717/1780 at the cb pairs
        //   (20,72)/(45,72)/(85,20) in the ±5 region — see the dec-rescue
        //   job report).
        //  22h(a) ZELLIJ-KIT landing (2026-12-11, zellij-kit worktree;
        //  frozen deliverable): the Moroccan zellij piece library
        //  (medallion::zellij_kit — pieces/edges/batteries + the honest-
        //  origin module doc) plus its one rendered example region as a
        //  finite-patch card zellij-star8-saft-patch (8-point star R = 1
        //  + eight safts, 9 tiles, exact Q(√2) edge-to-edge disk: 52
        //  segments / 12 shared / 40 boundary / area 80 − 52√2).
        //  Islamic family 74 -> 75, Nonperiodic tab 18 -> 19, built-ins
        //  284 -> 285, memberships 379 -> 380, NEVER_CLEAN_60 70 -> 71
        //  (the new card named "odd": 128 odd-degree vertices at δ=60 on
        //  the ±5 census region, measured per card). The Islamic tab
        //  stays 65 (the card is Nonperiodic-primary; its Islamic
        //  membership rides the classify families check, exactly the
        //  girih-decagon-patch precedent). No M-number at this frozen
        //  commit.
        //  UNIFORM-STAR landing (2026-12-12): the three periodic uniform
        //  star tilings of the G&S Table 12.3.1 / McNeill 22-form
        //  catalogue — star-dodecagonal (4*π/3, 12.12.4*π/3, p4m),
        //  star-octagonal (4*π/4, (8.4*π/4)², p4m), hexagram-hexagon-
        //  triangle (3.6.6*π/3.6, p6m) — registered via families/uniform.rs
        //  under the Experimental tab (M254 staging, pending evaluation;
        //  the dense {8/3,8}/{12/5,12} true-star forms have no periodic
        //  realization and the (6.6*π/3)² form duplicates the islamic
        //  hexagram card — both excluded). Uniform tab stays 12
        //  (Experimental-primary cards), built-ins 290 -> 293,
        //  memberships 385 -> 388, Experimental tab 4 -> 7, lattice
        //  class 149 -> 152.
        //  UNIFORM-STAR WAVE-2 (2026-12-13): the two further periodic
        //  catalogue forms — star-square-hexagon (4*π/6, 4.6.4*π/6.6,
        //  p4m) and tristar-dodecagonal (3*π/6, (12.3*π/6)², p6m) —
        //  registered via families/uniform.rs under the Experimental
        //  tab (same M254 staging; the wave-1 exclusions stand).
        //  Uniform tab stays 12 (Experimental-primary cards), uniform
        //  family 15 -> 17, built-ins 293 -> 295, memberships
        //  388 -> 390, Experimental tab 7 -> 9, lattice class
        //  152 -> 154.
        //  UNIFORM-STAR WAVE-3 (2026-12-13): the two remaining periodic
        //  catalogue forms — dodecagram-triangle (3.3.3.12*π/6.3.3.12*π/6,
        //  topological 3.12.12, p6m) and dodecagram-triangle-square-
        //  hexagon (3.4.6.3.12*π/6, topological 4.6.12, p6m) — both on
        //  {12/5} dodecagram substrates, registered via
        //  families/uniform.rs under the Experimental tab (same M254
        //  staging; the wave-1 exclusions stand). Uniform tab stays 12
        //  (Experimental-primary cards), uniform family 17 -> 19,
        //  built-ins 296 -> 298, memberships 391 -> 393, Experimental
        //  tab 9 -> 11, lattice class 154 -> 156.
        //  UNIFORM-STAR WAVE-4 (2026-12-13): the three heavy-star (8*π/12)
        //  catalogue forms — heavy-star-square-triangle
        //  (3.3.8*π/12.3.4.3.8*π/12, topological 4.8.8, p4m),
        //  heavy-star-tetrastar-triangle (3.3.8*π/12.4*π/3.8*π/12,
        //  topological 4.8.8, p4m) and heavy-star-octagon-square-
        //  triangle (3.4.8.3.8*π/12, topological 4.8.8, p4m) —
        //  registered via families/uniform.rs under the Experimental
        //  tab (same M254 staging; the wave-1 exclusions stand).
        //  Uniform tab stays 12 (Experimental-primary cards), uniform
        //  family 19 -> 22, built-ins 298 -> 301, memberships
        //  393 -> 396, Experimental tab 11 -> 14, lattice class
        //  156 -> 159.
        //  pic-square-45 landing (M170 PIC-explorer square δ=45°
        //  exact-pin): islamic family 78 -> 79, Islamic tab 67 -> 68,
        //  built-ins 301 -> 302, memberships 396 -> 397, lattice class
        //  159 -> 160 (the card joins islamic `LATTICE_ORDER`). The δ=90°
        //  sibling row refuses (plain 1/2-scale of the registered
        //  `square`, M175 precedent), so this is a +1, not +2.
        //  girih-isfahan-portal landing (frontier job girih-ls07; the
        //  second documented two-level girih panel, LS07 SOM Fig. S7B —
        //  Friday Mosque of Isfahan NW-iwan portal band, 14 large tiles
        //  -> 1682 small): islamic family 79 -> 80, Islamic tab stays 68
        //  (the card is Nonperiodic-primary like the girih-decagon-patch
        //  E17/A12 precedent), Nonperiodic tab +1, built-ins +1,
        //  memberships +1 — combined with the M382 rep-4-trapezoid
        //  landing (Nonperiodic 21 -> 22 primary): Nonperiodic tab
        //  21 -> 23, built-ins 302 -> 304, memberships 397 -> 399.
        //  rosette-transform-trihexagonal landing (fleet job
        //  rosette-transform-next; Kaplan §3.8 rosette map on the
        //  periodic 3.6.3.6 substrate — hexagon to inner hexagon +
        //  6 pentagons (rule 1), each triangle to 3 kites (rule 2,
        //  centroid cluster), 13 faces/cell on the (p+q√3)/12 grid):
        //  islamic family 80 -> 81, Islamic tab stays 68 (the card is
        //  Experimental-primary, M371 lane), Experimental tab
        //  14 -> 15, built-ins 304 -> 305, memberships 399 -> 400,
        //  lattice class 160 -> 161 (the card joins islamic
        //  `LATTICE_ORDER`).
        //  sugimoto-decagonal landing (2026-12-15, Hirschhorn-extras
        //  job): the n=10 member of the C11-T1A Sugimoto family
        //  (arXiv:2005.08470 Eq. 2; published realization Fig. 12) —
        //  the 156°/36°/168°/84°/96° pentagon with sides
        //  [1, 1, 1, e, 1], e = (√5−1)/2 = 2 sin 18°. Two edge
        //  lengths put it outside the Hirschhorn–Hunt 1985 equilateral
        //  census, so it carries Sugimoto's name. Nonperiodicity is
        //  derived: the realized growth has exact C10 symmetry and
        //  10 ∉ {1, 2, 3, 4, 6} (crystallographic restriction).
        //  pentagons family 14 -> 15, Nonperiodic tab 24 -> 25,
        //  built-ins 306 -> 307, memberships 401 -> 402 (no secondary
        //  tab — no PentagonTypes attribution is claimed).
        //  wave-2 ah consolidation landing (2026-12-15,
        //  ah-consolidation-2 fleet job): thirteen fixed-register
        //  islamic θ-field cards merged into eight parametric
        //  `AhParamCard` cards + two conversions to parametric
        //  (ah-oct-50-70, ah-dod-5); islamic family 82 -> 69, Islamic
        //  tab 68 -> 55, built-ins 307 -> 294, memberships 402 -> 389,
        //  lattice class 161 -> 138 (the ten converted cards leave
        //  `LATTICE_ORDER`; islamic LATTICE_ORDER 63 -> 40).
        //  M436: spaced-grid Hankin gap-grid registration (2026-12-28,
        //  orchestrator landing of the hankin-gap experiment branch
        //  `hankin-gap-strong-dodec` @ 6337044 + 16 registered cards):
        //  sixteen Experimental-primary, Islamic-family cards built on
        //  the additive outward-only gap-grid entry
        //  `hankin::build_cells_outward_gap_grid`; islamic family
        //  69 -> 85, Islamic tab stays 55 (Experimental primary),
        //  Experimental tab 15 -> 31, built-ins 294 -> 310,
        //  memberships 389 -> 405, docs/tilings 294 -> 310, islamic
        //  LATTICE_ORDER 40 -> 56, lattice class 138 -> 154 (all
        //  sixteen are LatticeTilings). All sixteen route to §3 Hankin
        //  constructions via the "Hankin greedy inference" method; the
        //  three P1 placeholder cards declare translational
        //  "periodic" so the Experimental symmetry line stays honest
        //  (browse.rs hides P1 in that staging tab).
        let sizes: Vec<usize> = tabs.iter().map(|t| t.cards.len()).collect();
        assert_eq!(
            sizes,
            crate::census::PER_TAB_SIZES,
            "per-tab census (update crate::census on registry landings)"
        );
        assert_eq!(
            r.len(),
            crate::census::REGISTRY_SIZE,
            "built-in tiling count (update crate::census on registry landings)"
        );
        assert_eq!(
            memberships,
            crate::census::TAB_MEMBERSHIPS,
            "membership census (update crate::census on registry landings)"
        );

        // The Wallpaper tab is the group catalog: exactly one card per
        // represented group, and the represented groups are precisely
        // the 17 groups minus the gap table.
        let wall = &tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Wallpaper)
            .unwrap();
        let mut groups: Vec<&WallpaperGroup> = wall
            .cards
            .iter()
            .filter_map(|c| c.group.as_ref())
            .collect();
        groups.sort_unstable_by_key(|g| {
            WallpaperGroup::ALL
                .iter()
                .position(|a| *a == **g)
                .unwrap()
        });
        assert_eq!(groups.len(), wall.cards.len(), "every Wallpaper card carries a group");
        assert_eq!(groups.len(), 17, "seventeen represented wallpaper groups");
        let expected: Vec<&WallpaperGroup> = WallpaperGroup::ALL
            .iter()
            .filter(|g| !tess_core::browse::WALLPAPER_GROUP_GAPS.contains(*g))
            .collect();
        assert_eq!(groups, expected, "represented groups = 17 - gaps");
    }

    /// Which family docs are guarded, and against which family
    /// `register()` (post-X1 the family's registration source is its
    /// `TILINGS` table, which `register()` iterates).
    /// Shared by the doc-sync guards below (cfg'd per family feature).
    fn family_cases()
    -> Vec<(&'static str, fn(tess_core::Registry) -> tess_core::Registry)> {
        // `mut` is unneeded only in builds with no family features
        // (every push below is cfg'd per family).
        #[allow(unused_mut)]
        let mut cases: Vec<(&'static str, fn(tess_core::Registry) -> tess_core::Registry)> =
            Vec::new();
        #[cfg(feature = "uniform")]
        cases.push(("uniform", crate::families::uniform::register));
        #[cfg(feature = "quasiperiodic")]
        cases.push(("quasiperiodic", crate::families::quasiperiodic::register));
        #[cfg(feature = "arrangements")]
        cases.push(("arrangements", crate::families::arrangements::register));
        #[cfg(feature = "pentagons")]
        cases.push(("pentagons", crate::families::pentagons::register));
        #[cfg(feature = "laves")]
        cases.push(("laves", crate::families::laves::register));
        #[cfg(feature = "kuniform")]
        cases.push(("kuniform", crate::families::kuniform::register));
        #[cfg(feature = "reptiles")]
        cases.push(("reptiles", crate::families::reptiles::register));
        #[cfg(feature = "aperiodic")]
        cases.push(("aperiodic", crate::families::aperiodic::register));
        #[cfg(feature = "pavers")]
        cases.push(("pavers", crate::families::pavers::register));
        #[cfg(feature = "islamic")]
        cases.push(("islamic", crate::families::islamic::register));
        #[cfg(feature = "isohedral")]
        cases.push(("isohedral", crate::families::isohedral::register));
        cases
    }

    /// Doc-sync guard, README tier: the README must mirror the registry —
    /// the census sentence ("N built-in tilings (M tab memberships)"),
    /// the per-tab counts in "The twelve tabs:" prose, and the per-family
    /// table (exactly one doc link per family, stating the family's
    /// registered size). Per-tiling specifications live in
    /// `docs/tilings/<id>.md` (guard: `tiling_docs_match_registry`) and
    /// per-family tables in `docs/families/<family>.md` (guard:
    /// `family_docs_match_registrations`). (History: this guard began
    /// life as `readme_catalog_matches_registry`, checking the README's
    /// inline catalog table; the 2026-11 docs restructure moved the
    /// per-tiling detail into `docs/tilings/` and left the README as the
    /// overview. Without such a guard the README once drifted to 119/133
    /// while the registry moved to 122/136 — 11 rows never landed.)
    #[test]
    fn readme_matches_registry() {
        /// The number immediately preceding `phrase` (digits only).
        fn phrase_number(text: &str, phrase: &str, what: &str) -> usize {
            let i = text
                .find(phrase)
                .unwrap_or_else(|| panic!("README phrase missing: {what}"));
            let before = text[..i].trim_end();
            let start = before
                .rfind(|c: char| !c.is_ascii_digit())
                .map_or(0, |p| p + 1);
            before[start..]
                .parse()
                .unwrap_or_else(|_| panic!("README number not parseable: {what}"))
        }

        let readme = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"),
        )
        .expect("README.md readable from crates/tess-tilings");
        let r = test_registry();
        let tabs = tess_core::browse_tabs(&r);
        let memberships: usize = tabs.iter().map(|t| t.cards.len()).sum();

        // Census sentence.
        assert_eq!(
            phrase_number(&readme, " built-in tilings (", "built-in census"),
            r.len(),
            "README built-in tiling count"
        );
        assert_eq!(
            phrase_number(&readme, " tab memberships)", "membership census"),
            memberships,
            "README tab-membership count"
        );

        // Per-tab prose counts, in canonical order. The README's tab
        // prose carries the same labels as the category tabs.
        let aliases = [
            "Uniform",
            "Two-Uniform",
            "Duals & variants",
            "Wallpaper",
            "Pentagon Types",
            "Isohedral",
            "Islamic",
            "Bonds & dissections",
            "Quasiperiodic",
            "Aperiodic",
            "Nonperiodic",
            "Experimental",
        ];
        for (tab, alias) in tabs.iter().zip(aliases) {
            let marker = format!("**{alias}** (");
            let i = readme
                .find(&marker)
                .unwrap_or_else(|| panic!("README per-tab prose missing for {alias}"));
            let digits: String = readme[i + marker.len()..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let n: usize = digits
                .parse()
                .unwrap_or_else(|_| panic!("README per-tab count not parseable for {alias}"));
            assert_eq!(n, tab.cards.len(), "README per-tab count for {alias}");
        }

        // Family table: exactly one doc link per family, and the count
        // cell must equal that family's registered size. (The README no
        // longer carries a per-tiling catalog table; per-tiling detail
        // lives in docs/tilings/<id>.md, guarded by
        // tiling_docs_match_registry.)
        assert_eq!(
            family_cases().len(),
            11,
            "README family table covers all eleven families"
        );
        for (fam, register) in family_cases() {
            let marker = format!("](docs/families/{fam}.md)");
            let rows: Vec<&str> =
                readme.lines().filter(|l| l.contains(&marker)).collect();
            assert_eq!(
                rows.len(),
                1,
                "README family table: exactly one row linking docs/families/{fam}.md"
            );
            let after = rows[0]
                .split(&marker)
                .nth(1)
                .expect("row contains its own marker");
            let digits: String = after
                .trim_start_matches([' ', '|'])
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let n: usize = digits
                .parse()
                .unwrap_or_else(|_| panic!("README family-table count not parseable for {fam}"));
            let fr = register(tess_core::Registry::new());
            assert_eq!(n, fr.len(), "README family-table count for {fam}");
        }
    }

    /// Doc-sync guard, census-surface tier: the remaining census-class
    /// numeric claims in the four doc surfaces — the README's word-form
    /// census claims `readme_matches_registry` does not cover, the
    /// `docs/INDEX.md` family/tab counts and per-family Tilings column,
    /// the `docs/DESIGN.md` family-count word, and the
    /// `docs/families/aperiodic.md` M168 status-line census — pinned
    /// against the live registry. This is the per-M-landing hand-check
    /// made permanent: a census-moving M-landing that forgets one of
    /// these surfaces fails CI naming the file. Line-scoped,
    /// whitespace-tolerant parsing; an anchor that is missing or
    /// ambiguous fails loudly (zero-or-one match per claim). The
    /// README census sentence / per-tab prose / family table are already
    /// pinned by `readme_matches_registry`; the `## Implemented (N
    /// tilings)` headings in `docs/families/*.md` are already pinned by
    /// `family_docs_match_registrations`; the historical status lines in
    /// `docs/families/aperiodic.md` (M34/M37/M38/M93) are frozen history
    /// and not pinned. The 1431 test-suite count is not a census claim
    /// and is not pinned (this job adds test fns and it would move).
    #[test]
    fn census_surface_docs_match_registry() {
        /// The whitespace-normalized single line containing `anchor_pos`.
        fn line_region(text: &str, anchor_pos: usize) -> String {
            let start = text[..anchor_pos]
                .rfind('\n')
                .map(|p| p + 1)
                .unwrap_or(0);
            let end = text[anchor_pos..]
                .find('\n')
                .map(|i| anchor_pos + i)
                .unwrap_or(text.len());
            text[start..end]
                .chars()
                .map(|c| if c.is_whitespace() { ' ' } else { c })
                .collect()
        }

        /// 1-based line number of the anchor at `anchor_pos`.
        fn anchor_line(text: &str, anchor_pos: usize) -> usize {
            text[..anchor_pos].chars().filter(|&c| c == '\n').count() + 1
        }

        /// The unique byte position of `anchor`; else panic loudly.
        fn unique_anchor(text: &str, anchor: &str, what: &str) -> usize {
            let positions: Vec<usize> =
                text.match_indices(anchor).map(|(i, _)| i).collect();
            match positions.len() {
                0 => panic!("{what}: anchor missing: {anchor:?}"),
                1 => positions[0],
                n => panic!("{what}: anchor ambiguous ({n} matches): {anchor:?}"),
            }
        }

        /// The parsed digit run immediately preceding `suffix` on the line.
        fn number_before_suffix(line: &str, suffix: &str, what: &str) -> usize {
            let s = line
                .find(suffix)
                .unwrap_or_else(|| panic!("{what}: suffix {suffix:?} missing on the anchor's line"));
            let before = line[..s].trim();
            let mut digits = String::new();
            for c in before.chars().rev() {
                if c.is_ascii_digit() {
                    digits.push(c);
                } else if !digits.is_empty() {
                    break;
                }
            }
            let digits: String = digits.chars().rev().collect();
            digits
                .parse()
                .unwrap_or_else(|_| panic!("{what}: number not parseable before {suffix:?}"))
        }

        /// The parsed digit run immediately following `marker` on the line.
        fn number_after_marker(line: &str, marker: &str, what: &str) -> usize {
            let i = line
                .find(marker)
                .unwrap_or_else(|| panic!("{what}: marker {marker:?} missing on the anchor's line"));
            let after = &line[i + marker.len()..];
            let mut digits = String::new();
            for c in after.chars() {
                if c.is_ascii_digit() {
                    digits.push(c);
                } else if !digits.is_empty() {
                    break;
                }
            }
            digits
                .parse()
                .unwrap_or_else(|_| panic!("{what}: no digit after {marker:?}"))
        }

        /// The English word immediately preceding `suffix` on the line.
        fn word_before_suffix(line: &str, suffix: &str, what: &str) -> String {
            let s = line
                .find(suffix)
                .unwrap_or_else(|| panic!("{what}: suffix {suffix:?} missing on the anchor's line"));
            let before = line[..s].trim_end();
            let mut word = String::new();
            for c in before.chars().rev() {
                if c.is_ascii_alphabetic() {
                    word.push(c);
                } else {
                    break;
                }
            }
            let word: String = word.chars().rev().collect();
            assert!(!word.is_empty(), "{what}: no word before {suffix:?}");
            word
        }

        /// The value an English small-number word stands for.
        fn word_value(word: &str) -> Option<usize> {
            Some(match word {
                "one" => 1,
                "two" => 2,
                "three" => 3,
                "four" => 4,
                "five" => 5,
                "six" => 6,
                "seven" => 7,
                "eight" => 8,
                "nine" => 9,
                "ten" => 10,
                "eleven" => 11,
                "twelve" => 12,
                "thirteen" => 13,
                "fourteen" => 14,
                "fifteen" => 15,
                "sixteen" => 16,
                "seventeen" => 17,
                "eighteen" => 18,
                "nineteen" => 19,
                "twenty" => 20,
                _ => return None,
            })
        }

        // ---- live values ----------------------------------------------

        let r = test_registry();
        let tabs = tess_core::browse_tabs(&r);
        let memberships: usize = tabs.iter().map(|t| t.cards.len()).sum();
        let tab_count = tess_core::TilingCategory::ALL.len();
        let family_count = family_cases().len();

        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

        // ---- README.md (remaining word-form census claims) ------------

        let readme = std::fs::read_to_string(docs_dir.join("../../README.md"))
            .expect("README.md readable from crates/tess-tilings");

        // "twelve tabs:" — the tab-count word (M254: the twelfth tab is
        // the Experimental staging tab; the anchor word travels with the
        // count, so a tab-count change re-anchors here).
        let anchor_pos = unique_anchor(
            &readme,
            "twelve tabs",
            "README.md: twelve-tabs word pin",
        );
        let line_no = anchor_line(&readme, anchor_pos);
        let line = line_region(&readme, anchor_pos);
        let word = word_before_suffix(
            &line,
            "tabs:",
            &format!("README.md line {line_no} twelve-tabs word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(tab_count),
            "README.md (line {line_no}): twelve-tabs word form"
        );

        // "The eleven families" — the family-count word.
        let anchor_pos = unique_anchor(
            &readme,
            "The eleven families",
            "README.md: The-eleven-families word pin",
        );
        let line_no = anchor_line(&readme, anchor_pos);
        let line = line_region(&readme, anchor_pos);
        let word = word_before_suffix(
            &line,
            "families",
            &format!("README.md line {line_no} family-count word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(family_count),
            "README.md (line {line_no}): The-eleven-families word form"
        );

        // "holds the 165 built-ins in eleven families" — the design-prose
        // built-in total and the family-count word.
        let anchor_pos = unique_anchor(
            &readme,
            " built-ins in eleven families",
            "README.md: built-ins-in-eleven-families pin",
        );
        let line_no = anchor_line(&readme, anchor_pos);
        let line = line_region(&readme, anchor_pos);
        let n = number_before_suffix(
            &line,
            " built-ins",
            &format!("README.md line {line_no} built-in tiling count pin"),
        );
        assert_eq!(
            n,
            r.len(),
            "README.md (line {line_no}): built-in tiling count"
        );
        let word = word_before_suffix(
            &line,
            "families",
            &format!("README.md line {line_no} family-count word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(family_count),
            "README.md (line {line_no}): built-ins-in-eleven-families word form"
        );

        // ---- docs/INDEX.md -------------------------------------------

        let index = std::fs::read_to_string(docs_dir.join("../../docs/INDEX.md"))
            .expect("docs/INDEX.md readable from crates/tess-tilings");

        // "the eleven families with doc links" — the family-count word.
        let anchor_pos = unique_anchor(
            &index,
            "eleven families with doc links",
            "docs/INDEX.md: eleven-families-with-doc-links word pin",
        );
        let line_no = anchor_line(&index, anchor_pos);
        let line = line_region(&index, anchor_pos);
        let word = word_before_suffix(
            &line,
            "families with doc links",
            &format!("docs/INDEX.md line {line_no} family-count word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(family_count),
            "docs/INDEX.md (line {line_no}): eleven-families-with-doc-links word form"
        );

        // "<N> files" — the per-tiling-documents count, pinned from the
        // census constants (one doc per registered tiling).
        let doc_files_anchor = format!("{} files", crate::census::TILING_DOC_FILES);
        let anchor_pos = unique_anchor(
            &index,
            &doc_files_anchor,
            "docs/INDEX.md: per-tiling-documents total pin",
        );
        let line_no = anchor_line(&index, anchor_pos);
        let line = line_region(&index, anchor_pos);
        let n = number_before_suffix(
            &line,
            " files)",
            &format!("docs/INDEX.md line {line_no} per-tiling-documents total pin"),
        );
        assert_eq!(
            n,
            r.len(),
            "docs/INDEX.md (line {line_no}): per-tiling-documents count"
        );

        // "the twelve-tab gallery taxonomy" — the tab-count word.
        let anchor_pos = unique_anchor(
            &index,
            "twelve-tab gallery taxonomy",
            "docs/INDEX.md: twelve-tab word pin",
        );
        let line_no = anchor_line(&index, anchor_pos);
        let line = line_region(&index, anchor_pos);
        let word = word_before_suffix(
            &line,
            "-tab gallery taxonomy",
            &format!("docs/INDEX.md line {line_no} twelve-tab word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(tab_count),
            "docs/INDEX.md (line {line_no}): twelve-tab-gallery-taxonomy word form"
        );

        // Per-family Tilings column: one row per family, the count cell
        // equal to that family's registered size.
        let row_count = index.matches("](families/").count();
        assert_eq!(
            row_count,
            family_count,
            "docs/INDEX.md: per-family table must have one row per family (expected {family_count}, got {row_count})"
        );
        for (fam, register) in family_cases() {
            let marker = format!("](families/{fam}.md)");
            let anchor_pos = unique_anchor(
                &index,
                &marker,
                &format!("docs/INDEX.md: per-family Tilings column pin ({fam})"),
            );
            let line_no = anchor_line(&index, anchor_pos);
            let line = line_region(&index, anchor_pos);
            let n = number_after_marker(
                &line,
                &marker,
                &format!("docs/INDEX.md (line {line_no}): per-family Tilings column count for {fam}"),
            );
            let fr = register(tess_core::Registry::new());
            assert_eq!(
                n,
                fr.len(),
                "docs/INDEX.md (line {line_no}): per-family Tilings column count for {fam}"
            );
        }

        // ---- docs/DESIGN.md -------------------------------------------

        let design = std::fs::read_to_string(docs_dir.join("../../docs/DESIGN.md"))
            .expect("docs/DESIGN.md readable from crates/tess-tilings");

        // "eleven family features" — the family-count word.
        let anchor_pos = unique_anchor(
            &design,
            "eleven family features",
            "docs/DESIGN.md: eleven-family-features word pin",
        );
        let line_no = anchor_line(&design, anchor_pos);
        let line = line_region(&design, anchor_pos);
        let word = word_before_suffix(
            &line,
            "family features",
            &format!("docs/DESIGN.md line {line_no} family-count word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(family_count),
            "docs/DESIGN.md (line {line_no}): eleven-family-features word form"
        );

        // ---- docs/families/aperiodic.md ------------------------------

        let aperiodic = std::fs::read_to_string(
            docs_dir.join("../../docs/families/aperiodic.md"),
        )
        .expect("docs/families/aperiodic.md readable from crates/tess-tilings");

        // "258 tilings, 353 memberships" — the M168 status-line census
        // (not the historical M34/M37/M38/M93 status lines, which are
        // frozen history, not live census). The test-suite count on the
        // same line is NOT pinned: it is not a census claim, and every
        // job adds test fns which would move it.
        let anchor_pos = unique_anchor(
            &aperiodic,
            "presentation (M168). ",
            "docs/families/aperiodic.md: M168 status-line pin",
        );
        let line_no = anchor_line(&aperiodic, anchor_pos);
        let line = line_region(&aperiodic, anchor_pos);
        let n = number_before_suffix(
            &line,
            " tilings,",
            &format!("docs/families/aperiodic.md line {line_no} M168 status-line total pin"),
        );
        assert_eq!(
            n,
            r.len(),
            "docs/families/aperiodic.md (line {line_no}): M168 status-line built-in total"
        );
        let m = number_before_suffix(
            &line,
            " memberships,",
            &format!("docs/families/aperiodic.md line {line_no} M168 status-line membership pin"),
        );
        assert_eq!(
            m,
            memberships,
            "docs/families/aperiodic.md (line {line_no}): M168 status-line membership count"
        );

        // ---- docs/TAXONOMY.md --------------------------------------

        let taxonomy = std::fs::read_to_string(docs_dir.join("../../docs/TAXONOMY.md"))
            .expect("docs/TAXONOMY.md readable from crates/tess-tilings");

        // "twelve since 2026-11-29" — the tab-count word (the M76 "ten
        // tabs" snapshot and the "eleven since 2026-11-24" Isohedral-tab
        // step are frozen history on the same sentence; the live claim,
        // twelve since the M254 Experimental staging tab, is what is
        // pinned here). The anchor embeds no number/word so a move of
        // the claim still locates the line and fails on the value, not
        // on a vanished anchor.
        let anchor_pos = unique_anchor(
            &taxonomy,
            " since 2026-11-29",
            "docs/TAXONOMY.md: twelve-since tab-count word pin",
        );
        let line_no = anchor_line(&taxonomy, anchor_pos);
        let line = line_region(&taxonomy, anchor_pos);
        let word = word_before_suffix(
            &line,
            "since 2026-11-29",
            &format!("docs/TAXONOMY.md line {line_no} tab-count word pin"),
        );
        assert_eq!(
            word_value(&word),
            Some(tab_count),
            "docs/TAXONOMY.md (line {line_no}): twelve-since word form"
        );

        // "353 memberships over the 258 implemented tilings; the 95 extra
        // are" — the live membership census and the derived "extra"
        // arithmetic: extra == memberships - built-ins, both live
        // values. The per-tab `**Label** (N)` figures in the same file
        // are pinned against the live per-tab census further below
        // (M384 audit repair: a stale comment here used to claim
        // `registry_groups_are_complete_and_canonically_ordered` pinned
        // them — it pins the lib.rs vector, not this doc — and the
        // unguarded surface let two stale-figure defects through:
        // README's caught by the M383 pool, TAXONOMY's by the
        // M380-383 audit).
        let anchor_pos = unique_anchor(
            &taxonomy,
            " memberships over the",
            "docs/TAXONOMY.md: memberships-over-built-ins pin",
        );
        let line_no = anchor_line(&taxonomy, anchor_pos);
        let line = line_region(&taxonomy, anchor_pos);
        let m = number_before_suffix(
            &line,
            " memberships",
            &format!("docs/TAXONOMY.md line {line_no} membership count pin"),
        );
        assert_eq!(
            m,
            memberships,
            "docs/TAXONOMY.md (line {line_no}): membership count"
        );
        let n = number_before_suffix(
            &line,
            " implemented tilings",
            &format!("docs/TAXONOMY.md line {line_no} built-in total pin"),
        );
        assert_eq!(
            n,
            r.len(),
            "docs/TAXONOMY.md (line {line_no}): built-in total"
        );
        let extra = number_before_suffix(
            &line,
            " extra are",
            &format!("docs/TAXONOMY.md line {line_no} extra-secondary-memberships pin"),
        );
        assert_eq!(
            extra,
            memberships - r.len(),
            "docs/TAXONOMY.md (line {line_no}): extra secondary-memberships arithmetic"
        );

        // The twelve-tab `**Label** (N)` figure list (M384 audit repair
        // F1/F2): every pair is pinned against the live per-tab census.
        // The haystack is whitespace-normalized (the doc hard-wraps the
        // list, including MID-LABEL — `**Pentagon\nTypes** (15)` — so a
        // raw-text match is not wrap-safe), and each pair is matched
        // independently so a stale figure fails with the tab named.
        let taxonomy_flat = taxonomy.split_whitespace().collect::<Vec<_>>().join(" ");
        for tab in &tabs {
            let pair = format!("**{}** ({})", tab.category.label(), tab.cards.len());
            assert!(
                taxonomy_flat.contains(&pair),
                "docs/TAXONOMY.md: per-tab figure missing/stale — expected {pair} (the twelve-tab list must carry the live per-tab census)"
            );
        }

        // "seventeen tilings appear under the Wallpaper catalog" — the
        // wallpaper-catalog card count word.
        let anchor_pos = unique_anchor(
            &taxonomy,
            " tilings appear under the Wallpaper",
            "docs/TAXONOMY.md: wallpaper-catalog seventeen-tilings word pin",
        );
        let line_no = anchor_line(&taxonomy, anchor_pos);
        let line = line_region(&taxonomy, anchor_pos);
        let word = word_before_suffix(
            &line,
            "tilings appear",
            &format!("docs/TAXONOMY.md line {line_no} wallpaper-catalog card-count word pin"),
        );
        let wallpaper_cards = tabs
            .iter()
            .find(|t| t.category == tess_core::TilingCategory::Wallpaper)
            .unwrap()
            .cards
            .len();
        assert_eq!(
            word_value(&word),
            Some(wallpaper_cards),
            "docs/TAXONOMY.md (line {line_no}): seventeen-tilings-under-Wallpaper word form"
        );
    }

    /// A ledger guard, not a census guard: the M-numbers cited in this
    /// file's own `// Census of today's taxonomy` comment block must all
    /// appear as CHANGELOG headers (audit VII measured this bijection
    /// once by hand: 0 STALE, 101 census M-numbers, all present).
    ///
    /// Scope guard: only census ⊆ CHANGELOG-headers is asserted. The
    /// converse is deliberately NOT asserted — the CHANGELOG is the
    /// pre-repo-era ledger (M3–M38 etc. carry no census rows), audit VII
    /// documented those as FIDEL-OK.
    ///
    /// Block-extraction rule (load-bearing, re-derived every run): the
    /// census-comment block is anchored on the first line whose trimmed
    /// content starts with `// Census of today`; it extends over every
    /// following line whose trimmed content starts with `//`; it ends at
    /// the first non-comment line. It never depends on line numbers, so
    /// a comment edit elsewhere in the file cannot shift the block, and
    /// a benign edit adding/removing M-note comment lines INSIDE the
    /// block is simply picked up (a new M-note with no CHANGELOG header
    /// fails this fn naming it).
    ///
    /// Dup-M clause: NOT pinned. M-tokens repeat legitimately in the
    /// current block (each M is named once in the header M-list and again
    /// in its per-family `-> M<N>` note lines — 22 distinct M-numbers on
    /// multiple lines, M99 on 3 lines). A repeated M-note LINE would be a
    /// copy-paste bug, but no such repeated-line signal is sound today.
    #[test]
    fn census_m_ledger_matches_changelog() {
        /// `\b`-style word byte for the M-token scanner.
        fn is_word_byte(b: u8) -> bool {
            b.is_ascii_alphanumeric() || b == b'_'
        }

        /// The M-numbers with word boundaries (``\bM([0-9]+)\b``).
        fn m_tokens(text: &str) -> Vec<u32> {
            let bytes = text.as_bytes();
            let mut out = Vec::new();
            let mut i = 0;
            while i < bytes.len() {
                if bytes[i] == b'M' {
                    let before_ok = i == 0 || !is_word_byte(bytes[i - 1]);
                    let mut j = i + 1;
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                    let after_ok = j == bytes.len() || !is_word_byte(bytes[j]);
                    if before_ok && j > i + 1 && after_ok {
                        out.push(
                            text[i + 1..j]
                                .parse::<u32>()
                                .expect("M-token digits parse as u32"),
                        );
                    }
                    i = j.max(i + 1);
                } else {
                    i += 1;
                }
            }
            out
        }

        let manifest = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let lib_src = std::fs::read_to_string(manifest.join("src/lib.rs"))
            .expect("src/lib.rs readable from crates/tess-tilings");

        // Extraction rule (see fn doc): header anchor + consecutive-//
        // lines. Re-derived from the file every run.
        let lines: Vec<&str> = lib_src.lines().collect();
        let header_idx = lines
            .iter()
            .position(|l| l.trim_start().starts_with("// Census of today"))
            .expect("census-comment header line missing from src/lib.rs");
        let mut block_end = header_idx;
        while block_end < lines.len()
            && lines[block_end].trim_start().starts_with("//")
        {
            block_end += 1;
        }
        let block = lines[header_idx..block_end].join("\n");

        let mut census_ms: Vec<u32> = m_tokens(&block);
        census_ms.sort_unstable();
        census_ms.dedup();
        assert!(
            !census_ms.is_empty(),
            "census-comment block extracted but contained no M-tokens"
        );

        // CHANGELOG header matcher (audit VII): the header LINE must
        // match `^\s*- 20\d\d-` — the M-token counts ONLY the
        // header line, never the body (body references do not count).
        let changelog = std::fs::read_to_string(
            manifest.join("../../docs/history/CHANGELOG.md"),
        )
        .expect("docs/history/CHANGELOG.md readable from crates/tess-tilings");
        let mut header_ms: Vec<u32> = Vec::new();
        let mut header_line_count = 0usize;
        for line in changelog.lines() {
            let t = line.trim_start();
            let bytes = t.as_bytes();
            let is_header = bytes.len() >= 7
                && t.starts_with("- 20")
                && bytes[4].is_ascii_digit()
                && bytes[5].is_ascii_digit()
                && bytes[6] == b'-';
            if is_header {
                header_line_count += 1;
                header_ms.extend(m_tokens(line));
            }
        }
        header_ms.sort_unstable();
        header_ms.dedup();

        assert!(
            !header_ms.is_empty(),
            "no CHANGELOG header lines matched the audit VII matcher"
        );

        // Assert: every census M-number is a CHANGELOG header. Failure
        // names EVERY missing M-number (not just the first).
        let missing: Vec<String> = census_ms
            .iter()
            .filter(|m| !header_ms.contains(m))
            .map(|m| format!("M{m}"))
            .collect();
        assert!(
            missing.is_empty(),
            "census-comment M-number(s) missing from CHANGELOG headers: {} \
             (census block: {} M-numbers, CHANGELOG headers: {} unique M-numbers, \
             {header_line_count} header lines) — every '// M<N>' note and header \
             M-list entry must land with a CHANGELOG header line \
             (audit VII matcher: '^\\s*- 20\\d\\d-', M-tokens on the header line only). \
             Scope guard: census ⊆ headers only, never the converse.",
            missing.join(", "),
            census_ms.len(),
            header_ms.len()
        );
    }

    /// Doc-sync guard, per-tiling tier: every registered tiling must own
    /// `docs/tilings/<id>.md`, titled with its registry name, and every
    /// family doc's "Per-tiling documents" section must link exactly its
    /// family's registered ids (section-scoped, so prose cross-links
    /// elsewhere in the family doc are tolerated). This is the third
    /// tier of the doc-sync guards: README overview (readme_matches_
    /// registry) → family docs (family_docs_match_registrations) →
    /// per-tiling documents.
    #[test]
    fn tiling_docs_match_registry() {
        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");
        let r = test_registry();
        for t in r.iter() {
            let path = docs_dir.join(format!("{}.md", t.id()));
            let doc = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("docs/tilings/{}.md readable: {e}", t.id()));
            let h1 = doc
                .lines()
                .next()
                .unwrap_or_else(|| panic!("docs/tilings/{}.md empty", t.id()));
            assert_eq!(
                h1,
                format!("# {}", t.name()),
                "docs/tilings/{}.md title must match the registry name",
                t.id()
            );
        }

        for (fam, register) in family_cases() {
            let doc = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("../../docs/families/{fam}.md")),
            )
            .unwrap_or_else(|e| panic!("docs/families/{fam}.md readable: {e}"));
            let r = register(tess_core::Registry::new());
            let s = doc
                .find("## Per-tiling documents")
                .unwrap_or_else(|| panic!("docs/families/{fam}.md '## Per-tiling documents' section"));
            let section_end = doc[s + 1..]
                .find("\n## ")
                .map_or(doc.len(), |i| s + 1 + i);
            let mut ids: Vec<&str> = doc[s..section_end]
                .lines()
                .filter_map(|l| l.strip_prefix("- [`"))
                .map(|rest| {
                    rest.split('`')
                        .next()
                        .expect("Per-tiling-documents link id has a closing backtick")
                })
                .collect();
            ids.sort_unstable();
            let mut expected: Vec<&str> = r.iter().map(|t| t.id()).collect();
            expected.sort_unstable();
            assert_eq!(
                ids, expected,
                "docs/families/{fam}.md Per-tiling-documents section must link every \
                 registered id of the family exactly once (missing, stale, or duplicated)"
            );
        }
    }

    /// Doc-sync guard, symmetry tier: every per-tiling doc's metadata line
    /// (the line starting with a backtick) must declare the wallpaper-group
    /// and lattice tokens the registry declares for that tiling — matching
    /// `declared_symmetry()` Display strings byte for byte — and docs for
    /// tilings the registry leaves symmetry-undeclared (`None`) must omit
    /// both tokens. Pinned against the registry, never against a
    /// hand-maintained table: a doc that loses a token, an extra token, or a
    /// stale token (or a registry symmetry change that no doc reflects)
    /// fails here with the id and the mismatch. Covers every registered
    /// tiling (the registry-size pin lives in [`crate::census`]).
    #[test]
    fn tiling_docs_metadata_tokens_match_registry() {
        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");
        let r = test_registry();
        assert_eq!(
            r.len(),
            crate::census::REGISTRY_SIZE,
            "registry census (this tier covers all registered docs)"
        );
        let n_docs = std::fs::read_dir(&docs_dir)
            .expect("docs/tilings readable")
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().map_or(false, |x| x == "md"))
            .count();
        assert_eq!(
            n_docs,
            r.len(),
            "docs/tilings must carry exactly one doc per registered tiling (registry={}, docs={})",
            r.len(),
            n_docs
        );

        let mut with_tokens = 0usize;
        for t in r.iter() {
            let path = docs_dir.join(format!("{}.md", t.id()));
            let doc = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("docs/tilings/{}.md readable: {e}", t.id()));
            let meta = doc
                .lines()
                .find(|l| l.trim_start().starts_with('`'))
                .unwrap_or_else(|| {
                    panic!("docs/tilings/{}.md has no metadata line", t.id())
                });

            let doc_group = meta.find("wallpaper group `").map(|i| {
                let rest = &meta[i + "wallpaper group `".len()..];
                rest.split('`')
                    .next()
                    .expect("wallpaper-group token has a closing backtick")
            });
            let doc_lattice = meta.find(" lattice").map(|i| {
                meta[..i]
                    .rsplit(|c: char| !c.is_ascii_lowercase() && c != '-')
                    .next()
                    .unwrap_or("")
            }).filter(|w| !w.is_empty());

            match t.declared_symmetry() {
                Some(s) => {
                    with_tokens += 1;
                    let expected_group = s.group.to_string();
                    let expected_lattice = s.lattice.to_string();
                    assert_eq!(
                        doc_group.as_deref(),
                        Some(expected_group.as_str()),
                        "docs/tilings/{}.md metadata wallpaper-group token must match the registry (expected `{expected_group}`)",
                        t.id()
                    );
                    assert_eq!(
                        doc_lattice.as_deref(),
                        Some(expected_lattice.as_str()),
                        "docs/tilings/{}.md metadata lattice token must match the registry (expected `{expected_lattice}`)",
                        t.id()
                    );
                }
                None => {
                    assert!(
                        doc_group.is_none() && doc_lattice.is_none(),
                        "docs/tilings/{}.md must omit symmetry tokens (registry declares none), saw group `{:?}` lattice `{:?}`",
                        t.id(),
                        doc_group,
                        doc_lattice
                    );
                }
            }
        }

        // A pin that silently passes while carrying no tokens is a bug:
        // the registry must drive a non-trivial token population.
        let expected_symmetry_docs = r.iter().filter(|t| t.declared_symmetry().is_some()).count();
        assert!(expected_symmetry_docs > 0, "registry declares no symmetry — pin would be vacuous");
        assert_eq!(
            with_tokens, expected_symmetry_docs,
            "docs carrying symmetry tokens must equal the tilings declaring symmetry"
        );
    }

    /// Doc-sync guard for the per-family docs: each
    /// `docs/families/<family>.md` must state its family's registered
    /// size in the "Implemented (N tilings)" heading and list every
    /// registered id of that family exactly once across its tables —
    /// and no others (the drift that shipped 119 rows for a 122-tiling
    /// registry — 27 rows never landed, and a mis-merge absorbed the
    /// two-uniform/dual/pentagon tables into the paver-bonds table
    /// without section headers — is what this guard prevents, now per
    /// family so a failure names the one file to fix).
    #[test]
    fn family_docs_match_registrations() {
        let cases = family_cases();
        assert!(!cases.is_empty(), "at least one family doc is guarded");

        for (fam, register) in cases {
            let doc = std::fs::read_to_string(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join(format!("../../docs/families/{fam}.md")),
            )
            .unwrap_or_else(|e| panic!("docs/families/{fam}.md readable: {e}"));
            let r = register(tess_core::Registry::new());

            let heading = doc
                .find("## Implemented (")
                .unwrap_or_else(|| panic!("docs/families/{fam}.md '## Implemented (' heading"));
            let heading_end = heading + "## Implemented (".len();
            let digits: String = doc[heading_end..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let n: usize = digits
                .parse()
                .unwrap_or_else(|_| panic!("docs/families/{fam}.md census not parseable"));
            assert_eq!(n, r.len(), "docs/families/{fam}.md Implemented census heading");

            // The Implemented section runs to the family's Build arcs.
            let section_end = doc[heading_end..]
                .find("\n## Build arcs")
                .map_or(doc.len(), |i| heading_end + i);
            let mut ids: Vec<&str> = doc[heading..section_end]
                .lines()
                .filter_map(|l| l.strip_prefix("| `"))
                .map(|rest| {
                    rest.split('`')
                        .next()
                        .expect("Implemented row id has a closing backtick")
                })
                .collect();
            ids.sort_unstable();
            let mut expected: Vec<&str> = r.iter().map(|t| t.id()).collect();
            expected.sort_unstable();
            assert_eq!(
                ids, expected,
                "docs/families/{fam}.md Implemented section must list every {fam} \
                 id exactly once (missing, stale, or duplicated rows)"
            );
        }
    }

    // -----------------------------------------------------------------
    // Doc-sync guard, per-tiling per-cell count tier: the audit-IV
    // derivations (2026-11) made permanent. For each verified per-cell
    // doc claim in `docs/tilings/<id>.md` — 7 hankin + 3 stragglers
    // (girih-w85, pentagon-10, pentagon-13) + 18 kuniform 2-uniform
    // primals (28 docs total) — the claimed number must equal the cell
    // count of the tiling built by its public constructor
    // (`LatticeTiling::cells.len()`; one Cell per motif face for hankin,
    // one Cell per tile per cell for lattice tables — the same
    // measurement audit IV used: the derived-vs-claimed tables live in
    // `.scratch/hankin-doc-verify/` and `.scratch/kuniform-doc-verify/`).
    //
    // The claim is parsed *tolerantly* on purpose: nothing depends on
    // line numbers, the metadata line, or the exact phrasing — the doc
    // may say "N faces per cell", "N faces per unit cell", "N tiles per
    // hexagonal cell", "N tiles/cell", or any other bare
    // "N (faces|tiles) (per [unit|hexagonal] cell | / cell)" token.
    // A doc with zero or more than one matching token fails loudly
    // rather than being silently skipped. The concurrent metadata-line
    // normalization job (group/lattice tokens) can reformat the header
    // without disturbing this pin.
    #[cfg(all(feature = "islamic", feature = "kuniform", feature = "pentagons"))]
    #[test]
    fn tiling_doc_claims_match_constructors() {
        use crate::families::islamic::girih_w85::girih_w85;
        use crate::families::islamic::hankin_3_3_3_4_4::hankin_3_3_3_4_4;
        use crate::families::islamic::hankin_3_3_4_3_4::hankin_3_3_4_3_4;
        use crate::families::islamic::hankin_3_4_6_4::hankin_3_4_6_4;
        use crate::families::islamic::hankin_3_6_3_6::hankin_3_6_3_6;
        use crate::families::islamic::hankin_3_12_12::hankin_3_12_12;
        use crate::families::islamic::hankin_4_6_12::hankin_4_6_12;
        use crate::families::islamic::hankin_square_two_point::hankin_square_two_point;
        use crate::families::kuniform::kuniform::{
            kuniform_n1, kuniform_n2, kuniform_n3, kuniform_n4, kuniform_n5, kuniform_n6,
            kuniform_n7, kuniform_n8, kuniform_n9, kuniform_n12, kuniform_n13, kuniform_n14,
            kuniform_n15, kuniform_n16, kuniform_n17, kuniform_n18, kuniform_n19, kuniform_n20,
        };
        use crate::families::pentagons::pentagon10::spec as pentagon10_spec;
        use crate::families::pentagons::pentagon13::spec as pentagon13_spec;
        use crate::lattice::LatticeTiling;

        /// Parse the doc's single per-cell count claim (see the doc
        /// comment above for the tolerant grammar). Fails loudly when
        /// the doc carries zero or more than one matching token.
        fn per_cell_claim(doc: &str, id: &str) -> usize {
            let tokens: Vec<&str> = doc
                .split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .filter(|t| !t.is_empty())
                .collect();
            let mut matches = 0usize;
            let mut value = 0usize;
            for (i, t) in tokens.iter().enumerate() {
                if !t.chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                let n: usize = t.parse().unwrap();
                let noun_ok = matches!(tokens.get(i + 1), Some(&"faces") | Some(&"tiles"));
                if !noun_ok {
                    continue;
                }
                let mut j = i + 2;
                if tokens.get(j) == Some(&"per") {
                    j += 1;
                }
                if matches!(tokens.get(j), Some(&"unit") | Some(&"hexagonal")) {
                    j += 1;
                }
                if tokens.get(j) == Some(&"cell") {
                    matches += 1;
                    value = n;
                }
            }
            assert_eq!(
                matches, 1,
                "docs/tilings/{id}.md: expected exactly one per-cell count claim \
                 (N faces/tiles per [unit|hexagonal] cell | N tiles/cell), found {matches}"
            );
            value
        }

        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");

        let cases: Vec<(&str, fn() -> LatticeTiling)> = vec![
            // Hankin family (audit IV, 7 docs).
            ("hankin-4-6-12", hankin_4_6_12),
            ("hankin-3-12-12", hankin_3_12_12),
            ("hankin-square-two-point", hankin_square_two_point),
            ("hankin-3-6-3-6", hankin_3_6_3_6),
            ("hankin-3-4-6-4", hankin_3_4_6_4),
            ("hankin-3-3-3-4-4", hankin_3_3_3_4_4),
            ("hankin-3-3-4-3-4", hankin_3_3_4_3_4),
            // Stragglers (audit IV, 3 docs).
            ("girih-w85", girih_w85),
            ("pentagon-10", pentagon10_spec),
            ("pentagon-13", pentagon13_spec),
            // Kuniform primals (audit IV, 18 docs — unpinned at the time
            // of writing: their doc claims were never pinned anywhere).
            ("kuniform-n1", kuniform_n1),
            ("kuniform-n2", kuniform_n2),
            ("kuniform-n3", kuniform_n3),
            ("kuniform-n4", kuniform_n4),
            ("kuniform-n5", kuniform_n5),
            ("kuniform-n6", kuniform_n6),
            ("kuniform-n7", kuniform_n7),
            ("kuniform-n8", kuniform_n8),
            ("kuniform-n9", kuniform_n9),
            ("kuniform-n12", kuniform_n12),
            ("kuniform-n13", kuniform_n13),
            ("kuniform-n14", kuniform_n14),
            ("kuniform-n15", kuniform_n15),
            ("kuniform-n16", kuniform_n16),
            ("kuniform-n17", kuniform_n17),
            ("kuniform-n18", kuniform_n18),
            ("kuniform-n19", kuniform_n19),
            ("kuniform-n20", kuniform_n20),
        ];

        for (id, make) in cases {
            let tiling = make();
            assert_eq!(
                tiling.id(), id,
                "docs/tilings/{id}.md: constructor id mismatch (doc id != constructor id)"
            );
            let doc = std::fs::read_to_string(docs_dir.join(format!("{id}.md")))
                .unwrap_or_else(|e| panic!("docs/tilings/{id}.md readable: {e}"));
            let claimed = per_cell_claim(&doc, id);
            assert_eq!(
                claimed,
                tiling.cells.len(),
                "docs/tilings/{id}.md: doc claims {claimed} per cell but the constructor produces {}",
                tiling.cells.len()
            );
        }
    }

    /// Kuniform dual doc pin. The 17 `kuniform-dual-*` docs claim, per cell,
    /// either an explicit "N faces over the primal's V vertex orbits" token
    /// (5 orbit-token docs — kuniform-dual-n3, n4, n14, n15, n16) or a
    /// face-by-polygon-type enumeration ("1 regular hexagon + 6 congruent
    /// quadrilaterals per cell" — the other 12). The constructors emit one
    /// canonical dual face per primal-vertex orbit
    /// (`families/kuniform/dual.rs`: "the per-cell table holds one canonical
    /// dual face per primal-vertex orbit, so every dual face is emitted
    /// exactly once by exactly one cell"), so the claimed per-cell face
    /// count equals `tiling.cells.len()` in both grammars. The orbit-token
    /// docs additionally pin the cross-check N == V == cells.len().
    ///
    /// The enumeration grammar is tolerant by design: it sums, over the text
    /// between the group parenthetical and the first " per cell", every
    /// (number, modifier?, polygon-noun) triple. Modifiers are "congruent" /
    /// "regular" / "isosceles" / "unit" plus bare-digit angle fragments
    /// (the `30°/60°/90°` token); polygon nouns are hexagon(s) /
    /// quadrilateral(s) / pentagon(s) / triangle(s) / kite(s) / rhombus /
    /// square(s). Parenthetical spans are stripped first — they carry side
    /// lengths, areas, orbit names and M-numbers, none of which is a face
    /// count. A doc whose enumeration or orbit token does not parse fails
    /// loudly rather than being silently skipped.
    #[cfg(feature = "kuniform")]
    #[test]
    fn kuniform_dual_doc_claims_match_constructors() {
        use crate::families::kuniform::dual::{
            kuniform_dual_n1, kuniform_dual_n2, kuniform_dual_n3, kuniform_dual_n4,
            kuniform_dual_n5, kuniform_dual_n6, kuniform_dual_n7, kuniform_dual_n8,
            kuniform_dual_n9, kuniform_dual_n12, kuniform_dual_n13, kuniform_dual_n14,
            kuniform_dual_n15, kuniform_dual_n16, kuniform_dual_n17, kuniform_dual_n18,
            kuniform_dual_n19, kuniform_dual_n20, kuniform_dual_p6m, kuniform_dual_pmm,
        };
        use crate::lattice::LatticeTiling;

        /// Alphanumeric/'-' tokens — drops everything else.
        fn tokens(s: &str) -> Vec<&str> {
            s.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
                .filter(|t| !t.is_empty())
                .collect()
        }

        /// Drop parenthetical spans (keeping the text outside them).
        fn strip_parens(s: &str) -> String {
            let mut out = String::new();
            let mut depth = 0usize;
            for c in s.chars() {
                match c {
                    '(' => depth += 1,
                    ')' => depth = depth.saturating_sub(1),
                    _ if depth == 0 => out.push(c),
                    _ => {}
                }
            }
            out
        }

        /// Sum every (number, modifier?, polygon-noun) triple in the
        /// face-enumeration region (the text between the group parenthetical
        /// and the first " per cell").
        fn enumeration_total(head_region: &str, id: &str) -> usize {
            let stripped = strip_parens(head_region);
            let toks = tokens(&stripped);
            let mut total = 0usize;
            let mut count = 0usize;
            let mut i = 0usize;
            while i < toks.len() {
                let t = toks[i];
                if !t.chars().all(|c| c.is_ascii_digit()) {
                    i += 1;
                    continue;
                }
                let n: usize = t.parse().unwrap();
                let mut j = i + 1;
                let mut matched_noun = false;
                loop {
                    match toks.get(j) {
                        // bare-digit angle fragments (30°/60°/90°) and
                        // modifier words are skipped; a polygon noun ends
                        // the triple
                        Some(&m) if m.chars().all(|c| c.is_ascii_digit()) => j += 1,
                        Some(&m)
                            if matches!(m, "congruent" | "regular" | "isosceles" | "unit") =>
                        {
                            j += 1
                        }
                        Some(&noun)
                            if matches!(
                                noun,
                                "hexagon"
                                    | "hexagons"
                                    | "quadrilateral"
                                    | "quadrilaterals"
                                    | "pentagon"
                                    | "pentagons"
                                    | "triangle"
                                    | "triangles"
                                    | "kite"
                                    | "kites"
                                    | "rhombus"
                                    | "rhombi"
                                    | "square"
                                    | "squares"
                            ) =>
                        {
                            matched_noun = true;
                            break;
                        }
                        _ => break,
                    }
                }
                if matched_noun {
                    total += n;
                    count += 1;
                    i = j + 1;
                } else {
                    i += 1;
                }
            }
            assert!(
                count >= 1,
                "docs/tilings/{id}.md: no polygon-count claims found in face-enumeration region"
            );
            total
        }

        /// Parse the "N faces over the primal's V vertex orbits" token, if
        /// present. Returns (N, V).
        fn orbit_token(line: &str, id: &str) -> Option<(usize, usize)> {
            let toks = tokens(line);
            let Some(f) = toks.iter().position(|&t| t == "faces") else {
                return None;
            };
            let n_faces: usize = toks
                .get(f.wrapping_sub(1))
                .and_then(|t| t.parse().ok())
                .unwrap_or_else(|| {
                    panic!("docs/tilings/{id}.md: 'N faces over the primal' — N missing")
                });
            let orbits_idx = toks
                .iter()
                .rposition(|&t| t == "orbits")
                .unwrap_or_else(|| {
                    panic!("docs/tilings/{id}.md: 'N faces over the primal' — orbits missing")
                });
            assert_eq!(
                toks.get(orbits_idx.wrapping_sub(1)),
                Some(&"vertex"),
                "docs/tilings/{id}.md: expected 'V vertex orbits' token"
            );
            let v_orbits: usize = toks
                .get(orbits_idx.wrapping_sub(2))
                .and_then(|t| t.parse().ok())
                .unwrap_or_else(|| {
                    panic!("docs/tilings/{id}.md: 'V vertex orbits' — V missing")
                });
            Some((n_faces, v_orbits))
        }

        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");

        let cases: Vec<(&str, fn() -> LatticeTiling)> = vec![
            ("kuniform-dual-p6m", kuniform_dual_p6m),
            ("kuniform-dual-pmm", kuniform_dual_pmm),
            ("kuniform-dual-n1", kuniform_dual_n1),
            ("kuniform-dual-n2", kuniform_dual_n2),
            ("kuniform-dual-n3", kuniform_dual_n3),
            ("kuniform-dual-n4", kuniform_dual_n4),
            ("kuniform-dual-n5", kuniform_dual_n5),
            ("kuniform-dual-n8", kuniform_dual_n8),
            ("kuniform-dual-n6", kuniform_dual_n6),
            ("kuniform-dual-n7", kuniform_dual_n7),
            ("kuniform-dual-n9", kuniform_dual_n9),
            ("kuniform-dual-n12", kuniform_dual_n12),
            ("kuniform-dual-n13", kuniform_dual_n13),
            ("kuniform-dual-n14", kuniform_dual_n14),
            ("kuniform-dual-n15", kuniform_dual_n15),
            ("kuniform-dual-n16", kuniform_dual_n16),
            ("kuniform-dual-n17", kuniform_dual_n17),
            ("kuniform-dual-n18", kuniform_dual_n18),
            ("kuniform-dual-n19", kuniform_dual_n19),
            ("kuniform-dual-n20", kuniform_dual_n20),
        ];

        for (id, make) in cases {
            let tiling = make();
            assert_eq!(
                tiling.id(), id,
                "docs/tilings/{id}.md: constructor id mismatch (doc id != constructor id)"
            );
            let doc = std::fs::read_to_string(docs_dir.join(format!("{id}.md")))
                .unwrap_or_else(|e| panic!("docs/tilings/{id}.md readable: {e}"));
            let claim_lines: Vec<&str> = doc
                .lines()
                .filter(|l| l.contains("face-centroid dual"))
                .collect();
            assert_eq!(
                claim_lines.len(), 1,
                "docs/tilings/{id}.md: expected exactly one face-claim line (contains 'face-centroid dual'), found {}",
                claim_lines.len()
            );
            let line = claim_lines[0];
            // Face-enumeration region: text between the group parenthetical
            // and the first " per cell".
            let head = line
                .split(" per cell")
                .next()
                .unwrap_or_else(|| panic!("docs/tilings/{id}.md: no ' per cell' found in face-claim line"));
            let claimed = enumeration_total(head, id);
            assert_eq!(
                claimed,
                tiling.cells.len(),
                "docs/tilings/{id}.md: doc claims {claimed} faces per cell (enumeration) but the constructor produces {}",
                tiling.cells.len()
            );
            // Orbit-token cross-check (the 5 token docs).
            if let Some((n_faces, v_orbits)) = orbit_token(line, id) {
                assert_eq!(
                    n_faces, v_orbits,
                    "docs/tilings/{id}.md: doc claims {n_faces} faces over the primal's {v_orbits} vertex orbits — N != V"
                );
                assert_eq!(
                    n_faces,
                    tiling.cells.len(),
                    "docs/tilings/{id}.md: doc claims {n_faces} faces over the primal's {v_orbits} vertex orbits but the constructor produces {}",
                    tiling.cells.len()
                );
            }
        }
    }

    /// Part A legality test (M76). Two independent claims per tiling:
    ///
    /// 1. *Group legality*: the declared (group, lattice kind) pair is a
    ///    row of the crystallographic table (owner doc §4,
    ///    `docs/2D_Tilings_Reference.md`): p1/p2 admit any lattice;
    ///    pm/pg/pmm/pmg/pgg are primitive-rectangular only; cm/cmm are
    ///    centered-rectangular only; p4/p4m/p4g are square only;
    ///    p3/p3m1/p31m/p6/p6m are hexagonal only.
    /// 2. *Basis measurement*: when a fixed lattice basis is declared
    ///    (`Tiling::lattice_basis`), the lattice it spans must actually
    ///    be of the declared kind. Measured from the basis vectors
    ///    alone — no `generate()` call — via [`measured_kind`]. The
    ///    measurement reports the lattice's MAXIMAL metric type, so two
    ///    degenerate realizations are admitted: a rectangular or
    ///    centered-rectangular lattice whose vectors happen to form a
    ///    square metric lattice (equal-length orthogonal vectors) is
    ///    measured as Square even though the pattern's point group has
    ///    no 4-fold — a square-metric translation lattice under a
    ///    ≤2-fold group is a valid rectangular/c-rectangular Bravais
    ///    realization (running-bond: L = {x+y even}, constant √2).
    ///    Similarly, a centered-rectangular lattice whose vectors happen
    ///    to form a hexagonal metric lattice (a 60° equal-length basis,
    ///    the special a² = 3b² case) is measured as Hexagonal even
    ///    though the pattern's point group has no 3-/6-fold
    ///    (pentagon-1: the cmm tiling on Λ = Z(3,−√3) + Z(3,√3)).
    ///    Cross-combos in the other direction are NOT admitted: a
    ///    declared Square must measure Square, a declared Oblique must
    ///    measure Oblique.
    #[test]
    fn declared_symmetry_is_legal_and_matches_the_measured_lattice() {
        /// The lattice kinds a wallpaper group may sit on (the 17-group
        /// legality table; see the test docs).
        fn legal_kinds(g: WallpaperGroup) -> &'static [LatticeKind] {
            match g {
                WallpaperGroup::P1 | WallpaperGroup::P2 => &[
                    LatticeKind::Oblique,
                    LatticeKind::Rectangular,
                    LatticeKind::CenteredRectangular,
                    LatticeKind::Square,
                    LatticeKind::Hexagonal,
                ],
                WallpaperGroup::Pm
                | WallpaperGroup::Pg
                | WallpaperGroup::Pmm
                | WallpaperGroup::Pmg
                | WallpaperGroup::Pgg => &[LatticeKind::Rectangular],
                WallpaperGroup::Cm | WallpaperGroup::Cmm => &[LatticeKind::CenteredRectangular],
                WallpaperGroup::P4 | WallpaperGroup::P4m | WallpaperGroup::P4g => {
                    &[LatticeKind::Square]
                }
                WallpaperGroup::P3
                | WallpaperGroup::P3m1
                | WallpaperGroup::P31m
                | WallpaperGroup::P6
                | WallpaperGroup::P6m => &[LatticeKind::Hexagonal],
            }
        }

        /// Measure the lattice type of L = Z a + Z b from the basis
        /// vectors alone. Priority: hexagonal (an equal-length 60/120°
        /// basis exists), then orthogonal basis (square when the pair is
        /// equal-length, rectangular otherwise), then centered
        /// rectangular (an orthogonal pair spanning an index-2
        /// sublattice whose cell center is a lattice point), else
        /// oblique. Every stage is an exact invariant of the lattice, so
        /// the search bounds only affect finding the certificate, never
        /// the answer.
        fn measured_kind(a: Vec2, b: Vec2) -> LatticeKind {
            let det = a.cross(b);
            let tol = 1e-6 * a.dot(a).max(b.dot(b)).max(1.0);
            let span = |m: i32, n: i32, p: i32, q: i32| -> (Vec2, Vec2) {
                (a * m as f64 + b * n as f64, a * p as f64 + b * q as f64)
            };
            let is_basis = |d: f64| (d - det).abs() <= tol || (d + det).abs() <= tol;

            // Stage 1: hexagonal — a 60/120° equal-length basis of L.
            for m in -2..=2 {
                for n in -2..=2 {
                    if m == 0 && n == 0 {
                        continue;
                    }
                    for p in -2..=2 {
                        for q in -2..=2 {
                            if p == 0 && q == 0 {
                                continue;
                            }
                            let (u, v) = span(m, n, p, q);
                            if !is_basis(u.cross(v)) {
                                continue;
                            }
                            let (u2, v2) = (u.dot(u), v.dot(v));
                            if (u2 - v2).abs() > tol {
                                continue;
                            }
                            // 2 u·v = ±|u|²  <=>  60° or 120°.
                            if (2.0 * u.dot(v) - u2).abs() <= tol
                                || (2.0 * u.dot(v) + u2).abs() <= tol
                            {
                                return LatticeKind::Hexagonal;
                            }
                        }
                    }
                }
            }

            // Stage 2: an orthogonal basis of L — square when the pair is
            // equal-length, rectangular otherwise. (A centered lattice
            // never has an orthogonal basis, so this stage cannot
            // misclassify one.)
            //
            // NOTE: the lattice kinds checked here are the MAXIMAL metric
            // type of the lattice itself. A centered-rectangular Bravais
            // lattice may, as a special parameter, be hexagonal-metric
            // (a² = 3b², so a 60° equal-length basis exists) even under
            // a ≤2-fold group; that is admitted below.
            for m in -3..=3 {
                for n in -3..=3 {
                    if m == 0 && n == 0 {
                        continue;
                    }
                    for p in -3..=3 {
                        for q in -3..=3 {
                            if p == 0 && q == 0 {
                                continue;
                            }
                            let (u, v) = span(m, n, p, q);
                            if !is_basis(u.cross(v)) || u.dot(v).abs() > tol {
                                continue;
                            }
                            return if (u.dot(u) - v.dot(v)).abs() <= tol {
                                LatticeKind::Square
                            } else {
                                LatticeKind::Rectangular
                            };
                        }
                    }
                }
            }

            // Stage 3: centered rectangular — an orthogonal pair (u, v)
            // spanning an index-2 sublattice with the cell center
            // (u+v)/2 back in L (even coefficient sums). A primitive
            // rectangular or oblique lattice has no such pair.
            for m in -3..=3 {
                for n in -3..=3 {
                    if m == 0 && n == 0 {
                        continue;
                    }
                    for p in -3..=3 {
                        for q in -3..=3 {
                            if p == 0 && q == 0 {
                                continue;
                            }
                            if (m + p) % 2 != 0 || (n + q) % 2 != 0 {
                                continue;
                            }
                            let (u, v) = span(m, n, p, q);
                            if (u.cross(v) - 2.0 * det).abs() > tol
                                && (u.cross(v) + 2.0 * det).abs() > tol
                            {
                                continue;
                            }
                            if u.dot(v).abs() > tol {
                                continue;
                            }
                            return LatticeKind::CenteredRectangular;
                        }
                    }
                }
            }

            LatticeKind::Oblique
        }

        for t in test_registry().iter() {
            let Some(meta) = t.declared_symmetry() else {
                continue; // aperiodic / quasiperiodic / parameterized
            };
            assert!(
                legal_kinds(meta.group).contains(&meta.lattice),
                "{}: {} does not permit lattice kind {}",
                t.id(),
                meta.group,
                meta.lattice
            );
            if let Some([a, b]) = t.lattice_basis() {
                let measured = measured_kind(a, b);
                assert!(
                    measured == meta.lattice
                        || (measured == LatticeKind::Square
                            && matches!(
                                meta.lattice,
                                LatticeKind::Rectangular | LatticeKind::CenteredRectangular
                            ))
                        || (measured == LatticeKind::Hexagonal
                            && meta.lattice == LatticeKind::CenteredRectangular),
                    "{}: declared {} but the declared basis measures as {}",
                    t.id(),
                    meta.lattice,
                    measured
                );
            }
        }
    }

    /// Every registered tiling generates without error (scale 1.0, fixed
    /// region) and produces tiles whose ear-clipped triangulation is
    /// valid: exactly n−2 triangles per polygon (n = vertex count), with
    /// the triangle-area sum matching the polygon's area (within
    /// 1e-9 × max(area, 1e-6)).
    #[test]
    fn all_tiles_triangulate() {
        let v2 = |x: f64, y: f64| Vec2::new(x, y);
        let region = BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0));
        for t in test_registry().iter() {
            let mut p = ParamSet::default_for(t.params());
            p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
            let r = t.generate(&p, &Query { region });
            assert!(
                r.message.is_none(),
                "{}: {msg}",
                t.name(),
                msg = r.message.unwrap_or("")
            );
            assert!(!r.tiles.is_empty(), "{}: no tiles", t.name());
            for tile in &r.tiles {
                let tris = tile.poly.triangulate();
                assert_eq!(
                    tris.len(),
                    tile.poly.pts.len() - 2,
                    "{}: triangle count",
                    t.name()
                );
                let area: f64 = tris
                    .iter()
                    .map(|[a, b, c]| {
                        let (a, b, c) = (
                            tile.poly.pts[*a as usize],
                            tile.poly.pts[*b as usize],
                            tile.poly.pts[*c as usize],
                        );
                        (b - a).cross(c - a).abs() * 0.5
                    })
                    .sum();
                let pa = tile.poly.area();
                assert!(
                    (area - pa).abs() <= 1e-9 * pa.max(1e-6),
                    "{}: triangulated area {area} != polygon area {pa}",
                    t.name()
                );
            }
        }
    }

    /// Pin (tile positivity, every built-in): every registered tiling
    /// generates at default parameters over a fixed region (same
    /// depth/region as `all_tiles_triangulate` above, which triangulates
    /// every tile) and every generated tile must carry at least 3 finite
    /// vertices and a strictly positive area. Zero-area or non-finite
    /// tiles would silently break ear-clipping, coverage bookkeeping and
    /// triangulation downstream; this is the hard validity gate on the
    /// tile geometry itself. Failures name the tiling.
    ///
    /// Strictly positive, not epsilon: area() is the polygon's own shoelace
    /// magnitude — 0.0 is a degenerate tile by definition (never legal),
    /// so the threshold is exactly 0.0 (no epsilon can be "just generous",
    /// 0.0 is the real validity cut). Vertex finiteness is checked
    /// separately because NaN/Inf vertices would poison every downstream
    /// computation while still passing area().
    #[test]
    fn all_built_ins_positive_area_tiles() {
        let v2 = |x: f64, y: f64| Vec2::new(x, y);
        let region = BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0));
        // Tracked so the runner can report how much geometry this pin
        // covered; printed on stdout (cargo captures it by default, so
        // it shows only under --nocapture).
        let mut total_tiles = 0usize;
        let mut tilings_checked = 0usize;
        for t in test_registry().iter() {
            let p = ParamSet::default_for(t.params());
            let r = t.generate(&p, &Query { region });
            assert!(
                r.message.is_none(),
                "{}: {msg}",
                t.name(),
                msg = r.message.unwrap_or("")
            );
            assert!(!r.tiles.is_empty(), "{}: no tiles", t.name());
            total_tiles += r.tiles.len();
            tilings_checked += 1;
            for tile in &r.tiles {
                assert!(
                    tile.poly.pts.len() >= 3,
                    "{}: tile with fewer than 3 vertices",
                    t.name()
                );
                for pt in &tile.poly.pts {
                    assert!(
                        pt.x.is_finite() && pt.y.is_finite(),
                        "{}: non-finite vertex {pt}",
                        t.name()
                    );
                }
                let area = tile.poly.area();
                assert!(
                    area > 0.0,
                    "{}: non-positive-area tile (area = {area})",
                    t.name()
                );
            }
        }
        // Reported so the CI run log shows the coverage of this pin.
        println!(
            "all_built_ins_positive_area_tiles: examined {total_tiles} tiles across {tilings_checked} tilings"
        );
    }

    // -----------------------------------------------------------------
    // Doc-structure pin, lattice-determinant tier (kuniform + hankin
    // families). For each of the 45 docs that state a lattice-basis
    // determinant token — 18 kuniform 2-uniform primals + 20 kuniform
    // face-centroid duals + 7 hankin family docs — the token is parsed
    // and compared against `|lattice[0].cross(lattice[1])|` of the live
    // constructor at 1e-9 relative tolerance.
    //
    // The value-carrying "det " token (trailing space — NOT "|det|",
    // which appears once more in 19 of 20 dual docs as the "sum ...
    // = |det|" tail) must occur exactly once per doc (fail loudly on
    // zero or more than one occurrence). Value-carrying grammar
    // (limited to the forms present in the scoped docs): plain integer
    // (`1`, `2`), `a√3` (`2√3`), `a+b√3` (`12+8√3`), `a√3/2` (`9√3/2`),
    // `a+b√3/2` (`1+3√3/2`), `a+√3/2` (`3+√3/2`), `a√3/2+b` (`4√3/2+3`),
    // and the two hand-written forms `2h² = 6+3√3` (kuniform-n16) and
    // `(1+√3)² = 4+2√3` (hankin-3-3-4-3-4) — both parse the right-hand
    // side after " = ". Anything else fails loudly rather than being
    // silently skipped.
    #[cfg(all(feature = "islamic", feature = "kuniform"))]
    #[test]
    fn doc_lattice_determinants_match_constructors() {
        use crate::families::islamic::hankin_3_3_3_4_4::hankin_3_3_3_4_4;
        use crate::families::islamic::hankin_3_3_4_3_4::hankin_3_3_4_3_4;
        use crate::families::islamic::hankin_3_4_6_4::hankin_3_4_6_4;
        use crate::families::islamic::hankin_3_6_3_6::hankin_3_6_3_6;
        use crate::families::islamic::hankin_3_12_12::hankin_3_12_12;
        use crate::families::islamic::hankin_4_6_12::hankin_4_6_12;
        use crate::families::islamic::hankin_square_two_point::hankin_square_two_point;
        use crate::families::kuniform::dual::{
            kuniform_dual_n1, kuniform_dual_n2, kuniform_dual_n3, kuniform_dual_n4,
            kuniform_dual_n5, kuniform_dual_n6, kuniform_dual_n7, kuniform_dual_n8,
            kuniform_dual_n9, kuniform_dual_n12, kuniform_dual_n13, kuniform_dual_n14,
            kuniform_dual_n15, kuniform_dual_n16, kuniform_dual_n17, kuniform_dual_n18,
            kuniform_dual_n19, kuniform_dual_n20, kuniform_dual_p6m, kuniform_dual_pmm,
        };
        use crate::families::kuniform::kuniform::{
            kuniform_n1, kuniform_n2, kuniform_n3, kuniform_n4, kuniform_n5, kuniform_n6,
            kuniform_n7, kuniform_n8, kuniform_n9, kuniform_n12, kuniform_n13, kuniform_n14,
            kuniform_n15, kuniform_n16, kuniform_n17, kuniform_n18, kuniform_n19,
            kuniform_n20,
        };
        use crate::lattice::LatticeTiling;

        /// Parse one Q(√3) det token (see the grammar note above).
        /// Fails loudly on anything outside the documented forms.
        fn parse_det_token(token: &str, doc_file: &str) -> f64 {
            let s = token.replace("\u{221a}3", "s");
            let mut total = 0.0f64;
            for term in s.split('+') {
                let term = term.trim();
                if term.is_empty() {
                    continue;
                }
                let (numerator, denominator) = match term.find('/') {
                    Some(i) => (&term[..i], Some(term[i + 1..].trim())),
                    None => (term, None),
                };
                let mut coef = String::new();
                let mut has_sqrt3 = false;
                for ch in numerator.chars() {
                    if ch == 's' {
                        has_sqrt3 = true;
                    } else if ch.is_ascii_digit() {
                        coef.push(ch);
                    } else {
                        panic!(
                            "docs/tilings/{doc_file}: det token numerator has unexpected char {ch:?}: {numerator:?}"
                        );
                    }
                }
                let coef: f64 = if coef.is_empty() {
                    1.0
                } else {
                    coef.parse().unwrap()
                };
                let mut val = coef * if has_sqrt3 { 3.0f64.sqrt() } else { 1.0 };
                if let Some(d) = denominator {
                    let d: f64 = d.parse().unwrap_or_else(|e| {
                        panic!("docs/tilings/{doc_file}: cannot parse det token denominator: {d:?} ({e})")
                    });
                    val /= d;
                }
                total += val;
            }
            total
        }

        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");

        let cases: Vec<(&str, fn() -> LatticeTiling)> = vec![
            // Hankin family (7 docs).
            ("hankin-4-6-12", hankin_4_6_12),
            ("hankin-3-12-12", hankin_3_12_12),
            ("hankin-square-two-point", hankin_square_two_point),
            ("hankin-3-6-3-6", hankin_3_6_3_6),
            ("hankin-3-4-6-4", hankin_3_4_6_4),
            ("hankin-3-3-3-4-4", hankin_3_3_3_4_4),
            ("hankin-3-3-4-3-4", hankin_3_3_4_3_4),
            // Kuniform 2-uniform primals (18 docs).
            ("kuniform-n1", kuniform_n1),
            ("kuniform-n2", kuniform_n2),
            ("kuniform-n3", kuniform_n3),
            ("kuniform-n4", kuniform_n4),
            ("kuniform-n5", kuniform_n5),
            ("kuniform-n6", kuniform_n6),
            ("kuniform-n7", kuniform_n7),
            ("kuniform-n8", kuniform_n8),
            ("kuniform-n9", kuniform_n9),
            ("kuniform-n12", kuniform_n12),
            ("kuniform-n13", kuniform_n13),
            ("kuniform-n14", kuniform_n14),
            ("kuniform-n15", kuniform_n15),
            ("kuniform-n16", kuniform_n16),
            ("kuniform-n17", kuniform_n17),
            ("kuniform-n18", kuniform_n18),
            ("kuniform-n19", kuniform_n19),
            ("kuniform-n20", kuniform_n20),
            // Kuniform face-centroid duals (17 docs).
            ("kuniform-dual-p6m", kuniform_dual_p6m),
            ("kuniform-dual-pmm", kuniform_dual_pmm),
            ("kuniform-dual-n1", kuniform_dual_n1),
            ("kuniform-dual-n2", kuniform_dual_n2),
            ("kuniform-dual-n3", kuniform_dual_n3),
            ("kuniform-dual-n4", kuniform_dual_n4),
            ("kuniform-dual-n5", kuniform_dual_n5),
            ("kuniform-dual-n8", kuniform_dual_n8),
            ("kuniform-dual-n6", kuniform_dual_n6),
            ("kuniform-dual-n7", kuniform_dual_n7),
            ("kuniform-dual-n9", kuniform_dual_n9),
            ("kuniform-dual-n12", kuniform_dual_n12),
            ("kuniform-dual-n13", kuniform_dual_n13),
            ("kuniform-dual-n14", kuniform_dual_n14),
            ("kuniform-dual-n15", kuniform_dual_n15),
            ("kuniform-dual-n16", kuniform_dual_n16),
            ("kuniform-dual-n17", kuniform_dual_n17),
            ("kuniform-dual-n18", kuniform_dual_n18),
            ("kuniform-dual-n19", kuniform_dual_n19),
            ("kuniform-dual-n20", kuniform_dual_n20),
        ];

        assert_eq!(cases.len(), 45, "det pin: expected 45 scoped docs");

        for (id, make) in cases {
            let tiling = make();
            assert_eq!(
                tiling.id(), id,
                "docs/tilings/{id}.md: constructor id mismatch (doc id != constructor id)"
            );
            let doc = std::fs::read_to_string(docs_dir.join(format!("{id}.md")))
                .unwrap_or_else(|e| panic!("docs/tilings/{id}.md readable: {e}"));

            let occurrences = doc.matches("det ").count();
            assert_eq!(
                occurrences, 1,
                "docs/tilings/{id}.md: expected exactly one \"det \" token (trailing space), found {occurrences}"
            );
            let rest = &doc[doc.find("det ").unwrap() + 4..];

            // Hand-written forms keep only the right-hand side; the
            // generic grammar must not see the leading "2h² = " or the
            // leading "(1+√3)² = ".
            let token: String = if let Some(tail) = rest.strip_prefix("2h² = ") {
                let end = tail.find(|c: char| c == ')' || c == ';' || c == ',' || c == ' ' || c == '\u{2014}').unwrap_or(tail.len());
                tail[..end].trim().to_string()
            } else if let Some(tail) = rest.strip_prefix("(1+√3)² = ") {
                let end = tail.find(|c: char| c == ')' || c == ';' || c == ',' || c == ' ' || c == '\u{2014}').unwrap_or(tail.len());
                tail[..end].trim().to_string()
            } else {
                let end = rest.find(|c: char| c == ' ' || c == ';' || c == ')' || c == ',' || c == '\u{2014}').unwrap_or(rest.len());
                rest[..end].trim().to_string()
            };

            let claimed = parse_det_token(&token, id);
            let actual = tiling.lattice[0].cross(tiling.lattice[1]).abs();
            assert!(
                (actual - claimed).abs() <= 1e-9 * claimed.abs().max(1.0),
                "docs/tilings/{id}.md: doc claims det {claimed} but the constructor's \\
                 basis spans |cross| = {actual}"
            );
        }
    }

    // -----------------------------------------------------------------
    // Doc-structure pin, per-cell shape-composition tier (kuniform +
    // hankin families). For each of the 30 docs that state a per-cell
    // shape composition — 9 kuniform 2-uniform primals + 20 kuniform
    // face-centroid duals + 1 hankin family doc (hankin-square-two-point) —
    // the noun multiset is parsed (side counts: triangle→3,
    // square/quadrilateral/kite/rhombus/quad→4, pentagon/pentagonal→5,
    // hexagon/hexagonal→6, octagon→8, decagon/decagonal→10,
    // dodecagon→12; adjectives stripped) and compared against the
    // multiset of `cell.poly.len()` side counts of the live constructor
    // cell polygons. The doc total (sum of the multiset) must equal
    // `cells.len()` (the total per-cell count the existing claim pin
    // already asserts) — internal consistency.
    //
    // Parser design (tolerant, limited to the forms present in the
    // scoped docs):
    // - Kuniform primals: segment = text between the first "tiles/cell"
    //   and the first ";"; trailing clauses ("in orbits {...}", "the
    //   2-hexagon + 8-triangle centered cell ...", "area ...") are
    //   dropped at the first ", " inside the segment.
    // - Kuniform duals: segment = text between the first ": " and the
    //   first " per cell"; split at " + " (each sub-segment is one
    //   "N noun" pair group); the walk from a count token tolerates
    //   non-noun tokens (adjectives, degree numbers, "in cyclic order"
    //   clauses, parenthetical shapes) but stops within 5 steps.
    // - hankin-square-two-point: segment = text between the first
    //   " per cell" and the first " — " (after the leading separator
    //   is dropped), i.e. the "four corner triangles, two pentagonal
    //   petals, one 10-gon core" list; ordinal words one..twelve are
    //   accepted as counts.
    // Anything outside the documented forms fails loudly (the multiset
    // parse must succeed and the doc total must match the cell count).
    #[cfg(all(feature = "islamic", feature = "kuniform"))]
    #[test]
    fn doc_per_cell_shape_compositions_match_constructors() {
        use crate::families::islamic::hankin_square_two_point::hankin_square_two_point;
        use crate::families::kuniform::dual::{
            kuniform_dual_n1, kuniform_dual_n2, kuniform_dual_n3, kuniform_dual_n4,
            kuniform_dual_n5, kuniform_dual_n6, kuniform_dual_n7, kuniform_dual_n8,
            kuniform_dual_n9, kuniform_dual_n12, kuniform_dual_n13, kuniform_dual_n14,
            kuniform_dual_n15, kuniform_dual_n16, kuniform_dual_n17, kuniform_dual_n18,
            kuniform_dual_n19, kuniform_dual_n20, kuniform_dual_p6m, kuniform_dual_pmm,
        };
        use crate::families::kuniform::kuniform::{
            kuniform_n2, kuniform_n3, kuniform_n4, kuniform_n6, kuniform_n7, kuniform_n12,
            kuniform_n14, kuniform_n15, kuniform_n17,
        };
        use crate::lattice::LatticeTiling;

        /// Map one noun token to polygon side counts. Returns `None`
        /// for anything that is not a shape noun (adjectives,
        /// connectives, degree numbers, ...), which the walk-forward
        /// tolerates by skipping.
        fn is_shape_noun(token: &str) -> Option<u32> {
            match token.to_ascii_lowercase().as_str() {
                "triangle" | "triangles" => Some(3),
                "square" | "squares" | "quad" | "quads" | "quadrilateral" | "quadrilaterals"
                | "kite" | "kites" | "rhombus" | "rhombi" | "rhombes" => Some(4),
                "pentagon" | "pentagons" | "pentagonal" => Some(5),
                "hexagon" | "hexagons" | "hexagonal" => Some(6),
                "octagon" | "octagons" => Some(8),
                "decagon" | "decagons" | "decagonal" => Some(10),
                "dodecagon" | "dodecagons" => Some(12),
                _ => None,
            }
        }

        /// Ordinals accepted as count tokens alongside plain digits.
        fn ordinal_count(token: &str) -> Option<u32> {
            match token.to_ascii_lowercase().as_str() {
                "one" => Some(1),
                "two" => Some(2),
                "three" => Some(3),
                "four" => Some(4),
                "five" => Some(5),
                "six" => Some(6),
                "seven" => Some(7),
                "eight" => Some(8),
                "nine" => Some(9),
                "ten" => Some(10),
                "eleven" => Some(11),
                "twelve" => Some(12),
                _ => None,
            }
        }

        /// Parse count-then-shape pairs from a segment. Each pair is
        /// (count, noun-side-count); the walk from each count token
        /// stops at the first shape noun within 5 steps and the span
        /// is consumed so degree numbers and shape-clauses in the span
        /// cannot double-match.
        fn parse_pairs(segment: &str) -> Vec<(u32, u32)> {
            let segment = segment.replace("10-gon", "decagon");
            let tokens: Vec<&str> = segment
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|t| !t.is_empty())
                .collect();
            let mut pairs = Vec::new();
            let mut i = 0usize;
            while i < tokens.len() {
                let count: u32 = if tokens[i].chars().all(|c| c.is_ascii_digit()) {
                    tokens[i].parse().unwrap()
                } else if let Some(n) = ordinal_count(tokens[i]) {
                    n
                } else {
                    i += 1;
                    continue;
                };
                // walk forward to the first shape noun (within 5 steps)
                let mut j = i + 1;
                let mut found: Option<usize> = None;
                while j < tokens.len() && j <= i + 5 {
                    if is_shape_noun(tokens[j]).is_some() {
                        found = Some(j);
                        break;
                    }
                    j += 1;
                }
                if let Some(j) = found {
                    let side = is_shape_noun(tokens[j]).unwrap();
                    pairs.push((count, side));
                    i = j + 1;
                } else {
                    i += 1;
                }
            }
            pairs
        }

        let docs_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../docs/tilings");

        // Doc id, constructor, and the class (anchor strategy) used to
        // extract the composition segment.
        let cases: Vec<(&str, fn() -> LatticeTiling, &str)> = vec![
            ("hankin-square-two-point", hankin_square_two_point, "hankin"),
            ("kuniform-n2", kuniform_n2, "primal"),
            ("kuniform-n3", kuniform_n3, "primal"),
            ("kuniform-n4", kuniform_n4, "primal"),
            ("kuniform-n6", kuniform_n6, "primal"),
            ("kuniform-n7", kuniform_n7, "primal"),
            ("kuniform-n12", kuniform_n12, "primal"),
            ("kuniform-n14", kuniform_n14, "primal"),
            ("kuniform-n15", kuniform_n15, "primal"),
            ("kuniform-n17", kuniform_n17, "primal"),
            ("kuniform-dual-p6m", kuniform_dual_p6m, "dual"),
            ("kuniform-dual-pmm", kuniform_dual_pmm, "dual"),
            ("kuniform-dual-n1", kuniform_dual_n1, "dual"),
            ("kuniform-dual-n2", kuniform_dual_n2, "dual"),
            ("kuniform-dual-n3", kuniform_dual_n3, "dual"),
            ("kuniform-dual-n4", kuniform_dual_n4, "dual"),
            ("kuniform-dual-n5", kuniform_dual_n5, "dual"),
            ("kuniform-dual-n8", kuniform_dual_n8, "dual"),
            ("kuniform-dual-n6", kuniform_dual_n6, "dual"),
            ("kuniform-dual-n7", kuniform_dual_n7, "dual"),
            ("kuniform-dual-n9", kuniform_dual_n9, "dual"),
            ("kuniform-dual-n12", kuniform_dual_n12, "dual"),
            ("kuniform-dual-n13", kuniform_dual_n13, "dual"),
            ("kuniform-dual-n14", kuniform_dual_n14, "dual"),
            ("kuniform-dual-n15", kuniform_dual_n15, "dual"),
            ("kuniform-dual-n16", kuniform_dual_n16, "dual"),
            ("kuniform-dual-n17", kuniform_dual_n17, "dual"),
            ("kuniform-dual-n18", kuniform_dual_n18, "dual"),
            ("kuniform-dual-n19", kuniform_dual_n19, "dual"),
            ("kuniform-dual-n20", kuniform_dual_n20, "dual"),
        ];

        assert_eq!(cases.len(), 30, "composition pin: expected 30 scoped docs");

        for (id, make, class) in cases {
            let tiling = make();
            assert_eq!(
                tiling.id(), id,
                "docs/tilings/{id}.md: constructor id mismatch (doc id != constructor id)"
            );
            let doc = std::fs::read_to_string(docs_dir.join(format!("{id}.md")))
                .unwrap_or_else(|e| panic!("docs/tilings/{id}.md readable: {e}"));

            let segment: String = match class {
                "primal" => {
                    let anchor = "tiles/cell";
                    assert_eq!(
                        doc.matches(anchor).count(), 1,
                        "docs/tilings/{id}.md: expected exactly one \"tiles/cell\" anchor"
                    );
                    let rest = &doc[doc.find(anchor).unwrap() + anchor.len()..];
                    let end = rest.find(';').unwrap_or(rest.len());
                    let mut seg = rest[..end].trim().to_string();
                    if let Some(i) = seg.find(", ") {
                        seg = seg[..i].trim().to_string();
                    }
                    seg
                }
                "dual" => {
                    let anchor = ": ";
                    let anchor_idx = doc.find(anchor).unwrap_or_else(|| {
                        panic!("docs/tilings/{id}.md: expected a \": \" anchor for the composition segment")
                    });
                    let rest = &doc[anchor_idx + anchor.len()..];
                    let end = rest.find(" per cell").unwrap_or_else(|| {
                        panic!("docs/tilings/{id}.md: expected a \" per cell\" anchor for the composition segment")
                    });
                    rest[..end].trim().to_string()
                }
                _ => {
                    // hankin-square-two-point: text between the first
                    // " per cell" and the first " — " (after dropping
                    // the leading separator).
                    let anchor = " per cell";
                    assert_eq!(
                        doc.matches(anchor).count(), 1,
                        "docs/tilings/{id}.md: expected exactly one \" per cell\" anchor"
                    );
                    let rest = &doc[doc.find(anchor).unwrap() + anchor.len()..];
                    let rest = rest.trim_start();
                    let rest = rest
                        .strip_prefix('\u{2014}')
                        .map(|s| s.trim_start())
                        .unwrap_or(rest);
                    let end = rest.find(" \u{2014} ").unwrap_or_else(|| {
                        panic!("docs/tilings/{id}.md: expected a \" — \" separator for the composition segment")
                    });
                    rest[..end].trim().to_string()
                }
            };

            let subsegments: Vec<&str> = if class == "dual" {
                segment.split(" + ").collect()
            } else {
                vec![segment.as_str()]
            };

            let mut claimed: Vec<u32> = Vec::new();
            for sub in subsegments {
                for (count, side) in parse_pairs(sub) {
                    let mut i = 0;
                    while i < count {
                        claimed.push(side);
                        i += 1;
                    }
                }
            }

            assert_eq!(
                claimed.len(),
                tiling.cells.len(),
                "docs/tilings/{id}.md: doc claims {} per-cell faces but the \\
                 constructor contains {}",
                claimed.len(),
                tiling.cells.len()
            );

            let mut claimed_sorted = claimed.clone();
            claimed_sorted.sort_unstable();
            let mut actual: Vec<u32> = tiling.cells.iter().map(|c| c.poly.len() as u32).collect();
            actual.sort_unstable();
            assert_eq!(
                claimed_sorted, actual,
                "docs/tilings/{id}.md: doc shape multiset {claimed_sorted:?} != \\
                 constructor cell polygon side counts {actual:?}"
            );
        }
    }
}

#[cfg(test)]
mod lattice_culling_tests {
    use super::lattice::LatticeTiling;
    // The lattice entries come from the family modules
    // (`families::<family>::lattice_tilings()`); a family feature
    // adds its own entries, so this list can never go stale.
    use tess_core::geometry::{BBox, Polygon, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tile, Tiling};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Independent emission: enumerate a wide fixed index window straight
    /// from the public table data and keep tiles whose world AABB
    /// intersects the region.
    fn brute_force(lt: &LatticeTiling, params: &ParamSet, region: &BBox, window: i64) -> Vec<Tile> {
        let t = (lt.make_map)(params);
        let l1 = t.transform(lt.lattice[0]);
        let l2 = t.transform(lt.lattice[1]);
        let origin = t.transform(lt.offset);
        let world_cells: Vec<(Polygon, u32)> = lt
            .cells
            .iter()
            .map(|c| (c.poly.transform(&t), c.seed))
            .collect();
        let mut out = Vec::new();
        for i in -window..=window {
            for j in -window..=window {
                let tr = origin + l1 * i as f64 + l2 * j as f64;
                for (ci, (poly, seed)) in world_cells.iter().enumerate() {
                    let bb = poly.aabb();
                    let bb = BBox::new(bb.min + tr, bb.max + tr);
                    if bb.intersects(*region) {
                        out.push(Tile { family: tess_core::tiling::FamilyTag::None, reflected: false,
                            proto: ci as u8,
                            poly: poly.translated(tr),
                            seed: lt.seed_pattern.base(i, j).wrapping_add(*seed),
                            level: 0,
                        });
                    }
                }
            }
        }
        out
    }

    /// Canonical sort key: (proto, seed, all vertex bits). Both
    /// implementations build tile geometry with identical operations, so
    /// equal keys imply bit-identical geometry.
    fn key(tile: &Tile) -> (u8, u32, Vec<u64>) {
        let mut bits = Vec::with_capacity(tile.poly.pts.len() * 2);
        for p in &tile.poly.pts {
            bits.push(p.x.to_bits());
            bits.push(p.y.to_bits());
        }
        (tile.proto, tile.seed, bits)
    }

    fn compare(lt: &LatticeTiling, params: &ParamSet, region: BBox, label: &str) {
        let got = lt.generate(params, &Query { region });
        assert!(got.message.is_none(), "{label}: {:?}", got.message);
        assert!(!got.tiles.is_empty(), "{label}: no tiles");
        let mut a: Vec<_> = got.tiles.iter().map(key).collect();
        let mut b: Vec<_> = brute_force(lt, params, &region, 40)
            .iter()
            .map(key)
            .collect();
        a.sort();
        b.sort();
        assert_eq!(
            a.len(),
            b.len(),
            "{label}: tile count {} vs {}",
            a.len(),
            b.len()
        );
        for (ka, kb) in a.iter().zip(b.iter()) {
            assert_eq!(ka, kb, "{label}: tile mismatch");
        }
    }

    #[test]
    fn lattice_culling_matches_brute_force() {
        // `mut` is unneeded only in builds with no lattice-carrying
        // family features (every extend below is cfg'd per family).
        #[allow(unused_mut)]
        let mut lattices: Vec<(&str, LatticeTiling)> = Vec::new();
        #[cfg(feature = "uniform")]
        lattices.extend(crate::families::uniform::lattice_tilings());
        #[cfg(feature = "arrangements")]
        lattices.extend(crate::families::arrangements::lattice_tilings());
        #[cfg(feature = "pentagons")]
        lattices.extend(crate::families::pentagons::lattice_tilings());
        #[cfg(feature = "laves")]
        lattices.extend(crate::families::laves::lattice_tilings());
        #[cfg(feature = "kuniform")]
        lattices.extend(crate::families::kuniform::lattice_tilings());
        #[cfg(feature = "pavers")]
        lattices.extend(crate::families::pavers::lattice_tilings());
        #[cfg(feature = "islamic")]
        lattices.extend(crate::families::islamic::lattice_tilings());
        for (name, lt) in &lattices {
            let specs = lt.params();
            // Default parameters and a rotated/scaled variant: the rotated
            // case is what makes naive cell-space padding wrong for
            // non-axis-aligned lattices.
            compare(
                lt,
                &ParamSet::default_for(specs),
                BBox::new(v2(-5.0, -4.0), v2(9.0, 8.0)),
                name,
            );
            let mut p = ParamSet::default_for(specs);
            p.set(
                crate::lattice::SCALE_ID,
                tess_core::params::ParamValue::Float(0.7),
            );
            p.set(
                crate::lattice::ROTATION_ID,
                tess_core::params::ParamValue::Angle(30.0),
            );
            compare(
                lt,
                &p,
                BBox::new(v2(-4.0, -3.0), v2(6.0, 5.0)),
                &format!("{name}(rot30,scale0.7)"),
            );
        }
    }

    /// Pin (lattice area identity, whole lattice class): per unit lattice cell,
    /// the per-cell tile count (one prototile instance per lattice translate per
    /// cell) weighted by prototile area equals the lattice determinant:
    ///
    /// ```text
    ///   Σᵢ area(cellᵢ.poly) == |lattice[0] × lattice[1]|
    /// ```
    ///
    /// The translates of the cell polygons tile the plane exactly once, so the
    /// area inside one fundamental domain is the sum of the cell areas — the
    /// cell-space determinant of the declared basis is the area of that domain.
    /// This is the exact identity the doc-determinant pin
    /// (`doc_lattice_determinants_match_constructors`, end of `mod tests`)
    /// asserts against; this pin makes the per-cell-count × prototile-area half
    /// permanent over the WHOLE data-table class (all 154 lattice tilings),
    /// parameter-independently (the cell polygons and the basis live in cell
    /// space), instead of only at the two 42- and 27-doc doc-pin scopes.
    ///
    /// Tolerance: 1e-9 relative (determinant and shoelace magnitudes in f64;
    /// the repo's other live-area pins use the same 1e-9 relative convention).
    /// Failures name the tiling id; the enumeration is the
    /// `lattice_culling_matches_brute_force` list shape — a family feature adds
    /// its entries, so this list can never go stale.
    #[test]
    fn lattice_area_identity_over_the_lattice_class() {
        // `mut` is unneeded only in builds with no lattice-carrying
        // family features (every extend below is cfg'd per family).
        #[allow(unused_mut)]
        let mut lattices: Vec<(&str, LatticeTiling)> = Vec::new();
        #[cfg(feature = "uniform")]
        lattices.extend(crate::families::uniform::lattice_tilings());
        #[cfg(feature = "arrangements")]
        lattices.extend(crate::families::arrangements::lattice_tilings());
        #[cfg(feature = "pentagons")]
        lattices.extend(crate::families::pentagons::lattice_tilings());
        #[cfg(feature = "laves")]
        lattices.extend(crate::families::laves::lattice_tilings());
        #[cfg(feature = "kuniform")]
        lattices.extend(crate::families::kuniform::lattice_tilings());
        #[cfg(feature = "pavers")]
        lattices.extend(crate::families::pavers::lattice_tilings());
        #[cfg(feature = "islamic")]
        lattices.extend(crate::families::islamic::lattice_tilings());

        assert_eq!(
            lattices.len(),
            154,
            "DESIGN.md claims \"All 154 lattice tilings\" — the lattice class enumerates {}",
            lattices.len()
        );
        // Cross-check: the enumeration is a subset of the registry — every
        // listed tiling is registered (no orphan data-table entry), and the
        // doc-name key is not the identity (the tiling's own id is).
        let registry = crate::tests::test_registry();
        for (_, lt) in &lattices {
            let registered = registry.get(lt.id()).unwrap_or_else(|| {
                panic!("lattice tiling {} not present in the registry", lt.id())
            });
            assert_eq!(
                registered.id(),
                lt.id(),
                "registry id mismatch for {}",
                lt.id()
            );
        }
        for (_, lt) in &lattices {
            let det = lt.lattice[0].cross(lt.lattice[1]).abs();
            assert!(det > 0.0, "{}: degenerate lattice basis", lt.id());
            assert!(!lt.cells.is_empty(), "{}: no cell polygons declared", lt.id());
            let sum: f64 = lt.cells.iter().map(|c| c.poly.area()).sum();
            assert!(
                (sum - det).abs() <= 1e-9 * det.max(1.0),
                "{}: Σ per-cell tile areas {sum} != |det| {det}",
                lt.id()
            );
        }
    }
}


/// M57 layer-mode verification anchors: the generic strapwork engine in
/// `tess_core::strapwork` laid on each canonical registry substrate at
/// the canonical contact angle must reproduce the registered PIC
/// partition's internal edges **exactly** (1e-9 on endpoints, 1e-6 key
/// grid) — layer mode and tiling mode pinned to each other (PROPOSED #14).
#[cfg(all(test, feature = "islamic", feature = "uniform"))]
mod strapwork_layer_mode {
    use std::collections::BTreeMap;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::strapwork::{walls, Wall};
    use tess_core::tiling::{Query, Tiling};

    type SegKey = ((i64, i64), (i64, i64));

    fn key_pt(p: Vec2) -> (i64, i64) {
        ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
    }

    /// Endpoint-canonical (order- and direction-independent) key.
    fn key_seg(a: Vec2, b: Vec2) -> SegKey {
        let (ka, kb) = (key_pt(a), key_pt(b));
        if ka <= kb {
            (ka, kb)
        } else {
            (kb, ka)
        }
    }

    fn inside(p: Vec2, r: f64) -> bool {
        p.x.abs() <= r && p.y.abs() <= r
    }

    /// Engine walls over the tiles of `substrate` intersecting `region`,
    /// kept inside the radius-`r` box (where coverage is complete).
    fn engine_set(substrate: &dyn Tiling, delta_deg: f64, region: BBox, r: f64) -> BTreeMap<SegKey, Wall> {
        let params = ParamSet::default_for(substrate.params());
        let res = substrate.generate(&params, &Query { region });
        walls(&res.tiles, delta_deg)
            .into_iter()
            .filter(|w| inside(w.a, r) && inside(w.b, r))
            .map(|w| (key_seg(w.a, w.b), w))
            .collect()
    }

    /// Internal edges of the registered PIC partition: edges shared by
    /// exactly 2 generated faces, kept inside the radius-`r` box.
    fn pic_set(pic: &dyn Tiling, region: BBox, r: f64) -> BTreeMap<SegKey, [Vec2; 2]> {
        let params = ParamSet::default_for(pic.params());
        let res = pic.generate(&params, &Query { region });
        let mut count: BTreeMap<SegKey, u32> = BTreeMap::new();
        let mut raw: BTreeMap<SegKey, [Vec2; 2]> = BTreeMap::new();
        for tile in &res.tiles {
            let q = &tile.poly.pts;
            for i in 0..q.len() {
                let (a, b) = (q[i], q[(i + 1) % q.len()]);
                let k = key_seg(a, b);
                *count.entry(k).or_default() += 1;
                raw.entry(k).or_insert([a, b]);
            }
        }
        raw.into_iter()
            .filter(|(k, seg)| count[k] == 2 && inside(seg[0], r) && inside(seg[1], r))
            .collect()
    }

    fn dist(a: Vec2, b: Vec2) -> f64 {
        (a - b).length()
    }

    /// The anchor: engine walls ≡ PIC internal edges — same key sets,
    /// endpoints to 1e-9 (best pairing), equal length sums; and stable
    /// against window growth (no boundary artifacts on either side).
    fn check_anchor(substrate_id: &str, pic_id: &str, delta_deg: f64, region: BBox, r: f64) {
        let registry = crate::tests::test_registry();
        let substrate = registry.get(substrate_id).expect(substrate_id);
        let pic = registry.get(pic_id).expect(pic_id);
        let grown = BBox::new(
            Vec2::new(region.min.x - 3.0, region.min.y - 3.0),
            Vec2::new(region.max.x + 3.0, region.max.y + 3.0),
        );

        let eng = engine_set(substrate, delta_deg, region, r);
        let pic_edges = pic_set(pic, region, r);
        assert!(!eng.is_empty() && !pic_edges.is_empty(), "{pic_id}: empty anchor sets");

        let missing: Vec<_> = pic_edges.keys().copied().filter(|k| !eng.contains_key(k)).collect();
        let extra: Vec<_> = eng.keys().copied().filter(|k| !pic_edges.contains_key(k)).collect();
        assert!(
            missing.is_empty() && extra.is_empty(),
            "{substrate_id}@{delta_deg}° vs {pic_id}: engine={} pic={} missing={missing:?} extra={extra:?}",
            eng.len(),
            pic_edges.len()
        );

        let mut worst = 0.0f64;
        let mut len_e = 0.0f64;
        let mut len_p = 0.0f64;
        for (k, w) in &eng {
            let seg = &pic_edges[k];
            let pair = dist(w.a, seg[0])
                .max(dist(w.b, seg[1]))
                .min(dist(w.a, seg[1]).max(dist(w.b, seg[0])));
            worst = worst.max(pair);
            len_e += w.length();
            len_p += dist(seg[0], seg[1]);
        }
        assert!(worst < 1e-9, "{pic_id}: worst endpoint mismatch {worst:e}");
        assert!((len_e - len_p).abs() < 1e-9, "{pic_id}: length sums {len_e} vs {len_p}");

        // Window-size invariance (same filter radius, grown region).
        assert_eq!(eng.keys().collect::<Vec<_>>(), engine_set(substrate, delta_deg, grown, r).keys().collect::<Vec<_>>(), "{substrate_id}: engine set shifted with the window");
        assert_eq!(pic_edges.keys().collect::<Vec<_>>(), pic_set(pic, grown, r).keys().collect::<Vec<_>>(), "{pic_id}: internal-edge set shifted with the window");
    }

    #[test]
    fn layer_walls_4_8_8_match_pic_partition() {
        check_anchor(
            "truncated-square",
            "pic-4-8-8",
            45.0,
            BBox::new(Vec2::new(-8.0, -8.0), Vec2::new(8.0, 8.0)),
            6.0,
        );
    }

    #[test]
    fn layer_walls_3_6_3_6_match_pic_partition() {
        check_anchor(
            "trihexagonal",
            "pic-3-6-3-6",
            60.0,
            BBox::new(Vec2::new(-8.0, -8.0), Vec2::new(8.0, 8.0)),
            5.0,
        );
    }

    #[test]
    fn layer_walls_3_12_12_match_pic_partition() {
        check_anchor(
            "truncated-hexagonal",
            "pic-3-12-12",
            60.0,
            BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
            6.0,
        );
    }
}

/// M164-follow-up battery: every decorated classic-δ export (12 rows × 4
/// styles) renders SVG with **zero non-finite coordinates**. This guards
/// the NaN band/side rings that shipped — the straight-through case in
/// `join_geometry` fell through to the parallel-lines mitre branch (isect
/// divides by ~0 → NaN) and the SVG bytes carried literal `NaN` components.
/// Only the CLI's exact 1200×900@scale-1.0 region is exercised (the one
/// `docs/rendering.md` documents).
#[cfg(all(test, feature = "uniform", feature = "islamic"))]
mod decoration_finiteness_battery {
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::strapwork::{plan_decoration, walls, Decoration};
    use tess_core::tiling::Query;
    use tess_core::svg::{render_svg_decorated, FacePaint};

    use crate::testkit::assert_finite_svg;

    /// The 12 classic-δ rows from `docs/rendering.md` (the only rows that
    /// pass all four styles' gates — verified against the CLI).
    const ROWS: [(&str, f64); 12] = [
        ("square", 45.0),
        ("square", 90.0),
        ("hexagon", 30.0),
        ("hexagon", 60.0),
        ("triangle", 30.0),
        ("triangle", 60.0),
        ("trihexagonal", 60.0),
        ("pic-3-6-3-6", 60.0),
        ("truncated-hexagonal", 60.0),
        ("truncated-square", 45.0),
        ("snub-trihexagonal", 60.0),
        ("hexagram", 60.0),
    ];

    const STYLES: [Decoration; 4] = [
        Decoration::Fill,
        Decoration::Outline,
        Decoration::Interlace,
        Decoration::OutlineInterlace,
    ];

    /// The CLI's scale-1.0, 1200×900 export: 20 world units tall,
    /// 20·(1200/900) wide, centered on the origin.
    fn cli_region() -> BBox {
        let world_h = 20.0;
        let world_w = world_h * 1200.0 / 900.0;
        BBox::new(
            Vec2::new(-world_w / 2.0, -world_h / 2.0),
            Vec2::new(world_w / 2.0, world_h / 2.0),
        )
    }

    #[test]
    fn classic_delta_matrix_is_finite() {
        let registry = crate::tests::test_registry();
        for &(id, delta) in &ROWS {
            let tiling = registry.get(id).unwrap_or_else(|| panic!("missing tiling {id}"));
            let params = ParamSet::default_for(tiling.params());
            let region = cli_region();
            let res = tiling.generate(&params, &Query { region });
            let walls = walls(&res.tiles, delta);
            for style in STYLES {
                let style_name = style.name();
                let where_ = format!("{id}@{delta}/{style_name}");
                let plan = plan_decoration(&walls, 0.1, style, &region.padding(-1e-9))
                    .unwrap_or_else(|e| panic!("{where_}: honest precondition error: {e}"));
                let svg = render_svg_decorated(&region, &plan, FacePaint::TwoTone);
                assert_finite_svg(&svg, &where_);
                assert!(
                    svg.contains("data-deco"),
                    "{where_}: no decoration layers painted"
                );
            }
        }
    }
}

/// The M245 `--strapwork-bands` on-state census: the islamic-scoped
/// 3-tone render path, re-derived at the base in the decoration-suite's
/// own r=5 window (TABLE.md note A — r=5/r=16 agree 192/192, the regime
/// is a property of (substrate, δ), and the CLI's 1200×900 region is too
/// slow to re-run the full sweep in-tree). This is deliberately NOT the
/// full 39×9×4 TABLE sweep (that authority is cited, not re-run); it
/// pins exactly what the mode does:
///
/// * scope: the mode's `classify_into` islamic gate selects exactly the
///   48-card islamic census — no other registry card claims the family;
/// * the 4 ever-clean cards (TABLE.md §2) render every clean classic-δ
///   cell in all four styles through [`FacePaint::ThreeTone`] with zero
///   non-finite coordinates, and the face layer is painted in the
///   star/petal/background palette only (parsed, not eyeballed);
/// * the two degenerate-median-chord cells (TABLE.md note D) close at
///   90° — fill + outline pass — and the interlace styles are refused on
///   the exact crossing counts (333 / 228);
/// * the 64 never-clean cards fail fast at the canonical 60° (the GUI's
///   fixed wall-map angle) with the honest, named [`DecorationError`] —
///   never a panic, never a silent 2-tone fallback.
#[cfg(all(test, feature = "islamic"))]
mod strapwork_bands_on_state_census {
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::strapwork::{plan_decoration, walls, Decoration, DecorationError};
    use tess_core::svg::{render_svg_decorated, FacePaint};
    use tess_core::tiling::Query;

    use crate::testkit::assert_finite_svg;

    /// The decoration-suite's r=5 square window (TABLE.md note A).
    fn census_region() -> BBox {
        let r = 5.0;
        BBox::new(Vec2::new(-r, -r), Vec2::new(r, r))
    }

    /// The islamic family census — 85 ids (registration order within
    /// the ah-oct run matters only to the docs; this list is sorted
    /// before comparison), drift-guarded against
    /// the live registry by `scope_gate_covers_exactly_the_85_islamic_ids`).
    const ISLAMIC_IDS: [&str; 85] = [
        "star-cross",
        "star-cross-8-2",
        "girih-shesh-band",
        "girih-bowtie",
        "girih-decagon",
        "girih-pentagon",
        "girih-rhombus",
        "girih-star-cross",
        "girih-w85",
        "girih-quasiperiodic",
        "girih-decagon-patch",
        "girih-isfahan-portal",
        "zellij-star8-saft-patch",
        "zellij-vcvc-filler-patch",
        "andritz-bowtie-hexagon",
        "andritz-bowtie-hexagon-10gon-1",
        "andritz-bowtie-hexagon-10gon-2",
        "andritz-bowtie-hexagon-10gon-3",
        "rosette-transform-penrose",
        "rosette-transform-ammann-beenker",
        "rosette-transform-trihexagonal",
        "pic-4-8-8",
        "pic-3-6-3-6",
        "pic-3-12-12",
        "pic-4-8-8-90",
        "pic-3-6-3-6-90",
        "pic-square-45",
        "hankin-4-8-8-rosette",
        "hankin-4-6-12",
        "hankin-hex-two-point",
        "hankin-square-two-point",
        "hankin-4-8-8-rosette-transform",
        "hankin-3-6-3-6",
        "hankin-3-4-6-4",
        "hankin-3-3-3-4-4",
        "hankin-3-3-4-3-4",
        "hankin-3-12-12",
        "hankin-4-8-8-motifs",
        "hankin-hex-motifs",
        "ah-col-35-60",
        "khatam-girih",
        "dodecagon-hexagram-honeycomb",
        "najm-63-2e-0-3e-ac",
        "najm-63-motifs",
        "najm-44-3e-0-0-a",
        "najm-44-2e-0-3e-ac",
        "najm-63-3v-0-3e-ac",
        "hexagram",
        "ah-3col-45-60-67p5",
        "ah-col-45-60",
        "ah-check-45-60",
        "ah-hsq-60-60",
        "ah-oct-50-70",
        "ah-oct-k70",
        "ah-oct-25",
        "ah-oct-col-50-70",
        "ah-oct-sp-cb-50-70",
        "ah-oct-sp-tri-50-70-50p0001",
        "ah-dod-5",
        "ah-dod-b-5",
        "ah-dod-25-45",
        "ah-dod-b-25-45",
        "ah-dod-tri-25-45-65",
        "ah-dod-b-tri-20-30-45",
        "ah-dod-45",
        "ah-dod-b-45",
        "ah-dec-72",
        "ah-dec-20-72",
        "ah-dec-k75",
        // Spaced-grid Hankin gap-grid cards (M436, 2026-12-28): 16
        // Experimental-primary, Islamic-family cards (gap-grid candidates
        // from the `.scratch/hankin-gap-grid/` experiment).
        "hankin-hex-gap-grid",
        "hankin-hex-gap-grid-d0-g1",
        "hankin-hex-gap-grid-g1p5-d0p45-cross",
        "hankin-dod-gap-grid",
        "hankin-dod-gap-grid-sq",
        "hankin-dod-gap-grid-tri-g1",
        "hankin-dod-gap-grid-centred",
        "hankin-oct-gap-grid",
        "hankin-oct-gap-grid-g1",
        "hankin-hex-oriented-gap-grid",
        "hankin-hex-oriented-gap-grid-phi25",
        "hankin-hex-oriented-gap-grid-phi30-cross",
        "hankin-hex-uniform-gap-grid",
        "hankin-oct-uniform-gap-grid",
        "hankin-dodec-tri-uniform-gap-grid",
        "hankin-dodec-sq-uniform-gap-grid",
    ];

    /// The 4 ever-clean cards (TABLE.md §2) with every δ at which the
    /// wall map closes: girih-star-cross and girih-w85 at all 9 classic
    /// δ; pic-3-6-3-6 and hexagram at δ=60 only (their 90° cells close
    /// but fail the interlace gate — see [`CROSSINGS_90`]).
    const EVER_CLEAN_CELLS: [(&str, f64); 20] = [
        ("girih-star-cross", 30.0),
        ("girih-star-cross", 40.0),
        ("girih-star-cross", 45.0),
        ("girih-star-cross", 50.0),
        ("girih-star-cross", 60.0),
        ("girih-star-cross", 67.5),
        ("girih-star-cross", 75.0),
        ("girih-star-cross", 80.0),
        ("girih-star-cross", 90.0),
        ("girih-w85", 30.0),
        ("girih-w85", 40.0),
        ("girih-w85", 45.0),
        ("girih-w85", 50.0),
        ("girih-w85", 60.0),
        ("girih-w85", 67.5),
        ("girih-w85", 75.0),
        ("girih-w85", 80.0),
        ("girih-w85", 90.0),
        ("pic-3-6-3-6", 60.0),
        ("hexagram", 60.0),
    ];

    /// The degenerate-median-chord (δ=90) cells of TABLE.md note D: the
    /// map closes (fill + outline pass) but no total over/under order
    /// exists — the interlace styles fail on exactly N multi-strand
    /// crossings (the known degenerate regime, notes.md:34).
    const CROSSINGS_90: [(&str, usize); 2] = [
        ("pic-3-6-3-6", 333),
        ("hexagram", 228),
    ];

    /// The 57 never-clean cards (the census minus the 4 ever-clean) with
    /// the gate kind their δ=60 Fill refusal takes — TABLE.md §3's δ=60
    /// fill column, re-derived here: 56 odd-degree, 1 ray-edge
    /// (hankin-3-6-3-6). The AH-5 addition (ah-col-20-80) was likewise
    /// odd-degree:
    /// its two non-classic-angle motif classes (20° / 80°) leave odd-degree
    /// vertices in the δ=60 wall map (Fill refuses, named "odd-degree" error;
    /// verified odd-degree by the AH-5 battery). The strange-stars-918 addition (najm-63-3v-0-3e-ac)
    /// is the newest odd-degree entry: its concave octagon fillers (4×60° +
    /// 2×200° + 2×220° reflex) leave odd-degree vertices in the δ=60 wall
    /// map (Fill refuses, named "odd-degree" error; odd at all 9 classic δ,
    /// verified in this run). The strange-stars-812 addition (najm-44-2e-0-3e-ac) is likewise
    /// odd-degree: its concave hexagon fillers (4×75° + 2×210° reflex) leave
    /// odd-degree vertices in the wall map at the canonical 60°. The M252 addition
    /// (rosette-transform-penrose) is likewise odd-degree: its non-conformal
    /// rhombus<->triangle seams leave odd-degree vertices in the wall map at
    /// the canonical 60° (Fill refuses, named "odd-degree" error). The
    /// theta-field additions (ah-3col-30-45-60, ah-3col-45-60-67p5,
    /// ah-col-45-60, ah-col-30-60) are likewise odd-degree: per-class
    /// contact angles leave odd face-valence vertices in the δ=60 wall map
    /// at every kinked midpoint (measured 2026-12-02 in this worktree:
    /// 11160 / 16600 / 11120 / 3480 odd vertices in the census region).
    /// The AH-7 additions (ah-check-30-60, ah-check-45-60, ah-check-20-80)
    /// are likewise odd-degree: the same per-class contact-angle geometry
    /// on the tricolor two-tone substrate leaves odd-degree vertices in the
    /// δ=60 wall map (measured in this worktree at the canonical 60°).
    /// The orthogonal-grid hexagon cards (ah-hsq-60-60, ah-hsq-60-90) are likewise
    /// odd-degree at 60° (measured 2026-12-03, post-rewire in this worktree:
    /// 1212 / 1044 odd vertices in the census region) — the per-class contact
    /// angles leave odd face-valence vertices in the δ=60 wall map at every
    /// kinked midpoint, same mechanism as the other θ-field cards.
    /// The extended-ray octagon cards (ah-oct-45, ah-oct-60, ah-oct-30) are
    /// likewise odd-degree at 60° (measured 2026-12-03 in this worktree:
    /// 1088 / 1088 / 1248 odd vertices in the ±5 census region) — the
    /// extended field's ray-line crossings at the shared axis midpoints
    /// open the strands exactly as a generic contact angle does. The
    /// Kaplan-register shallow cards ah-oct-k70/ah-oct-k80 share the
    /// same X-crossing topology (wide X at the shared midpoints) and sit
    /// in this census too (measured by this test's live gate). The
    /// eight 2026-12-05 uniform registers (ah-oct-25 … ah-oct-85) are
    /// likewise odd at 60° (measured in this worktree, same region:
    /// 1600 / 1696 / 1632 / 1728 / 1696 / 1696 / 1312 / 1760 odd
    /// vertices) — same mechanism.
    /// The octagon column-pair cards (ah-oct-col-50-70, ah-oct-col-45-65)
    /// are likewise odd-degree at 60° (measured 2026-12-05 in the
    /// oct-build-col worktree: 2832 / 2200 odd vertices in the ±5 census
    /// region, every one degree-1 — the extended field's dangling ray
    /// ends at the mixed vertical-axis midpoints).
    /// The spaced extended-ray cards (ah-oct-sp-cb-50-70,
    /// ah-oct-sp-tri-50-70-50p0001) are likewise odd-degree at 60°
    /// (measured 2026-12-05 in the card-11-spaced worktree: 1744 / 1754
    /// odd vertices in the ±5 census region — the gap bands carry no
    /// rays of their own, so the generic-angle wall map leaves dangling
    /// ray ends in the silent corridors).
    /// in this census too (measured by this test's live gate).
    /// The interior-gated dodecagon rescue cards (DOD-RESCUE: `ah-dod-5`,
    /// `ah-dod-b-5`, `ah-dod-25-45`, `ah-dod-b-25-45`,
    /// `ah-dod-tri-25-45-65`, `ah-dod-b-tri-20-30-45`) close the FIELD at
    /// their own angles but are ordinary non-classic angles at 60°: measured
    /// in the same ±5 census region they are odd-degree with 1180 / 960 /
    /// 1654 / 1152 / 1972 / 770 odd vertices respectively (odd-degree kind,
    /// no ray-edge endpoint among the 72 dodecagon-midpoint firings — the
    /// ray lines leave every edge midpoint, they just do not pair).
    /// The extended-ray dodecagon cards (ah-dod-16/45/72, ah-dod-b-16/b-45)
    /// are odd-degree at 60° for the same reason (measured 2026-12-05 in
    /// the dod-build worktree; the live kit gate
    /// `hankin_dod_field::all_five_cards_refuse_delta60_fill` re-asserts
    /// the refusal).
    /// AH-DEC girih-decagon cards (ah-dec-20, ah-dec-45, ah-dec-72,
    /// ah-dec-85) join the census (measured 2026-12-05 in this worktree:
    /// 1425 / 1265 / 1040 / 1478 odd vertices in the ±5 census region) —
    /// the same extended-field mechanism on the 10.6.10 substrate.
    /// The AH-DEC rescue additions (ah-dec-20-72, ah-dec-45-72,
    /// ah-dec-85-20, ah-dec-k75, ah-dec-k80, ah-dec-k85) are likewise
    /// odd-degree at 60° (measured 2026-12-05 in the dec-rescue worktree:
    /// 1408 / 1410 / 1404 odd vertices at θe 15 / 10 / 5 and 1762 / 1717 /
    /// 1780 at the checkerboard pairs (20,72) / (45,72) / (85,20) in the
    /// ±5 census region; the live kit gate re-asserts every refusal).
    /// The 2026-12-15 wave-2 consolidation REMOVED thirteen of the
    /// absorbed-register entries from this census (ah-col-20-80,
    /// ah-3col-30-45-60, ah-col-30-60, ah-dod-16, ah-dod-72, ah-dod-b-16,
    /// ah-dec-20, ah-dec-45, ah-dec-85, ah-dec-45-72, ah-dec-85-20,
    /// ah-dec-k80, ah-dec-k85 — 72 → 59 entries; the surviving parametric
    /// cards' default registers keep their odd-degree refusals); the
    /// merged-away geometry stays reachable at the parametric cards'
    /// editable registers, whose δ=60 refusals are the same mechanism.
    const NEVER_CLEAN_60: [(&str, &str); 59] = [
        ("star-cross", "odd"),
        ("star-cross-8-2", "odd"),
        ("girih-shesh-band", "odd"),
        ("girih-quasiperiodic", "odd"),
        ("girih-decagon-patch", "odd"),
        ("zellij-star8-saft-patch", "odd"),
        ("zellij-vcvc-filler-patch", "odd"),
        ("andritz-bowtie-hexagon", "odd"),
        ("andritz-bowtie-hexagon-10gon-1", "odd"),
        ("andritz-bowtie-hexagon-10gon-2", "odd"),
        ("andritz-bowtie-hexagon-10gon-3", "odd"),
        ("pic-4-8-8", "odd"),
        ("pic-3-12-12", "odd"),
        ("hankin-4-8-8-rosette", "odd"),
        ("hankin-4-6-12", "odd"),
        ("hankin-hex-two-point", "odd"),
        ("hankin-square-two-point", "odd"),
        ("hankin-4-8-8-rosette-transform", "odd"),
        ("hankin-3-6-3-6", "ray-edge"),
        ("hankin-3-4-6-4", "odd"),
        ("hankin-3-3-3-4-4", "odd"),
        ("hankin-3-3-4-3-4", "odd"),
        ("hankin-3-12-12", "odd"),
        ("hankin-4-8-8-motifs", "odd"),
        ("hankin-hex-motifs", "odd"),
        ("khatam-girih", "odd"),
        ("dodecagon-hexagram-honeycomb", "odd"),
        ("najm-63-2e-0-3e-ac", "odd"),
        ("najm-63-motifs", "odd"),
        ("najm-44-3e-0-0-a", "odd"),
        ("girih-bowtie", "odd"),
        ("girih-decagon", "odd"),
        ("girih-pentagon", "odd"),
        ("girih-rhombus", "odd"),
        ("rosette-transform-penrose", "odd"),
        ("najm-44-2e-0-3e-ac", "odd"),
        ("najm-63-3v-0-3e-ac", "odd"),
        ("ah-col-35-60", "odd"),
        ("ah-3col-45-60-67p5", "odd"),
        ("ah-col-45-60", "odd"),
        ("ah-check-45-60", "odd"),
        ("ah-hsq-60-60", "odd"),
        ("ah-oct-50-70", "odd"),
        ("ah-oct-k70", "odd"),
        ("ah-oct-25", "odd"),
        ("ah-oct-col-50-70", "odd"),
        ("ah-oct-sp-cb-50-70", "odd"),
        ("ah-oct-sp-tri-50-70-50p0001", "odd"),
        ("ah-dod-5", "odd"),
        ("ah-dod-b-5", "odd"),
        ("ah-dod-25-45", "odd"),
        ("ah-dod-b-25-45", "odd"),
        ("ah-dod-tri-25-45-65", "odd"),
        ("ah-dod-b-tri-20-30-45", "odd"),
        ("ah-dod-45", "odd"),
        ("ah-dod-b-45", "odd"),
        ("ah-dec-72", "odd"),
        ("ah-dec-20-72", "odd"),
        ("ah-dec-k75", "odd"),
    ];

    const STYLES: [Decoration; 4] = [
        Decoration::Fill,
        Decoration::Outline,
        Decoration::Interlace,
        Decoration::OutlineInterlace,
    ];

    /// The 3-tone tone of a wall-map class, spelled exactly as the
    /// rendered SVG carries it (star lapis / petal ochre / background
    /// charcoal — see the `DECOR_FACE_*` constants).
    fn face_tone(cls: u8) -> String {
        let hex = match cls {
            0 => tess_core::svg::DECOR_FACE_STAR,
            1 => tess_core::svg::DECOR_FACE_PETAL,
            _ => tess_core::svg::DECOR_FACE_BG,
        };
        let (r, g, b) = tess_core::paint::rgb(hex);
        format!("rgb({r},{g},{b})")
    }

    /// Parse every `data-deco="faceN"` path in the render: assert its
    /// fill is exactly the 3-tone tone of its class (never the 2-tone
    /// bone, never a fabricated fourth tone) and return the per-class
    /// counts `(face0, face1, other)`.
    fn parse_face_tones(svg: &str, where_: &str) -> (usize, usize, usize) {
        const MARK: &str = "data-deco=\"face";
        let mut rest = svg;
        let (mut f0, mut f1, mut fother) = (0usize, 0usize, 0usize);
        while let Some(i) = rest.find(MARK) {
            let after = i + MARK.len();
            let Some(close) = rest[after..].find('"') else { break };
            let cls_txt = &rest[after..after + close];
            let cls: u8 = match cls_txt.parse() {
                Ok(c) => c,
                Err(_) => panic!("{where_}: unparseable face class {cls_txt:?}"),
            };
            // The face path's own `fill=` follows its `d="..."`.
            let fill_i = rest[after + close..]
                .find("fill=\"")
                .unwrap_or_else(|| {
                    panic!("{where_}: face class {cls} path carries no fill attribute")
                });
            let fs = after + close + fill_i + "fill=\"".len();
            let fe = rest[fs..]
                .find('"')
                .unwrap_or_else(|| panic!("{where_}: unterminated fill attribute"));
            let fill = &rest[fs..fs + fe];
            assert_eq!(
                fill, &face_tone(cls),
                "{where_}: face class {cls} is painted {fill:?} — outside the 3-tone palette"
            );
            match cls {
                0 => f0 += 1,
                1 => f1 += 1,
                _ => fother += 1,
            }
            rest = &rest[fs + fe..];
        }
        (f0, f1, fother)
    }

    /// The mode's islamic scope gate — the authoritative
    /// `islamic_scope` predicate (the same `classify_into` check the
    /// CLI's named refusal (c) and the GUI's plan hook run, routed
    /// through the shared helper) selects exactly the 85-card census —
    /// no other registry card claims the "Islamic" family (the string
    /// is declared only through `FAMILY_ISLAMIC` in islamic.rs's arms
    /// and the classify helpers).
    #[test]
    fn scope_gate_covers_exactly_the_85_islamic_ids() {
        let registry = crate::tests::test_registry();
        for id in ISLAMIC_IDS {
            assert!(
                registry.get(id).is_some(),
                "census id missing from the live registry: {id}"
            );
        }
        assert_eq!(ISLAMIC_IDS.len(), 85);
        let live: std::collections::BTreeSet<String> = registry
            .iter()
            .filter(|t| crate::classify::islamic_scope(t.id()))
            .map(|t| t.id().to_string())
            .collect();
        let census: std::collections::BTreeSet<String> =
            ISLAMIC_IDS.iter().map(|s| s.to_string()).collect();
        assert_eq!(
            live, census,
            "the islamic-scope gate drifted from the 85-card census"
        );
    }

    /// The 20 ever-clean (card, δ) cells of TABLE.md §2/§3: every clean
    /// classic-δ cell of the 4 ever-clean cards plans and renders in all
    /// four styles through `FacePaint::ThreeTone` with zero non-finite
    /// coordinates, the face layer in the 3-tone palette only, and the
    /// canonical girih-star-cross view carrying both star and petal
    /// faces (the 2-coloring's class 0 / class 1).
    #[test]
    fn ever_clean_cells_render_three_tone_finite() {
        let registry = crate::tests::test_registry();
        for (id, delta) in EVER_CLEAN_CELLS {
            let tiling = registry.get(id).unwrap_or_else(|| panic!("missing tiling {id}"));
            let params = ParamSet::default_for(tiling.params());
            let region = census_region();
            let res = tiling.generate(&params, &Query { region });
            let wv = walls(&res.tiles, delta);
            for style in STYLES {
                let where_ = format!("{id}@{delta}/{}", style.name());
                let plan =
                    plan_decoration(&wv, 0.1, style, &region.padding(-1e-9)).unwrap_or_else(
                        |e| panic!("{where_}: TABLE.md records this cell clean — {e}"),
                    );
                let svg = render_svg_decorated(&region, &plan, FacePaint::ThreeTone);
                assert_finite_svg(&svg, &where_);
                assert!(
                    svg.contains("data-deco"),
                    "{where_}: no decoration layers painted"
                );
                let (f0, f1, fother) = parse_face_tones(&svg, &where_);
                // The engine's BFS 2-coloring emits classes 0/1 only; a
                // third class would hit the defensive background arm and
                // is a regression the palette assert above would also
                // miss (it accepts the bg tone) — count it here.
                assert_eq!(
                    fother, 0,
                    "{where_}: the 2-coloring emitted a class outside 0/1"
                );
                if id == "girih-star-cross" && delta == 60.0 && style == Decoration::Fill {
                    assert!(
                        f0 > 0 && f1 > 0,
                        "{where_}: the canonical view must contain star (face0) and petal (face1) faces"
                    );
                }
            }
        }
    }

    /// The two degenerate-median-chord cells of TABLE.md note D: at
    /// δ=90 the map closes (fill + outline plan and render cleanly in
    /// the 3-tone palette) but the interlace styles are refused with the
    /// exact multi-strand-crossing count (333 / 228) — an honest
    /// [`DecorationError`], not a paint.
    #[test]
    fn degenerate_90_cells_pass_fill_outline_and_refuse_interlace() {
        let registry = crate::tests::test_registry();
        for (id, crossings) in CROSSINGS_90 {
            let tiling = registry.get(id).unwrap_or_else(|| panic!("missing tiling {id}"));
            let params = ParamSet::default_for(tiling.params());
            let region = census_region();
            let res = tiling.generate(&params, &Query { region });
            let wv = walls(&res.tiles, 90.0);
            for style in [Decoration::Fill, Decoration::Outline] {
                let where_ = format!("{id}@90/{}", style.name());
                let plan =
                    plan_decoration(&wv, 0.1, style, &region.padding(-1e-9)).unwrap_or_else(
                        |e| {
                            panic!(
                                "{where_}: TABLE.md records the map closed at 90° — {e}"
                            )
                        },
                    );
                let svg = render_svg_decorated(&region, &plan, FacePaint::ThreeTone);
                assert_finite_svg(&svg, &where_);
                let (_f0, _f1, fother) = parse_face_tones(&svg, &where_);
                assert_eq!(
                    fother, 0,
                    "{where_}: the 2-coloring emitted a class outside 0/1"
                );
            }
            for style in [Decoration::Interlace, Decoration::OutlineInterlace] {
                let where_ = format!("{id}@90/{}", style.name());
                let err =
                    match plan_decoration(&wv, 0.1, style, &region.padding(-1e-9)) {
                        Err(e) => e,
                        Ok(_) => panic!(
                            "{where_}: TABLE.md records {crossings} multi-strand crossings — the plan must be refused, not succeed"
                        ),
                    };
                let want = format!(
                    "decoration '{}' precondition failed: {crossings} crossing",
                    style.name()
                );
                assert!(
                    err.to_string().starts_with(&want),
                    "{where_}: the honest crossings refusal drifted from TABLE.md (want prefix {want:?})"
                );
            }
        }
    }

    /// The 71 never-clean cards: at the canonical 60° (the GUI's fixed
    /// wall-map angle; TABLE.md §3 records all 34 cards never-clean at
    /// every δ — the full sweep is the cited authority, not re-run here)
    /// the mode's Fill plan is an honest, named [`DecorationError`] of
    /// the gate kind TABLE.md §3 records for δ=60 (70 odd-degree, 1
    /// ray-edge; the 71st is the 22h(a) zellij finite patch, measured
    /// odd at δ=60 on the census region) — never a panic, never a silent
    /// 2-tone paint.
    #[test]
    fn never_clean_cards_fail_fast_with_honest_errors() {
        let registry = crate::tests::test_registry();
        for (id, kind) in NEVER_CLEAN_60 {
            let tiling = registry.get(id).unwrap_or_else(|| panic!("missing tiling {id}"));
            let params = ParamSet::default_for(tiling.params());
            let region = census_region();
            let res = tiling.generate(&params, &Query { region });
            let wv = walls(&res.tiles, 60.0);
            let err: DecorationError =
                match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
                    Err(e) => e,
                    Ok(_) => panic!(
                        "{id}@60: TABLE.md records this card never-clean — the mode must refuse, not paint a silent 2-tone"
                    ),
                };
            let msg = err.to_string();
            assert!(
                msg.starts_with("decoration 'fill' precondition failed: "),
                "{id}@60: the refusal must be the named DecorationError, got: {msg}"
            );
            let gate = match kind {
                "odd" => "odd-degree vertex/vertices inside the view",
                "ray-edge" => "a ray ends on a host edge inside the view",
                other => panic!("internal: unknown census gate kind {other:?}"),
            };
            assert!(
                msg.contains(gate),
                "{id}@60: the honest gate kind drifted from TABLE.md §3 (expected {gate:?}): {msg}"
            );
        }
    }
}

/// Phase-1 (islamic expansion) battery: the flag-gated **declared
/// interstitial secondary** on `dodecagon-hexagram-honeycomb` — the one
/// card that declares one. Scoped to this single card (brief §3.7: the
/// new fused map's δ regime is map-local; nothing is inherited from the
/// plain TABLE.md or from the banked U5-MEASURE.md — that is prior
/// evidence, not a prediction).
///
/// Three columns over U5's δ grid × the four decoration styles, at
/// U5's exact CLI region (1200×800 px, scale 1.0 → 30×20 world units,
/// `BBox(-15,-10)-(15,10)` — `main.rs` builds `world_h = 20/scale`,
/// `world_w = 20·1200/800 = 30`, centered at the origin), so every count
/// here is directly comparable with the banked U5-MEASURE.md:
///
/// * **OFF** (regression): flag absent — `fused_weave` — must reproduce
///   U5's measured fused column: outline COMPLETE 9/9; fill
///   `odd-degree-vertex` 9/9 (unnamed); interlace + outline-interlace
///   `open-wall-end` 9/9, every fused interlace error carrying the
///   medallion-witness clause.
/// * **ON** (measurement): `fused_weave_interstitial` with the declared
///   secondary fixed at 45° — `Plain { deg: 45 }` (a grid δ, so its
///   δ=45 cell is the §3.3 no-op-trap equality) and `Star { deg: 45 }`.
///   Every cell either renders finite with a `data-deco` layer or fails
///   with an honest named `DecorationError` — no panic, no hang, no
///   silent fallback. The measured regime is pinned verbatim.
/// * **on ≠ off** (the §3.3 no-op trap): exact wall-multiset equality at
///   δ = 45 for the plain selection (re-firing the implicit layer at the
///   strapwork angle re-derives it — the parse-level refusal this trap
///   motivates), exact multiset inequality at the probed δ = 60 for both
///   selections, and different rendered outline SVG bytes at δ = 60.
#[cfg(all(test, feature = "islamic"))]
mod interstitial_secondary_battery {
    use std::collections::BTreeMap;

    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::strapwork::{plan_decoration_medallion, walls, Decoration, Wall};
    use tess_core::svg::{render_svg_decorated, FacePaint};
    use tess_core::tiling::{Query, Tile};

    use crate::medallion::weave::{self, InterstitialSel};
    use crate::testkit::assert_finite_svg_with_deco as assert_finite_svg;

    /// U5's δ grid (banked in U5-MEASURE.md).
    const DELTAS: [f64; 9] = [30.0, 40.0, 45.0, 50.0, 60.0, 67.5, 75.0, 80.0, 90.0];

    /// The fixed contact angle of the ON-column secondary: a grid δ, so
    /// the no-op-trap cell (secondary angle == strapwork angle) sits
    /// inside the sweep.
    const SECONDARY_DEG: f64 = 45.0;

    /// The CLI's decoration band width default (`main.rs`: `band_w: 0.1`).
    const BAND_W: f64 = 0.1;

    const STYLES: [Decoration; 4] = [
        Decoration::Fill,
        Decoration::Outline,
        Decoration::Interlace,
        Decoration::OutlineInterlace,
    ];

    /// U5-MEASURE.md's measured FUSED column at this exact region: the
    /// fill odd-degree counts and the interlace open-wall-end counts per
    /// δ (δ = 30 … 90 in grid order).
    const U5_FUSED_FILL_ODD: [usize; 9] =
        [8268, 16648, 16508, 16508, 10944, 16536, 16468, 16588, 13760];
    const U5_FUSED_OPEN_ENDS: [usize; 9] =
        [4014, 4014, 6690, 6690, 4014, 6690, 6690, 6714, 4014];

    /// The CLI's 1200×800 @ scale-1.0 export region: 30×20 world units
    /// centered on the origin.
    fn region() -> BBox {
        BBox::new(Vec2::new(-15.0, -10.0), Vec2::new(15.0, 10.0))
    }

    /// The card's registry plus its tiles at the battery region — the
    /// registry is the process-shared `test_registry()` (T-2.1). The old
    /// note here claimed `Registry` is not `Sync` so it "cannot live in a
    /// static"; that was stale — the tiles are `Send + Sync` (the
    /// `Tiling` supertrait bound), the `OnceLock` static compiles, and
    /// the per-test rebuild is gone.
    fn card() -> (&'static tess_core::Registry, Vec<Tile>) {
        let registry = crate::tests::test_registry();
        let tiling = registry
            .get("dodecagon-hexagram-honeycomb")
            .expect("M172 card registered");
        let params = ParamSet::default_for(tiling.params());
        let res = tiling.generate(&params, &Query { region: region() });
        assert!(
            res.message.is_none(),
            "card generation refused: {:?}",
            res.message
        );
        (registry, res.tiles)
    }

    fn card_tiling(reg: &tess_core::Registry) -> &dyn tess_core::tiling::Tiling {
        reg.get("dodecagon-hexagram-honeycomb").expect("M172 card registered")
    }

    type SegKey = ((i64, i64), (i64, i64));

    fn key_pt(p: Vec2) -> (i64, i64) {
        ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64)
    }

    /// Endpoint-canonical (order- and direction-independent) key on the
    /// engine's 1e-6 endpoint grid (the `strapwork_layer_mode` precedent).
    fn key_seg(a: Vec2, b: Vec2) -> SegKey {
        let (ka, kb) = (key_pt(a), key_pt(b));
        if ka <= kb {
            (ka, kb)
        } else {
            (kb, ka)
        }
    }

    fn multiset(ws: &[Wall]) -> BTreeMap<SegKey, usize> {
        let mut m: BTreeMap<SegKey, usize> = BTreeMap::new();
        for w in ws {
            *m.entry(key_seg(w.a, w.b)).or_insert(0) += 1;
        }
        m
    }

    /// First whitespace token after the first occurrence of `marker`.
    fn count_after(msg: &str, marker: &str) -> Option<usize> {
        msg.split(marker).nth(1)?.split_whitespace().next()?.parse().ok()
    }

    /// **OFF column (regression):** the flag-absent fused map reproduces
    /// U5's measured fused column exactly — exact odd-degree / open-end
    /// counts per δ, outline COMPLETE 9/9, fill unnamed, and the fused
    /// interlace errors carrying the medallion-witness clause.
    #[test]
    fn off_column_reproduces_u5_fused_column() {
        let (reg, tiles) = card();
        let t = card_tiling(&reg);
        let r = region();
        let plan_r = r.padding(-1e-9);
        for (i, &delta) in DELTAS.iter().enumerate() {
            let wv = weave::fused_weave(t, &tiles, &r, delta);
            let med = wv.med.as_ref().expect("the card carries a layer");
            // outline: ungated, COMPLETE at every δ (U5: 9/9).
            plan_decoration_medallion(
                &wv.walls, BAND_W, Decoration::Outline, &plan_r, Some(&med.ctx()),
            )
            .unwrap_or_else(|e| panic!("outline δ={delta}: {e}"));
            // fill: odd-degree gate at every δ (U5: 9/9), exact counts, unnamed.
            let e = plan_decoration_medallion(
                &wv.walls, BAND_W, Decoration::Fill, &plan_r, Some(&med.ctx()),
            )
            .expect_err("fill must fail (U5: odd-degree at all 9 δ)");
            let msg = e.to_string();
            assert!(
                msg.contains(&format!("{} odd-degree", U5_FUSED_FILL_ODD[i])),
                "fill odd-degree count δ={delta} drifted from U5: {msg}"
            );
            assert!(!msg.contains("medallion"), "fill must stay unnamed (U5): {msg}");
            // interlace styles: open-wall-end at every δ (U5: 9/9), exact
            // counts, WITH the named-record witness clause.
            for &style in &[Decoration::Interlace, Decoration::OutlineInterlace] {
                let e = plan_decoration_medallion(
                    &wv.walls, BAND_W, style, &plan_r, Some(&med.ctx()),
                )
                .expect_err("interlace must fail (U5: 0/9)");
                let msg = e.to_string();
                assert!(
                    msg.contains(&format!("{} open wall end(s)", U5_FUSED_OPEN_ENDS[i])),
                    "open-wall-end count δ={delta} {style:?} drifted from U5: {msg}"
                );
                assert!(
                    msg.contains("medallion layer 'M172 {12/4} dodecagon \u{2295} {6/2} hexagram'"),
                    "witness record missing δ={delta} {style:?}: {msg}"
                );
                assert!(
                    msg.contains("declared absorption LandingIdentity"),
                    "witness absorption missing δ={delta} {style:?}: {msg}"
                );
                assert!(
                    msg.contains("law (L) requires theta_record = delta"),
                    "witness law (L) missing δ={delta} {style:?}: {msg}"
                );
            }
        }
    }

    /// **ON column (measurement, pinned):** the declared secondary fixed
    /// at 45° — `plain:45` and `star:45` — through the same plan → render
    /// path as the CLI. Every cell either renders finite with a
    /// `data-deco` layer or fails with an honest named `DecorationError`
    /// of a known class (no panic, no hang, no silent fallback).
    ///
    /// The first measurement run (`battery-measure.log`, this battery)
    /// produced the regime pinned below, cell by cell:
    ///
    /// * **Outline COMPLETE at all 9 δ in both columns** — the only
    ///   style that ever completes on this card (matches the OFF
    ///   column's U5 regime; no interlace claim is made anywhere).
    /// * Fill fails `odd-degree-vertex` 9/9 in both columns (unnamed —
    ///   no medallion witness), open-wall-end 9/9 in both columns
    ///   (every interlace/outline-interlace error carries the medallion
    ///   witness clause), and `ray-edge` 0/72.
    /// * The no-op-trap cell (plain45 at δ = 45) measures EXACTLY the
    ///   OFF fused column at δ = 45 (odd 16508 / open 6690 / walls
    ///   122648) — the in-process proof of the parse-level refusal.
    /// * star45 at δ = 45 likewise re-derives the OFF wall multiset
    ///   exactly (its arms ARE the interstices' PIC rays at 45°):
    ///   same counts, wall map equal as a multiset (asserted in
    ///   `on_state_differs_from_off_except_at_the_strapwork_angle`);
    ///   the rendered SVG differs only in path ordering (2 bytes).
    ///
    /// Pinned: per (column, δ, style) the fused wall count, and either
    /// the exact `data-deco` count + exact rendered byte length (OK) or
    /// the error kind + exact count + witness-clause presence (ERR).
    #[derive(Debug, Clone, Copy)]
    struct Cell {
        ok: bool,
        /// 1 = odd-degree-vertex, 2 = open-wall-end (ERR cells only).
        kind: u8,
        /// The exact error count (ERR) / `data-deco` attribute count (OK).
        n: usize,
        /// The fused wall-map length (every cell in a row shares it).
        walls: usize,
        /// The exact rendered SVG byte length (OK cells only).
        bytes: usize,
        /// The medallion-witness clause is present (open ERR cells).
        witness: bool,
    }

    /// δ-major (9 δ × 4 styles, style order Fill, Outline, Interlace,
    /// OutlineInterlace), measured at SECONDARY_DEG = 45.
    const PLAIN45_REGIME: [Cell; 36] = [
        // δ = 30
        Cell { ok: false, kind: 1, n: 24776, walls: 218804, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 106239, walls: 218804, bytes: 17449802, witness: false },
        Cell { ok: false, kind: 2, n: 9366, walls: 218804, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 9366, walls: 218804, bytes: 0, witness: true },
        // δ = 40
        Cell { ok: false, kind: 1, n: 33156, walls: 349396, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 129673, walls: 349396, bytes: 21285828, witness: false },
        Cell { ok: false, kind: 2, n: 9366, walls: 349396, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 9366, walls: 349396, bytes: 0, witness: true },
        // δ = 45 — the no-op trap: EXACTLY the OFF fused column
        Cell { ok: false, kind: 1, n: 16508, walls: 122648, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 67479, walls: 122648, bytes: 11106783, witness: false },
        Cell { ok: false, kind: 2, n: 6690, walls: 122648, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 6690, walls: 122648, bytes: 0, witness: true },
        // δ = 50
        Cell { ok: false, kind: 1, n: 33016, walls: 355168, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 125775, walls: 355168, bytes: 20647843, witness: false },
        Cell { ok: false, kind: 2, n: 12042, walls: 355168, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 12042, walls: 355168, bytes: 0, witness: true },
        // δ = 60
        Cell { ok: false, kind: 1, n: 27452, walls: 277680, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 107743, walls: 277680, bytes: 17696127, witness: false },
        Cell { ok: false, kind: 2, n: 9366, walls: 277680, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 9366, walls: 277680, bytes: 0, witness: true },
        // δ = 67.5
        Cell { ok: false, kind: 1, n: 33044, walls: 369528, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 124829, walls: 369528, bytes: 20493317, witness: false },
        Cell { ok: false, kind: 2, n: 12042, walls: 369528, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 12042, walls: 369528, bytes: 0, witness: true },
        // δ = 75
        Cell { ok: false, kind: 1, n: 32976, walls: 383916, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 122475, walls: 383916, bytes: 20108158, witness: false },
        Cell { ok: false, kind: 2, n: 12042, walls: 383916, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 12042, walls: 383916, bytes: 0, witness: true },
        // δ = 80
        Cell { ok: false, kind: 1, n: 33096, walls: 418352, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 126299, walls: 418352, bytes: 20734141, witness: false },
        Cell { ok: false, kind: 2, n: 12066, walls: 418352, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 12066, walls: 418352, bytes: 0, witness: true },
        // δ = 90
        Cell { ok: false, kind: 1, n: 30268, walls: 180060, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 94329, walls: 180060, bytes: 15499833, witness: false },
        Cell { ok: false, kind: 2, n: 9366, walls: 180060, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 9366, walls: 180060, bytes: 0, witness: true },
    ];

    const STAR45_REGIME: [Cell; 36] = [
        // δ = 30
        Cell { ok: false, kind: 1, n: 22128, walls: 118368, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 86793, walls: 118368, bytes: 14311013, witness: false },
        Cell { ok: false, kind: 2, n: 16534, walls: 118368, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 16534, walls: 118368, bytes: 0, witness: true },
        // δ = 40
        Cell { ok: false, kind: 1, n: 30508, walls: 208752, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 109737, walls: 208752, bytes: 18066829, witness: false },
        Cell { ok: false, kind: 2, n: 16534, walls: 208752, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 16534, walls: 208752, bytes: 0, witness: true },
        // δ = 45 — star re-derives the OFF wall multiset exactly
        Cell { ok: false, kind: 1, n: 16508, walls: 122648, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 67479, walls: 122648, bytes: 11106785, witness: false },
        Cell { ok: false, kind: 2, n: 6690, walls: 122648, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 6690, walls: 122648, bytes: 0, witness: true },
        // δ = 50
        Cell { ok: false, kind: 1, n: 30368, walls: 185804, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 105805, walls: 185804, bytes: 17423311, witness: false },
        Cell { ok: false, kind: 2, n: 19210, walls: 185804, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 19210, walls: 185804, bytes: 0, witness: true },
        // δ = 60
        Cell { ok: false, kind: 1, n: 24804, walls: 137036, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 87773, walls: 137036, bytes: 14471596, witness: false },
        Cell { ok: false, kind: 2, n: 16534, walls: 137036, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 16534, walls: 137036, bytes: 0, witness: true },
        // δ = 67.5
        Cell { ok: false, kind: 1, n: 30396, walls: 240372, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 104893, walls: 240372, bytes: 17274320, witness: false },
        Cell { ok: false, kind: 2, n: 19210, walls: 240372, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 19210, walls: 240372, bytes: 0, witness: true },
        // δ = 75
        Cell { ok: false, kind: 1, n: 30328, walls: 251888, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 102539, walls: 251888, bytes: 16889162, witness: false },
        Cell { ok: false, kind: 2, n: 19210, walls: 251888, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 19210, walls: 251888, bytes: 0, witness: true },
        // δ = 80
        Cell { ok: false, kind: 1, n: 30448, walls: 283452, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 105873, walls: 283452, bytes: 17434921, witness: false },
        Cell { ok: false, kind: 2, n: 19234, walls: 283452, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 19234, walls: 283452, bytes: 0, witness: true },
        // δ = 90
        Cell { ok: false, kind: 1, n: 27620, walls: 99728, bytes: 0, witness: false },
        Cell { ok: true,  kind: 0, n: 74393, walls: 99728, bytes: 12280830, witness: false },
        Cell { ok: false, kind: 2, n: 16534, walls: 99728, bytes: 0, witness: true },
        Cell { ok: false, kind: 2, n: 16534, walls: 99728, bytes: 0, witness: true },
    ];

    #[test]
    fn on_column_regime() {
        let (reg, tiles) = card();
        let t = card_tiling(&reg);
        let r = region();
        let plan_r = r.padding(-1e-9);
        let cols: [(&str, InterstitialSel, &[Cell; 36]); 2] = [
            ("plain45", InterstitialSel::Plain { deg: SECONDARY_DEG }, &PLAIN45_REGIME),
            ("star45", InterstitialSel::Star { deg: SECONDARY_DEG }, &STAR45_REGIME),
        ];
        for &(col, sel, table) in &cols {
            let mut ci = 0usize;
            for &delta in &DELTAS {
                let wv = weave::fused_weave_interstitial(t, &tiles, &r, delta, sel)
                    .expect("carrier card");
                let med = wv.med.as_ref().unwrap();
                for &style in &STYLES {
                    let where_ = format!("{col} δ={delta} {style:?}");
                    let exp = table[ci];
                    ci += 1;
                    assert_eq!(
                        wv.walls.len(), exp.walls,
                        "{where_}: fused wall count drifted from the measured regime"
                    );
                    match plan_decoration_medallion(
                        &wv.walls, BAND_W, style, &plan_r, Some(&med.ctx()),
                    ) {
                        Ok(plan) => {
                            assert!(exp.ok, "{where_}: measured OK but the pin is ERR");
                            let svg = render_svg_decorated(&r, &plan, FacePaint::TwoTone);
                            assert_finite_svg(&svg, &where_);
                            let deco = svg.matches("data-deco=").count();
                            assert_eq!(deco, exp.n, "{where_}: data-deco count drifted");
                            assert_eq!(svg.len(), exp.bytes, "{where_}: rendered byte length drifted");
                        }
                        Err(e) => {
                            assert!(!exp.ok, "{where_}: pinned OK but measured ERR: {e}");
                            let msg = e.to_string();
                            let (kind, n) = if msg.contains("odd-degree vertex/vertices") {
                                (1u8, count_after(&msg, "the wall map has "))
                            } else if msg.contains("open wall end(s)") {
                                (2u8, count_after(&msg, "precondition failed: "))
                            } else if msg.contains("a ray ends on a host edge") {
                                (3u8, None)
                            } else {
                                panic!("{where_}: unclassified DecorationError: {msg}");
                            };
                            let witness = msg.contains("medallion layer 'M172");
                            assert_eq!(kind, exp.kind, "{where_}: error class drifted (pin: {}): {msg}", if exp.kind == 1 { "odd" } else { "open" });
                            let n = n.expect("error count missing from the message");
                            assert_eq!(n, exp.n, "{where_}: error count drifted: {msg}");
                            assert_eq!(witness, exp.witness, "{where_}: medallion-witness clause presence drifted: {msg}");
                        }
                    }
                }
            }
            assert_eq!(ci, 36, "{col}: exactly 9 δ × 4 styles measured");
        }
    }

    /// **on ≠ off (the §3.3 no-op trap):** at δ = 45 the plain:45
    /// secondary re-derives the implicit generic layer on the kept
    /// (seed-2) tiles exactly — the wall multiset is EQUAL (per-tile
    /// independence of the PIC firing + the 1e-6-grid dedup absorb the
    /// coincident layer: `walls_layered`'s "coincide" anchor). At the
    /// probed δ = 60 both selections change the wall map strictly
    /// (multiset inequality) and the rendered outline SVG bytes differ.
    /// Also pins the measured coincidence: star:45 at δ = 45 re-derives
    /// the off wall multiset exactly (its arms are the interstices' own
    /// PIC rays at 45°) — first measurement run, pinned.
    #[test]
    fn on_state_differs_from_off_except_at_the_strapwork_angle() {
        let (reg, tiles) = card();
        let t = card_tiling(&reg);
        let r = region();
        let plan_r = r.padding(-1e-9);

        // δ = 45: plain:45 re-fires the implicit layer → no-op (exact).
        let off45 = weave::fused_weave(t, &tiles, &r, 45.0);
        let plain45 = weave::fused_weave_interstitial(
            t, &tiles, &r, 45.0, InterstitialSel::Plain { deg: 45.0 },
        )
        .expect("carrier card");
        assert_eq!(
            multiset(&plain45.walls),
            multiset(&off45.walls),
            "plain:45 at δ=45 must re-derive the implicit layer exactly (the no-op the parse refuses)"
        );

        // The star at its own strapwork angle: the first measurement run
        // found its wall multiset EQUAL to the off map (its arms ARE the
        // interstices' own PIC rays at 45°) — pinned: if a future change
        // breaks that geometric coincidence, re-measure before relaxing.
        let star45_at45 = weave::fused_weave_interstitial(
            t, &tiles, &r, 45.0, InterstitialSel::Star { deg: 45.0 },
        )
        .expect("carrier card");
        assert_eq!(
            multiset(&star45_at45.walls),
            multiset(&off45.walls),
            "star:45 at δ=45 re-derives the off wall multiset exactly (measured coincidence — its arms are the interstices' PIC rays at 45°)"
        );

        // δ = 60: both selections strictly change the map.
        let off60 = weave::fused_weave(t, &tiles, &r, 60.0);
        let off_plan = plan_decoration_medallion(
            &off60.walls, BAND_W, Decoration::Outline, &plan_r,
            Some(&off60.med.as_ref().unwrap().ctx()),
        )
        .unwrap();
        let svg_off = render_svg_decorated(&r, &off_plan, FacePaint::TwoTone);
        for (col, sel) in [
            ("plain45", InterstitialSel::Plain { deg: 45.0 }),
            ("star45", InterstitialSel::Star { deg: 45.0 }),
        ] {
            let on =
                weave::fused_weave_interstitial(t, &tiles, &r, 60.0, sel).expect("carrier card");
            assert_ne!(
                multiset(&on.walls),
                multiset(&off60.walls),
                "{col} at δ=60 must change the wall map (on != off)"
            );
            let on_plan = plan_decoration_medallion(
                &on.walls, BAND_W, Decoration::Outline, &plan_r,
                Some(&on.med.as_ref().unwrap().ctx()),
            )
            .unwrap();
            let svg_on = render_svg_decorated(&r, &on_plan, FacePaint::TwoTone);
            assert_ne!(
                svg_off, svg_on,
                "{col} at δ=60: on-state outline SVG must differ from off-state"
            );
        }
    }

    /// The plain secondary is the generic layer RESTRICTED to the
    /// interstice class: exactly the generic PIC firing on the seed-2
    /// tiles (bit-identical call), and a proper multiset subset of the
    /// full generic firing (seeds 0/1 contribute strictly more).
    #[test]
    fn plain_secondary_is_a_restriction_of_the_generic_layer() {
        let (_reg, tiles) = card();
        let interstices: Vec<Tile> =
            tiles.iter().filter(|x| x.seed == 2).cloned().collect();
        assert!(!interstices.is_empty(), "the card carries interstice tiles");
        let secondary =
            crate::families::islamic::dodecagon_hexagram_honeycomb::interstitial_walls(
                &tiles,
                InterstitialSel::Plain { deg: SECONDARY_DEG },
            );
        assert_eq!(
            multiset(&secondary),
            multiset(&walls(&interstices, SECONDARY_DEG)),
            "the plain secondary must be exactly the generic firing on the interstice tiles"
        );
        let generic = multiset(&walls(&tiles, SECONDARY_DEG));
        let secondary = multiset(&secondary);
        for (k, &n) in &secondary {
            assert!(
                generic.get(k).is_some_and(|&m| m >= n),
                "secondary segment {k:?}×{n} is missing from the full generic layer at 45°"
            );
        }
        assert!(
            generic.len() > secondary.len(),
            "the generic layer over ALL tiles must strictly extend the interstice-only layer (seeds 0/1 contribute)"
        );
    }

    /// The star figure stays inside its own interstice: every emitted
    /// segment endpoint lies in the closed seed-2 tile (arms are cut at
    /// the first motif crossing or the tile boundary — `arm_cut` caps at
    /// `boundary_exit`), and the per-tile emission is rigid-motion
    /// invariant (constant segment count across all interstices).
    #[test]
    fn star_segments_stay_inside_their_interstice() {
        use crate::families::islamic::hankin_motifs::{motif_segments, Motif};
        let (_reg, tiles) = card();
        let interstices: Vec<&Tile> = tiles.iter().filter(|x| x.seed == 2).collect();
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new(); // segs per tile
        for tile in &interstices {
            let segs = motif_segments(
                &tile.poly.pts,
                &Motif::Star { n: 6, theta_deg: SECONDARY_DEG, s: 1 },
            );
            for &(p, q) in &segs {
                assert!(
                    point_in_closed_poly(p, &tile.poly.pts),
                    "star endpoint {:?} escapes its interstice tile", p
                );
                assert!(
                    point_in_closed_poly(q, &tile.poly.pts),
                    "star endpoint {:?} escapes its interstice tile", q
                );
            }
            counts.insert(segs.len(), counts.get(&segs.len()).copied().unwrap_or(0) + 1);
        }
        assert_eq!(
            counts.len(),
            1,
            "per-tile star emission must be rigid-motion invariant, got {counts:?}"
        );
        // Measured pin (first run, 45°): 12 segments on every one of the
        // 1436 interstices of the U5 region.
        assert_eq!(
            counts,
            BTreeMap::from([(12usize, interstices.len())]),
            "measured pin: 12 star segments per interstice tile, got {counts:?}"
        );
    }

    /// Point-in-closed-polygon (ray-cast — valid for the reflex
    /// interstice hexagon) with a 1e-6 boundary tolerance.
    fn point_in_closed_poly(p: Vec2, poly: &[Vec2]) -> bool {
        let tol = 1e-6;
        let n = poly.len();
        let mut inside = false;
        for i in 0..n {
            let a = poly[i];
            let b = poly[(i + 1) % n];
            // On the boundary?
            let ab = b - a;
            let l2 = ab.dot(ab);
            let t = if l2 > 0.0 {
                (p - a).dot(ab) / l2
            } else {
                0.0
            };
            let t = t.clamp(0.0, 1.0);
            if (a + ab * t - p).length() <= tol {
                return true;
            }
            if (a.y > p.y) != (b.y > p.y) {
                let xint = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
                if p.x < xint {
                    inside = !inside;
                }
            }
        }
        inside
    }
}

#[cfg(test)]
mod tests_param_surface_pins {
    //! Pins for the self-describing parameter surface —
    //! ParamSpec well-formedness, set/parse round-trip, and the
    //! fingerprint contract — over the live registry.
    //!
    //! These pins make the "self-describing params" claim permanent:
    //! every tiling declares its parameters via `ParamSpec`, the specs
    //! are well-formed, values round-trip, and the UIs' params
    //! fingerprint (tess-tui `params_key` / tess-gui `preview_params_str`,
    //! byte-identical construction) is stable, sensitive, and ordered.
    //!
    //! Deliberately NOT pinned (per the fleet's in-flight `depth`-param
    //! job for glb-binary-n7): global param totals, per-tiling param
    //! counts, or defaults beyond the claims the README makes.
    use tess_core::params::{ParamId, ParamKind, ParamSpec, ParamSet, ParamValue};

    /// The params fingerprint — the cache-key construction the UIs use.
    /// Byte-identical to tess-tui `thumb::params_key` (thumb.rs) and
    /// tess-gui `ui::preview_params_str` (ui.rs): `id=value` fragments
    /// in declaration order, joined with `,`, missing values falling back
    /// to the spec default. Re-implemented here because the UIs cannot be
    /// reached from this registry-level crate.
    fn fingerprint(specs: &[ParamSpec], params: &ParamSet) -> String {
        specs.iter()
            .map(|s| {
                let v = params.get(s.id).unwrap_or_else(|| s.default_value());
                format!("{}={}", s.id.as_str(), v.display())
            })
            .collect::<Vec<_>>()
            .join(",")
    }

    /// A different in-bounds value for a spec — the sensitivity input.
    fn alternate(spec: ParamSpec) -> ParamValue {
        match spec.kind {
            ParamKind::Float { min, max, .. } => {
                let d = match spec.default_value() { ParamValue::Float(d) => d, _ => unreachable!() };
                ParamValue::Float(if d == min { max } else { min })
            }
            ParamKind::Angle { min, max, .. } => {
                let d = match spec.default_value() { ParamValue::Angle(d) => d, _ => unreachable!() };
                ParamValue::Angle(if d == min { max } else { min })
            }
            ParamKind::Int { min, max, .. } => {
                let d = match spec.default_value() { ParamValue::Int(d) => d, _ => unreachable!() };
                ParamValue::Int(if d == min { max } else { min })
            }
            ParamKind::Bool { .. } => {
                let d = match spec.default_value() { ParamValue::Bool(d) => d, _ => unreachable!() };
                ParamValue::Bool(!d)
            }
        }
    }

    #[test]
    fn registry_params_well_formed() {
        let registry = crate::tests::test_registry();
        let mut total = 0usize;
        for t in registry.iter() {
            let specs = t.params();
            for s in specs {
                total += 1;
                let where_ = format!("{} / {}", t.id(), s.id.as_str());
                assert!(
                    !s.id.as_str().trim().is_empty(),
                    "{where_}: empty param id"
                );
                assert!(
                    !s.label.trim().is_empty(),
                    "{where_}: empty label"
                );
                match s.kind {
                    ParamKind::Float { min, max, step, default } => {
                        assert!(min.is_finite() && max.is_finite() && step.is_finite(), "{where_}: non-finite bound or step");
                        assert!(min < max, "{where_}: min {min} >= max {max}");
                        assert!(step > 0.0, "{where_}: step {step} <= 0");
                        assert!(default.is_finite(), "{where_}: default not finite");
                        assert!(min <= default && default <= max, "{where_}: default {default} outside [{min}, {max}]");
                    }
                    ParamKind::Angle { min, max, step, default } => {
                        assert!(min.is_finite() && max.is_finite() && step.is_finite(), "{where_}: non-finite bound or step");
                        assert!(min < max, "{where_}: min {min} >= max {max}");
                        assert!(step > 0.0, "{where_}: step {step} <= 0");
                        assert!(default.is_finite(), "{where_}: default not finite");
                        assert!(min <= default && default < max, "{where_}: default {default} outside [{min}, {max})");
                    }
                    ParamKind::Int { min, max, step, default } => {
                        assert!(min < max, "{where_}: min {min} >= max {max}");
                        assert!(step > 0, "{where_}: step {step} <= 0");
                        assert!(min <= default && default <= max, "{where_}: default {default} outside [{min}, {max}]");
                    }
                    ParamKind::Bool { .. } => {
                        // Default is a bool by construction — nothing to check.
                    }
                }
            }
        }
        // `ParamKind` has no Choice variant (Float/Int/Bool/Angle only), so
        // there is no Choice clause to pin — Float/Angle/Int are checked
        // per-kind above and Bool by construction. Reported, not pinned.
        assert!(total > 0, "registry has no param specs at all");
    }

    #[test]
    fn registry_params_round_trip() {
        let registry = crate::tests::test_registry();
        for t in registry.iter() {
            let specs = t.params();
            let set = ParamSet::default_for(specs);
            let where_ = format!("{}", t.id());
            for s in specs {
                // Default set→get: identical.
                assert_eq!(
                    set.get(s.id),
                    Some(s.default_value()),
                    "{where_} / {}: default round-trip",
                    s.id.as_str()
                );
                match s.kind {
                    ParamKind::Float { min, max, step, .. } => {
                        // Clamped semantics: stepping past either edge stays
                        // at that edge (not wrapping).
                        let lo = ParamValue::Float(min);
                        let hi = ParamValue::Float(max);
                        assert_eq!(s.step_by(lo, -1), lo, "{where_} / {}: min edge", s.id.as_str());
                        assert_eq!(s.step_by(hi, 1), hi, "{where_} / {}: max edge", s.id.as_str());
                        // Mid-range step lands on the grid and in range.
                        let mid = ParamValue::Float((min + max) / 2.0);
                        let stepped = s.step_by(mid, 1);
                        if let ParamValue::Float(v) = stepped {
                            assert!(min <= v && v <= max, "{where_} / {}: mid step {v} outside range", s.id.as_str());
                            let _ = step; // grid exercised via step_by itself
                        } else {
                            panic!("{where_} / {}: mid step returned non-float {stepped:?}", s.id.as_str());
                        }
                    }
                    ParamKind::Angle { min, max, .. } => {
                        // Wrap semantics: stepping at the edges wraps into
                        // [min, max).
                        let stepped_lo = s.step_by(ParamValue::Angle(min), -1);
                        let stepped_hi = s.step_by(ParamValue::Angle(max - 1e-9), 1);
                        for (v, what) in [(stepped_lo, "wrap from min"), (stepped_hi, "wrap from max")] {
                            if let ParamValue::Angle(x) = v {
                                assert!(min <= x && x < max, "{where_} / {}: {} wrapped to {x} outside [{min}, {max})", s.id.as_str(), what);
                            } else {
                                panic!("{where_} / {}: {} returned non-angle {v:?}", s.id.as_str(), what);
                            }
                        }
                    }
                    ParamKind::Int { min, max, .. } => {
                        let lo = ParamValue::Int(min);
                        let hi = ParamValue::Int(max);
                        assert_eq!(s.step_by(lo, -1), lo, "{where_} / {}: int min edge", s.id.as_str());
                        assert_eq!(s.step_by(hi, 1), hi, "{where_} / {}: int max edge", s.id.as_str());
                    }
                    ParamKind::Bool { .. } => {
                        let d = match s.default_value() { ParamValue::Bool(d) => d, _ => unreachable!() };
                        assert_eq!(s.step_by(ParamValue::Bool(d), 1), ParamValue::Bool(!d), "{where_} / {}: bool toggle", s.id.as_str());
                    }
                }
            }
        }
    }

    #[test]
    fn registry_fingerprint_stability_sensitivity_order_sensitivity() {
        let registry = crate::tests::test_registry();
        for t in registry.iter() {
            let specs = t.params();
            let where_ = format!("{} ({} specs)", t.id(), specs.len());
            let baseline = fingerprint(specs, &ParamSet::default_for(specs));
            // Stability: two constructions of the same values → byte-identical.
            let again = fingerprint(specs, &ParamSet::default_for(specs));
            assert_eq!(baseline, again, "{where_}: fingerprint not stable");
            // Construction with an explicit set carrying the same values → same bytes.
            let explicit = {
                let mut p = ParamSet::EMPTY;
                for s in specs {
                    p.set(s.id, s.default_value());
                }
                p
            };
            assert_eq!(fingerprint(specs, &explicit), baseline, "{where_}: default and explicit agree");
            // Sensitivity: every spec — change one value → fingerprint moves.
            for (i, s) in specs.iter().enumerate() {
                let mut p = ParamSet::default_for(specs);
                p.set(s.id, alternate(*s));
                let changed = fingerprint(specs, &p);
                assert_ne!(changed, baseline, "{where_}: spec {} ({:?}) change invisible", i, s.id);
            }
            // Order-sensitivity: swap the last two specs → fingerprint moves.
            assert!(specs.len() >= 2, "{where_}: expected >=2 specs");
            let mut swapped = specs.to_vec();
            swapped.swap(specs.len() - 2, specs.len() - 1);
            let reordered = fingerprint(&swapped, &ParamSet::default_for(&swapped));
            assert_ne!(reordered, baseline, "{where_}: spec-order change invisible");
        }
    }

    #[test]
    fn glb_binary_n7_fingerprint_locks_appended_spec() {
        // The depth-param job LANDED (M-integration): `depth` Int is a
        // real appended spec on this tiling (bounds 0..=5, default 0).
        // Pin the real appended tail, and keep the generic property —
        // appending a spec must be a detectable, non-colliding change —
        // with a fresh hypothetical id.
        let registry = crate::tests::test_registry();
        let t = registry.get("glb-binary-n7").unwrap_or_else(|| panic!("missing glb-binary-n7"));
        let specs = t.params();
        let baseline = fingerprint(specs, &ParamSet::default_for(specs));
        assert!(baseline.ends_with(",depth=0"), "glb-binary-n7: the landed depth spec must be the appended tail: {baseline}");
        let mut specs_plus: Vec<ParamSpec> = specs.to_vec();
        specs_plus.push(ParamSpec::int(
            ParamId::new("future_param"), "future_param", 1, 4, 1, 2,
        ));
        let appended = fingerprint(&specs_plus, &ParamSet::default_for(&specs_plus));
        assert_ne!(appended, baseline, "appending a param must change the fingerprint");
        assert!(appended.ends_with(",future_param=2"), "the new spec is appended, not spliced: {appended}");
        // And the appended spec must not collide with the existing ids.
        let existing: std::collections::BTreeSet<&str> = specs.iter().map(|s| s.id.as_str()).collect();
        assert!(!existing.contains("future_param"), "future_param id would collide with an existing spec");
    }

    #[test]
    fn hexagram_declaration_order_is_scale_then_rotation() {
        // The fingerprint is positional: scale and rotation are declared
        // first, in that order, and any third param comes after them —
        // structural invariant, not a count (a future fourth param is
        // allowed). If the order flips, the fingerprint re-keying the UIs
        // depend on would silently reshuffle.
        let registry = crate::tests::test_registry();
        let t = registry.get("hexagram").unwrap_or_else(|| panic!("missing hexagram"));
        let ids: Vec<&str> = t.params().iter().map(|s| s.id.as_str()).collect();
        assert!(ids.len() >= 2, "hexagram: expected >=2 specs, got {ids:?}");
        assert_eq!(ids[0], "scale", "hexagram: first spec must be scale, got {ids:?}");
        assert_eq!(ids[1], "rotation", "hexagram: second spec must be rotation, got {ids:?}");
    }
}

#[cfg(test)]
mod tests_param_surface_doc_pins {
    //! Doc-vs-code pins for the self-describing parameter surface.
    //!
    //! Mirrors the census-surface-pin pattern: line-scoped,
    //! whitespace-tolerant pins whose anchors must match exactly once
    //! (zero or several matches fail loudly, naming file/line/claim).
    //! Code-visible claims are asserted against the live registry; the
    //! process/architecture claims are anchor-guarded (a deletion of
    //! the claim fails this test) but are not computable here — they
    //! are documented in the module head.
    use tess_core::params::{ParamKind, ParamSpec};

    /// Whitespace-normalized paragraph containing `anchor_pos` (from the
    /// nearest blank line above to the nearest blank line below) — claims
    /// routinely span several lines and the anchor is only one line of it.
    fn line_region(text: &str, anchor_pos: usize) -> String {
        let start = text[..anchor_pos]
            .rfind("\n\n")
            .map(|p| p + 2)
            .unwrap_or(0);
        let end = text[anchor_pos..]
            .find("\n\n")
            .map(|i| anchor_pos + i)
            .unwrap_or(text.len());
        text[start..end]
            .chars()
            .map(|c| if c.is_whitespace() { ' ' } else { c })
            .collect()
    }

    /// 1-based line number of the anchor at `anchor_pos`.
    fn anchor_line(text: &str, anchor_pos: usize) -> usize {
        text[..anchor_pos].chars().filter(|&c| c == '\n').count() + 1
    }

    /// The unique byte position of `anchor`; else panic loudly.
    fn unique_anchor(text: &str, anchor: &str, what: &str) -> usize {
        let positions: Vec<usize> = text.match_indices(anchor).map(|(i, _)| i).collect();
        match positions.len() {
            0 => panic!("{what}: anchor missing: {anchor:?}"),
            1 => positions[0],
            n => panic!("{what}: anchor ambiguous ({n} matches): {anchor:?}"),
        }
    }

    fn readme() -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"),
        )
        .expect("read README.md")
    }

    fn design() -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/DESIGN.md"),
        )
        .expect("read DESIGN.md")
    }

    fn agents() -> String {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../AGENTS.md"),
        )
        .expect("read AGENTS.md")
    }

    fn spec_by_label<'a>(specs: &'a [ParamSpec], label: &str) -> &'a ParamSpec {
        specs
            .iter()
            .find(|s| s.label == label)
            .unwrap_or_else(|| panic!("no spec with label {label:?} in {}", label))
    }

    #[test]
    fn readme_scale_and_rotation_ranges_match_registry() {
        let text = readme();
        let what = "README scale/rotation";
        let pos = unique_anchor(&text, "Each periodic tiling accepts", what);
        let line_no = anchor_line(&text, pos);
        let line = line_region(&text, pos);
        assert!(
            line.contains("scale") && line.contains("0.1–50") && line.contains("0.05"),
            "{what}: README.md:{line_no}: anchor's line must claim scale (0.1–50, step 0.05): line: {line}"
        );
        assert!(
            line.contains("rotation") && line.contains("0–360°") && line.contains("5°"),
            "{what}: README.md:{line_no}: anchor's line must claim rotation (0–360°, step 5°): line: {line}"
        );
        let registry = crate::tests::test_registry();
        for t in registry.iter() {
            let specs = t.params();
            let where_ = format!("{}", t.id());
            let scale = specs
                .iter()
                .find(|s| s.id.as_str() == "scale")
                .unwrap_or_else(|| panic!("{where_}: no scale spec (README claims every periodic tiling accepts scale)"));
            match scale.kind {
                ParamKind::Float { min, max, step, .. } => {
                    assert!((min - 0.1).abs() < 1e-12 && (max - 50.0).abs() < 1e-12, "{where_}: scale range {min}..{max} != claimed 0.1..50");
                    assert!((step - 0.05).abs() < 1e-12, "{where_}: scale step {step} != claimed 0.05");
                }
                other => panic!("{where_}: scale spec is {other:?}, not Float"),
            }
            let rotation = specs
                .iter()
                .find(|s| s.id.as_str() == "rotation")
                .unwrap_or_else(|| panic!("{where_}: no rotation spec (README claims every periodic tiling accepts rotation)"));
            match rotation.kind {
                ParamKind::Angle { min, max, step, .. } => {
                    assert!((min - 0.0).abs() < 1e-12 && (max - 360.0).abs() < 1e-12, "{where_}: rotation range {min}..{max} != claimed 0..360");
                    assert!((step - 5.0).abs() < 1e-12, "{where_}: rotation step {step} != claimed 5°");
                }
                other => panic!("{where_}: rotation spec is {other:?}, not Angle"),
            }
        }
    }

    #[test]
    fn readme_third_parameter_ranges_match_registry() {
        let text = readme();
        // star-and-cross: star radius (0.05–0.5)
        let what = "README star-cross star radius";
        let pos = unique_anchor(&text, "star radius", what);
        let line_no = anchor_line(&text, pos);
        let line = line_region(&text, pos);
        assert!(line.contains("0.05") && line.contains("0.5"), "{what}: README.md:{line_no}: anchor's line must claim 0.05–0.5: line: {line}");
        let registry = crate::tests::test_registry();
        let star_cross = registry.get("star-cross").unwrap_or_else(|| panic!("missing star-cross"));
        let spec = spec_by_label(star_cross.params(), "star radius");
        match spec.kind {
            ParamKind::Float { min, max, step: _, default } => {
                assert!((min - 0.05).abs() < 1e-12 && (max - 0.5).abs() < 1e-12, "star-cross: star radius range {min}..{max} != claimed 0.05..0.5");
                assert!(default > 0.0 && default <= 0.5, "star-cross: star radius default {default} out of range");
            }
            other => panic!("star-cross: star radius is {other:?}, not Float"),
        }
        // hexagram: star tip radius (0.05–0.5, default 0.5)
        let what = "README hexagram star tip radius";
        let pos = unique_anchor(&text, "star tip radius", what);
        let line_no = anchor_line(&text, pos);
        let line = line_region(&text, pos);
        assert!(line.contains("0.05") && line.contains("0.5") && line.contains("default 0.5"), "{what}: README.md:{line_no}: anchor's line must claim 0.05–0.5 default 0.5: line: {line}");
        let hexagram = registry.get("hexagram").unwrap_or_else(|| panic!("missing hexagram"));
        let spec = spec_by_label(hexagram.params(), "star tip radius");
        match spec.kind {
            ParamKind::Float { min, max, step: _, default } => {
                assert!((min - 0.05).abs() < 1e-12 && (max - 0.5).abs() < 1e-12, "hexagram: star tip radius range {min}..{max} != claimed 0.05..0.5");
                assert!((default - 0.5).abs() < 1e-12, "hexagram: star tip radius default {default} != claimed 0.5");
            }
            other => panic!("hexagram: star tip radius is {other:?}, not Float"),
        }
        // Pythagorean two-square: square ratio b/a (0.2–10, default φ)
        let what = "README pythagorean square ratio";
        let pos = unique_anchor(&text, "square ratio", what);
        let line_no = anchor_line(&text, pos);
        let line = line_region(&text, pos);
        assert!(line.contains("0.2") && line.contains("10") && line.contains("φ"), "{what}: README.md:{line_no}: anchor's line must claim 0.2–10 default φ: line: {line}");
        let pythagorean = registry.get("pythagorean").unwrap_or_else(|| panic!("missing pythagorean"));
        let spec = spec_by_label(pythagorean.params(), "square ratio b/a");
        match spec.kind {
            ParamKind::Float { min, max, step: _, default } => {
                assert!((min - 0.2).abs() < 1e-12 && (max - 10.0).abs() < 1e-12, "pythagorean: square ratio range {min}..{max} != claimed 0.2..10");
                assert!((default - 1.618033988749895).abs() < 1e-12, "pythagorean: square ratio default {default} != claimed φ");
            }
            other => panic!("pythagorean: square ratio is {other:?}, not Float"),
        }
    }

    #[test]
    fn design_md_self_describing_claim_anchored() {
        let text = design();
        let what = "DESIGN.md self-describing";
        let pos = unique_anchor(&text, "Every tiling declares its parameters", what);
        let line_no = anchor_line(&text, pos);
        let line = line_region(&text, pos);
        assert!(
            line.contains("ParamSpec") && line.contains("Angle"),
            "{what}: docs/DESIGN.md:{line_no}: anchor's line must claim ParamSpec + Angle: line: {line}"
        );
        // Anchor presence only — the code-visible content (every spec is a
        // valid ParamSpec) is pinned by registry_params_well_formed; the
        // process/architecture claim (adding a tiling never requires touching
        // UI code) is not computable here and is deliberately not pinned.
    }

    #[test]
    fn readme_and_agents_self_describing_anchors_present() {
        let readme = readme();
        let what = "README self-describing";
        let pos = unique_anchor(&readme, "adding a tiling never requires touching UI code", what);
        let line_no = anchor_line(&readme, pos);
        let line = line_region(&readme, pos);
        assert!(line.contains("self-describing"), "{what}: README.md:{line_no}: anchor's line must claim self-describing params: line: {line}");
        let agents = agents();
        let what = "AGENTS.md self-describing";
        let pos = unique_anchor(&agents, "Parameters are self-describing (`ParamSpec`), so", what);
        let line_no = anchor_line(&agents, pos);
        let line = line_region(&agents, pos);
        assert!(line.contains("adding a tiling never requires touching UI code"), "{what}: AGENTS.md:{line_no}: anchor's line must claim never-touching-UI: line: {line}");
    }

    // ------------------------------------------------------------------
    // R3 guard (review 2026-12): no fresh registry builds in test code.
    // ------------------------------------------------------------------

    /// Recursive `.rs` file collector for the source scan below.
    fn collect_rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let entries = std::fs::read_dir(dir)
            .unwrap_or_else(|e| panic!("read_dir {}: {e}", dir.display()));
        for entry in entries {
            let entry = entry
                .unwrap_or_else(|e| panic!("read_dir entry in {}: {e}", dir.display()));
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if let Some(ext) = path.extension() {
                if ext == "rs" {
                    out.push(path);
                }
            }
        }
    }

    /// Strip `//` line comments and `/* */` block comments from one
    /// source line; `in_block` carries the "inside a block comment"
    /// state across lines. String and char literals are copied verbatim
    /// (escape-aware) so a `//` or `/*` inside a literal never starts a
    /// comment; the crate's sources contain no raw strings, so `r"..."`
    /// needs no special handling. Lifetime prefixes (`'a`) are consumed
    /// by the char-literal arm but their text is preserved verbatim, so
    /// only comment *state* could be affected — never the scanned text.
    fn strip_rust_comments(line: &str, in_block: &mut bool) -> String {
        let mut out = String::with_capacity(line.len());
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if *in_block {
                if c == '*' && chars.peek() == Some(&'/') {
                    *in_block = false;
                    chars.next();
                }
                continue;
            }
            match c {
                '/' => match chars.peek() {
                    Some('*') => {
                        *in_block = true;
                        chars.next();
                    }
                    Some('/') => break, // rest of the line is a comment
                    _ => out.push('/'),
                },
                '"' => {
                    out.push('"');
                    while let Some(e) = chars.next() {
                        out.push(e);
                        if e == '\\' {
                            if let Some(n) = chars.next() {
                                out.push(n);
                            }
                        } else if e == '"' {
                            break;
                        }
                    }
                }
                '\'' => {
                    out.push('\'');
                    while let Some(e) = chars.next() {
                        out.push(e);
                        if e == '\\' {
                            if let Some(n) = chars.next() {
                                out.push(n);
                            }
                        } else if e == '\'' {
                            break;
                        }
                    }
                }
                _ => out.push(c),
            }
        }
        out
    }

    /// Extract the function name from a line defining a function
    /// (`[pub] fn <name>(...)` or `<...<name>...>`), else `None`. Used
    /// only to attribute a scan hit to its enclosing function: the
    /// nearest preceding such line is the lexical owner (no module can
    /// be declared inside a fn body). A missed attribution fails loud
    /// with `<module level>` as the owner — never silently passes.
    fn fn_name_on_line(line: &str) -> Option<String> {
        let idx = line.find("fn ")?;
        let after = &line[idx + 3..];
        let name: String = after
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() {
            return None;
        }
        let rest = &after[name.len()..];
        (rest.starts_with('(') || rest.starts_with('<')).then_some(name)
    }

    /// R3 guard: building the full registry is expensive (T-2: ~60 s
    /// per debug rebuild, concurrently contending), so test code reads
    /// the process-shared [`test_registry`] fixture instead of calling
    /// the production builder. This guard scans every `.rs` source
    /// under `src/` (comments stripped, so doc references never fire)
    /// and fails on any fresh-build call outside the allowlist below.
    /// The allowlist is (file, function) pairs — line numbers would
    /// drift — and every entry must be a *production* code path (one
    /// build per CLI axis run), never a test. Each entry is asserted
    /// to match at least once, so a removed/renamed helper fails loud
    /// instead of leaving stale allowlist capacity for a real
    /// violation to hide in.
    #[test]
    fn fresh_registry_builds_are_allowlisted_production_helpers_only() {
        // The needle is built at runtime so this guard's own source
        // never contains the literal call text it scans for.
        let needle = format!("crate::{}()", "registry");

        // The only legitimate fresh-build call sites — production
        // helpers resolving a substrate from a fresh registry build on
        // a production path:
        // - `theta_search::contact_grid` — the contact-axis entry
        //   point behind `run_contact_axis` (one build per axis run);
        // - `theta_search::refine_contact_axis` — the refinement leg
        //   behind `run_refinement` (same one-build-per-run shape);
        // - `sweep::declared_symmetry_of` — the substrate symmetry
        //   lookup hoisted out of the per-row path (PERF note there).
        let allowlist: &[(&str, &str)] = &[
            ("theta_search.rs", "contact_grid"),
            ("theta_search.rs", "refine_contact_axis"),
            ("sweep.rs", "declared_symmetry_of"),
        ];

        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut rs_files = Vec::new();
        collect_rs_files(&src, &mut rs_files);
        rs_files.sort();
        assert!(
            !rs_files.is_empty(),
            "no .rs sources found under {}",
            src.display()
        );

        let mut allow_counts = vec![0usize; allowlist.len()];
        let mut violations: Vec<String> = Vec::new();
        for path in &rs_files {
            let text = std::fs::read_to_string(path)
                .unwrap_or_else(|e| panic!("{} readable: {e}", path.display()));
            let rel = path.strip_prefix(&src).unwrap_or(path);
            let file_name = rel
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let mut in_block = false;
            let stripped: Vec<String> = text
                .lines()
                .map(|line| strip_rust_comments(line, &mut in_block))
                .collect();
            for (i, line) in stripped.iter().enumerate() {
                if !line.contains(&needle) {
                    continue;
                }
                // Attribute the hit to its enclosing function.
                let mut owner = None;
                for prev in stripped[..i].iter().rev() {
                    if let Some(name) = fn_name_on_line(prev) {
                        owner = Some(name);
                        break;
                    }
                }
                let owner = owner.unwrap_or_else(|| "<module level>".to_string());
                match allowlist
                    .iter()
                    .position(|&(f, n)| f == file_name && n == owner)
                {
                    Some(pos) => allow_counts[pos] += 1,
                    None => violations.push(format!(
                        "{}:{} in fn `{owner}` (test code must use crate::tests::test_registry())",
                        rel.display(),
                        i + 1
                    )),
                }
            }
        }
        assert!(
            violations.is_empty(),
            "fresh registry builds are forbidden outside the allowlisted production helpers: {violations:#?}"
        );
        for (i, &(f, n)) in allowlist.iter().enumerate() {
            assert!(
                allow_counts[i] > 0,
                "allowlist entry ({f}, {n}) matched no scan hit — the helper was removed, renamed, or converted; update the allowlist"
            );
        }
    }
}
