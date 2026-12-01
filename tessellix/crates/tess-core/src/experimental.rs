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

/// The curated surface (25 entries, all class-(b) compositions per the
/// ruling of 2026-11-30), grouped by source experiment. Measurement
/// values quoted in the notes are the cited reports' numbers at their
/// capture size; the gallery renders
/// (`.scratch/experimental-tab/gallery/`) are reference renders, not
/// pins. The six class-(a) seeds M253 shipped are REMOVED under the
/// admission bar (their configs stay documented in the cited reports).
pub const ENTRIES: &[ExpEntry] = &[
    // --- exp-dip: the honeycomb interstitial-weave defaults on the
    // δ=60 capture (`.scratch/exp-dip/REPORT.md`).
    ExpEntry {
        id: "exp-hc-weave-star26",
        title: "Honeycomb interstitial weave star:26",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 60 --decoration outline \
                --interstitial-weave star:26",
        provenance: "exp-dip — .scratch/exp-dip/REPORT.md",
        origin: "two-weave composition: the interstitial `star:26` \
                 motif chosen and layered over the medallion-weave \
                 strapwork base at δ=60; inherited: honeycomb \
                 substrate + Kaplan/Hankin contact machinery",
        note: "exp-dip's collapse-validated star default: 14,045,484 B \
               at 1200×800. Warning: the δ=60 base is exp-angle-\
               measured collapsed — judge the weave layer against \
               the δ=75 carrier.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-weave-plain26",
        title: "Honeycomb interstitial weave plain:26",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 60 --decoration outline \
                --interstitial-weave plain:26",
        provenance: "exp-dip — .scratch/exp-dip/REPORT.md",
        origin: "two-weave composition with the `plain:26` motif \
                 chosen instead of star (the star-vs-plain motif \
                 selection is itself the creative act); inherited: \
                 honeycomb substrate + Kaplan/Hankin contact \
                 machinery",
        note: "exp-dip's collapse-validated plain default: 18,942,550 B \
               at 1200×800. Same δ=60 collapse warning as the star \
               sibling.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-angle: the strapwork-angle trilogy's composed pair on
    // the non-collapsed δ=75 base (`.scratch/exp-angle/REPORT.md`).
    ExpEntry {
        id: "exp-hc-ang75-star26",
        title: "Honeycomb weave star:26 at δ=75",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 75 --decoration outline \
                --interstitial-weave star:26",
        provenance: "exp-angle — .scratch/exp-angle/REPORT.md",
        origin: "weave-over-angle composition: the interstitial \
                 `star:26` motif composited onto the medallion-weave \
                 base at the judged-stable δ=75 angle; inherited: \
                 honeycomb substrate + Kaplan/Hankin contact \
                 machinery",
        note: "The star:26 family's primary candidate: 16,463,040 B / \
               208,764 pts, non-collapsed in the 65–85 stable window. \
               Weave-over-angle composition itself is unlanded.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-ang75-plain26",
        title: "Honeycomb weave plain:26 at δ=75",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 75 --decoration outline \
                --interstitial-weave plain:26",
        provenance: "exp-angle — .scratch/exp-angle/REPORT.md",
        origin: "weave-over-angle composition with the `plain:26` \
                 motif composited onto the medallion-weave base at \
                 the judged-stable δ=75 angle; inherited: honeycomb \
                 substrate + Kaplan/Hankin contact machinery",
        note: "The plain:26 family's primary candidate: 21,268,760 B / \
               262,816 pts, non-collapsed in the 65–85 stable window. \
               Densist entry here — render cost is part of what is \
               unproven.",
        status: EXPERIMENTAL_STATUS,
    },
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
    // --- exp-construction-overlays: the construction-family flagship
    // (.scratch/exp-construction-overlays/REPORT.md).
    ExpEntry {
        id: "exp-hc-constr-triple",
        title: "Honeycomb construction-lines × vertex-orbits × symmetry-overlay triple",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --vertex-orbits \
                --symmetry-overlay",
        provenance: "exp-construction-overlays — .scratch/exp-construction-overlays/REPORT.md",
        origin: "Composed a three-machinery triple (construction-lines \
                 × vertex-orbits × symmetry-overlay) additively \
                 layered on the dodecagon-hexagram-honeycomb carrier \
                 — the construction-family flagship; inherited: the \
                 construction-lines machinery, vertex-orbits orbit \
                 overlay, symmetry-overlay machinery, and the \
                 dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 2,022,483 B / FNV 39df0b4d6f339b54 \
               (4170064207174409044). TRIPLE-NEW, byte- and \
               element-distinct from every single and every pair; \
               additive layering verified in-memory. Gate PASS \
               (fresh on tip 0ac7a7c M251); 1/1 fresh determinism; \
               δ-invariant (δ=75 ≡ δ=60); byte-identical across \
               45c0bce/0ac7a7c. No --decoration (working shape).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-triples: the iwp/iws weave-over-triple pair and the hat /
    // ih1 triples (.scratch/exp-triples/REPORT.md).
    ExpEntry {
        id: "exp-hc-iwp-triple",
        title: "Honeycomb medallion-weave × interstitial-weave plain:26 × symmetry-overlay × vertex-orbits triple",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --medallion-weave --interstitial-weave plain:26 \
                --symmetry-overlay --vertex-orbits",
        provenance: "exp-triples — .scratch/exp-triples/REPORT.md",
        origin: "Composed a three-machinery triple (interstitial-weave plain:26 \
                 × symmetry-overlay × vertex-orbits) additively layered \
                 over the medallion-weave base at δ=60 — pair1 and pair2 \
                 BOTH-VISIBLE (interstitial-weave plain:26 × symmetry-overlay; \
                 interstitial-weave plain:26 × vertex-orbits), third pair \
                 (symmetry-overlay × vertex-orbits) fresh; inherited: \
                 medallion-weave machinery, interstitial-weave machinery, \
                 symmetry-overlay machinery, vertex-orbits orbit overlay, \
                 and the published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 12,853,996 B / FNV 324dc3722bbbf189 \
               (3624768170230542729). Gate PASS (collapse CLEAN: δ=55 \
               21→204,398 B dev 0.0%; δ=65 31→267,582 B dev −23.6%); \
               1/1 fresh determinism byte-identical (r1/r2 re-verified at \
               the worktree binary, M260); 6/6 TRIPLE-NEW census. The plain:26 \
               sibling — the star-vs-plain motif selection is itself the \
               creative act.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-iws-triple",
        title: "Honeycomb medallion-weave × interstitial-weave star:26 × symmetry-overlay × vertex-orbits triple",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --medallion-weave --interstitial-weave star:26 \
                --symmetry-overlay --vertex-orbits",
        provenance: "exp-triples — .scratch/exp-triples/REPORT.md",
        origin: "Composed a three-machinery triple (interstitial-weave star:26 \
                 × symmetry-overlay × vertex-orbits) additively layered \
                 over the medallion-weave base at δ=60 — pair1 and pair2 \
                 BOTH-VISIBLE (interstitial-weave star:26 × symmetry-overlay; \
                 interstitial-weave star:26 × vertex-orbits), third pair \
                 (symmetry-overlay × vertex-orbits) fresh; inherited: \
                 medallion-weave machinery, interstitial-weave machinery, \
                 symmetry-overlay machinery, vertex-orbits orbit overlay, \
                 and the published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 9,547,120 B / FNV 3ae4c6a0488c1c05 \
               (4243735140604058629). Gate PASS (collapse CLEAN: δ=55 \
               dev 0.0%; δ=65 dev +8.5%); 1/1 fresh determinism byte-identical \
               (r1/r2 re-verified at the worktree binary, M260); 6/6 TRIPLE-NEW. \
               The star:26 sibling of the plain:26 triple.",
        status: EXPERIMENTAL_STATUS,
    },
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
    ExpEntry {
        id: "exp-ih1-so-marks-orbits",
        title: "IH1-p1 hexagon symmetry-overlay × tile-marks × vertex-orbits triple",
        tiling: "ih1-p1-hexagon",
        flags: "--symmetry-overlay --tile-marks --vertex-orbits",
        provenance: "exp-triples — .scratch/exp-triples/REPORT.md",
        origin: "Composed a three-machinery triple (symmetry-overlay × \
                 tile-marks × vertex-orbits) on the published ih1-p1-hexagon \
                 substrate — pair1 (symmetry-overlay × tile-marks) and pair2 \
                 (tile-marks × vertex-orbits) BOTH-VISIBLE, third pair \
                 (symmetry-overlay × vertex-orbits) fresh; inherited: \
                 symmetry-overlay machinery, tile-marks machinery, vertex-orbits \
                 orbit overlay, and the published ih1-p1-hexagon substrate.",
        note: "1200×800: 1,300,471 B / FNV e39ee985e91ed35e \
               (16401803654280958814). Gate SKIP (no angle-family axis); \
               degeneracy + acceptance PASS; 6/6 TRIPLE-NEW census. Determinism \
               NOT recorded at source — the r1/r2 fresh byte-identical pair at \
               the worktree binary is the determinism evidence.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-construction-ssets: the size-6 anchor and the two non-default
    // S-set families (.scratch/exp-construction-ssets/REPORT.md).
    ExpEntry {
        id: "exp-hc-ssets-max6",
        title: "Honeycomb construction-lines × maximal size-6 S-set {0,45,75,105,120,165}",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --construction-classes \
                0,45,75,105,120,165 --decoration outline",
        provenance: "exp-construction-ssets — .scratch/exp-construction-ssets/REPORT.md",
        origin: "Maximal size-6 S-set (27 enumerated, all maximal; class set \
                 {0,3,5,7,8,11}) for the δ-free construction-lines render \
                 — a new non-default arrangement over the same carrier, \
                 geometry (not cardinality) as the driver; inherited: \
                 construction-lines machinery and the published \
                 dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 706,017 B / FNV c0e4bc31da2c4d5f \
               (13899441272271949151). Gate PASS (δ-free family; collapse \
               no-op; 0.0% neighbor deviation); 1/1 fresh determinism byte-identical \
               (r1/r2 re-verified at the worktree binary, M260). Golden-adjacent; \
               byte-distinct from the default and {15,75,135}. Heaviest row (~210 s).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-ssets-15-75-135",
        title: "Honeycomb construction-lines × dense 15° family {15,75,135}",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --construction-classes \
                15,75,135 --decoration outline",
        provenance: "exp-construction-ssets — .scratch/exp-construction-ssets/REPORT.md",
        origin: "Dense 15-degree family (classes {1,5,9}, ~526 lines each; \
                 3,136 paths vs the default's 160) for the δ-free construction-lines \
                 render — a new non-default arrangement, geometry-dominant; \
                 inherited: construction-lines machinery and the published \
                 dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 516,871 B / FNV 3c8075555c954ba1 \
               (4359613448780598177). Gate PASS (collapse no-op, δ-free family); \
               in-arrangement classes only (1,5,9). Determinism NOT recorded at \
               source — the r1/r2 fresh byte-identical pair at the worktree \
               binary is the determinism evidence. Byte-distinct from default and \
               max6.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-ssets-0-15-60-75-120",
        title: "Honeycomb construction-lines × size-5 in-arrangement S-set {0,15,60,75,120}",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --construction-classes \
                0,15,60,75,120 --decoration outline",
        provenance: "exp-construction-ssets — .scratch/exp-construction-ssets/REPORT.md",
        origin: "Size-5 in-arrangement S-set (classes {0,1,4,5,8}, no empty \
                 classes) for the δ-free construction-lines render — a new \
                 non-default arrangement; inherited: construction-lines machinery \
                 and the published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 367,977 B / FNV 9accd271921f9dd5 \
               (11154521762314558933). Gate PASS (collapse no-op, δ-free family); \
               size-5, 2,208 paths. Determinism NOT recorded at source — the r1/r2 \
               fresh byte-identical pair at the worktree binary is the determinism \
               evidence. Byte-identical to {0,15,30,60,75,120} (collision fully \
               explained — off-arrangement class 2 carries zero geometry; consumed \
               as a group, never two tabs).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-construction-overlays: the two construction-family pair rows
    // (.scratch/exp-construction-overlays/REPORT.md).
    ExpEntry {
        id: "exp-hc-construction-orbits",
        title: "Honeycomb construction-lines × vertex-orbits pair",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --vertex-orbits",
        provenance: "exp-construction-overlays — .scratch/exp-construction-overlays/REPORT.md",
        origin: "Composed a two-machinery pair (construction-lines × \
                 vertex-orbits) additively layered on the dodecagon-hexagram-honeycomb \
                 carrier — BOTH-VISIBLE (walls block byte-identical to construction-alone; \
                 orbits block byte-identical to vertex-orbits-alone); inherited: \
                 construction-lines machinery, vertex-orbits orbit overlay, and the \
                 published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 1,576,127 B / FNV 245ad66738061f84 \
               (2619641872079265668). Gate PASS (acceptance=PASS, collapse=CLEAN 0.0%, \
               degeneracy=PASS, neighbors δ=55/65 byte-identical); 1/1 fresh determinism \
               (C1-det-K2); δ-invariant (δ=75 ≡ δ=60, C3-delta75); byte-identical at \
               the worktree binary (r1/r2). No --decoration (working shape).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-construction-sym-overlay",
        title: "Honeycomb construction-lines × symmetry-overlay pair",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --symmetry-overlay",
        provenance: "exp-construction-overlays — .scratch/exp-construction-overlays/REPORT.md",
        origin: "Composed a two-machinery pair (construction-lines × \
                 symmetry-overlay) additively layered on the dodecagon-hexagram-honeycomb \
                 carrier — BOTH-VISIBLE (walls block byte-identical to construction-alone; \
                 symmetry-overlay block byte-identical to symmetry-overlay-alone); \
                 inherited: construction-lines machinery, symmetry-overlay machinery, \
                 and the published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×800: 1,820,952 B / FNV b375b7e11520df21 \
               (12931444082414247713). Gate PASS (acceptance=PASS, collapse=CLEAN 0.0%, \
               degeneracy=PASS, neighbors δ=55/65 byte-identical); 1/1 fresh determinism \
               (C1-det-K4). NOT δ-invariance-proven (no δ=75 re-run recorded — only \
               K2 carries C3-delta75; carry this caveat). No --decoration (working shape).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-construction-alpha: the bands-composition anchor
    // (.scratch/exp-construction-alpha/REPORT.md).
    ExpEntry {
        id: "exp-hc-bands-default",
        title: "Honeycomb construction-lines × strapwork-bands",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --strapwork-bands",
        provenance: "exp-construction-alpha — .scratch/exp-construction-alpha/REPORT.md",
        origin: "Composed a fill-style composition (construction-lines × \
                 strapwork-bands) — the ONLY bands render class on the honeycomb \
                 carrier (bands alone refuses by name: Eulerian precondition; \
                 7396 odd-degree vertices); distinct 3-tone face paint (~25× paths \
                 vs construction alone); inherited: construction-lines machinery, \
                 strapwork-bands machinery, and the published dodecagon-hexagram-honeycomb \
                 substrate.",
        note: "1200×1200: 452,232 B / FNV 30cfcb0ce716b1b6 \
               (3517253090276716982). Gate NOT RUN (pre-existing census record — no \
               gate in this census); 1/1 determinism at source (C-det-bands-default), \
               r1/r2 byte-identical fresh at the worktree binary; δ-free law extends \
               (δ=75 byte-identical). Canvas is 1200×1200, not the 1200×800 convention.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-construction-alpha: the bands-composition heavy siblings +
    // the repaint-mode sibling (.scratch/exp-construction-alpha/REPORT.md).
    ExpEntry {
        id: "exp-hc-bands-max6",
        title: "Honeycomb construction-lines × strapwork-bands, maximal size-6 S-set {0,45,75,105,120,165}",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --construction-classes \
                0,45,75,105,120,165 --strapwork-bands",
        provenance: "exp-construction-alpha — .scratch/exp-construction-alpha/REPORT.md",
        origin: "Composed a fill-style composition (construction-lines × \
                 strapwork-bands) with the maximal size-6 S-set \
                 {0,45,75,105,120,165} — the same bands render class as \
                 bands-default-S at the maximal class-set density (588,351 \
                 paths; the default-S row records 3,999); inherited: \
                 construction-lines machinery, strapwork-bands machinery, \
                 and the published dodecagon-hexagram-honeycomb substrate.",
        note: "1200×1200: 66,767,232 B / FNV 4f891dc8403f57ae \
               (5731144746714224558). HEAVY: 66.8 MB / 588,351 paths / \
               ~55–102 s wall at the worktree binary (54.65/101.61 s r1/r2, \
               r2 a system-load outlier; recon at the 91c1e39 binary measured \
               56.55/59.62 s) — 1 of 2 heavy bands rows; gate NOT RUN (pre-existing \
               census record — no gate in this census); r1/r2 byte-identical \
               fresh at the worktree binary. Canvas is 1200×1200, not the \
               1200×800 convention.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-bands-s3",
        title: "Honeycomb construction-lines × strapwork-bands, dense size-3 S-set {15,75,135}",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --construction-classes \
                15,75,135 --strapwork-bands",
        provenance: "exp-construction-alpha — .scratch/exp-construction-alpha/REPORT.md",
        origin: "Composed a fill-style composition (construction-lines × \
                 strapwork-bands) with the dense size-3 S-set \
                 {15,75,135} — the bands render class at a dense low-\
                 degree configuration; inherited: construction-lines \
                 machinery, strapwork-bands machinery, and the published \
                 dodecagon-hexagram-honeycomb substrate.",
        note: "1200×1200: 32,612,555 B / FNV a30c4406e81a0f19 \
               (11748840324357295897). HEAVY: 32.6 MB / 287,367 paths / \
               ~25 s wall at the worktree binary (24.72/25.31 s r1/r2; recon at \
               the 91c1e39 binary measured 27.14/27.25 s) — 2 of 2 heavy bands \
               rows; gate NOT RUN (pre-existing census record — no gate in this \
               census); r1/r2 byte-identical fresh at the worktree binary. \
               Canvas is 1200×1200, not the 1200×800 convention.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-bands-palette-invert",
        title: "Honeycomb construction-lines × strapwork-bands — palette invert",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--strapwork 60 --construction-lines --strapwork-bands \
                --palette invert",
        provenance: "exp-construction-alpha — .scratch/exp-construction-alpha/REPORT.md",
        origin: "Composed a repaint-mode composition (construction-lines × \
                 strapwork-bands × --palette invert) — an arm-swap palette \
                 repaint of the same 3-tone faces (classic face0 rgb(42,82,132) \
                 → invert rgb(198,138,61)) over the bands carrier; the only \
                 creative content over row 12 is the repaint mode; honest \
                 alternative reading (a); inherited: strapwork-bands \
                 machinery + palette machinery (M249) and the published \
                 dodecagon-hexagram-honeycomb substrate.",
        note: "1200×1200: 453,617 B / FNV 085d0901983bf331 \
               (602647827591197489). Repaint-only, not a new geometry class: \
               same geometry/paths (3,999)/faces (2692/1307/1)/data-deco as \
               bands-default-S, +1,385 B; ordering constraint (bands-default-S \
               first) satisfied by table order — batch-2 exp-hc-bands-default sits \
               above this row in the curated table; LOW priority; never promote \
               above row 12. Gate NOT RUN (pre-existing \
               census record — no gate in this census); r1/r2 byte-identical \
               fresh at the worktree binary. Canvas is 1200×1200, not the \
               1200×800 convention.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- batch-4: ih dual-overlay postings — the M257 centroid-dual
    // overlay over the 81 isohedral cards (.scratch/dual-overlay-impl/REPORT.md §4).
    ExpEntry {
        id: "exp-ih1-dual-overlay",
        title: "IH1-p1 hexagon dual+primal overlay (M257 --dual-overlay)",
        tiling: "ih1-p1-hexagon",
        flags: "--dual-overlay",
        provenance: "exp-dual-overlay-ih — .scratch/dual-overlay-impl/REPORT.md",
        origin: "Composed a dual+primal view of the published \
                 ih1-p1-hexagon substrate via M257 --dual-overlay \
                 machinery (centroid dual over the 81 ih cards) — class (b) \
                 composition; inherited: M257 dual-overlay machinery \
                 (dual_cells ih arm) + the published ih1-p1-hexagon substrate.",
        note: "400×400: 387,105 B / FNV 4447aea174887fee \
               (4920093126393626606). stdout: 367 primal, +724 dual \
               (IH_PILOT_PINS (367, 724)). r1/r2 byte-identical fresh \
               at the worktree binary. Cross-base parity vs M257 golden: \
               387,105 B / FNV 4920093126393626606 (test-pinned \
               dual_overlay_on_state_goldens_ih1_ih27, L6957; \
               .scratch/dual-overlay-impl/REPORT.md §4) — MATCH at this base. \
               Two-group contract (<g id=\"primal\"> then <g id=\"dual\">). \
               Gate NOT RUN (no gate recorded in this census); det recorded \
               fresh at the worktree binary.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ih27-dual-overlay",
        title: "IH27-pgg pentagon dual+primal overlay (M257 --dual-overlay)",
        tiling: "ih27-pgg-pentagon",
        flags: "--dual-overlay",
        provenance: "exp-dual-overlay-ih — .scratch/dual-overlay-impl/REPORT.md",
        origin: "Composed a dual+primal view of the published \
                 ih27-pgg-pentagon substrate via M257 --dual-overlay \
                 machinery (centroid dual over the 81 ih cards) — class (b) \
                 composition; inherited: M257 dual-overlay machinery \
                 (dual_cells ih arm) + the published ih27-pgg-pentagon substrate.",
        note: "400×400: 563,466 B / FNV 4576e4f1f33f9f16 \
               (5005439763688169238). stdout: 676 primal, +937 dual \
               (IH_PILOT_PINS (676, 937)). r1/r2 byte-identical fresh \
               at the worktree binary. Cross-base parity vs M257 golden: \
               563,466 B / FNV 5005439763688169238 (test-pinned \
               dual_overlay_on_state_goldens_ih1_ih27, L6957; \
               .scratch/dual-overlay-impl/REPORT.md §4) — MATCH at this base. \
               Two-group contract (<g id=\"primal\"> then <g id=\"dual\">). \
               Gate NOT RUN (no gate recorded in this census); det recorded \
               fresh at the worktree binary.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ih77-dual-overlay",
        title: "IH77-p6m triangle dual+primal overlay (M257 --dual-overlay)",
        tiling: "ih77-p6m-triangle",
        flags: "--dual-overlay",
        provenance: "exp-dual-overlay-ih — .scratch/dual-overlay-impl/REPORT.md",
        origin: "Composed a dual+primal view of the published \
                 ih77-p6m-triangle substrate via M257 --dual-overlay \
                 machinery (centroid dual over the 81 ih cards) — class (b) \
                 composition; inherited: M257 dual-overlay machinery \
                 (dual_cells ih arm) + the published ih77-p6m-triangle substrate.",
        note: "400×400: 394,183 B / FNV 1a3911a0d9f70ca4 \
               (1889560901207919780). stdout: 1560 primal, +743 dual \
               (IH_PILOT_PINS (1560, 743)). r1/r2 byte-identical fresh \
               at the worktree binary. Cross-base parity vs M257 supplementary \
               golden: 394,183 B / FNV 1889560901207919780 (REPORT.md §4 — \
               supplementary, report-only, NOT test-pinned: no byte-pin test, \
               tile counts only in IH_PILOT_PINS) — MATCH at this base. \
               Two-group contract (<g id=\"primal\"> then <g id=\"dual\">). \
               Gate NOT RUN (no gate recorded in this census); det recorded \
               fresh at the worktree binary.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ih10-dual-overlay",
        title: "IH10-p3 hexagon dual+primal overlay (M257 --dual-overlay)",
        tiling: "ih10-p3-hexagon",
        flags: "--dual-overlay",
        provenance: "exp-dual-overlay-ih — .scratch/dual-overlay-impl/REPORT.md",
        origin: "Composed a dual+primal view of the published \
                 ih10-p3-hexagon substrate via M257 --dual-overlay \
                 machinery (centroid dual over the 81 ih cards) — class (b) \
                 composition; inherited: M257 dual-overlay machinery \
                 (dual_cells ih arm) + the published ih10-p3-hexagon substrate.",
        note: "400×400: 229,090 B / FNV f38d496ccacc0267 \
               (17549764054540354151). stdout: 187 primal, +350 dual \
               (stdout-verified, no IH_PILOT_PINS entry). r1/r2 byte-identical \
               fresh at the worktree binary — first byte-pins for ih10 \
               (capability evidence: 10/81, first-third hexagon band). No prior \
               byte pin (M257 pilots were ih1/ih27/ih77 only). Two-group \
               contract (<g id=\"primal\"> then <g id=\"dual\">). Gate NOT RUN \
               (no gate recorded in this census); det recorded fresh at the \
               worktree binary.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ih45-dual-overlay",
        title: "IH45-cm quadrilateral dual+primal overlay (M257 --dual-overlay)",
        tiling: "ih45-cm-quadrilateral",
        flags: "--dual-overlay",
        provenance: "exp-dual-overlay-ih — .scratch/dual-overlay-impl/REPORT.md",
        origin: "Composed a dual+primal view of the published \
                 ih45-cm-quadrilateral substrate via M257 --dual-overlay \
                 machinery (centroid dual over the 81 ih cards) — class (b) \
                 composition; inherited: M257 dual-overlay machinery \
                 (dual_cells ih arm) + the published ih45-cm-quadrilateral substrate.",
        note: "400×400: 246,745 B / FNV 50b1bd8e3f2f1d84 \
               (5814637012555079044). stdout: 484 primal, +441 dual \
               (stdout-verified, no IH_PILOT_PINS entry). r1/r2 byte-identical \
               fresh at the worktree binary — first byte-pins for ih45 \
               (capability evidence: 45/81, mid-range quadrilateral). No prior \
               byte pin (M257 pilots were ih1/ih27/ih77 only). Two-group \
               contract (<g id=\"primal\"> then <g id=\"dual\">). Gate NOT RUN \
               (no gate recorded in this census); det recorded fresh at the \
               worktree binary.",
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

    /// This surface's OWN count assert: the pane lists exactly 20
    /// curated entries with these stable ids, in this order. Separate
    /// from — and never merged into — the built-ins census. Updated
    /// at every posting/drop micro-landing.
    #[test]
    fn entry_count_and_ids() {
        assert_eq!(entries().len(), 25);
        let ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        assert_eq!(
            ids,
            vec![
                "exp-hc-weave-star26",
                "exp-hc-weave-plain26",
                "exp-hc-ang75-star26",
                "exp-hc-ang75-plain26",
                "exp-penrose-motif22e-orbits",
                "exp-armchair-mw-insets-orbits",
                "exp-hc-constr-triple",
                "exp-hc-iwp-triple",
                "exp-hc-iws-triple",
                "exp-hat-hl-outline-orbits",
                "exp-ih1-so-marks-orbits",
                "exp-hc-ssets-max6",
                "exp-hc-ssets-15-75-135",
                "exp-hc-ssets-0-15-60-75-120",
                "exp-hc-construction-orbits",
                "exp-hc-construction-sym-overlay",
                "exp-hc-bands-default",
                "exp-hc-bands-max6",
                "exp-hc-bands-s3",
                "exp-hc-bands-palette-invert",
                "exp-ih1-dual-overlay",
                "exp-ih27-dual-overlay",
                "exp-ih77-dual-overlay",
                "exp-ih10-dual-overlay",
                "exp-ih45-dual-overlay",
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

    /// The pane parser understands EVERY posted entry's flags: all 25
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

    /// Verify-pair (i) — palette: `exp-hc-bands-default` vs
    /// `exp-hc-bands-palette-invert` share the base tiling, the bands
    /// mode and the δ; ONLY the palette differs, and the parsed pane
    /// state + captions must say so (param state, never pixels).
    #[test]
    fn pane_flags_palette_pair_distinct() {
        let id = |s: &str| {
            entries()
                .iter()
                .find(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        let base = parse_pane_flags(id("exp-hc-bands-default").flags).unwrap();
        let invert = parse_pane_flags(id("exp-hc-bands-palette-invert").flags).unwrap();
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

    /// Verify-pair (ii) — δ: `exp-hc-weave-star26` vs
    /// `exp-hc-ang75-star26` (and the plain26 twins) differ ONLY in
    /// the contact angle; the parsed state records 60 vs 75 and the
    /// captions name the export-only angle.
    #[test]
    fn pane_flags_delta_pair_distinct() {
        let id = |s: &str| {
            entries()
                .iter()
                .find(|e| e.id == s)
                .unwrap_or_else(|| panic!("{s} posted"))
        };
        for (lo_s, hi_s) in [
            ("exp-hc-weave-star26", "exp-hc-ang75-star26"),
            ("exp-hc-weave-plain26", "exp-hc-ang75-plain26"),
        ] {
            let lo = parse_pane_flags(id(lo_s).flags).unwrap();
            let hi = parse_pane_flags(id(hi_s).flags).unwrap();
            assert_eq!(lo.strapwork, Some(60.0), "{lo_s}");
            assert_eq!(hi.strapwork, Some(75.0), "{hi_s}");
            // Same everything else: strip the angle and compare.
            let mut lo2 = lo.clone();
            let mut hi2 = hi.clone();
            lo2.strapwork = None;
            hi2.strapwork = None;
            assert_eq!(lo2, hi2, "{lo_s} vs {hi_s}: only δ differs");
            // The weave entries carry no bands mode: the angle is
            // consumed by the delta-driven wall-map arms on the GUI
            // canvas, and remains export-only context on the TUI.
            assert!(
                lo.canvas_applied(PaneSurface::Gui)
                    .iter()
                    .any(|c| c == "strapwork 60°"),
                "{lo_s}: Gui must name the applied angle: {:?}",
                lo.canvas_applied(PaneSurface::Gui)
            );
            for s in [PaneSurface::Tui] {
                assert!(
                    lo.export_only(s)
                        .iter()
                        .any(|c| c == "strapwork 60°"),
                    "{lo_s}: {s:?} must name the export-only angle: {:?}",
                    lo.export_only(s)
                );
            }
        }
    }

    /// Verify-pair (iii) — distinctness: the three same-base
    /// construction entries (`exp-hc-constr-triple`,
    /// `exp-hc-construction-orbits`, `exp-hc-construction-sym-overlay`)
    /// carry three flag sets, so three caption pairs — the pane must
    /// never present them identically (their M263-era export pins are
    /// byte-distinct: 2,022,483 / 1,576,127 / 1,820,952 B).
    #[test]
    fn pane_flags_construction_trio_caption_distinct() {
        let ids = [
            "exp-hc-constr-triple",
            "exp-hc-construction-orbits",
            "exp-hc-construction-sym-overlay",
        ];
        let mut captions = Vec::new();
        for s in ids {
            let e = entries().iter().find(|e| e.id == s).unwrap();
            let pf = parse_pane_flags(e.flags).unwrap();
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
