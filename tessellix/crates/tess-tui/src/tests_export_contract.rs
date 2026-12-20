// ---------------------------------------------------------------------------
// USAGE.md export-section contract pins (audit IX doc-vs-code made permanent).
// ---------------------------------------------------------------------------
//
// Same discipline as tests_explore_contract: doc claims are extracted from
// docs/USAGE.md — zero-or-one match per anchor, failures naming the file +
// line + claim — and compared against the live parse layer, the SVG writer
// and the tile-budget constant. No CLI process spawn, no interactive TUI;
// purely test-only. Deliberately NOT pinned here:
//   - exact tile counts in the taylor-socolar examples (example-specific
//     narrative, not a contract claim)
//
// `--band-w` "requires `--decoration` or `--strapwork-bands`" IS pinned
// (usage_band_w_requires_carrier_matches_doc): the doc claim and the
// enforcement are asserted together — parse_export errors with a named parse
// error when `--band-w` is given without either carrier.

use super::{export, parse_export};
use tess_core::strapwork::Decoration;
use tess_core::view::ColorMode;
use tess_tilings::lattice::MAX_TILES;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn usage_doc() -> String {
    // Baked into the binary at compile time (include_str!) — the doc and the
    // compiled pins share one commit; a docs/USAGE.md change forces a
    // recompile, closing the mid-suite doc/binary race window.
    include_str!("../../../docs/USAGE.md").to_string()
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

/// 1-based line number of the anchor at `pos`.
fn anchor_line(text: &str, pos: usize) -> usize {
    text[..pos].chars().filter(|&c| c == '\n').count() + 1
}

/// Whitespace-normalized single line containing `pos`.
fn line_region(text: &str, pos: usize) -> String {
    let start = text[..pos].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let end = text[pos..].find('\n').map(|i| pos + i).unwrap_or(text.len());
    text[start..end]
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .collect()
}

/// The parsed digit run immediately following `marker` on `line`.
fn digits_after(line: &str, marker: &str, what: &str) -> usize {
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
    digits.parse().unwrap_or_else(|_| panic!("{what}: no digit after {marker:?}"))
}

/// The (line number, whitespace-normalized line) of a unique anchor,
/// with a failure message naming the file + line + claim.
fn anchor_line_for(text: &str, anchor: &str, claim: &str) -> (usize, String) {
    let pos = unique_anchor(text, anchor, &format!("docs/USAGE.md: {claim}"));
    (anchor_line(text, pos), line_region(text, pos))
}

/// Split a table line into trimmed cells; cells[1] = flag, cells[2] =
/// default, cells[3] = meaning (cells[0] is the empty leading cell).
fn table_cells(line: &str, what: &str) -> Vec<String> {
    let cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
    assert!(
        cells.len() >= 4,
        "{what}: expected flag|default|meaning in {line:?}"
    );
    cells
}

/// Resolve a table-row anchor and return (line_no, line, cells).
fn export_table_row(
    text: &str,
    anchor: &str,
    claim: &str,
) -> (usize, String, Vec<String>) {
    let (line_no, line) = anchor_line_for(text, anchor, claim);
    let cells = table_cells(&line, &format!("docs/USAGE.md line {line_no} ({claim})"));
    (line_no, line, cells)
}

/// Extract flag names from a flag cell: "`--width` / `--height`" →
/// ["--width", "--height"]; "`--out`, `-o`" → ["--out", "-o"].
fn flag_names(cell: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for part in cell.split(['/', ',']) {
        let part = part.trim().trim_start_matches('`').trim_end_matches('`').trim();
        if part.is_empty() {
            continue;
        }
        let word = part.split_whitespace().next().unwrap();
        if word.starts_with("--") || word == "-o" {
            out.push(word);
        }
    }
    out
}

/// A unique temp SVG path (per test tag), removed on success by the caller.
fn temp_svg(tag: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("tess_tui_export_contract_{tag}_{}.svg", std::process::id()))
}

/// The background rect attributes from a rendered SVG (world units).
fn background_rect(svg: &str) -> (f64, f64, f64, f64) {
    let i = svg.find("<rect ").unwrap_or_else(|| panic!("SVG has no <rect>: {svg}"));
    let rest = &svg[i..];
    let end = rest.find("/>").unwrap_or(rest.len());
    let tag = &rest[..end];
    let get = |key: &str| -> f64 {
        let needle = format!("{key}=\"");
        let j = tag.find(&needle).unwrap_or_else(|| {
            panic!("rect attribute {key}=\" missing in {tag}")
        });
        let after = &tag[j + needle.len()..];
        let e = after.find('"').expect("rect attribute truncated");
        after[..e].parse().unwrap_or_else(|_| panic!("rect attribute {key} not numeric: {tag}"))
    };
    (get("x"), get("y"), get("width"), get("height"))
}

/// Every numeric-looking token in the SVG parses as a finite f64,
/// and no NaN/inf literal appears anywhere in the document.
fn all_tokens_finite(svg: &str) -> bool {
    if svg.contains("NaN") || svg.contains("inf") {
        return false;
    }
    let mut tok = String::new();
    let check = |t: &str| -> bool {
        if t.chars().any(|c| c.is_ascii_digit()) {
            match t.parse::<f64>() {
                Ok(f) => f.is_finite(),
                Err(_) => false,
            }
        } else {
            true
        }
    };
    for c in svg.chars() {
        if c.is_ascii_digit() || c == '.' || c == '-' || c == '+' || c == 'e' || c == 'E' {
            tok.push(c);
        } else {
            if !tok.is_empty() && !check(&tok) {
                return false;
            }
            tok.clear();
        }
    }
    if !tok.is_empty() && !check(&tok) {
        return false;
    }
    true
}

// ---- flag set -------------------------------------------------------

/// The export table documents exactly the flags the parse layer accepts;
/// every documented flag parses; an unknown option errors.
#[test]
fn usage_export_flag_set_matches_code() {
    let doc = usage_doc();
    let rows = [
        ("tiling id, see `list` |", "--tiling"),
        ("absolute-geometry card render route", "--abs"),
        ("SVG canvas size in px", "--width"),
        ("uniform scale", "--scale"),
        ("rotation in degrees", "--rotation"),
        ("center the view at world", "--center"),
        ("override a tiling parameter", "--param"),
        ("| `--mode` | pattern |", "--mode"),
        ("Hankin PIC strapwork walls", "--strapwork"),
        ("Islamic parquet deformation", "--deform"),
        ("ornamentation style", "--decoration"),
        ("band width in world units", "--band-w"),
        ("medallion third layer", "--medallion-weave"),
        ("monster medallion figure", "--motif"),
        ("declared interstitial secondary layer", "--interstitial-weave"),
        ("construction-line render (islamic expansion, phase 2)", "--construction-lines"),
        ("orientation-class set of the", "--construction-classes"),
        ("supertile-member tiles", "--highlight-supertiles"),
        ("enantiomorph", "--mirror"),
        ("centroid dual", "--dual-overlay"),
        ("certified wallpaper-group symmetry elements", "--symmetry-overlay"),
        ("two vertex-figure-class orbits", "--vertex-orbits"),
        ("lightened accent of their own mode color", "--highlight-reflected"),
        ("large tile of an aperiodic family", "--large-tile-outline"),
        ("copy across that edge", "--tile-marks"),
        ("prototile-inset overlay for the 17 shaped", "--prototile-insets"),
        ("strap-line render style", "--strap-lines"),
        ("the verdict annotated honestly", "--strapwork-bands"),
        ("role→color taxonomy", "--palette"),
        ("θ_e contact-angle freedom on the two-point carriers", "--two-point-theta"),
        ("split-δ freedom as a fraction of the carrier's class-0 edge", "--two-point-delta"),
        ("per-class motif-angle offsets in degrees, comma-separated", "--motif-offset"),
        ("output SVG file", "--out"),
    ];
    let mut documented: Vec<String> = Vec::new();
    for (anchor, _flag) in rows {
        let (line_no, _line, cells) =
            export_table_row(&doc, anchor, "docs/USAGE.md: export flag-set pin");
        let found = flag_names(&cells[1]);
        assert!(
            !found.is_empty(),
            "docs/USAGE.md line {line_no} (flag set): no flag name in cells[1] {:?}",
            cells[1]
        );
        documented.extend(found.into_iter().map(|s| s.to_string()));
    }
    let expected: &[&str] = &[
        "--tiling", "--width", "--height", "--scale", "--rotation", "--center",
        "--param", "--mode", "--strapwork", "--deform", "--decoration",
        "--band-w", "--medallion-weave", "--motif", "--highlight-supertiles", "--mirror",
        "--dual-overlay", "--symmetry-overlay", "--vertex-orbits",
        "--highlight-reflected", "--large-tile-outline", "--tile-marks",
        "--prototile-insets", "--strapwork-bands", "--palette", "--interstitial-weave",
        "--construction-lines", "--construction-classes",
        "--two-point-theta", "--two-point-delta", "--motif-offset",
        "--strap-lines", "--abs", "--out", "-o",
    ];
    for flag in expected {
        assert!(
            documented.iter().any(|f| f == flag),
            "docs/USAGE.md: flag {flag:?} missing from the documented set {documented:?}"
        );
    }
    assert_eq!(
        documented.len(),
        expected.len(),
        "docs/USAGE.md: documented flags must match exactly (documented {documented:?} vs expected {expected:?})"
    );

    // Unknown options are named parse errors.
    for other in ["--bogus", "--bogus-two"] {
        let err = parse_export(&args(&["--tiling", "square", other])).unwrap_err();
        assert!(
            err.contains("unknown option"),
            "docs/USAGE.md: unknown option must be a named parse error, got {err:?}"
        );
    }

    // Every documented flag parses successfully (values chosen valid).
    let cases: Vec<(&[&str], &str)> = vec![
        (&["--tiling", "square", "--width", "400", "--height", "300"], "--width/--height"),
        (&["--tiling", "square", "--scale", "2.0"], "--scale"),
        (&["--tiling", "square", "--rotation", "45"], "--rotation"),
        (&["--tiling", "square", "--center", "1,2"], "--center"),
        (&["--tiling", "square", "--param", "scale=2.0"], "--param"),
        (&["--tiling", "square", "--mode", "pattern"], "--mode"),
        (&["--tiling", "square", "--strapwork", "45"], "--strapwork"),
        (&["--tiling", "square", "--deform", "sine", "60", "15", "1"], "--deform"),
        (&["--tiling", "square", "--strapwork", "45", "--decoration", "fill"], "--decoration"),
        (&["--tiling", "square", "--band-w", "0.2", "--strapwork", "45", "--decoration", "fill"], "--band-w"),
        (&["--tiling", "square", "--strapwork", "45", "--medallion-weave"], "--medallion-weave"),
        (&["--tiling", "penrose", "--strapwork", "36", "--motif", "22e"], "--motif"),
        (&["--tiling", "penrose", "--strapwork", "36", "--motif", "aa"], "--motif aa"),
        (
            &[
                "--tiling",
                "dodecagon-hexagram-honeycomb",
                "--strapwork",
                "60",
                "--medallion-weave",
                "--interstitial-weave",
                "star:45",
            ],
            "--interstitial-weave",
        ),
        (
            &[
                "--tiling",
                "dodecagon-hexagram-honeycomb",
                "--strapwork",
                "60",
                "--construction-lines",
            ],
            "--construction-lines",
        ),
        (
            &[
                "--tiling",
                "dodecagon-hexagram-honeycomb",
                "--strapwork",
                "60",
                "--construction-lines",
                "--construction-classes",
                "0,60,120",
            ],
            "--construction-classes",
        ),
        (&["--tiling", "square", "--highlight-supertiles"], "--highlight-supertiles"),
        (&["--tiling", "square", "--mirror"], "--mirror"),
        (&["--tiling", "square", "--dual-overlay"], "--dual-overlay"),
        (&["--tiling", "square", "--symmetry-overlay"], "--symmetry-overlay"),
        (&["--tiling", "square", "--vertex-orbits"], "--vertex-orbits"),
        (&["--tiling", "hat", "--highlight-reflected"], "--highlight-reflected"),
        (&["--tiling", "hat", "--large-tile-outline"], "--large-tile-outline"),
        (&["--tiling", "ih1-p1-hexagon", "--tile-marks"], "--tile-marks"),
        (&["--tiling", "hat", "--prototile-insets"], "--prototile-insets"),
        (&["--tiling", "square", "--strap-lines"], "--strap-lines"),
        (
            &[
                "--tiling",
                "hexagram",
                "--strapwork",
                "60",
                "--strapwork-bands",
            ],
            "--strapwork-bands",
        ),
        (
            &[
                "--tiling",
                "hexagram",
                "--strapwork",
                "60",
                "--strapwork-bands",
                "--palette",
                "invert",
            ],
            "--palette",
        ),
        (
            &["--tiling", "hankin-square-two-point", "--two-point-theta", "38", "--two-point-delta", "0.25"],
            "--two-point-theta/--two-point-delta",
        ),
        (&["--tiling", "hankin-4-8-8-motifs", "--motif-offset", "5,-5"], "--motif-offset"),
        (&["--tiling", "square", "--out", "a.svg"], "--out"),
        (&["--tiling", "square", "-o", "b.svg"], "-o"),
        (&["--abs", "sphere-33"], "--abs"),
    ];
    for (argv, what) in cases {
        parse_export(&args(argv))
            .unwrap_or_else(|e| panic!("docs/USAGE.md: documented flag {what} must parse: {e}"));
    }

    // The --abs row's carry contract: only --out rides; every other
    // flag (including --tiling) is a named parse refusal, and an
    // empty card id is named at parse time. Values are valid so the
    // refusal under test is the carry audit, not a value parse error.
    for (extra, flag) in [
        (["--tiling", "square"], "--tiling"),
        (["--strapwork", "45"], "--strapwork"),
        (["--palette", "invert"], "--palette"),
    ] {
        let mut argv: Vec<&str> = vec!["--abs", "sphere-33"];
        argv.extend_from_slice(&extra);
        let err = parse_export(&args(&argv)).unwrap_err();
        assert!(
            err.contains("--abs renders carry only --out"),
            "docs/USAGE.md: {flag} with --abs must be a named refusal, got {err:?}"
        );
    }
    let err = parse_export(&args(&["--abs", "sphere-33", "-o", "a.svg"])).unwrap();
    assert_eq!(err.abs_card.as_deref(), Some("sphere-33"));
    let err = parse_export(&args(&["--abs", ""])).unwrap_err();
    assert!(
        err.contains("--abs requires a card id"),
        "docs/USAGE.md: empty --abs id must be a named parse error, got {err:?}"
    );

    // --band-w WITHOUT a carrier (--decoration or --strapwork-bands)
    // is a named parse error (the doc's "requires" requirement); it is
    // not silently accepted.
    let err = parse_export(&args(&["--tiling", "square", "--band-w", "0.2"])).unwrap_err();
    assert!(
        err.contains("--band-w requires --decoration"),
        "docs/USAGE.md: --band-w without a carrier must be a named parse error, got {err:?}"
    );

    // --highlight-supertiles, --mirror, --dual-overlay and
    // --symmetry-overlay are documented as mutually exclusive with
    // --decoration (the decoration replaces the tiling render); each
    // must be a named parse error, not a silent no-op.
    for flag in [
        "--highlight-supertiles",
        "--mirror",
        "--dual-overlay",
        "--symmetry-overlay",
        "--vertex-orbits",
        "--highlight-reflected",
        "--large-tile-outline",
        "--tile-marks",
        "--strap-lines",
        "--strapwork-bands",
    ] {
        let err = parse_export(&args(&[
            "--tiling", "square", "--strapwork", "45", "--decoration", "fill", flag,
        ]))
        .unwrap_err();
        assert!(
            err.contains(flag),
            "docs/USAGE.md: {flag} with --decoration must be a named parse error, got {err:?}"
        );
        assert!(
            err.contains("--decoration"),
            "docs/USAGE.md: {flag} with --decoration must name the collision, got {err:?}"
        );
    }
}

// ---- requirement claim: --band-w requires a carrier -------------------

/// The doc states that `--band-w` "requires `--decoration` or
/// `--strapwork-bands`"; parse_export enforces it as a named parse
/// error (not silently accepted), and both carrier combinations
/// parse. Failures name the file + line + claim.
#[test]
fn usage_band_w_requires_carrier_matches_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --band-w requires carrier pin";

    // Doc side: the "(requires `--decoration` or `--strapwork-bands`)"
    // claim lives on the band-w row.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "band width in world units",
        claim,
    );
    assert!(
        cells[1].contains("--band-w"),
        "docs/USAGE.md line {line_no} (--band-w row): flag cell {:?} should name --band-w",
        cells[1]
    );
    assert!(
        cells[3].contains("requires `--decoration` or `--strapwork-bands`"),
        "docs/USAGE.md line {line_no} (--band-w requires carrier): meaning cell {:?} must claim \"requires `--decoration` or `--strapwork-bands`\"",
        cells[3]
    );

    // Code side: the claim is enforced — --band-w without a carrier is
    // a named parse error, and each carrier combination still parses.
    let err = parse_export(&args(&["--tiling", "square", "--band-w", "0.2"])).unwrap_err();
    assert!(
        err.contains("--band-w requires --decoration or --strapwork-bands"),
        "docs/USAGE.md line {line_no} (--band-w requires carrier): named parse error expected, got {err:?}"
    );
    parse_export(&args(&["--tiling", "square", "--band-w", "0.2", "--strapwork", "45", "--decoration", "fill"]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--band-w requires carrier): --band-w WITH --decoration must parse: {e}"));
    parse_export(&args(&["--tiling", "square", "--band-w", "0.2", "--deform", "sine", "60", "15", "1", "--decoration", "fill"]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--band-w requires carrier): --band-w WITH --decoration (deform) must parse: {e}"));
    parse_export(&args(&["--tiling", "hexagram", "--strapwork", "60", "--strapwork-bands", "--band-w", "0.3"]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--band-w requires carrier): --band-w WITH --strapwork-bands must parse: {e}"));
}

// ---- requirement claims: --motif gate row ----------------------------

/// The doc states that `--motif` "requires `--strapwork DEG`" and is
/// "mutually exclusive with `--medallion-weave`" (refused with
/// `--deform` and `--dual-overlay`); parse_export enforces every
/// claim as a named parse error, unknown motif values are refused by
/// name, and the valid combination parses.
#[test]
fn usage_motif_gates_match_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --motif gate pin";

    // Doc side: the claims live on the --motif row.
    let (line_no, _line, cells) =
        export_table_row(&doc, "monster medallion figure", claim);
    assert!(
        cells[1].contains("--motif"),
        "docs/USAGE.md line {line_no} (--motif row): flag cell {:?} should name --motif",
        cells[1]
    );
    assert!(
        cells[3].contains("requires `--strapwork DEG`"),
        "docs/USAGE.md line {line_no} (--motif requires --strapwork): meaning cell {:?} must claim \"requires `--strapwork DEG`\"",
        cells[3]
    );
    assert!(
        cells[3].contains("mutually exclusive with `--medallion-weave`"),
        "docs/USAGE.md line {line_no} (--motif exclusions): meaning cell {:?} must claim the --medallion-weave exclusion",
        cells[3]
    );

    // Code side: every claim is enforced as a named parse error.
    let err = parse_export(&args(&["--tiling", "penrose", "--motif", "22e"])).unwrap_err();
    assert!(
        err.contains("--motif requires --strapwork DEG"),
        "docs/USAGE.md line {line_no} (--motif requires --strapwork): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "penrose", "--strapwork", "36", "--motif", "22e", "--medallion-weave",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--motif") && err.contains("--medallion-weave"),
        "docs/USAGE.md line {line_no} (--motif exclusions): the collision must name both flags, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "penrose", "--deform", "sine", "36", "10", "1", "--motif", "22e",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--motif") && err.contains("--strapwork"),
        "docs/USAGE.md line {line_no} (--motif refused with --deform): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "penrose", "--strapwork", "36", "--motif", "22e", "--dual-overlay",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--motif") && err.contains("--dual-overlay"),
        "docs/USAGE.md line {line_no} (--motif refused with --dual-overlay): named parse error expected, got {err:?}"
    );

    // Unknown motif values are refused by name at parse time
    // (mirroring the --decoration value refusal).
    let err = parse_export(&args(&[
        "--tiling", "penrose", "--strapwork", "36", "--motif", "24x",
    ]))
    .unwrap_err();
    assert!(
        err.contains("bad --motif '24x'") && err.contains("expected 22e | aa"),
        "docs/USAGE.md line {line_no} (--motif values): unknown motif must name the value and the expected set, got {err:?}"
    );

    // The valid combinations still parse (both values).
    for v in ["22e", "aa"] {
        parse_export(&args(&[
            "--tiling", "penrose", "--strapwork", "36", "--motif", v,
        ]))
        .unwrap_or_else(|e| {
            panic!("docs/USAGE.md line {line_no} (--motif gate pin): valid --motif {v} must parse: {e}")
        });
    }
}

// ---- requirement claims: --interstitial-weave gate row ----------------

/// The doc states that `--interstitial-weave` "requires
/// `--medallion-weave` and `--strapwork DEG`", is "mutually exclusive
/// with `--motif`" and "refused with `--deform` and `--dual-overlay`",
/// and that non-carrier tilings and the `plain:<deg> == --strapwork`
/// no-op trap are named refusals; parse_export enforces every claim as
/// a named parse error, unknown values are refused by name, and the
/// valid combinations parse.
#[test]
fn usage_interstitial_weave_gates_match_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --interstitial-weave gate pin";

    // Doc side: the claims live on the --interstitial-weave row.
    let (line_no, _line, cells) =
        export_table_row(&doc, "declared interstitial secondary layer", claim);
    assert!(
        cells[1].contains("--interstitial-weave"),
        "docs/USAGE.md line {line_no} (--interstitial-weave row): flag cell {:?} should name --interstitial-weave",
        cells[1]
    );
    assert!(
        cells[3].contains("requires `--medallion-weave`"),
        "docs/USAGE.md line {line_no} (--interstitial-weave requires --medallion-weave): meaning cell {:?} must claim \"requires `--medallion-weave`\"",
        cells[3]
    );
    assert!(
        cells[3].contains("`--strapwork DEG`"),
        "docs/USAGE.md line {line_no} (--interstitial-weave requires --strapwork): meaning cell {:?} must claim the --strapwork DEG requirement",
        cells[3]
    );
    assert!(
        cells[3].contains("mutually exclusive with `--motif`"),
        "docs/USAGE.md line {line_no} (--interstitial-weave exclusions): meaning cell {:?} must claim the --motif exclusion",
        cells[3]
    );
    assert!(
        cells[3].contains("refused with `--deform`"),
        "docs/USAGE.md line {line_no} (--interstitial-weave refusals): meaning cell {:?} must claim the --deform refusal",
        cells[3]
    );
    assert!(
        cells[3].contains("named refusal"),
        "docs/USAGE.md line {line_no} (--interstitial-weave non-carrier): meaning cell {:?} must claim the named refusal",
        cells[3]
    );

    // Code side: every claim is enforced as a named parse error.
    // Requires --medallion-weave (the secondary rides on the fused
    // medallion layer).
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--interstitial-weave", "star:45",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--interstitial-weave requires --medallion-weave"),
        "docs/USAGE.md line {line_no} (--interstitial-weave requires --medallion-weave): named parse error expected, got {err:?}"
    );
    // Requires --strapwork DEG (named on this flag when
    // --medallion-weave is itself absent; when --medallion-weave IS
    // set, its own pre-existing strapwork requirement names it
    // first — both are pinned below).
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb",
        "--interstitial-weave", "star:45",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--interstitial-weave requires --strapwork DEG"),
        "docs/USAGE.md line {line_no} (--interstitial-weave requires --strapwork): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--medallion-weave",
        "--interstitial-weave", "star:45",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--medallion-weave requires --strapwork DEG"),
        "docs/USAGE.md line {line_no} (--medallion-weave set, no --strapwork): the medallion-weave strapwork requirement must fire, got {err:?}"
    );
    // Refused with --deform (the secondary fuses at a constant
    // contact angle) — named on this flag when --medallion-weave is
    // absent; when it is set, the pre-existing --medallion-weave
    // deform refusal fires first (pinned below).
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "60", "15", "1",
        "--interstitial-weave", "star:45",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--interstitial-weave") && err.contains("--strapwork"),
        "docs/USAGE.md line {line_no} (--interstitial-weave refused with --deform): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "60", "15", "1",
        "--medallion-weave", "--interstitial-weave", "star:45",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--medallion-weave") && err.contains("--strapwork"),
        "docs/USAGE.md line {line_no} (--medallion-weave set with --deform): the medallion-weave deform refusal must fire, got {err:?}"
    );
    // Mutually exclusive with --motif (both select the medallion
    // third layer).
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--interstitial-weave", "star:45", "--motif", "22e",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--interstitial-weave") && err.contains("--motif"),
        "docs/USAGE.md line {line_no} (--interstitial-weave exclusions): the collision must name both flags, got {err:?}"
    );
    // Refused with --dual-overlay.
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--interstitial-weave", "star:45", "--dual-overlay",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--interstitial-weave") && err.contains("--dual-overlay"),
        "docs/USAGE.md line {line_no} (--interstitial-weave refused with --dual-overlay): named parse error expected, got {err:?}"
    );
    // The no-op trap: a `plain` secondary at the strapwork angle
    // re-derives the implicit interstice layer byte-for-byte — a
    // named refusal, not a silent identical file.
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--medallion-weave", "--interstitial-weave", "plain:60",
    ]))
    .unwrap_err();
    assert!(
        err.contains("no-op"),
        "docs/USAGE.md line {line_no} (--interstitial-weave no-op trap): the deg==delta coincidence must be refused by name, got {err:?}"
    );

    // Unknown values are refused by name at parse time (mirroring
    // the --motif value refusal).
    for (value, needle) in [
        ("plain60", "bad --interstitial-weave 'plain60'"),
        ("blob:45", "unknown kind 'blob'"),
        ("plain:xx", "bad --interstitial-weave angle: xx"),
        ("plain:nan", "--interstitial-weave angle must be a finite number: nan"),
        ("plain:-5", "--interstitial-weave angle must be >= 0: -5"),
    ] {
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--medallion-weave", "--interstitial-weave", value,
        ]))
        .unwrap_err();
        assert!(
            err.contains(needle),
            "docs/USAGE.md line {line_no} (--interstitial-weave values): '{value}' must be refused by name, got {err:?}"
        );
    }
    // A missing value is a named parse error.
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--interstitial-weave",
    ]))
    .unwrap_err();
    assert!(
        err.contains("missing value for --interstitial-weave"),
        "docs/USAGE.md line {line_no} (--interstitial-weave value): a missing value must be a named parse error, got {err:?}"
    );

    // The valid combinations still parse and record the chosen
    // figure (chosen, never inferred).
    let a = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--medallion-weave", "--interstitial-weave", "star:45",
    ]))
    .unwrap_or_else(|e| {
        panic!("docs/USAGE.md line {line_no} (--interstitial-weave gate pin): valid star figure must parse: {e}")
    });
    assert_eq!(
        a.interstitial_weave,
        Some(tess_tilings::medallion::weave::InterstitialSel::Star { deg: 45.0 })
    );
    let a = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--medallion-weave", "--interstitial-weave", "plain:30",
    ]))
    .unwrap_or_else(|e| {
        panic!("docs/USAGE.md line {line_no} (--interstitial-weave gate pin): a non-degenerate plain figure must parse: {e}")
    });
    assert_eq!(
        a.interstitial_weave,
        Some(tess_tilings::medallion::weave::InterstitialSel::Plain { deg: 30.0 })
    );
}

// ---- requirement claims: --construction-lines gate rows ------------

/// The doc states that `--construction-lines` "requires `--strapwork
/// DEG`", that the map is δ-free (the DEG angle is the family gate
/// only and does not change the construction geometry), names the
/// forbidden consecutive triples and the single carrier, and that
/// the flag is mutually exclusive with `--medallion-weave`,
/// `--motif` and `--interstitial-weave` and refused with `--deform`
/// and `--dual-overlay`; `--construction-classes` requires
/// `--construction-lines`. parse_export enforces every claim as a
/// named parse error; the render-time carrier refusal is tested at
/// the export level. Failures name the file + line + claim.
#[test]
fn usage_construction_gates_match_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --construction-lines gate pin";

    // Doc side: the claims live on the --construction-lines row.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "construction-line render (islamic expansion, phase 2)",
        claim,
    );
    assert!(
        cells[1].contains("--construction-lines"),
        "docs/USAGE.md line {line_no} (--construction-lines row): flag cell {:?} should name --construction-lines",
        cells[1]
    );
    assert!(
        cells[3].contains("requires `--strapwork DEG`"),
        "docs/USAGE.md line {line_no} (--construction-lines requires --strapwork): meaning cell {:?} must claim \"requires `--strapwork DEG`\"",
        cells[3]
    );
    assert!(
        cells[3].contains("δ-free") && cells[3].contains("does not change the construction geometry"),
        "docs/USAGE.md line {line_no} (--construction-lines δ-free): meaning cell {:?} must document that DEG does not change the construction geometry (never a hidden no-op)",
        cells[3]
    );
    assert!(
        cells[3].contains("forbidden consecutive"),
        "docs/USAGE.md line {line_no} (--construction-lines forbidden triples): meaning cell {:?} must name the forbidden consecutive triples",
        cells[3]
    );
    assert!(
        cells[3].contains("Carrier: `dodecagon-hexagram-honeycomb`"),
        "docs/USAGE.md line {line_no} (--construction-lines carrier): meaning cell {:?} must name the single carrier",
        cells[3]
    );
    assert!(
        cells[3].contains("all-empty class set"),
        "docs/USAGE.md line {line_no} (--construction-lines all-empty refusal): meaning cell {:?} must name the all-empty class-set refusal",
        cells[3]
    );
    assert!(
        cells[3].contains("mutually exclusive with `--medallion-weave`"),
        "docs/USAGE.md line {line_no} (--construction-lines exclusions): meaning cell {:?} must claim the --medallion-weave exclusion",
        cells[3]
    );
    assert!(
        cells[3].contains("refused with `--deform`"),
        "docs/USAGE.md line {line_no} (--construction-lines refusals): meaning cell {:?} must claim the --deform refusal",
        cells[3]
    );

    // Doc side: the --construction-classes row.
    let (line_no, _line, cells) =
        export_table_row(&doc, "orientation-class set of the", claim);
    assert!(
        cells[1].contains("--construction-classes"),
        "docs/USAGE.md line {line_no} (--construction-classes row): flag cell {:?} should name --construction-classes",
        cells[1]
    );
    assert!(
        cells[3].contains("multiple of 15 in [0, 180)"),
        "docs/USAGE.md line {line_no} (--construction-classes grid): meaning cell {:?} must claim the 15° grid",
        cells[3]
    );
    assert!(
        cells[3].contains("requires `--construction-lines`"),
        "docs/USAGE.md line {line_no} (--construction-classes carrier): meaning cell {:?} must claim \"requires `--construction-lines`\"",
        cells[3]
    );

    // Code side: every claim is enforced as a named parse error.
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--construction-lines",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--construction-lines requires --strapwork DEG"),
        "docs/USAGE.md line {line_no} (--construction-lines requires --strapwork): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--deform", "sine", "36", "10", "1",
        "--construction-lines",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--construction-lines") && err.contains("--deform"),
        "docs/USAGE.md line {line_no} (--construction-lines refused with --deform): named parse error expected, got {err:?}"
    );
    for (flag, argv) in [
        (
            "--medallion-weave",
            vec![
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--construction-lines", "--medallion-weave",
            ],
        ),
        (
            "--motif",
            vec![
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--construction-lines", "--motif", "22e",
            ],
        ),
        (
            "--interstitial-weave",
            vec![
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--construction-lines", "--interstitial-weave", "star:45",
            ],
        ),
        (
            "--dual-overlay",
            vec![
                "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
                "--construction-lines", "--dual-overlay",
            ],
        ),
    ] {
        let err = parse_export(&args(&argv)).unwrap_err();
        assert!(
            err.contains("--construction-lines") && err.contains(flag),
            "docs/USAGE.md line {line_no} (--construction-lines exclusions): the collision with {flag} must name both flags, got {err:?}"
        );
    }
    // The class set without its carrier flag is a named refusal.
    let err = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--construction-classes", "0,60,120",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--construction-classes requires --construction-lines"),
        "docs/USAGE.md line {line_no} (--construction-classes requires --construction-lines): named parse error expected, got {err:?}"
    );
    // Off-grid degrees, duplicates and forbidden triples are named
    // parse refusals (the doc's grid + triple claims).
    for value in ["47.5", "60,60", "165,0,15"] {
        let err = parse_export(&args(&[
            "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
            "--construction-lines", "--construction-classes", value,
        ]))
        .unwrap_err();
        assert!(
            err.contains(&format!("bad --construction-classes '{value}'")),
            "docs/USAGE.md line {line_no} (--construction-classes validation): {value} must be a named parse refusal, got {err:?}"
        );
    }

    // The valid combinations still parse and record the parsed
    // class set (default = the axis grid; explicit values replace it).
    let a = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--construction-lines",
    ]))
    .unwrap_or_else(|e| {
        panic!("docs/USAGE.md line {line_no} (--construction-lines gate pin): the flag alone must parse: {e}")
    });
    assert!(a.construction_lines);
    assert_eq!(a.construction_classes, vec![0, 4, 8], "default is the axis grid");
    let a = parse_export(&args(&[
        "--tiling", "dodecagon-hexagram-honeycomb", "--strapwork", "60",
        "--construction-lines", "--construction-classes", "15,105",
    ]))
    .unwrap_or_else(|e| {
        panic!("docs/USAGE.md line {line_no} (--construction-lines gate pin): a legal non-default class set must parse: {e}")
    });
    assert_eq!(a.construction_classes, vec![1, 7], "degrees map to sorted class indices");
}

// ---- requirement claims: --palette gate row -----------------------------

/// The doc states that `--palette`'s non-`classic` modes "require
/// `--strapwork-bands`", names the three landed modes, and that unknown
/// mode names are named parse errors; parse_export enforces all of it
/// (not silently accepted). Failures name the file + line + claim.
#[test]
fn usage_palette_gates_match_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --palette gate pin";

    // Doc side: the claims live on the --palette row.
    let (line_no, _line, cells) =
        export_table_row(&doc, "role→color taxonomy", claim);
    assert!(
        cells[1].contains("--palette"),
        "docs/USAGE.md line {line_no} (--palette row): flag cell {:?} should name --palette",
        cells[1]
    );
    for mode in ["`classic`", "`invert`", "`mono-ochre`"] {
        assert!(
            cells[3].contains(mode),
            "docs/USAGE.md line {line_no} (--palette modes): meaning cell {:?} must name {mode}",
            cells[3]
        );
    }
    assert!(
        cells[3].contains("require `--strapwork-bands`"),
        "docs/USAGE.md line {line_no} (--palette carrier): meaning cell {:?} must claim the --strapwork-bands requirement",
        cells[3]
    );
    assert!(
        cells[3].contains("named parse errors"),
        "docs/USAGE.md line {line_no} (--palette unknown modes): meaning cell {:?} must claim the named parse errors",
        cells[3]
    );

    // Code side: the carrier requirement fires as a named parse error
    // for both landed non-classic modes (the M247 carrier-refusal
    // shape — never a silent no-op on a two-tone render)…
    for mode in ["invert", "mono-ochre"] {
        let err = parse_export(&args(&[
            "--tiling", "hexagram", "--strapwork", "60", "--palette", mode,
        ]))
        .unwrap_err();
        assert!(
            err.contains(&format!("--palette {mode} requires --strapwork-bands")),
            "docs/USAGE.md line {line_no} (--palette requires --strapwork-bands): named parse error expected for {mode}, got {err:?}"
        );
    }
    // …classic needs no carrier (it is the shipped rule everywhere)…
    parse_export(&args(&["--tiling", "square", "--palette", "classic"]))
        .unwrap_or_else(|e| {
            panic!(
                "docs/USAGE.md line {line_no} (--palette classic everywhere): \
                 must parse without the carrier: {e}"
            )
        });
    // …and an unknown name is refused by name (the verbatim refusal is
    // pinned in the tests module).
    let err = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60",
        "--strapwork-bands", "--palette", "bogus",
    ]))
    .unwrap_err();
    assert!(
        err.starts_with("bad --palette 'bogus'"),
        "docs/USAGE.md line {line_no} (--palette unknown mode): named parse error expected, got {err:?}"
    );
}

// ---- flags documented as required ------------------------------------

#[test]
fn usage_tiling_is_required_matches_export_doc() {
    let doc = usage_doc();
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "tiling id, see `list` |",
        "docs/USAGE.md: --tiling required pin",
    );
    assert!(
        cells[2].contains("required"),
        "docs/USAGE.md line {line_no} (--tiling required): default cell {:?} should say required",
        cells[2]
    );
    let err = parse_export(&args(&["--out", "x"])).unwrap_err();
    assert!(
        err.contains("--tiling"),
        "docs/USAGE.md line {line_no} (--tiling required): named error expected, got {err:?}"
    );
}

// ---- documented defaults asserted from parsed values ------------------

#[test]
fn usage_export_defaults_match_doc() {
    let doc = usage_doc();
    let defaults = parse_export(&args(&["--tiling", "square"])).expect("defaults parse");

    // --width / --height default 1200 / 800.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "SVG canvas size in px",
        "docs/USAGE.md: --width/--height default pin",
    );
    let mut it = cells[2].split('/').map(|s| s.trim().parse::<u32>());
    let (dw, dh) = (it.next().unwrap().unwrap(), it.next().unwrap().unwrap());
    assert_eq!(
        defaults.width, dw,
        "docs/USAGE.md line {line_no} (--width default): documented {dw} vs parsed {}",
        defaults.width
    );
    assert_eq!(
        defaults.height, dh,
        "docs/USAGE.md line {line_no} (--height default): documented {dh} vs parsed {}",
        defaults.height
    );

    // --scale: the parse layer records absence when the flag is not
    // passed (None) — the export resolves the tiling's declared default
    // scale, never a hardcoded 1.0. The doc's "1.0" default cell (and
    // the claim "1.0 → ~20 world units tall", otherwise pinned below)
    // is stale after the E14 export-path fallback landed; the USAGE
    // fold is orchestrator work at integration, so this pin records
    // the NEW contract instead of asserting the stale default.
    let (line_no, _line, _cells) = export_table_row(
        &doc,
        "uniform scale",
        "docs/USAGE.md: --scale default pin",
    );
    let _ = line_no;
    assert!(
        defaults.scale.is_none(),
        "docs/USAGE.md (--scale default): --scale must record absence (None) when not passed, got {:?}",
        defaults.scale
    );
    let with_flag = parse_export(&args(&["--tiling", "square", "--scale", "2.0"]))
        .expect("--scale 2.0 parses");
    assert_eq!(
        with_flag.scale,
        Some(2.0),
        "docs/USAGE.md (--scale default): --scale 2.0 must be recorded verbatim, got {:?}",
        with_flag.scale
    );

    // --rotation default 0.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "rotation in degrees",
        "docs/USAGE.md: --rotation default pin",
    );
    let doc_rot: f64 = cells[2].parse().unwrap_or_else(|_| {
        panic!(
            "docs/USAGE.md line {line_no} (--rotation default): cells[2] {:?}",
            cells[2]
        )
    });
    assert_eq!(
        defaults.rotation, doc_rot,
        "docs/USAGE.md line {line_no} (--rotation default): documented {doc_rot} vs parsed {}",
        defaults.rotation
    );

    // --center default origin (no flag = origin centering).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "center the view at world",
        "docs/USAGE.md: --center default pin",
    );
    assert!(
        cells[2].contains("origin"),
        "docs/USAGE.md line {line_no} (--center default): default cell {:?} should name origin",
        cells[2]
    );
    assert!(
        defaults.center.is_none(),
        "docs/USAGE.md line {line_no} (--center default): default should be origin (None), got {:?}",
        defaults.center
    );

    // --param default — optional, empty.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "override a tiling parameter",
        "docs/USAGE.md: --param default pin",
    );
    assert!(
        cells[2].contains("optional"),
        "docs/USAGE.md line {line_no} (--param default): default cell {:?} should say optional",
        cells[2]
    );
    assert!(
        defaults.params.is_empty(),
        "docs/USAGE.md line {line_no} (--param default): default should be empty, got {:?}",
        defaults.params
    );

    // --mode default pattern; the doc lists exactly the eleven modes the
    // live parser accepts (escaped pipes in the doc mean the raw line
    // is split on " | ", then the meaning cell on " \| ").
    let (line_no, raw_line) = anchor_line_for(
        &doc,
        "| `--mode` | pattern |",
        "docs/USAGE.md: --mode default pin",
    );
    let cells: Vec<&str> = raw_line.split(" | ").collect();
    assert!(
        cells.len() >= 3,
        "docs/USAGE.md line {line_no} (--mode): expected flag|default|meaning in {raw_line:?}"
    );
    assert_eq!(
        cells[1], "pattern",
        "docs/USAGE.md line {line_no} (--mode default): documented default {:?}",
        cells[1]
    );
    assert!(
        matches!(defaults.mode, ColorMode::Pattern),
        "docs/USAGE.md line {line_no} (--mode default): default should be pattern, got {:?}",
        defaults.mode
    );
    let meaning = cells[2].trim_end_matches('|').trim();
    let doc_modes: Vec<&str> = meaning
        .split(" \\| ")
        .map(|c: &str| c.trim().trim_start_matches('`').trim_end_matches('`').trim())
        .filter(|s| !s.is_empty())
        .collect();
    let expected_modes = ["single", "pattern", "proto", "gray", "pattern-gray", "shape", "role", "metatile", "orientation", "level", "orbit"];
    assert_eq!(
        doc_modes, expected_modes,
        "docs/USAGE.md line {line_no} (--mode values): documented modes {doc_modes:?}, expected {expected_modes:?}"
    );
    for mode in expected_modes {
        assert!(
            ColorMode::parse(mode).is_some(),
            "docs/USAGE.md line {line_no} (--mode values): mode {mode:?} documented but not parseable"
        );
    }

    // --strapwork default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "Hankin PIC strapwork walls",
        "docs/USAGE.md: --strapwork default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--strapwork default): documented default {:?}",
        cells[2]
    );
    assert!(
        defaults.strapwork.is_none(),
        "docs/USAGE.md line {line_no} (--strapwork default): default should be off (None), got {:?}",
        defaults.strapwork
    );

    // --deform default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "Islamic parquet deformation",
        "docs/USAGE.md: --deform default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--deform default): documented default {:?}",
        cells[2]
    );
    assert!(
        defaults.deform.is_none(),
        "docs/USAGE.md line {line_no} (--deform default): default should be off (None), got {:?}",
        defaults.deform
    );

    // --decoration default off. (Deliberately NOT pinning the
    // "requires --decoration" requirement — see the module note.)
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "ornamentation style",
        "docs/USAGE.md: --decoration default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--decoration default): documented default {:?}",
        cells[2]
    );
    assert!(
        defaults.decoration.is_none(),
        "docs/USAGE.md line {line_no} (--decoration default): default should be off (None), got {:?}",
        defaults.decoration
    );

    // --highlight-supertiles default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "supertile-member tiles",
        "docs/USAGE.md: --highlight-supertiles default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--highlight-supertiles default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.highlight_supertiles,
        "docs/USAGE.md line {line_no} (--highlight-supertiles default): default should be off, got {}",
        defaults.highlight_supertiles
    );

    // --mirror default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "enantiomorph",
        "docs/USAGE.md: --mirror default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--mirror default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.mirror,
        "docs/USAGE.md line {line_no} (--mirror default): default should be off, got {}",
        defaults.mirror
    );

    // --dual-overlay default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "centroid dual",
        "docs/USAGE.md: --dual-overlay default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--dual-overlay default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.dual_overlay,
        "docs/USAGE.md line {line_no} (--dual-overlay default): default should be off, got {}",
        defaults.dual_overlay
    );

    // --symmetry-overlay default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "certified wallpaper-group symmetry elements",
        "docs/USAGE.md: --symmetry-overlay default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--symmetry-overlay default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.symmetry_overlay,
        "docs/USAGE.md line {line_no} (--symmetry-overlay default): default should be off, got {}",
        defaults.symmetry_overlay
    );

    // --vertex-orbits default off.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "two vertex-figure-class orbits",
        "docs/USAGE.md: --vertex-orbits default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--vertex-orbits default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.vertex_orbits,
        "docs/USAGE.md line {line_no} (--vertex-orbits default): default should be off, got {}",
        defaults.vertex_orbits
    );

    // --highlight-reflected default off (Landing B).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "lightened accent of their own mode color",
        "docs/USAGE.md: --highlight-reflected default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--highlight-reflected default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.highlight_reflected,
        "docs/USAGE.md line {line_no} (--highlight-reflected default): default should be off, got {}",
        defaults.highlight_reflected
    );

    // --large-tile-outline default off (Landing B).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "large tile of an aperiodic family",
        "docs/USAGE.md: --large-tile-outline default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--large-tile-outline default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.large_tile_outline,
        "docs/USAGE.md line {line_no} (--large-tile-outline default): default should be off, got {}",
        defaults.large_tile_outline
    );

    // --tile-marks default off (C4).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "copy across that edge",
        "docs/USAGE.md: --tile-marks default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--tile-marks default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.tile_marks,
        "docs/USAGE.md line {line_no} (--tile-marks default): default should be off, got {}",
        defaults.tile_marks
    );

    // --prototile-insets default off (D4).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "prototile-inset overlay for the 17 shaped",
        "docs/USAGE.md: --prototile-insets default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--prototile-insets default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.prototile_insets,
        "docs/USAGE.md line {line_no} (--prototile-insets default): default should be off, got {}",
        defaults.prototile_insets
    );

    // --strapwork-bands default off (M245; bands v4).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "the verdict annotated honestly",
        "docs/USAGE.md: --strapwork-bands default pin",
    );
    assert_eq!(
        cells[2], "off",
        "docs/USAGE.md line {line_no} (--strapwork-bands default): documented default {:?}",
        cells[2]
    );
    assert!(
        !defaults.strapwork_bands,
        "docs/USAGE.md line {line_no} (--strapwork-bands default): default should be off, got {}",
        defaults.strapwork_bands
    );

    // --palette default classic (the flag's absence == the shipped rule).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "role→color taxonomy",
        "docs/USAGE.md: --palette default pin",
    );
    assert_eq!(
        cells[2], "classic",
        "docs/USAGE.md line {line_no} (--palette default): documented default {:?}",
        cells[2]
    );
    assert_eq!(
        defaults.palette,
        tess_core::svg::Palette::Classic,
        "docs/USAGE.md line {line_no} (--palette default): code default should be classic, got {:?}",
        defaults.palette
    );

    // --band-w default 0.1 (the "requires --decoration" requirement is
    // deliberately not pinned here — doc/code mismatch, reported only).
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "band width in world units",
        "docs/USAGE.md: --band-w default pin",
    );
    let doc_band_w: f64 = cells[2].parse().unwrap_or_else(|_| {
        panic!("docs/USAGE.md line {line_no} (--band-w default): cells[2] {:?}", cells[2])
    });
    assert_eq!(
        defaults.band_w, doc_band_w,
        "docs/USAGE.md line {line_no} (--band-w default): documented {doc_band_w} vs parsed {}",
        defaults.band_w
    );

    // --out default tessellix.svg.
    let (line_no, _line, cells) = export_table_row(
        &doc,
        "output SVG file",
        "docs/USAGE.md: --out default pin",
    );
    assert_eq!(
        cells[2], "tessellix.svg",
        "docs/USAGE.md line {line_no} (--out default): documented default {:?}",
        cells[2]
    );
    assert_eq!(
        defaults.out, "tessellix.svg",
        "docs/USAGE.md line {line_no} (--out default): default should be tessellix.svg, got {:?}",
        defaults.out
    );
}

// ---- flag behaviors ---------------------------------------------------

#[test]
fn usage_param_is_repeatable_matches_doc() {
    let doc = usage_doc();
    let (line_no, line) = anchor_line_for(
        &doc,
        "override a tiling parameter",
        "docs/USAGE.md: --param repeatable pin",
    );
    assert!(
        line.contains("repeatable"),
        "docs/USAGE.md line {line_no} (--param repeatable): claim must say repeatable, line: {line}"
    );
    let a = parse_export(&args(&[
        "--tiling", "square",
        "--param", "scale=2.0",
        "--param", "rotation=90",
    ]))
    .expect("two --param flags parse");
    assert_eq!(a.params.len(), 2, "docs/USAGE.md line {line_no} (--param): two --param flags must each be recorded");
    assert_eq!(a.params[0], ("scale".to_string(), "2.0".to_string()));
    assert_eq!(a.params[1], ("rotation".to_string(), "90".to_string()));
}

// ---- the "1.0 → ~20 world units tall" coupling ----------------------

#[test]
fn usage_scale_world_units_claim_matches_export() {
    let doc = usage_doc();
    let (line_no, line) = anchor_line_for(
        &doc,
        "world units tall",
        "docs/USAGE.md: --scale world-units pin",
    );
    let doc_h = digits_after(&line, "~", &format!("docs/USAGE.md line {line_no} (world units)"));
    let svg_path = temp_svg("scale_world_units");
    let mut argv = args(&[
        "--tiling", "square", "--width", "1200", "--height", "800",
    ]);
    argv.push("--out".to_string());
    argv.push(svg_path.to_string_lossy().into_owned());
    export(&argv).expect("default export must succeed");
    let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
    let (_x, _y, w, h) = background_rect(&svg);
    assert!(
        (h - doc_h as f64).abs() < 1e-3,
        "docs/USAGE.md line {line_no} (world units): documented ~{doc_h} world units tall vs emitted height {h}"
    );
    assert!(
        (w / h - 1200.0 / 800.0).abs() < 1e-3,
        "docs/USAGE.md line {line_no} (canvas size in px): SVG ratio {w}x{h} should match 1200/800"
    );
    assert!(
        all_tokens_finite(&svg),
        "docs/USAGE.md line {line_no} (world units): SVG tokens must be finite"
    );
    let _ = std::fs::remove_file(&svg_path);
}

// ---- E14: --scale resolution fallback (explicit > declared > 1.0) ----

/// The E14 residual: the export path must honor the tiling's declared
/// default scale (the GUI's own `ParamSet::default_for(specs)` path)
/// when `--scale` is absent, and the explicit `--scale` value must win.
/// Pinned live against real exports — the background rect height is the
/// frame's world-unit height (`20.0 / scale`).
#[test]
fn usage_scale_resolution_fallback_matches_doc() {
    let registry = crate::export_registry();

    // Registry-wide: the ONLY tilings with a non-1.0 declared SCALE_ID
    // default are golden-bee (3.5), golden-triangle (3.5),
    // glb-binary-n7 (2.75), hirschhorn (2.5) and
    // sugimoto-decagonal (2.5).
    let mut found: Vec<(&'static str, f64)> = Vec::new();
    for t in registry.iter() {
        for spec in t.params() {
            if spec.id.as_str() == tess_tilings::lattice::SCALE_ID.as_str() {
                if let tess_core::params::ParamKind::Float { default, .. } = spec.kind {
                    if (default - 1.0).abs() > 1e-12 {
                        found.push((t.id(), default));
                    }
                }
            }
        }
    }
    found.sort_by(|a, b| a.0.cmp(b.0));
    assert_eq!(
        found,
        vec![
            ("glb-binary-n7", 2.75),
            ("golden-bee", 3.5),
            ("golden-triangle", 3.5),
            ("hirschhorn", 2.5),
            ("sugimoto-decagonal", 2.5),
        ],
        "non-1.0 declared SCALE_ID defaults must be exactly the five pinned tilings: {:?}",
        found
    );

    // hirschhorn (declared 2.5) default export: frame is 20/2.5 = 8 world units tall.
    let default_svg = temp_svg("e14_default");
    let mut argv = args(&["--tiling", "hirschhorn", "--width", "1200", "--height", "900"]);
    argv.push("--out".to_string());
    argv.push(default_svg.to_string_lossy().into_owned());
    export(&argv).expect("hirschhorn default export must succeed");
    let svg = std::fs::read_to_string(&default_svg).expect("SVG readable");
    let (_x, _y, _w, h) = background_rect(&svg);
    assert!(
        (h - 20.0 / 2.5).abs() < 1e-3,
        "hirschhorn default export: frame height must be 20/2.5 = 8.0 world units, got {h}"
    );

    // Explicit --scale 1.0 wins: frame is 20.0 world units tall.
    let explicit_svg = temp_svg("e14_explicit");
    let mut argv = args(&[
        "--tiling", "hirschhorn", "--width", "1200", "--height", "900",
        "--scale", "1.0",
    ]);
    argv.push("--out".to_string());
    argv.push(explicit_svg.to_string_lossy().into_owned());
    export(&argv).expect("hirschhorn --scale 1.0 export must succeed");
    let svg = std::fs::read_to_string(&explicit_svg).expect("SVG readable");
    let (_x, _y, _w, h) = background_rect(&svg);
    assert!(
        (h - 20.0).abs() < 1e-3,
        "hirschhorn --scale 1.0 must force 20.0 world-unit frame (explicit wins), got {h}"
    );

    // Explicit --scale equal to the declared default: identical bytes.
    let declared_svg = temp_svg("e14_declared");
    let mut argv = args(&[
        "--tiling", "hirschhorn", "--width", "1200", "--height", "900",
        "--scale", "2.5",
    ]);
    argv.push("--out".to_string());
    argv.push(declared_svg.to_string_lossy().into_owned());
    export(&argv).expect("hirschhorn --scale 2.5 export must succeed");
    let bytes_default = std::fs::read(&default_svg).expect("SVG readable");
    let bytes_declared = std::fs::read(&declared_svg).expect("SVG readable");
    assert_eq!(
        bytes_default, bytes_declared,
        "hirschhorn default vs explicit --scale 2.5 (declared default): exports must be byte-identical"
    );

    // A declared-1.0 tiling (square) is unaffected by the fallback.
    let square_svg = temp_svg("e14_square");
    let mut argv = args(&["--tiling", "square", "--width", "1200", "--height", "900"]);
    argv.push("--out".to_string());
    argv.push(square_svg.to_string_lossy().into_owned());
    export(&argv).expect("square default export must succeed");
    let svg = std::fs::read_to_string(&square_svg).expect("SVG readable");
    let (_x, _y, _w, h) = background_rect(&svg);
    assert!(
        (h - 20.0).abs() < 1e-3,
        "square default export: frame height must be 20.0 world units (declared 1.0), got {h}"
    );

    for f in [&default_svg, &explicit_svg, &declared_svg, &square_svg] {
        let _ = std::fs::remove_file(f);
    }
}

// ---- --center: exact translation + finite values ----------------------

#[test]
fn usage_center_translation_and_finite_values_match_doc() {
    let doc = usage_doc();
    let (line_no, line) = anchor_line_for(
        &doc,
        "centers the frame at world",
        "docs/USAGE.md: --center translation pin",
    );
    assert!(
        line.contains("translated"),
        "docs/USAGE.md line {line_no} (--center): claim must mention translation, line: {line}"
    );

    // Default-centered vs --center 60,0: the frame is translated exactly
    // by (60, 0); frame size and scale are unchanged.
    let origin = temp_svg("center_origin");
    let centered = temp_svg("center_60_0");
    let base = ["--tiling", "square", "--width", "1200", "--height", "900"];
    let mut argv_a = args(&base);
    argv_a.push("--out".to_string());
    argv_a.push(origin.to_string_lossy().into_owned());
    export(&argv_a).expect("origin-centered export succeeds");
    let mut argv_b = args(&base);
    argv_b.push("--center".to_string());
    argv_b.push("60,0".to_string());
    argv_b.push("--out".to_string());
    argv_b.push(centered.to_string_lossy().into_owned());
    export(&argv_b).expect("--center 60,0 export succeeds");
    let svg_o = std::fs::read_to_string(&origin).expect("origin SVG readable");
    let svg_c = std::fs::read_to_string(&centered).expect("centered SVG readable");
    let (ox, oy, ow, oh) = background_rect(&svg_o);
    let (cx, cy, cw, ch) = background_rect(&svg_c);
    assert!(
        (cx - ox - 60.0).abs() < 1e-3,
        "docs/USAGE.md line {line_no} (--center): rect x should shift exactly by +60 ({ox} → {cx})"
    );
    assert!(
        (cy - oy).abs() < 1e-3,
        "docs/USAGE.md line {line_no} (--center): rect y should be unchanged ({oy} → {cy})"
    );
    assert!(
        (cw - ow).abs() < 1e-3 && (ch - oh).abs() < 1e-3,
        "docs/USAGE.md line {line_no} (--center): frame size must be unchanged ({ow}x{oh} → {cw}x{ch})"
    );
    // The doc's own far-field example: background rect at x = 26.67.
    let example = temp_svg("center_far_field");
    let mut argv_e = args(&["--tiling", "square", "--width", "1200", "--height", "900",
                             "--scale", "0.4", "--center", "60,0"]);
    argv_e.push("--out".to_string());
    argv_e.push(example.to_string_lossy().into_owned());
    export(&argv_e).expect("far-field --center 60,0 export succeeds");
    let svg_e = std::fs::read_to_string(&example).expect("far-field SVG readable");
    let (ex, _ey, _ew, _eh) = background_rect(&svg_e);
    assert!(
        (ex - 26.67).abs() < 0.05,
        "docs/USAGE.md (far-field rect x): rect should sit at x = 26.67, got {ex}"
    );
    let _ = std::fs::remove_file(&origin);
    let _ = std::fs::remove_file(&centered);
    let _ = std::fs::remove_file(&example);

    // A malformed or non-finite --center is refused, and no SVG is written.
    let nan_path = temp_svg("center_nan");
    let mut argv_nan = args(&["--tiling", "square", "--center", "NaN,0"]);
    argv_nan.push("--out".to_string());
    argv_nan.push(nan_path.to_string_lossy().into_owned());
    let err = export(&argv_nan).expect_err("--center NaN,0 must be refused");
    assert!(
        err.contains("finite"),
        "docs/USAGE.md line {line_no} (--center finite): named parse error expected, got {err:?}"
    );
    assert!(
        !nan_path.exists(),
        "docs/USAGE.md line {line_no} (--center finite): no SVG may be written on a refusal"
    );
}

// ---- finite patches beyond their domain ------------------------------

/// `--center 500,500` on wis-12-fold / golden-bee / girih-decagon-patch
/// writes a rect-only SVG (one background rect, zero shapes, all tokens
/// finite, exit 0). The exact tile counts are narrative, not contract.
#[test]
fn usage_rect_only_svg_matches_doc() {
    let doc = usage_doc();
    let (line_no, _line) = anchor_line_for(
        &doc,
        "rect-only SVG",
        "docs/USAGE.md: rect-only SVG pin",
    );
    for tiling in ["wis-12-fold", "golden-bee", "girih-decagon-patch"] {
        let svg_path = temp_svg("rect_only");
        let mut argv = args(&[
            "--tiling", tiling,
            "--center", "500,500",
        ]);
        argv.push("--out".to_string());
        argv.push(svg_path.to_string_lossy().into_owned());
        export(&argv)
            .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (rect-only {tiling}): export must succeed, got {e:?}"));
        let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
        let rects = svg.matches("<rect ").count();
        let paths = svg.matches("<path ").count();
        let lines = svg.matches("<line ").count();
        assert_eq!(
            rects, 1,
            "docs/USAGE.md line {line_no} (rect-only {tiling}): expected exactly one background rect, got {rects}"
        );
        assert_eq!(
            paths, 0,
            "docs/USAGE.md line {line_no} (rect-only {tiling}): expected zero <path> elements, got {paths}"
        );
        assert_eq!(
            lines, 0,
            "docs/USAGE.md line {line_no} (rect-only {tiling}): expected zero <line> elements, got {lines}"
        );
        assert!(
            all_tokens_finite(&svg),
            "docs/USAGE.md line {line_no} (rect-only {tiling}): SVG tokens must be finite"
        );
        let (rx, ry, rw, rh) = background_rect(&svg);
        assert!(
            (rx - (500.0 - rw / 2.0)).abs() < 1e-3 && (ry - (500.0 - rh / 2.0)).abs() < 1e-3,
            "docs/USAGE.md line {line_no} (rect-only {tiling}): rect [{rx},{ry}] {rw}x{rh} should be centered on (500,500)"
        );
        let _ = std::fs::remove_file(&svg_path);
    }
}

// ---- rim behavior: partial subset, well-formed, never an error --------

#[test]
fn usage_rim_behavior_is_well_formed_never_an_error() {
    let doc = usage_doc();
    let (line_no, _line) = anchor_line_for(
        &doc,
        "still well-formed",
        "docs/USAGE.md: rim behavior pin",
    );
    let svg_path = temp_svg("rim");
    let mut argv = args(&[
        "--tiling", "wis-12-fold",
        "--center", "-14,0",
    ]);
    argv.push("--out".to_string());
    argv.push(svg_path.to_string_lossy().into_owned());
    export(&argv).expect("rim export must succeed (never an error)");
    let svg = std::fs::read_to_string(&svg_path).expect("SVG readable");
    assert!(
        svg.contains("<path"),
        "docs/USAGE.md line {line_no} (rim behavior): rim export must render a partial subset, got {svg}"
    );
    assert!(
        all_tokens_finite(&svg),
        "docs/USAGE.md line {line_no} (rim behavior): SVG tokens must be finite"
    );
    let _ = std::fs::remove_file(&svg_path);
}

// ---- tile budget: MAX_TILES constant + named refusal ------------------

#[test]
fn usage_max_tiles_budget_matches_doc() {
    let doc = usage_doc();
    let (line_no, _line) = anchor_line_for(
        &doc,
        "Every view is subject to the tile budget",
        "docs/USAGE.md: MAX_TILES pin",
    );
    let pos = doc.match_indices("250,000").next().map(|(i, _)| i).expect("250,000 in doc");
    // The budget constant and the doc's "250,000" must agree.
    let after = &doc[pos..];
    let mut digits = String::new();
    for c in after.chars() {
        if c.is_ascii_digit() || c == ',' {
            digits.push(c);
        } else {
            break;
        }
    }
    let doc_budget: usize = digits.replace(',', "").parse().expect("doc tile budget parses");
    assert_eq!(
        MAX_TILES, doc_budget,
        "docs/USAGE.md line {line_no} (MAX_TILES): documented {doc_budget} vs live constant {MAX_TILES}"
    );

    // Behavior: a view whose window would exceed the budget is refused
    // with the named error and no SVG written.
    let svg_path = temp_svg("max_tiles");
    let mut argv = args(&[
        "--tiling", "square",
        "--scale", "0.01",
    ]);
    argv.push("--out".to_string());
    argv.push(svg_path.to_string_lossy().into_owned());
    let err = export(&argv).expect_err("scale 0.01 must be refused by the tile budget");
    assert!(
        err.contains("too many tiles for this view — zoom in"),
        "docs/USAGE.md (MAX_TILES refusal): named error expected, got {err:?}"
    );
    assert!(
        !svg_path.exists(),
        "docs/USAGE.md (MAX_TILES refusal): no SVG may be written on a refusal"
    );
}

// ---- determinism: byte-identical across identical invocations --------

#[test]
fn usage_export_is_byte_deterministic_matches_doc() {
    let doc = usage_doc();
    let (line_no, _line) = anchor_line_for(
        &doc,
        "byte-identical across identical invocations",
        "docs/USAGE.md: determinism pin",
    );
    // Two identical invocations must produce identical bytes (the
    // mechanism behind the existing byte-determinism tests).
    let a_path = temp_svg("det_a");
    let b_path = temp_svg("det_b");
    for out in [&a_path, &b_path] {
        let mut argv = args(&["--tiling", "square", "--width", "400", "--height", "300"]);
        argv.push("--out".to_string());
        argv.push(out.to_string_lossy().into_owned());
        export(&argv).expect("determinism run must succeed");
    }
    let bytes_a = std::fs::read(&a_path).expect("SVG A readable");
    let bytes_b = std::fs::read(&b_path).expect("SVG B readable");
    assert_eq!(
        bytes_a, bytes_b,
        "docs/USAGE.md line {line_no} (determinism): identical invocations must be byte-identical"
    );
    let _ = std::fs::remove_file(&a_path);
    let _ = std::fs::remove_file(&b_path);
}

// ---- --strapwork/--deform mutual exclusion + the --decoration gate ----

#[test]
fn usage_strapwork_deform_exclusion_matches_doc() {
    let doc = usage_doc();
    let (line_no, _line) = anchor_line_for(
        &doc,
        "mutually exclusive with `--strapwork`",
        "docs/USAGE.md: --deform exclusion pin",
    );
    let argv = args(&[
        "--tiling", "square",
        "--strapwork", "45",
        "--deform", "sine", "60", "15", "1",
    ]);
    let err = parse_export(&argv).expect_err("--strapwork + --deform must be refused");
    assert!(
        err.contains("mutually exclusive"),
        "docs/USAGE.md line {line_no} (--deform exclusion): named error expected, got {err:?}"
    );

    // --decoration without an overlay flag is refused (the doc states
    // it requires `--strapwork` or `--deform`, one required).
    let (line_no2, _line2) = anchor_line_for(
        &doc,
        "ornamentation style",
        "docs/USAGE.md: --decoration gate pin",
    );
    let _ = line_no2;
    let argv = args(&["--tiling", "square", "--decoration", "fill"]);
    let err = parse_export(&argv).expect_err("decoration without overlay must be refused");
    assert!(
        err.contains("--decoration"),
        "docs/USAGE.md line {line_no2} (--decoration gate): named error expected, got {err:?}"
    );
}

// ---- --decoration styling claims --------------------------------------

#[test]
fn usage_decoration_claims_match_doc() {
    let doc = usage_doc();
    let (line_no, line) = anchor_line_for(
        &doc,
        "ignored under `--decoration`",
        "docs/USAGE.md: --mode-ignored-under-decoration pin",
    );
    assert!(
        line.contains("--mode"),
        "docs/USAGE.md line {line_no} (--mode ignored): claim must name --mode, line: {line}"
    );
    // The doc lists exactly the four styles the live parser accepts.
    let (styles_line, styles_line_text, _cells) = export_table_row(
        &doc,
        "ornamentation style",
        "docs/USAGE.md: --decoration styles pin",
    );
    for style in ["fill", "outline", "interlace", "outline-interlace"] {
        assert!(
            Decoration::parse(style).is_some(),
            "docs/USAGE.md line {styles_line} (--decoration styles): style {style:?} documented but not parseable"
        );
    }
    assert!(
        styles_line_text.contains("outline-interlace"),
        "docs/USAGE.md line {styles_line} (--decoration styles): line should list outline-interlace: {styles_line_text}"
    );
    // The --mode-is-ignored claim: the doc promises --mode is ignored
    // under --decoration (behavioral consequence is covered by the
    // existing decoration smoke tests); the claim itself is doc-coupled here.
    let _ = line_no;
}

// ---- no z-order claim --------------------------------------------------

#[test]
fn usage_no_z_order_claim_documented() {
    let doc = usage_doc();
    for claim in ["z-order", "paint order", "on top"] {
        let n = doc.matches(claim).count();
        assert_eq!(
            n, 0,
            "docs/USAGE.md: unexpected z-order-like claim {claim:?} ({n} match(es))"
        );
    }
}

// ---- param bounds/refusal: pins for the resolution entry point --------
//
// Registry-wide out-of-range/step/Bool behavior is pinned at the CLI
// resolution entry point (the `--param` loop inside `export`). The
// resolution step is parse-only for Float/Angle/Int — it enforces
// finiteness (Float/Angle) and i64 parsing (Int), never declared bounds
// or steps — so an out-of-range value flows into the tiling's
// `generate()`. Only the one tiling with a tiling-level range refusal
// (glb-binary-n7 `depth`) refuses, and that named refusal is the
// outermost behavior the CLI surfaces. Nothing here asserts the tiling's
// own output, which is the tiling-crate's job.

#[test]
fn param_bounds_float_angle_step_not_enforced_at_resolution() {
    // scale is 0.1..=50.0 step 0.05; rotation is 0.0..=360.0 step 5.0.
    // All three values below violate the declared bounds or step grid
    // and are accepted by the resolution loop (finiteness/parse only).
    for (param, value) in [
        ("scale", "60"),     // above the 50.0 max
        ("rotation", "720"), // above the 360.0 max
        ("scale", "1.03"),   // off the 0.05 grid (step not enforced)
    ] {
        let out = temp_svg("float_ok");
        let mut argv = args(&[
            "--tiling", "square",
            "--param", &format!("{param}={value}"),
            "--width", "100", "--height", "100",
        ]);
        argv.push("--out".to_string());
        argv.push(out.to_string_lossy().into_owned());
        export(&argv).unwrap_or_else(|e| {
            panic!("out-of-range {param}={value} must be accepted at resolution, got {e:?}")
        });
        assert!(out.exists(), "SVG must be written for {param}={value}");
        let _ = std::fs::remove_file(&out);
    }
}

#[test]
fn param_bounds_float_finiteness_enforced_at_resolution() {
    // NaN and infinity are refused by the finite() helper — the only
    // numeric property the resolution entry point enforces for Float/Angle.
    for (param, value) in [("scale", "nan"), ("rotation", "inf")] {
        let argv = args(&[
            "--tiling", "square",
            "--param", &format!("{param}={value}"),
        ]);
        let err = export(&argv).expect_err("non-finite must be refused");
        assert!(
            err.contains(&format!("value for parameter '{param}' must be a finite number")),
            "error must name the parameter and value: {err}"
        );
    }
}

#[test]
fn param_bounds_bool_accepted_input_set_and_rejection_is_named() {
    // Accepted set, by construction: true|on|1 -> true, false|off|0 -> false.
    for accepted in ["true", "on", "1", "false", "off", "0"] {
        let out = temp_svg("bool_ok");
        let mut argv = args(&[
            "--tiling", "penrose_p2",
            "--param", &format!("star seed={accepted}"),
            "--width", "100", "--height", "100",
        ]);
        argv.push("--out".to_string());
        argv.push(out.to_string_lossy().into_owned());
        export(&argv).unwrap_or_else(|e| {
            panic!("accepted Bool input {accepted:?} must be accepted at resolution, got {e:?}")
        });
        let _ = std::fs::remove_file(&out);
    }
    // Rejects: anything else — named error naming the id and value.
    for rejected in ["yes", "TRUE", "2"] {
        let argv = args(&[
            "--tiling", "penrose_p2",
            "--param", &format!("star seed={rejected}"),
        ]);
        let err = export(&argv).expect_err("non-accepted Bool input must be refused");
        assert_eq!(
            err,
            format!("bad boolean value for parameter 'star seed': {rejected}")
        );
    }
}

#[test]
fn param_bounds_int_out_of_range_refused_by_tiling_not_resolution() {
    // The Int spec (glb-binary-n7 `depth`) is parsed at the resolution
    // entry point with no range check — an out-of-range i64 flows into
    // generate(), which refuses with the named tiling-level refusal.
    let err = export(&args(&[
        "--tiling", "glb-binary-n7",
        "--param", "depth=6", // above the 1..=5 range
        "--width", "100", "--height", "100",
    ]))
    .expect_err("out-of-range depth must be refused by the tiling");
    assert_eq!(err, "unsupported depth — must be 0 (auto) or 1..=5");
    // A non-i64 value is refused at the resolution entry point with the
    // named parse error; no bound is named here.
    let err = export(&args(&[
        "--tiling", "glb-binary-n7",
        "--param", "depth=abc",
        "--width", "100", "--height", "100",
    ]))
    .expect_err("non-i64 depth must be refused at resolution");
    assert_eq!(err, "bad value for parameter 'depth': abc");
}

// ── θ-freedom flags (--two-point-theta / --two-point-delta /
//    --motif-offset): parse-time value validation, parse-time
//    conflicts, render-time carrier refusals. The rebuild-cells byte
//    gates live in `mod tests` (classic agreement / two-run
//    determinism / defaulting / the 3-12-12 engine-split pin); the
//    wrapper-level cell pins live in tess-tilings' theta_search
//    tests. ──

#[test]
fn theta_freedom_flags_parse_value_validation() {
    // Range: --two-point-delta is a fraction in [0.0, 1.0] at parse
    // time (the engine range; the v2 search grid is [0.0, 0.5]).
    for v in ["1.5", "-0.1", "2"] {
        let err = parse_export(&args(&["--tiling", "square", "--two-point-delta", v]))
            .unwrap_err();
        assert!(
            err.contains("[0.0, 1.0]"),
            "delta {v} must be range-refused, got {err:?}"
        );
    }
    // Finite: non-finite values are named parse errors on both
    // two-point flags.
    for (flag, v) in [
        ("--two-point-theta", "nan"),
        ("--two-point-theta", "inf"),
        ("--two-point-delta", "nan"),
    ] {
        let err = parse_export(&args(&["--tiling", "square", flag, v])).unwrap_err();
        assert!(
            err.contains(flag) && err.contains("finite"),
            "{flag} {v} must be finite-refused, got {err:?}"
        );
    }
    // --motif-offset: comma-separated finite f64s; an empty or
    // non-numeric part is a named parse error carrying the offset
    // index.
    let err = parse_export(&args(&["--tiling", "square", "--motif-offset", ""])).unwrap_err();
    assert!(
        err.contains("--motif-offset"),
        "an empty list must be refused, got {err:?}"
    );
    let err = parse_export(&args(&["--tiling", "square", "--motif-offset", "5,x"])).unwrap_err();
    assert!(
        err.contains("--motif-offset offset 1"),
        "a bad part must name its index, got {err:?}"
    );
    let err = parse_export(&args(&["--tiling", "square", "--motif-offset", "5,,5"])).unwrap_err();
    assert!(
        err.contains("--motif-offset offset 1"),
        "an empty middle part must be refused, got {err:?}"
    );
    // Missing values are named (the shared next() contract).
    let err = parse_export(&args(&["--tiling", "square", "--two-point-theta"])).unwrap_err();
    assert!(
        err.contains("missing value for --two-point-theta"),
        "got {err:?}"
    );
    // The allowed compositions parse: --strapwork and (for the
    // two-point pair) the medallion flags are NOT conflicts.
    parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--two-point-theta", "38",
    ]))
    .expect("two-point × --strapwork is not a conflict");
    parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--medallion-weave",
        "--two-point-delta", "0.25",
    ]))
    .expect("two-point × the medallion flags is not a conflict");
    parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--motif-offset", "5,5",
    ]))
    .expect("--motif-offset × --strapwork is not a conflict");
}

#[test]
fn theta_freedom_flags_parse_conflicts() {
    // The two-point pair × --deform (one message names the pair).
    let err = parse_export(&args(&[
        "--tiling", "square", "--two-point-theta", "38",
        "--deform", "sine", "60", "15", "1",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--two-point-theta/--two-point-delta") && err.contains("--deform"),
        "two-point × --deform must name both, got {err:?}"
    );
    // --two-point-delta alone hits the same pair conflict.
    let err = parse_export(&args(&[
        "--tiling", "square", "--two-point-delta", "0.25",
        "--deform", "linear", "1", "0", "0", "1",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--two-point-theta/--two-point-delta"),
        "got {err:?}"
    );
    // --motif-offset × --deform.
    let err = parse_export(&args(&[
        "--tiling", "square", "--motif-offset", "5,5",
        "--deform", "radial", "1", "0", "0", "0", "1", "2",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--motif-offset") && err.contains("--deform"),
        "got {err:?}"
    );
    // --motif-offset × the medallion-layer readers (each refusal
    // names both flags).
    for (extra, flag) in [
        (vec!["--medallion-weave"], "--medallion-weave"),
        (vec!["--motif", "aa"], "--motif"),
        (vec!["--interstitial-weave", "star:45"], "--interstitial-weave"),
    ] {
        let mut argv: Vec<&str> = vec![
            "--tiling",
            "dodecagon-hexagram-honeycomb",
            "--strapwork",
            "60",
        ];
        if flag == "--motif" {
            // `--motif`'s carrier is penrose/ammann-beenker; `aa` is
            // one of its known motif names (the conflict fires at
            // parse time before any carrier check).
            argv = vec!["--tiling", "penrose", "--strapwork", "36"];
        }
        argv.extend_from_slice(&extra);
        argv.extend_from_slice(&["--motif-offset", "5,5"]);
        let err = parse_export(&args(&argv)).unwrap_err();
        assert!(
            err.contains(flag) && err.contains("--motif-offset"),
            "{flag} × --motif-offset must name both flags, got {err:?}"
        );
    }
}

#[test]
fn theta_freedom_flags_render_carrier_refusals() {
    // Non-carriers are named render refusals (the wrappers refuse in
    // the rebuild branch; parse accepts — the carrier is resolved in
    // the pipeline, the parse/render split the USAGE rows document).
    let err = export(&args(&[
        "--tiling", "square", "--two-point-theta", "38",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(
        err.contains("two-point carriers") && err.contains("square"),
        "square must be refused by name, got {err:?}"
    );
    let err = export(&args(&[
        "--tiling", "square", "--motif-offset", "5,5",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(
        err.contains("motif-theta carriers") && err.contains("square"),
        "got {err:?}"
    );
    // Cross-family refusals: each freedom flag refuses the other
    // family's carriers by name.
    let err = export(&args(&[
        "--tiling", "hankin-4-8-8-motifs", "--two-point-theta", "38",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(err.contains("two-point carriers"), "got {err:?}");
    let err = export(&args(&[
        "--tiling", "hankin-square-two-point", "--motif-offset", "5,5",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(err.contains("motif-theta carriers"), "got {err:?}");
    // Class-count mismatches are named refusals.
    let err = export(&args(&[
        "--tiling", "hankin-4-8-8-motifs", "--motif-offset", "5",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(
        err.contains("one offset per tile class") && err.contains("2 classes"),
        "got {err:?}"
    );
    let err = export(&args(&[
        "--tiling", "hankin-3-12-12", "--motif-offset", "0,0",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(
        err.contains("one offset per tile class") && err.contains("3 classes"),
        "got {err:?}"
    );
    // The `--param` refusal on a carrier hints its freedom flags (the
    // cell freedoms are typed flags, not --param parameters; the hint
    // never makes --param an alternate spelling).
    let err = export(&args(&[
        "--tiling", "hankin-square-two-point", "--param", "theta_e=38",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(
        err.contains("unknown parameter 'theta_e'") && err.contains("--two-point-theta"),
        "the refusal must hint the freedom flags, got {err:?}"
    );
    let err = export(&args(&[
        "--tiling", "hankin-3-12-12", "--param", "offset=5",
        "--width", "200", "--height", "200",
    ]))
    .unwrap_err();
    assert!(err.contains("--motif-offset"), "got {err:?}");
}

// ---- --strap-lines gate row (user ruling 2026-12-04) -----------------

/// The doc row states the strap-line style's exclusions; parse_export
/// enforces them as named parse errors, and every composing flag
/// parses. Failures name the file + line + claim.
#[test]
fn usage_strap_lines_gates_match_doc() {
    let doc = usage_doc();
    let claim = "docs/USAGE.md: --strap-lines gate pin";

    // Doc side: the claims live on the --strap-lines row.
    let (line_no, _line, cells) =
        export_table_row(&doc, "strap-line render style", claim);
    assert!(
        cells[1].contains("--strap-lines"),
        "docs/USAGE.md line {line_no} (--strap-lines row): flag cell {:?} should name --strap-lines",
        cells[1]
    );
    assert!(
        cells[3].contains("mutually exclusive with the renders that replace the tiling render")
            && cells[3].contains("--dual-overlay"),
        "docs/USAGE.md line {line_no} (--strap-lines exclusions): meaning cell {:?} must name the --decoration/--strapwork-bands/--dual-overlay exclusions",
        cells[3]
    );

    // Code side: every exclusion is a named parse error.
    let err = parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--decoration", "fill", "--strap-lines",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--strap-lines") && err.contains("--decoration"),
        "docs/USAGE.md line {line_no} (--strap-lines refused with --decoration): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "hexagram", "--strapwork", "60", "--strapwork-bands", "--strap-lines",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--strap-lines") && err.contains("--strapwork-bands"),
        "docs/USAGE.md line {line_no} (--strap-lines refused with --strapwork-bands): named parse error expected, got {err:?}"
    );
    let err = parse_export(&args(&[
        "--tiling", "square", "--dual-overlay", "--strap-lines",
    ]))
    .unwrap_err();
    assert!(
        err.contains("--strap-lines") && err.contains("--dual-overlay"),
        "docs/USAGE.md line {line_no} (--strap-lines refused with --dual-overlay): named parse error expected, got {err:?}"
    );
    // --abs carries only --out: the strap-line flag rides the audit.
    let err = parse_export(&args(&["--abs", "sphere-33", "--strap-lines"])).unwrap_err();
    assert!(
        err.contains("--abs renders carry only --out"),
        "docs/USAGE.md line {line_no} (--strap-lines with --abs): the carry audit must refuse it, got {err:?}"
    );

    // The composing flags parse.
    parse_export(&args(&["--tiling", "square", "--strap-lines"]))
        .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines): bare flag must parse: {e}"));
    parse_export(&args(&[
        "--tiling", "square", "--strap-lines", "--mirror", "--highlight-supertiles",
        "--tile-marks", "--symmetry-overlay", "--vertex-orbits", "--highlight-reflected",
        "--large-tile-outline",
    ]))
    .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines composition): the documented composing flags must parse: {e}"));
    parse_export(&args(&[
        "--tiling", "square", "--strapwork", "45", "--strap-lines",
    ]))
    .unwrap_or_else(|e| panic!("docs/USAGE.md line {line_no} (--strap-lines + --strapwork): must parse: {e}"));
}
