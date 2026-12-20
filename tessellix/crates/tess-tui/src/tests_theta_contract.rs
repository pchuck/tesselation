// Doc-vs-code coupling pins for docs/USAGE.md's `theta` section
// (modeled on the explore contract module): the theta flag set matches
// parse_theta. Review 2026-12-12 T-8: the engine-side byte gates moved
// to tess-tilings' `tests/engine_output_contract.rs` (the emission is
// library-side now — `tess_tilings::theta_search::v2_document` — so the
// two-run identity + structure pins validate engine changes at the
// tilings surface; the banked artifact's absolute pins were already
// dropped per review T-1). No CLI process spawn; purely test-only.

use super::parse_theta;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn usage_doc() -> String {
    // Baked into the binary at compile time (include_str!) — the doc
    // and the compiled pins share one commit; a docs/USAGE.md change
    // forces a recompile, closing the mid-suite doc/binary race
    // window.
    include_str!("../../../docs/USAGE.md").to_string()
}

#[test]
fn usage_theta_flag_set_matches_code() {
    let doc = usage_doc();
    // The theta table documents exactly the flag set parse_theta
    // accepts: the --out row (default stdout), matched by its unique
    // meaning-cell anchor.
    let anchor = "write the v2 leaderboard JSON to PATH instead of printing it";
    let positions: Vec<usize> = doc.match_indices(anchor).map(|(i, _)| i).collect();
    assert_eq!(
        positions.len(),
        1,
        "docs/USAGE.md: the theta --out row anchor must be unique"
    );
    let line_start = doc[..positions[0]].rfind('\n').map(|p| p + 1).unwrap_or(0);
    let line_end = doc[positions[0]..]
        .find('\n')
        .map(|i| positions[0] + i)
        .unwrap_or(doc.len());
    let line = &doc[line_start..line_end];
    let cells: Vec<String> = line.split('|').map(|c| c.trim().to_string()).collect();
    assert!(
        cells.len() >= 4,
        "docs/USAGE.md: theta --out row must be flag|default|meaning: {line:?}"
    );
    let doc_flag = cells[1]
        .trim_start_matches('`')
        .trim_end_matches('`')
        .split(' ')
        .next()
        .unwrap();
    assert_eq!(
        doc_flag, "--out",
        "docs/USAGE.md: theta table row flag cell: {line:?}"
    );
    // The section exists, names the v2 schema exactly once, and
    // states the emission path this subcommand reuses.
    assert_eq!(
        doc.matches("`theta-search-leaderboard/v2`").count(),
        1,
        "docs/USAGE.md: the theta section must name the v2 schema exactly once"
    );
    assert!(
        doc.contains("**theta** —"),
        "docs/USAGE.md: the theta walkthrough paragraph must be present"
    );
    assert!(
        doc.contains("`run_search` → `run_refinement` → `leaderboard_json_v2_with`"),
        "docs/USAGE.md: the theta section must state the caller-computed emission path"
    );
    // Each documented flag parses (both spellings); unknown options
    // are named parse errors.
    for flag in ["--out", "-o"] {
        parse_theta(&args(&[flag, "x"]))
            .unwrap_or_else(|e| panic!("docs/USAGE.md: theta {flag} must parse ({e})"));
    }
    let err = parse_theta(&args(&["--bogus"])).unwrap_err();
    assert!(
        err.contains("unknown option --bogus"),
        "docs/USAGE.md: unknown theta option must be a named parse error, got {err:?}"
    );
}
