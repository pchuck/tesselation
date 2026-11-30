//! The curated EXPERIMENTAL entry table backing the TUI's trailing
//! experimental pane (user directive 2026-11-28: "for really
//! unproven/unconventional patterns … create an 'experimental' tab
//! where new designs are linked for review").
//!
//! This is a **separate surface**, not a registry change: the built-ins
//! census (247 tilings / 342 tab memberships, per-tab counts, survival,
//! secondaries, color modes) and the CLI flags census (30) are
//! untouched — the pane adds no [`tess_core::category::TilingCategory`],
//! no card to `tess-core`'s browse model, and no CLI flag. (Distinct
//! from the registry's own `TilingCategory::Experimental` tab, M254 — a
//! category whose members are registered built-ins, first resident
//! `rosette-transform-penrose`; this pane lists unregistered design
//! configurations and shares only the name.)
//!
//! Each entry is a *design configuration*: an existing registered tiling
//! id plus the exact shipped export flags that draw it, with provenance
//! to the measurement report under `.scratch/` that produced it. The user is
//! the visual evaluator; the orchestrator promotes a well-reviewed
//! entry to a real M-landing or drops it.
//!
//! The entries are pinned by [`entry_count_and_ids`] (this surface's
//! OWN count assert — deliberately separate from the built-ins census
//! asserts, the M228/22e lesson) and smoke-rendered through the real
//! export path by `app_ui`'s per-entry render-smoke test.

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
    /// One line on why this is experimental / what is unproven.
    pub note: &'static str,
    /// Always [`EXPERIMENTAL_STATUS`] initially.
    pub status: &'static str,
}

/// The curated seed set (10 entries), grouped by source experiment.
/// Measurement values quoted in the notes are the cited reports'
/// numbers at their capture size; the gallery renders
/// (`.scratch/experimental-tab/gallery/`) are reference renders, not
/// pins.
pub const ENTRIES: &[ExpEntry] = &[
    // --- exp-bands: the M245 `--strapwork-bands` render on the
    // girih star-cross carrier (`.scratch/exp-bands/REPORT.md`).
    ExpEntry {
        id: "exp-sc-bands-45",
        title: "Girih star-cross bands δ=45",
        tiling: "girih-star-cross",
        flags: "--scale 2.0 --strapwork 45 --strapwork-bands",
        provenance: "exp-bands — .scratch/exp-bands/REPORT.md",
        note: "Full-bodied strapwork bands at δ=45: 225,159 B in the \
               exp-bands δ grid, non-degenerate. The M245 fill render \
               at this angle is unreviewed as a design.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-sc-bands-75",
        title: "Girih star-cross bands δ=75",
        tiling: "girih-star-cross",
        flags: "--scale 2.0 --strapwork 75 --strapwork-bands",
        provenance: "exp-bands — .scratch/exp-bands/REPORT.md",
        note: "Thin-angle bands: 17,945 B at δ=75 in the exp-bands δ \
               grid (the sparse 18–20 KB tier at 75–80). Render is \
               valid but the fine weave is unproven aesthetically.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-dip: the honeycomb interstitial-weave defaults on the
    // δ=60 capture (`.scratch/exp-dip/REPORT.md`).
    ExpEntry {
        id: "exp-hc-weave-star26",
        title: "Honeycomb interstitial weave star:26",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 60 --decoration outline \
                --interstitial-weave star:26",
        provenance: "exp-dip — .scratch/exp-dip/REPORT.md",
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
        note: "exp-dip's collapse-validated plain default: 18,942,550 B \
               at 1200×800. Same δ=60 collapse warning as the star \
               sibling.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-angle: the strapwork-angle trilogy's headline pair and
    // the δ=75 per-family primaries (`.scratch/exp-angle/REPORT.md`).
    ExpEntry {
        id: "exp-hc-ang60",
        title: "Honeycomb medallion weave δ=60 (collapsed)",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 60 --decoration outline",
        provenance: "exp-angle — .scratch/exp-angle/REPORT.md",
        note: "Headline pair vs δ=75. MEASURED collapsed: total points \
               −29.3%/−26.4% against its δ-neighbours. Seeded so the \
               user can judge the collapse's authenticity; not a \
               candidate default.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-ang75",
        title: "Honeycomb medallion weave δ=75",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 75 --decoration outline",
        provenance: "exp-angle — .scratch/exp-angle/REPORT.md",
        note: "exp-angle's per-setting primary across all three weave \
               settings: non-collapsed, stable window 65–85, minimal \
               bytes in window (10,575,714 B / 132,268 pts).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-hc-ang75-star26",
        title: "Honeycomb weave star:26 at δ=75",
        tiling: "dodecagon-hexagram-honeycomb",
        flags: "--medallion-weave --strapwork 75 --decoration outline \
                --interstitial-weave star:26",
        provenance: "exp-angle — .scratch/exp-angle/REPORT.md",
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
        note: "The plain:26 family's primary candidate: 21,268,760 B / \
               262,816 pts, non-collapsed in the 65–85 stable window. \
               Densist entry here — render cost is part of what is \
               unproven.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-interlace-angle: the two-peak interlace finding
    // (`.scratch/exp-interlace-angle/REPORT.md`).
    ExpEntry {
        id: "exp-w85-interlace-60",
        title: "Girih W85 interlace δ=60",
        tiling: "girih-w85",
        flags: "--strapwork 60 --decoration interlace",
        provenance: "exp-interlace-angle — \
                     .scratch/exp-interlace-angle/REPORT.md",
        note: "The angle-stable acceptor of the two-peak finding: \
               girih-w85 accepts plain interlace at 9/9 probed angles \
               (58,131 B at δ=60, 1200×800). The fused look is \
               unconventional and never reviewed.",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-square-interlace-45",
        title: "Square interlace δ=45",
        tiling: "square",
        flags: "--strapwork 45 --decoration interlace",
        provenance: "exp-interlace-angle — \
                     .scratch/exp-interlace-angle/REPORT.md",
        note: "The 45° square-family interlace accept (536,699 B at \
               1200×800): the 45° wall map renders identically across \
               the square-lattice family cards. 45° interlace on a \
               plain grid is unproven as a design.",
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
/// what [`crate::export`] takes (the subcommand token stripped, as
/// in `main`'s dispatch). Consumed by the render-smoke test
/// (`app_ui::tests::experimental_entries_export_smoke`); the gallery
/// driver runs the same tokens through the CLI, so it is not wired
/// into the binary's UI path.
#[allow(dead_code)] // smoke-test-only helper, pinned by export_args_shape
pub fn export_args(e: &ExpEntry) -> Vec<String> {
    let mut args = vec!["--tiling".to_string(), e.tiling.to_string()];
    args.extend(e.flags.split_whitespace().map(str::to_string));
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This surface's OWN count assert: the pane lists exactly 10
    /// curated entries with these stable ids, in this order. Separate
    /// from — and never merged into — the built-ins census.
    #[test]
    fn entry_count_and_ids() {
        assert_eq!(entries().len(), 10);
        let ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        assert_eq!(
            ids,
            vec![
                "exp-sc-bands-45",
                "exp-sc-bands-75",
                "exp-hc-weave-star26",
                "exp-hc-weave-plain26",
                "exp-hc-ang60",
                "exp-hc-ang75",
                "exp-hc-ang75-star26",
                "exp-hc-ang75-plain26",
                "exp-w85-interlace-60",
                "exp-square-interlace-45",
            ]
        );
    }

    /// No entry without provenance: every entry cites a `.scratch/`
    /// measurement report, carries the one initial status, has a
    /// non-empty note, flags and title, and stable unique ids.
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
        }
        let mut ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), entries().len(), "entry ids must be unique");
    }

    /// Every entry renders on a registered built-in tiling: the pane
    /// is a listing of configs of shipped cards, never of invented
    /// tiling ids (which would silently miss the registry).
    #[test]
    fn every_entry_tiling_is_registered() {
        let registry = tess_tilings::registry();
        for e in entries() {
            assert!(
                registry.get(e.tiling).is_some(),
                "entry {} names unregistered tiling {}",
                e.id,
                e.tiling
            );
        }
    }

    /// The export-args builder produces what [`crate::export`]
    /// consumes (subcommand token stripped): `--tiling <id>` first,
    /// then the flag tokens in order (values with no whitespace, as
    /// in the cited captures).
    #[test]
    fn export_args_shape() {
        let e = &entries()[0];
        assert_eq!(e.id, "exp-sc-bands-45");
        assert_eq!(
            export_args(e),
            vec![
                "--tiling",
                "girih-star-cross",
                "--scale",
                "2.0",
                "--strapwork",
                "45",
                "--strapwork-bands",
            ]
        );
        assert_eq!(
            command_line(e),
            "tess-tui export --tiling girih-star-cross --scale 2.0 \
             --strapwork 45 --strapwork-bands"
        );
    }
}
