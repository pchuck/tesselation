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
//! census (247 tilings / 342 tab memberships, per-tab counts, survival,
//! secondaries, color modes) and the CLI flags census (30) are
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

/// The curated surface (7 entries, all class-(b) compositions per the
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

    /// This surface's OWN count assert: the pane lists exactly 7
    /// curated entries with these stable ids, in this order. Separate
    /// from — and never merged into — the built-ins census. Updated
    /// at every posting/drop micro-landing.
    #[test]
    fn entry_count_and_ids() {
        assert_eq!(entries().len(), 7);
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
}
