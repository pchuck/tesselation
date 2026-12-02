//! The curated EXPERIMENTAL entry table backing the experimental pane
//! in BOTH front ends — the posting surface for **original patterns**
//! (user directives 2026-11-28 and 2026-11-30).
//!
//! The pane is where original experimental tiling patterns are posted,
//! evaluated at full resolution, and judged. The user is the visual
//! evaluator; the orchestrator promotes a well-reviewed entry to a
//! real M-landing or drops it. Promotion graduates the entry OUT of
//! this table (the pattern becomes a registry card — the pane is the
//! queue, not the archive); dropped entries are removed by their
//! posting micro-landing.
//!
//! **Admission bar (ruling of 2026-11-30, broadened).** An entry
//! belongs on the pane iff it answers its [`ExpEntry::origin`]
//! question honestly with a composition or novel-construction
//! contribution: compositions, derivations and extrapolations USING
//! existing published formulae and machinery qualify (e.g. "a
//! combination of rosettes using existing formulae, interspersed with
//! straps or some creative interstitial pattern"); plain single-knob
//! re-parameterizations of published tilings do NOT — they belong to
//! the registry's own interactive surface, not the pane.
//!
//! This is a **separate surface**, not a registry change: the built-ins
//! census (249 tilings / 344 tab memberships, per-tab counts, survival,
//! secondaries, color modes) and the CLI flags census (34 — 30 through
//! M262, +3 θ-freedom export flags at M263, +1 --abs at M266) are
//! untouched — the pane adds no [`TilingCategory`](crate::category::TilingCategory),
//! no card to [`crate::browse`]'s card model, and no CLI flag. (Distinct
//! from the registry's own `TilingCategory::Experimental` tab, M254 — a
//! category whose members are registered built-ins, first resident
//! `rosette-transform-penrose`; this pane lists unregistered design
//! configurations and shares only the name.)
//!
//! Each entry is a *design configuration*: an existing registered tiling
//! id plus the exact shipped export flags that draw it, with provenance
//! to the measurement/derivation report under `.scratch/` that produced
//! it. The table lives here, in zero-dep tess-core, because both UIs
//! render it; registry membership of the base tilings is verified by
//! the tess-tui test that consumes [`ENTRIES`] (tess-core cannot depend
//! on the registry crate).
//!
//! The entries are pinned by [`entry_count_and_ids`] (this surface's
//! OWN count assert — deliberately separate from the built-ins census
//! asserts, the M228/22e lesson), updated at every posting/drop
//! micro-landing, and smoke-rendered through the real export path by
//! the TUI's per-entry render-smoke test.

/// The only status an entry carries initially: it is an unproven
/// design configuration awaiting the user's visual review. Promotion
/// (to a shipped default or a landed feature) graduates the config out
/// of this table; the pane therefore only ever holds `experimental`.
pub const EXPERIMENTAL_STATUS: &str = "experimental";

/// One curated design configuration. All string fields are
/// `'static` (a const table); `flags` is the exact space-separated
/// export-flag set (no `--tiling`, no `--out`, no view size — the
/// size is the viewer's business, the flags are the design).
#[derive(Debug, Clone, Copy)]
pub struct ExpEntry {
    /// Stable id, `exp-…` prefixed (the pane's citation handle).
    pub id: &'static str,
    /// Human title shown in the pane.
    pub title: &'static str,
    /// The registered base tiling id the config renders on.
    pub tiling: &'static str,
    /// Exact export flags, e.g. `--strapwork 45 --strapwork-bands`.
    pub flags: &'static str,
    /// Experiment name + report path under `.scratch/`.
    pub provenance: &'static str,
    /// One honest line stating the CREATIVE CONTRIBUTION and what is
    /// inherited machinery (ruling 3: compositions/derivations/
    /// extrapolations using existing machinery qualify; plain
    /// single-knob re-parameterizations of published tilings do not —
    /// class (a) stays off the pane). Honest, not maximalist.
    pub origin: &'static str,
    /// One line on why this is experimental / what is unproven.
    pub note: &'static str,
    /// Always [`EXPERIMENTAL_STATUS`] initially.
    pub status: &'static str,
}

/// The curated surface (6 entries, post-2026-12-01 curation + the
/// prototype-1, prototype-2 and prototype-3 postings): the duplicate
/// postings were removed by their ruling, and the pane was rebuilt from
/// this minimal residue — the three possibly-original entries named by
/// the user (the penrose motif × vertex-orbits composition, the armchair
/// three-machinery triple, the hat highlight-reflected triple), plus
/// the three from-scratch postings (`exp-girih-qp-interleave`,
/// prototype-1, `exp-theta-search-hex-two-point`, prototype-2, and
/// `exp-pic-bands-d90`, prototype-3).
/// Measurement values quoted in the notes are the cited reports' numbers at
/// their capture size; the gallery renders
/// (`.scratch/experimental-tab/gallery/`) are reference renders, not
/// pins. The six class-(a) seeds M253 shipped are REMOVED under the
/// admission bar (their configs stay documented in the cited reports).
pub const ENTRIES: &[ExpEntry] = &[
    // --- exp-pairs: the flagship r12 composed render — the ONE clean
    // composed render in the tab-entry roster (.scratch/exp-pairs/REPORT.md).
    ExpEntry {
        id: "exp-penrose-motif22e-orbits",
        title: "Penrose motif-22e × vertex-orbits (δ=60)",
        tiling: "penrose",
        flags: "--strapwork 60 --motif 22e --vertex-orbits",
        provenance: "exp-pairs — .scratch/exp-pairs/REPORT.md",
        origin: "Composed motif-22e × vertex-orbits on the published \
                 Penrose carrier — two orthogonal machinery layers \
                 (strapwork motif 22e + vertex-orbits overlay), \
                 rulebook BOTH-VISIBLE; inherited: the published \
                 P3/penrose substrate, Kaplan rosette/motif \
                 machinery, and the vertex-orbits orbit overlay.",
        note: "1200×800: 17,884,294 B / FNV 3b1052495e307cea \
               (4255992122931444970). 3/3 determinism \
               byte-identical; gate collapse CLEAN (δ=55 −3.64%, \
               δ=65 −2.78%). The ONE clean composed render in the \
               tab-entry roster (108-row plan: 1 OK / 77 REFUSED). \
               Not (c) — both machineries exist.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-triples: the strongest three-machinery composition in the
    // roster (.scratch/exp-triples/REPORT.md).
    ExpEntry {
        id: "exp-armchair-mw-insets-orbits",
        title: "Armchair medallion-weave × prototile-insets × vertex-orbits triple",
        tiling: "armchair",
        flags: "--strapwork 60 --medallion-weave --prototile-insets \
                --vertex-orbits",
        provenance: "exp-triples — .scratch/exp-triples/REPORT.md",
        origin: "Composed a three-machinery triple (medallion-weave \
                 × prototile-insets × vertex-orbits) on the published \
                 armchair substrate — six of six TRIPLE-NEW census; \
                 inherited: medallion-weave machinery, prototile-insets \
                 machinery, vertex-orbits orbit overlay, and the \
                 published armchair substrate.",
        note: "1200×800: 689,993 B / FNV 91851cfbf6acfef2 \
               (10485819175902969586). 3-flag triple; 6/6 TRIPLE-NEW \
               census; pair1/pair2 BOTH-VISIBLE (third pair fresh, \
               not measured on armchair). 1/1 determinism; gate \
               PASS. The strongest three-machinery composition in \
               the roster (weakly: third pair unmeasured on armchair).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-triples: the ONLY triple whose third pair
    // (large-tile-outline × vertex-orbits) is already measured on
    // card (.scratch/exp-triples/REPORT.md).
    ExpEntry {
        id: "exp-hat-hl-outline-orbits",
        title: "Hat highlight-reflected × large-tile-outline × vertex-orbits triple",
        tiling: "hat",
        flags: "--highlight-reflected --large-tile-outline --vertex-orbits",
        provenance: "exp-triples — .scratch/exp-triples/REPORT.md",
        origin: "Composed a three-machinery triple (highlight-reflected × \
                 large-tile-outline × vertex-orbits) on the published hat \
                 substrate — the ONLY triple whose third pair (large-tile-outline \
                 × vertex-orbits) is already measured on card (BOTH-VISIBLE); \
                 inherited: highlight-reflected machinery, large-tile-outline \
                 machinery, vertex-orbits orbit overlay, and the published hat \
                 substrate.",
        note: "1200×800: 51,549 B / FNV baebcb1c1eb2b6f5 \
               (13469082432216151797). Gate SKIP (no angle-family axis); \
               degeneracy + acceptance PASS; 6/6 TRIPLE-NEW census. Determinism \
               NOT recorded at source — the r1/r2 fresh byte-identical pair at \
               the worktree binary is the determinism evidence. Small render \
               (189 paths, 5 markers, 12 fills).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- p1-build: the FIRST from-scratch posting (prototype-1) — a
    // {10/3} Hankin rosette medallion layer fused over the quasiperiodic
    // Darb-i-Imam substrate with a census-chosen interstitial star:75
    // secondary, rendered as one weave
    // (.scratch/pane-rebuild/p1-build/REPORT.md).
    ExpEntry {
        id: "exp-girih-qp-interleave",
        title: "Darb-i-Imam aperiodic interleave ({10/3} rosettes × star:75 interstitial)",
        tiling: "girih-quasiperiodic",
        flags: "--strapwork 54 --medallion-weave --interstitial-weave star:75",
        provenance: "exp-girih-qp-interleave — .scratch/pane-rebuild/p1-build/REPORT.md",
        origin: "Novel derivation — the first aperiodic interleave in the \
                 pane: a {10/3} Hankin rosette medallion layer inside every \
                 decagon of the published Darb-i-Imam 3-prototile \
                 substitution, fused with an interstitial star:75 secondary \
                 over the suppressed bobbin/bow-tie interstices into one \
                 wall map; the figure choices (rosette step k=3, interstice \
                 regime, δ*=54) were selected by banked census/scan \
                 [.scratch/pane-rebuild/p1-build/REPORT.md], not copied from \
                 a published formula; inherited: Hankin contact machinery, \
                 medallion layer table + fused weave engine (M172 lineage), \
                 published Darb-i-Imam substrate (M18; Lu & Steinhardt \
                 2007). Aperiodic by substrate — no translational unit \
                 exists, so the ornament field itself is quasiperiodic.",
        note: "δ*=54 = the {10/3} tangent-chord angle (absorption law L: \
               clean LandingIdentity — the rosette chords are the 54° generic \
               layer's own continuation: med-only baseline 316 open ends / \
               202 strands vs 1854/1578 at δ60). 1200×800 δ scan of this \
               entry (fused map): bytes {45: 987001, 54: 574200, \
               55: 987601, 60: 987587, 65: 987545, 70: 1019689, \
               75: 565407 — star:75 degenerates to the med-only map at \
               δ=75, a silent no-op}; open ends 2120 at δ54 vs 3658 at δ60, \
               wall maps 14958 vs 28494 — δ54 is the sparsest legible \
               non-trivial fused map. Outline only: Fill/Interlace fail at \
               every δ on this substrate (pinned regime, honeycomb M172 \
               precedent; the interlace witness clause fires on the \
               medallion chords). 1200×800 export: 574,200 B / 3,394 paths; \
               480×480: 409,208 B / 2,434 paths — 7.8× the 52,339 B / 296 \
               plain-medallion baseline, 9.3% d-shape overlap vs that \
               baseline (226/2434), 0% vs the bare card.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- p2-entry: the prototype-2 posting — the θ-search v2 census
    // winner on the two-point freedom axis: leaderboard row
    // tp-hex-ref0 (hankin-hex-two-point, parent 30°/0.5, refined rank 0)
    // re-validated at 480×480 (.scratch/pane-rebuild/p2-entry/REPORT.md).
    ExpEntry {
        id: "exp-theta-search-hex-two-point",
        title: "θ-search-selected two-point weave — leaderboard tp-hex-ref0",
        tiling: "hankin-hex-two-point",
        flags: "--strapwork 45 --two-point-theta 25.000252506123434 \
                --two-point-delta 0.5997627517420715 --decoration outline",
        provenance: "exp-theta-search-hex-two-point — .scratch/pane-rebuild/p2-entry/REPORT.md",
        origin: "Selected by the landed θ-search v2 objective (band \
                 balance B + crossing density D; M177/M255/M263 \
                 machinery) over the documented two-point freedom set — \
                 leaderboard row tp-hex-ref0 (parent 30°/0.5) at the \
                 sha256-pinned artifact; the winning point's pattern is \
                 not a published render; inherited: the two-point \
                 θ-freedom engine (M99 lineage) and the published \
                 hankin-hex-two-point substrate (Kaplan, dissertation \
                 Fig. 3.6).",
        note: "Unproven — posted for the user's full-resolution \
                evaluation. Winner card: B=0.836901200983532, D=0.0, \
                score_v2=17.309879901646795; 480×480 census: 2,929,434 B \
                / 17,532 paths / 106 distinct d-shapes; two-run \
                byte-identical (md5 9132b29f4b4f4dbca11b64db05a57a92); \
                vs the carrier's classic-outline render: 18.5% multiset \
                / 3.3% set d-shape overlap, 100 novelty shapes. \
                Honest-refusal context: the square-variant rows \
                tp-sq-ref0/tp-sq-ref1 refuse at CLI parse (δ_frac \
                −7.33e-05 outside [0,1]) — recorded, not clamped. The \
                canvas shows the classic δ=45 wall map with outline \
                decoration; the winning θ/δ point is export-only on \
                both surfaces (no canvas re-renders θ-freedom points).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- p3-entry: the prototype-3 posting — the census-selected
    // FILL-class bands render (the 3-tone face paint on the wall map,
    // the visual counterpoint to P1/P2's outline weaves) on
    // pic-3-6-3-6, the survey-verified Eulerian-passing substrate at
    // δ = 90 with the perfect 1:1 face split
    // (.scratch/pane-rebuild/p3-entry/REPORT.md).
    ExpEntry {
        id: "exp-pic-bands-d90",
        title: "pic-3-6-3-6 strapwork-bands interleave, δ=90 classic",
        tiling: "pic-3-6-3-6",
        flags: "--strapwork 90 --strapwork-bands --palette classic",
        provenance: "exp-pic-bands-d90 — .scratch/pane-rebuild/p3-entry/REPORT.md",
        origin: "Composed fill-class render on pic-3-6-3-6 — the \
                 survey-verified Eulerian-passing substrate (nearest \
                 miss banked: girih-star-cross, 193 odd-degree \
                 vertices); δ = 90° and the classic palette selected \
                 by the banked census [.scratch/pane-rebuild/\
                 p3-census/RESULTS.md], not copied from a published \
                 figure; inherited: strapwork-bands machinery, \
                 palette machinery (M249), and the published \
                 pic-3-6-3-6 substrate.",
        note: "Unproven — posted for the user's full-resolution \
                evaluation. 480×480 census: 365,569 B / 2,546 paths / \
                md5 05fb5cab40f31d53921cd7ecc1d8ceb3 (two-run \
                byte-identical); face classes 1,273 lapis star + \
                1,273 ochre petal + 1 paper rect; 0.0% d-shape overlap \
                vs the bare substrate (the δ=60 and δ=90 d-shape \
                populations are fully disjoint — the honeycomb δ-free \
                law does NOT extend to 3.6.3.6). B′ = 1.0000 is a \
                TEXT-ONLY PROXY (1 − CV over per-class path counts), \
                NOT the true M177 face-width objective. Eulerian \
                honesty: --strapwork-bands refuses on every other \
                surveyed Islamic substrate (hexagram 22,240/11,200 \
                odd at δ45/75; pic-3-6-3-6 itself 11,200/11,280 odd \
                at δ45/75; girih-star-cross 193 odd) — only δ = 60 \
                and δ = 90 render here; this card exists BECAUSE the \
                substrate's wall map closes at those angles.",
        status: EXPERIMENTAL_STATUS,
    },
];

/// The curated table.
pub fn entries() -> &'static [ExpEntry] {
    ENTRIES
}

/// The full export command line for an entry (without `--out` or a
/// view size — the gallery/driver appends them).
pub fn command_line(e: &ExpEntry) -> String {
    format!("tess-tui export --tiling {} {}", e.tiling, e.flags)
}

/// The entry's config as `export`-ready argument tokens — exactly
/// what the `tess-tui export` subcommand takes (the subcommand token
/// stripped, as in `main`'s dispatch). Consumed by the render-smoke
/// test (`app_ui::tests::experimental_entries_export_smoke`); the
/// gallery driver runs the same tokens through the CLI, so it is not
/// wired into the binary's UI path.
pub fn export_args(e: &ExpEntry) -> Vec<String> {
    let mut args = vec!["--tiling".to_string(), e.tiling.to_string()];
    args.extend(e.flags.split_whitespace().map(str::to_string));
    args
}

/// The empty-state line both panes render when [`entries`] returns no
/// entries (ruled drops make 0 a reachable state even though it is
/// not the boot state): one honest sentence stating what the pane
/// curates, so an empty pane never reads as a bug.
pub fn empty_state_line() -> &'static str {
    "no experimental postings yet — this pane curates original \
     patterns (compositions and novel constructions, not \
     single-knob re-parameterizations of published tilings); \
     postings land here for full-resolution evaluation"
}

/// Which pane surface is asking for the caption split: the two UIs'
/// canvases honor different flag subsets (the GUI paints the aperiodic
/// toggles, the C4 marks/insets twins and the M245 bands twin; the TUI
/// raster carries only the two aperiodic toggles — its `m`/`i` toggles
/// deliberately draw nothing and its bands mode is export-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneSurface {
    /// tess-gui's egui canvas (the full-resolution evaluation surface).
    Gui,
    /// tess-tui's ratatui raster.
    Tui,
}

/// The canvas-relevant parse of an entry's `flags` string — the SAME
/// vocabulary [`export_args`] feeds the CLI's `parse_export`, parsed
/// here so BOTH pane surfaces can apply and caption an entry without
/// reaching into the binary crate. Vocabulary drift is caught by the
/// per-entry parity test in tess-tui (`parse_export` vs this parser on
/// every entry); an unknown token is a NAMED error, and the pane then
/// captions the whole entry instead of silently rendering a subset.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PaneFlags {
    /// `--strapwork DEG` — the wall-map contact angle. On the GUI this
    /// parameterizes the bands twin (when `strapwork_bands` is set) or
    /// a delta-driven wall map (medallion-weave / interstitial-weave /
    /// motif); otherwise it is export-only context, named by the
    /// captions. The plain delta-free construction render ignores it.
    pub strapwork: Option<f64>,
    /// `--two-point-theta DEG` — the θ-freedom engine angle. Export-only
    /// on BOTH surfaces: neither canvas re-renders the θ-freedom point
    /// (the canvas paints the carrier's classic wall map), so both
    /// captions name it as the export-only remainder, with the full
    /// float-precision value.
    pub two_point_theta: Option<f64>,
    /// `--two-point-delta FRAC` — the two-point truncation fraction in
    /// [0.0, 1.0] (the engine range). Export-only on BOTH surfaces, as
    /// [`Self::two_point_theta`].
    pub two_point_delta: Option<f64>,
    /// `--decoration STYLE` (the Kaplan §3.7 render styles;
    /// canvas-live on the GUI — the two-tone decoration render built
    /// from the wall map, never the bands Fill twin).
    pub decoration: Option<crate::strapwork::Decoration>,
    /// `--medallion-weave` (canvas-live on the GUI — the fused weave
    /// layer, interleaved with the band twin).
    pub medallion_weave: bool,
    /// `--interstitial-weave TOKEN` (canvas-live on the GUI — the fused
    /// interstitial layer; the raw `plain:<deg>` | `star:<deg>` value,
    /// parsed at the canvas).
    pub interstitial_weave: Option<String>,
    /// `--motif NAME` (canvas-live on the GUI — the §22e motif layer).
    pub motif: Option<String>,
    /// `--construction-lines` (canvas-live on the GUI — the δ-free
    /// construction render).
    pub construction_lines: bool,
    /// `--construction-classes SET` (canvas-live on the GUI, capped to
    /// the construction render; `None` when the flag is absent — the
    /// export then uses [`crate::construction::DEFAULT_CLASSES`]).
    pub construction_classes: Option<Vec<u8>>,
    /// `--symmetry-overlay` (canvas-live on the GUI — the C5 overlay
    /// derived from the rendered patch; periodic tilings only).
    pub symmetry_overlay: bool,
    /// `--vertex-orbits` (canvas-live on the GUI — the C1 vertex dots).
    pub vertex_orbits: bool,
    /// `--dual-overlay` (canvas-live on the GUI — the centered dual
    /// pair, primal + centroid dual).
    pub dual_overlay: bool,
    /// `--highlight-reflected` (canvas-live on BOTH surfaces).
    pub highlight_reflected: bool,
    /// `--large-tile-outline` (canvas-live on BOTH surfaces).
    pub large_tile_outline: bool,
    /// `--tile-marks` (canvas-live on the GUI only; the TUI raster
    /// draws nothing for it — status-line vocabulary there).
    pub tile_marks: bool,
    /// `--prototile-insets` (canvas-live on the GUI only).
    pub prototile_insets: bool,
    /// `--strapwork-bands` (canvas-live on the GUI only — the M245
    /// bands twin).
    pub strapwork_bands: bool,
    /// `--palette MODE` (the bands face-paint taxonomy; meaningful only
    /// with `strapwork_bands`, per the export's own carrier rule).
    pub palette: crate::svg::Palette,
}

/// Parse an entry's `flags` string into [`PaneFlags`]. Unknown tokens
/// and malformed values are named errors — the pane captions the whole
/// entry rather than rendering a silent subset. This is a VOCABULARY
/// parse only: the export's mutual-exclusion law (palette needs bands,
/// marks refuse decoration, …) stays in `parse_export` — the pane has
/// nothing to refuse (it applies what its canvas honors and captions
/// the rest), and the parity test pins the two parsers' agreement per
/// entry.
pub fn parse_pane_flags(flags: &str) -> Result<PaneFlags, String> {
    let mut pf = PaneFlags::default();
    let mut toks = flags.split_whitespace();
    while let Some(tok) = toks.next() {
        match tok {
            "--strapwork" => {
                let v = toks.next().ok_or("--strapwork requires a DEG value")?;
                let deg: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --strapwork '{v}': not a number"))?;
                if !deg.is_finite() {
                    return Err(format!("bad --strapwork '{v}': not finite"));
                }
                pf.strapwork = Some(deg);
            }
            "--two-point-theta" => {
                let v = toks.next().ok_or("--two-point-theta requires a DEG value")?;
                let deg: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --two-point-theta '{v}': not a number"))?;
                if !deg.is_finite() {
                    return Err(format!("bad --two-point-theta '{v}': not finite"));
                }
                pf.two_point_theta = Some(deg);
            }
            "--two-point-delta" => {
                let v = toks.next().ok_or("--two-point-delta requires a FRAC value")?;
                let frac: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --two-point-delta '{v}': not a number"))?;
                if !frac.is_finite() || !(0.0..=1.0).contains(&frac) {
                    return Err(format!(
                        "bad --two-point-delta '{v}': expected a finite fraction in [0.0, 1.0]"
                    ));
                }
                pf.two_point_delta = Some(frac);
            }
            "--decoration" => {
                let v = toks.next().ok_or("--decoration requires a STYLE value")?;
                pf.decoration = Some(crate::strapwork::Decoration::parse(v).ok_or_else(
                    || {
                        format!(
                            "bad --decoration '{v}': expected fill | outline | interlace | outline-interlace"
                        )
                    },
                )?);
            }
            "--medallion-weave" => pf.medallion_weave = true,
            "--interstitial-weave" => {
                let v = toks
                    .next()
                    .ok_or("--interstitial-weave requires a plain:<deg>|star:<deg> value")?;
                let (kind, deg_s) = v.split_once(':').ok_or_else(|| {
                    format!("bad --interstitial-weave '{v}': expected plain:<deg> or star:<deg>")
                })?;
                if kind != "plain" && kind != "star" {
                    return Err(format!(
                        "bad --interstitial-weave '{v}': expected plain:<deg> or star:<deg>"
                    ));
                }
                let deg: f64 = deg_s
                    .parse()
                    .map_err(|_| format!("bad --interstitial-weave '{v}': angle is not a number"))?;
                if !deg.is_finite() || deg < 0.0 {
                    return Err(format!(
                        "bad --interstitial-weave '{v}': angle must be finite and >= 0"
                    ));
                }
                pf.interstitial_weave = Some(v.to_string());
            }
            "--motif" => {
                let v = toks.next().ok_or("--motif requires a NAME value")?;
                if v != "22e" && v != "aa" {
                    return Err(format!("bad --motif '{v}': expected 22e | aa"));
                }
                pf.motif = Some(v.to_string());
            }
            "--construction-lines" => pf.construction_lines = true,
            "--construction-classes" => {
                let v = toks
                    .next()
                    .ok_or("--construction-classes requires a SET value")?;
                pf.construction_classes = Some(crate::construction::parse_classes(v)?);
            }
            "--symmetry-overlay" => pf.symmetry_overlay = true,
            "--vertex-orbits" => pf.vertex_orbits = true,
            "--dual-overlay" => pf.dual_overlay = true,
            "--highlight-reflected" => pf.highlight_reflected = true,
            "--large-tile-outline" => pf.large_tile_outline = true,
            "--tile-marks" => pf.tile_marks = true,
            "--prototile-insets" => pf.prototile_insets = true,
            "--strapwork-bands" => pf.strapwork_bands = true,
            "--palette" => {
                let v = toks.next().ok_or("--palette requires a MODE value")?;
                pf.palette = crate::svg::Palette::parse(v).ok_or_else(|| {
                    format!("bad --palette '{v}': expected one of {:?}", crate::svg::PALETTE_MODES)
                })?;
            }
            other => {
                return Err(format!(
                    "unrecognized pane flag '{other}': the pane parser tracks parse_export's \
                     export vocabulary — extend both parsers together (the tess-tui parity \
                     test pins them per entry)"
                ));
            }
        }
    }
    Ok(pf)
}

/// The orientation classes back in degree form (the caption echoes the
/// user-facing token, `parse_classes` stores grid indices).
fn caption_classes(classes: &[u8]) -> String {
    classes
        .iter()
        .map(|c| (*c as u32 * 15).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

impl PaneFlags {
    /// The bands label the captions use: the flag plus the angle and
    /// palette that parameterize the render (the export requires
    /// `--strapwork DEG` with bands, so the 60° fallback is defensive).
    fn bands_label(&self) -> String {
        format!(
            "strapwork-bands @ {}° (palette {})",
            self.strapwork.unwrap_or(60.0),
            self.palette.name(),
        )
    }

    /// The wall-map flag set the GUI canvas paints for its wall map.
    /// The contact angle is consumed by any wall-map arm that is NOT
    /// the δ-free construction render: it stacks on top of (or beside)
    /// the bands render — the latter carrying it inside its own label —
    /// and the bare `strapwork {DEG}°` is applied by the canvas. The
    /// construction render is δ-free (its geometry ignores the contact
    /// angle), so there the angle is named export-only.
    fn delta_driven_walls(&self) -> bool {
        self.strapwork.is_some() && !self.strapwork_bands && !self.construction_lines
    }

    /// The flags `surface` paints on its canvas beyond the base
    /// tiling, in the pane census order (the class-(a) toggles first,
    /// then the decoration twins, then the wall-map layers, then the
    /// overlays, then dual).
    pub fn canvas_applied(&self, surface: PaneSurface) -> Vec<String> {
        let mut out = Vec::new();
        if self.highlight_reflected {
            out.push("highlight-reflected".to_string());
        }
        if self.large_tile_outline {
            out.push("large-tile-outline".to_string());
        }
        if let PaneSurface::Gui = surface {
            if self.tile_marks {
                out.push("tile-marks".to_string());
            }
            if self.prototile_insets {
                out.push("prototile-insets".to_string());
            }
            if let Some(d) = self.decoration {
                out.push(format!("decoration {}", d.name()));
            }
            if self.medallion_weave {
                out.push("medallion-weave".to_string());
            }
            if let Some(w) = &self.interstitial_weave {
                out.push(format!("interstitial-weave {w}"));
            }
            if let Some(m) = &self.motif {
                out.push(format!("motif {m}"));
            }
            if self.construction_lines {
                out.push("construction-lines".to_string());
                if let Some(c) = &self.construction_classes {
                    out.push(format!("construction-classes {}", caption_classes(c)));
                }
            }
            if self.delta_driven_walls() {
                out.push(format!("strapwork {}°", self.strapwork.unwrap()));
            }
            if self.symmetry_overlay {
                out.push("symmetry-overlay".to_string());
            }
            if self.vertex_orbits {
                out.push("vertex-orbits".to_string());
            }
            if self.dual_overlay {
                out.push("dual-overlay".to_string());
            }
            if self.strapwork_bands {
                out.push(self.bands_label());
            }
        }
        out
    }

    /// The complement of [`Self::canvas_applied`]: every flag present
    /// in the entry that `surface`'s canvas does NOT render — the
    /// honest per-entry omission list, in the same census order.
    pub fn export_only(&self, surface: PaneSurface) -> Vec<String> {
        let mut out = Vec::new();
        // The wall-map angle: consumed by the bands label whenever the
        // bands render is selected (that label carries "@ DEG°"), by
        // the delta-driven wall-map arms (named in canvas_applied), or
        // silently for the δ-free construction render — in the last
        // case the export-only angle is named on its own.
        let angle_applied = surface == PaneSurface::Gui && self.delta_driven_walls();
        if self.strapwork.is_some() && !self.strapwork_bands && !angle_applied {
            out.push(format!("strapwork {}°", self.strapwork.unwrap()));
        }
        // The θ-freedom coordinates: export-only on BOTH canvases
        // (neither canvas re-renders the θ-freedom point), so the
        // surface split never applies — both surfaces caption them,
        // at full float precision (the `{}` Display is the shortest
        // round-trip of the exact engine value).
        if let Some(t) = self.two_point_theta {
            out.push(format!("two-point θ {t}°"));
        }
        if let Some(d) = self.two_point_delta {
            out.push(format!("two-point δ {d}"));
        }
        if self.strapwork_bands && surface == PaneSurface::Tui {
            out.push(self.bands_label());
        }
        if self.tile_marks && surface == PaneSurface::Tui {
            out.push("tile-marks".to_string());
        }
        if self.prototile_insets && surface == PaneSurface::Tui {
            out.push("prototile-insets".to_string());
        }
        if self.decoration.is_some() && surface == PaneSurface::Tui {
            out.push(format!("decoration {}", self.decoration.unwrap().name()));
        }
        if self.medallion_weave && surface == PaneSurface::Tui {
            out.push("medallion-weave".to_string());
        }
        if let Some(w) = &self.interstitial_weave {
            if surface == PaneSurface::Tui {
                out.push(format!("interstitial-weave {w}"));
            }
        }
        if let Some(m) = &self.motif {
            if surface == PaneSurface::Tui {
                out.push(format!("motif {m}"));
            }
        }
        if self.construction_lines && surface == PaneSurface::Tui {
            out.push("construction-lines".to_string());
            if let Some(c) = &self.construction_classes {
                out.push(format!("construction-classes {}", caption_classes(c)));
            }
        }
        // A bare classes set without the construction arm is inert on
        // both canvases — named export-only so it never reads as
        // applied.
        if !self.construction_lines {
            if let Some(c) = &self.construction_classes {
                out.push(format!("construction-classes {}", caption_classes(c)));
            }
        }
        if self.symmetry_overlay && surface == PaneSurface::Tui {
            out.push("symmetry-overlay".to_string());
        }
        if self.vertex_orbits && surface == PaneSurface::Tui {
            out.push("vertex-orbits".to_string());
        }
        if self.dual_overlay && surface == PaneSurface::Tui {
            out.push("dual-overlay".to_string());
        }
        out
    }
}

/// The per-entry detail-card caption lines for `surface`: what the
/// canvas carries beyond the base tiling, and the honest export-only
/// remainder. IDENTICAL text in both UIs (one source, no drift); the
/// second line is `None` when nothing is omitted. A parse failure is
/// itself captioned — the whole entry reads as export-only, never a
/// silent subset.
pub fn pane_caption_lines(flags: &str, surface: PaneSurface) -> (String, Option<String>) {
    match parse_pane_flags(flags) {
        Err(err) => (
            "canvas: base tiling only (flag parse failed — nothing applied)".to_string(),
            Some(format!("export-only here: {err}")),
        ),
        Ok(pf) => {
            let applied = pf.canvas_applied(surface);
            let omitted = pf.export_only(surface);
            let first = if applied.is_empty() {
                "canvas: base tiling only".to_string()
            } else {
                format!("canvas: + {}", applied.join(", "))
            };
            let second = if omitted.is_empty() {
                None
            } else {
                Some(format!("export-only here: {}", omitted.join(", ")))
            };
            (first, second)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shape-contract sample — NEVER a posted entry (it cites a
    /// placeholder report and its `origin` line is a schema fixture,
    /// not a ruling). The `export_args_shape` and
    /// `schema_constructs_end_to_end` tests run against THIS, never
    /// against `entries()[0]`: the contracts must survive a posting
    /// batch or a ruled drop mutating the real table — including an
    /// empty one.
    const SAMPLE: ExpEntry = ExpEntry {
        id: "exp-sample",
        title: "Sample two-machinery composition",
        tiling: "square",
        flags: "--strapwork 45 --decoration outline",
        provenance: "exp-sample — .scratch/exp-sample/REPORT.md",
        origin: "sample composition of the strapwork and decoration \
                 layers; inherited: square substrate",
        note: "Shape-contract sample, never posted.",
        status: EXPERIMENTAL_STATUS,
    };

    /// This surface's OWN count assert: the pane lists exactly 6
    /// curated entries with these stable ids, in this order (the
    /// post-2026-12-01 curation residue — the duplicate postings were
    /// removed by their ruling, the pane was rebuilt from that minimal
    /// set, and the three from-scratch postings — prototype-1
    /// `exp-girih-qp-interleave`, prototype-2
    /// `exp-theta-search-hex-two-point` and prototype-3
    /// `exp-pic-bands-d90` — were appended in order).
    /// Separate from — and never merged into — the built-ins census.
    /// Updated at every posting/drop micro-landing.
    #[test]
    fn entry_count_and_ids() {
        assert_eq!(entries().len(), 6);
        let ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        assert_eq!(
            ids,
            vec![
                "exp-penrose-motif22e-orbits",
                "exp-armchair-mw-insets-orbits",
                "exp-hat-hl-outline-orbits",
                "exp-girih-qp-interleave",
                "exp-theta-search-hex-two-point",
                "exp-pic-bands-d90",
            ]
        );
    }

    /// No entry without provenance: every entry cites a `.scratch/`
    /// measurement report, carries the one initial status, has a
    /// non-empty note, title, flags and `origin` (the honest creative-
    /// contribution line, ruling 3), and ids are unique.
    #[test]
    fn every_entry_has_provenance_status_and_note() {
        for e in entries() {
            assert!(e.id.starts_with("exp-"), "entry id {}", e.id);
            assert!(
                e.provenance.contains(".scratch/"),
                "entry {} provenance must cite a .scratch/ report: {}",
                e.id,
                e.provenance
            );
            assert!(e.provenance.contains("REPORT.md"), "entry {}", e.id);
            assert_eq!(e.status, EXPERIMENTAL_STATUS, "entry {}", e.id);
            assert!(!e.note.trim().is_empty(), "entry {}", e.id);
            assert!(!e.title.trim().is_empty(), "entry {}", e.id);
            assert!(!e.flags.trim().is_empty(), "entry {}", e.id);
            assert!(
                !e.origin.trim().is_empty(),
                "entry {} must state its creative contribution",
                e.id
            );
        }
        let mut ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), entries().len(), "entry ids must be unique");
    }

    /// The export-args builder produces what the `export` subcommand
    /// consumes (subcommand token stripped): `--tiling <id>` first,
    /// then the flag tokens in order, and `command_line`'s prose
    /// matches. Runs on [`SAMPLE`], never on the live table (§9.2:
    /// postings mutate it).
    #[test]
    fn export_args_shape() {
        assert_eq!(
            export_args(&SAMPLE),
            vec![
                "--tiling",
                "square",
                "--strapwork",
                "45",
                "--decoration",
                "outline",
            ]
        );
        assert_eq!(
            command_line(&SAMPLE),
            "tess-tui export --tiling square --strapwork 45 \
             --decoration outline"
        );
    }

    /// Every field of [`ExpEntry`] fills from a const context and the
    /// derived accessors see it — the schema the posting protocol
    /// writes against, checked without touching the live table.
    #[test]
    fn schema_constructs_end_to_end() {
        assert_eq!(SAMPLE.id, "exp-sample");
        assert_eq!(SAMPLE.tiling, "square");
        assert_eq!(SAMPLE.status, EXPERIMENTAL_STATUS);
        assert!(SAMPLE.origin.contains("inherited"));
        assert!(SAMPLE.provenance.contains("exp-sample"));
        assert!(!SAMPLE.title.trim().is_empty());
        assert!(!SAMPLE.note.trim().is_empty());
    }

    /// The empty-state line asserts the CONTRACT (ruling ODM-3), not
    /// the exact prose: non-empty, names what the pane curates
    /// (original patterns), states the admission bar (compositions /
    /// novel constructions in, single-knob re-parameterizations out),
    /// and points at the evaluation purpose.
    #[test]
    fn empty_state_line_is_honest() {
        let line = empty_state_line();
        assert!(!line.trim().is_empty(), "empty state must say something");
        assert!(
            line.contains("original"),
            "empty state must name the originals bar, got {line:?}"
        );
        assert!(
            line.contains("single-knob"),
            "empty state must state the admission bar, got {line:?}"
        );
        assert!(
            line.contains("evaluation"),
            "empty state must point at full-resolution evaluation, \
             got {line:?}"
        );
    }

    /// The pane parser understands EVERY posted entry's flags: all 6
    /// live entries parse Ok (the vocabulary parse covers the table;
    /// the tess-tui parity test additionally pins field agreement with
    /// the CLI's `parse_export` per entry).
    #[test]
    fn pane_flags_parse_every_entry() {
        for e in entries() {
            let pf = parse_pane_flags(e.flags)
                .unwrap_or_else(|err| panic!("{} must parse: {err}", e.id));
            // The export requires --strapwork with every wall-map mode
            // the entries use, so every Some is finite and sane.
            if let Some(deg) = pf.strapwork {
                assert!(deg.is_finite() && deg > 0.0, "{}: bad δ {deg}", e.id);
            }
        }
    }

    /// Unknown tokens are NAMED errors — the pane captions the whole
    /// entry rather than silently rendering a subset.
    #[test]
    fn pane_flags_refuse_unknown_tokens_by_name() {
        let err = parse_pane_flags("--strapwork 60 --some-future-flag").unwrap_err();
        assert!(err.contains("--some-future-flag"), "named token: {err}");
        assert!(err.contains("parse_export"), "names the law: {err}");
    }

    /// Verify-pair (i) — palette: the classic vs inverted bands
    /// flag SETS share the base render class, the bands mode and the
    /// δ; ONLY the palette differs, and the parsed pane state +
    /// captions must say so (param state, never pixels). The pair is
    /// driven PROGRAMMATICALLY as literal flag strings (the bands
    /// postings were removed by the 2026-12-01 curation ruling) — the
    /// contract under test is the parser/caption machinery, not any
    /// particular row.
    #[test]
    fn pane_flags_palette_pair_distinct() {
        const CLASSIC: &str = "--strapwork 60 --construction-lines --strapwork-bands";
        const INVERT: &str =
            "--strapwork 60 --construction-lines --strapwork-bands --palette invert";
        let base = parse_pane_flags(CLASSIC).unwrap();
        let invert = parse_pane_flags(INVERT).unwrap();
        assert_eq!(base.palette, crate::svg::Palette::Classic);
        assert_eq!(invert.palette, crate::svg::Palette::Invert);
        assert_eq!(base.strapwork, invert.strapwork, "same δ");
        assert!(base.strapwork_bands && invert.strapwork_bands, "same bands mode");
        let b_applied = base.canvas_applied(PaneSurface::Gui);
        let i_applied = invert.canvas_applied(PaneSurface::Gui);
        assert_ne!(b_applied, i_applied, "the applied caption must differ");
        assert!(
            i_applied.iter().any(|c| c.contains("palette invert")),
            "{i_applied:?}"
        );
        assert!(
            b_applied.iter().any(|c| c.contains("palette classic")),
            "{b_applied:?}"
        );
    }

    /// Verify-pair (ii) — δ: the weave flag sets differ ONLY in the
    /// contact angle (driven programmatically as literal flag strings
    /// after the 2026-12-01 curation removed the weave postings —
    /// the contract is the parser/caption machinery): 60 vs 75 are
    /// recorded, and the captions name the angle applied/export-only.
    #[test]
    fn pane_flags_delta_pair_distinct() {
        for (lo_name, lo_f, hi_f) in [
            (
                "weave-star",
                "--medallion-weave --strapwork 60 --decoration outline \
                 --interstitial-weave star:26",
                "--medallion-weave --strapwork 75 --decoration outline \
                 --interstitial-weave star:26",
            ),
            (
                "weave-plain",
                "--medallion-weave --strapwork 60 --decoration outline \
                 --interstitial-weave plain:26",
                "--medallion-weave --strapwork 75 --decoration outline \
                 --interstitial-weave plain:26",
            ),
        ] {
            let lo = parse_pane_flags(lo_f).unwrap();
            let hi = parse_pane_flags(hi_f).unwrap();
            assert_eq!(lo.strapwork, Some(60.0), "{lo_name}");
            assert_eq!(hi.strapwork, Some(75.0), "{lo_name}");
            // Same everything else: strip the angle and compare.
            let mut lo2 = lo.clone();
            let mut hi2 = hi.clone();
            lo2.strapwork = None;
            hi2.strapwork = None;
            assert_eq!(lo2, hi2, "{lo_name}: only δ differs");
            // The weave sets carry no bands mode: the angle is
            // consumed by the delta-driven wall-map arms on the GUI
            // canvas, and remains export-only context on the TUI.
            assert!(
                lo.canvas_applied(PaneSurface::Gui)
                    .iter()
                    .any(|c| c == "strapwork 60°"),
                "{lo_name}: Gui must name the applied angle: {:?}",
                lo.canvas_applied(PaneSurface::Gui)
            );
            for s in [PaneSurface::Tui] {
                assert!(
                    lo.export_only(s)
                        .iter()
                        .any(|c| c == "strapwork 60°"),
                    "{lo_name}: {s:?} must name the export-only angle: {:?}",
                    lo.export_only(s)
                );
            }
        }
    }

    /// Verify-pair (iii) — distinctness: the three same-base
    /// construction flag sets (triple / orbits pair / symmetry-overlay
    /// pair; the postings were removed by the 2026-12-01 curation
    /// ruling, so the sets are driven programmatically) carry three
    /// distinct caption pairs — the pane must never present them
    /// identically.
    #[test]
    fn pane_flags_construction_trio_caption_distinct() {
        let flags = [
            "--strapwork 60 --construction-lines --vertex-orbits \
             --symmetry-overlay",
            "--strapwork 60 --construction-lines --vertex-orbits",
            "--strapwork 60 --construction-lines --symmetry-overlay",
        ];
        let mut captions = Vec::new();
        for f in flags {
            let pf = parse_pane_flags(f).unwrap();
            captions.push((
                pf.canvas_applied(PaneSurface::Gui),
                pf.export_only(PaneSurface::Gui),
            ));
        }
        assert_ne!(captions[0], captions[1]);
        assert_ne!(captions[1], captions[2]);
        assert_ne!(captions[0], captions[2]);
        // The named layers land in the right slot: orbits and
        // symmetry-overlay are canvas-applied on the GUI (the mesh
        // layer draws both); the δ-free construction render leaves the
        // contact angle export-only on the Gui canvas.
        assert!(captions[0].0.contains(&"vertex-orbits".to_string()));
        assert!(captions[0].0.contains(&"symmetry-overlay".to_string()));
        assert!(captions[1].0.contains(&"vertex-orbits".to_string()));
        assert!(!captions[1].0.contains(&"symmetry-overlay".to_string()));
        assert!(captions[2].0.contains(&"symmetry-overlay".to_string()));
        assert!(!captions[2].0.contains(&"vertex-orbits".to_string()));
        for c in &captions {
            assert!(c.1.contains(&"strapwork 60°".to_string()));
        }
    }

    /// The surface split is the honesty contract: the GUI honors
    /// marks/insets/bands; the TUI captions them. The aperiodic pair
    /// is canvas-live on BOTH.
    #[test]
    fn pane_caption_surface_split_matches_canvas_reach() {
        let hl = "--highlight-reflected --large-tile-outline --vertex-orbits";
        let marks = "--symmetry-overlay --tile-marks --vertex-orbits";
        let bands = "--strapwork 60 --construction-lines --strapwork-bands";
        let (a, o) = pane_caption_lines(hl, PaneSurface::Gui);
        assert_eq!(
            a,
            "canvas: + highlight-reflected, large-tile-outline, vertex-orbits"
        );
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(marks, PaneSurface::Gui);
        assert_eq!(a, "canvas: + tile-marks, symmetry-overlay, vertex-orbits");
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(marks, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some("export-only here: tile-marks, symmetry-overlay, vertex-orbits")
        );
        let (a, o) = pane_caption_lines(bands, PaneSurface::Gui);
        assert_eq!(
            a,
            "canvas: + construction-lines, strapwork-bands @ 60° (palette classic)"
        );
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(bands, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: strapwork-bands @ 60° (palette classic), \
                 construction-lines"
            )
        );
    }

    /// The θ-freedom tokens (prototype-2's posting vocabulary): both
    /// parse with the CLI's own value laws (theta finite; delta finite
    /// in [0.0, 1.0] — the engine range, never clamped), refuse
    /// malformed values by NAME, and caption export-only on BOTH
    /// surfaces at full float precision (neither canvas re-renders the
    /// θ-freedom point). The entry's exact flags are the test vector —
    /// the caption text they produce is the pane's honest remainder.
    #[test]
    fn pane_flags_two_point_tokens() {
        const FLAGS: &str = "--strapwork 45 --two-point-theta 25.000252506123434 \
                             --two-point-delta 0.5997627517420715 --decoration outline";
        let pf = parse_pane_flags(FLAGS).unwrap();
        assert_eq!(pf.two_point_theta, Some(25.000252506123434));
        assert_eq!(pf.two_point_delta, Some(0.5997627517420715));
        // Neither token is canvas-applied anywhere: the captions carry
        // them as the export-only remainder on BOTH surfaces, at full
        // float precision.
        for s in [PaneSurface::Gui, PaneSurface::Tui] {
            let (applied, omitted) = pane_caption_lines(FLAGS, s);
            assert!(!applied.contains("two-point"), "{s:?}: {applied}");
            let o = omitted.expect("the two-point tokens must caption export-only");
            assert!(
                o.contains("two-point θ 25.000252506123434°"),
                "{s:?}: full-precision θ caption: {o}"
            );
            assert!(
                o.contains("two-point δ 0.5997627517420715"),
                "{s:?}: full-precision δ caption: {o}"
            );
        }
        // The GUI canvas DOES apply the δ=45 wall map + the outline
        // decoration on top of the classic cells; the TUI raster
        // carries nothing, so its export-only line also names the
        // angle and the decoration.
        let (a, o) = pane_caption_lines(FLAGS, PaneSurface::Gui);
        assert_eq!(a, "canvas: + decoration outline, strapwork 45°");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: two-point θ 25.000252506123434°, \
                 two-point δ 0.5997627517420715"
            )
        );
        let (a, o) = pane_caption_lines(FLAGS, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: strapwork 45°, two-point θ 25.000252506123434°, \
                 two-point δ 0.5997627517420715, decoration outline"
            )
        );
        // Refusals, named (the CLI's own laws: theta finite, delta a
        // finite fraction in [0.0, 1.0] — the engine range; the
        // square-variant census rows were recorded, not clamped).
        let err = parse_pane_flags("--two-point-theta nan").unwrap_err();
        assert!(err.contains("not finite"), "{err}");
        let err = parse_pane_flags("--two-point-delta 1.5").unwrap_err();
        assert!(err.contains("in [0.0, 1.0]"), "{err}");
        let err = parse_pane_flags("--two-point-delta -0.0000733").unwrap_err();
        assert!(err.contains("in [0.0, 1.0]"), "{err}");
        let err = parse_pane_flags("--two-point-theta").unwrap_err();
        assert!(err.contains("requires a DEG value"), "{err}");
    }

    /// A parse failure captions the WHOLE entry (never a silent
    /// subset) on both surfaces.
    #[test]
    fn pane_caption_failure_is_honest() {
        for s in [PaneSurface::Gui, PaneSurface::Tui] {
            let (a, o) = pane_caption_lines("--not-a-flag", s);
            assert!(a.contains("base tiling only"), "{a}");
            assert!(a.contains("parse failed"), "{a}");
            let o = o.expect("failure must be named");
            assert!(o.contains("--not-a-flag"), "{o}");
        }
    }
}
