//! Engine output contract pins — review 2026-12-12 T-8.
//!
//! The theta v2 leaderboard document and the explore leaderboard / CSV /
//! gallery bytes are engine output, so their contracts are pinned HERE —
//! at the tess-tilings surface — instead of in tess-tui's suite (the
//! slowest gate for engine work: every pin used to require a full TUI
//! suite run to validate). The tess-tui `theta` / `explore` commands are
//! thin delegates to the same library functions these tests pin
//! (`theta_search::v2_document`, `sweep::leaderboard_json`,
//! `sweep::leaderboard_csv`, `sweep::write_gallery`); the tess-tui side
//! keeps only the CLI-parse and doc-coupling pins.
//!
//! Moved verbatim from tess-tui's `tests_theta_contract` /
//! `tests_explore` modules (the review-T1 twins), with two adaptations:
//!
//! * no absolute byte-length pins (review T-1 policy — the tess-tui
//!   structure gate had already dropped them; none are reintroduced
//!   here); the bar is the two-run byte identity (portable, still a
//!   strong regression gate) plus the structural assertions;
//! * the CLI-level two-run tests run at the library surface: they write
//!   the builders' bytes to temp files exactly the way the CLI does
//!   (the CLI adds only argument parsing + `std::fs::write`, both
//!   pinned on the tess-tui side).
//!
//! No golden files, no RNG, no time — the engines are pure.
// T-9 feature gate: the theta pipeline consumes the uniform contact
// substrates (square, truncated-square) + the islamic hankin freedom
// axes; the explore pins consume the same pair (the square sweep + the
// hankin θ-axis gallery). Honest union of the two.
// Review 2026-12-12 T-2(c): the engines themselves (`sweep`,
// `theta_search`) are behind the non-default `research` feature, so the
// contract pins compile only when the engines do — the default lane
// skips this target's contents entirely.
#![cfg(all(
    feature = "uniform",
    feature = "islamic",
    feature = "research"
))]

use std::path::Path;
use std::sync::OnceLock;

use tess_tilings::sweep::{
    leaderboard_csv, leaderboard_json, run_sweep, write_gallery, REGION, SweepOutcome,
};
use tess_tilings::theta_search::v2_document;

// ---------------------------------------------------------------------------
// theta — the whole-search v2 leaderboard document
// ---------------------------------------------------------------------------

#[test]
fn theta_v2_document_is_two_run_byte_identical() {
    // B1 (document level): the whole-search v2 emission is a pure
    // function of the fixed probe — two full search + refinement +
    // emission passes produce the same bytes.
    // PERF (M312 shape preserved, test-only): the two independent
    // full-search passes run concurrently in scoped threads — each still
    // builds its own FRESH registry (the M304 cache never reaches
    // theta_search's internal `crate::registry()` calls), so the two-run
    // byte-identity contract is preserved exactly; only wall time drops.
    // The byte/count asserts stay on this thread, in the original order.
    let (a, n_a, b, n_b) = std::thread::scope(|s| {
        let ha = s.spawn(|| v2_document());
        let hb = s.spawn(|| v2_document());
        let (a, n_a) = ha.join().expect("theta run A thread");
        let (b, n_b) = hb.join().expect("theta run B thread");
        (a, n_a, b, n_b)
    });
    assert_eq!(a, b, "theta v2 document two-run byte identity");
    assert_eq!(n_a, n_b, "refined row count is deterministic");
    assert!(
        a.starts_with("{\"schema\": \"theta-search-leaderboard/v2\""),
        "the document must lead with the v2 schema"
    );
}

#[test]
fn theta_v2_document_structure_gate() {
    // B2 (in-suite gate, made portable per review 2026-12-12 T-1): the
    // absolute pins on the banked artifact (137,591 B + FNV-1a-64
    // 0x1a807fe9b7013ece, sha256 dedebfc6…4217) were dropped —
    // full-precision float serialization differs across
    // toolchains/machines, so an absolute byte identity only holds
    // on the banking host. The portable bar stays: the structural
    // assertions below (refined row count + schema/region prefix)
    // plus the two-run byte-identity gate above
    // (theta_v2_document_is_two_run_byte_identical), which re-runs
    // the full pipeline and compares bytes.
    let (json, refined_n) = v2_document();
    assert_eq!(refined_n, 18, "refined row count");
    assert!(
        json.starts_with("{\"schema\": \"theta-search-leaderboard/v2\", \"region\":"),
        "schema + region must lead the document"
    );
}

#[test]
fn theta_cli_two_runs_produce_identical_bytes() {
    // B1 (CLI level, at the library surface): two independent full
    // `v2_document()` runs, each written to its own file exactly the way
    // `tess-tui theta --out` writes it, must produce identical file
    // bytes (mirrors explore_two_runs_produce_identical_bytes). The
    // tess-tui CLI layer adds only parse_theta + std::fs::write, both
    // pinned on the tess-tui side.
    let tmp = std::env::temp_dir();
    let name = std::process::id().to_string();
    let out_a = tmp.join(format!("tess_theta_a_{name}.json"));
    let out_b = tmp.join(format!("tess_theta_b_{name}.json"));
    // PERF (M312 shape preserved, test-only): the two independent runs
    // execute concurrently in scoped threads — each still builds its own
    // FRESH registry and writes its own file, so the CLI two-run
    // byte-identity contract is preserved exactly.
    std::thread::scope(|s| {
        let ha = s.spawn(|| {
            let (json, _refined_n) = v2_document();
            std::fs::write(&out_a, json).expect("write theta run A");
        });
        let hb = s.spawn(|| {
            let (json, _refined_n) = v2_document();
            std::fs::write(&out_b, json).expect("write theta run B");
        });
        ha.join().expect("theta run A thread");
        hb.join().expect("theta run B thread");
    });
    assert_eq!(
        std::fs::read(&out_a).unwrap(),
        std::fs::read(&out_b).unwrap(),
        "theta CLI two-run byte identity"
    );
    let _ = std::fs::remove_file(&out_a);
    let _ = std::fs::remove_file(&out_b);
}

// ---------------------------------------------------------------------------
// explore — the leaderboard / CSV / gallery contracts
// ---------------------------------------------------------------------------

/// Shared, process-wide `run_sweep("square", REGION)` outcome — the
/// tess-tui `tests_shared` shape: the outcome is pure (registry +
/// classification, no test state), so every direct-`run_sweep` test
/// shares it: the expensive sweep is paid once per test binary instead
/// of once per test. All consumers read it read-only.
static SHARED_OUTCOME: OnceLock<SweepOutcome> = OnceLock::new();

fn shared_outcome() -> &'static SweepOutcome {
    SHARED_OUTCOME.get_or_init(|| {
        let reg = tess_tilings::registry();
        let tiling = reg.get("square").expect("square registered");
        run_sweep(tiling, &REGION)
    })
}

#[test]
fn explore_leaderboard_is_byte_deterministic() {
    let outcome = shared_outcome();
    let a = leaderboard_json(outcome);
    let b = leaderboard_json(outcome);
    assert_eq!(a, b);
    assert!(a.contains("\"schema\": \"pic-explorer-leaderboard/v1\""));
}

/// One full `tess-tui explore` pipeline run (the command's engine +
/// document path, verbatim call order): FRESH registry → sweep →
/// leaderboard JSON + CSV + gallery written to the three given paths.
fn explore_run(json: &Path, csv: &Path, gallery: &Path) -> Result<(), String> {
    let registry = tess_tilings::registry();
    let tiling = registry
        .get("square")
        .ok_or_else(|| "unknown tiling: square".to_string())?;
    let outcome = run_sweep(tiling, &REGION);
    std::fs::write(json, leaderboard_json(&outcome))
        .map_err(|e| format!("failed to write {}: {e}", json.display()))?;
    std::fs::write(csv, leaderboard_csv(&outcome))
        .map_err(|e| format!("failed to write {}: {e}", csv.display()))?;
    write_gallery(&outcome, gallery.to_str().unwrap(), 3)?;
    Ok(())
}

#[test]
fn explore_two_runs_produce_identical_bytes() {
    // Two independent explore pipelines — each builds its own FRESH
    // registry + sweep (the M304 cache is untouched) and writes its own
    // output files, so the two-run byte-identity contract is preserved
    // exactly (moved from tess-tui's tests_explore; the M312
    // scoped-thread shape is preserved). The byte/file comparisons stay
    // on this thread.
    let tmp = std::env::temp_dir();
    let name = std::process::id().to_string();
    let json_a = tmp.join(format!("tess_explore_a_{name}.json"));
    let json_b = tmp.join(format!("tess_explore_b_{name}.json"));
    let csv_a = tmp.join(format!("tess_explore_a_{name}.csv"));
    let csv_b = tmp.join(format!("tess_explore_b_{name}.csv"));
    let dir_a = tmp.join(format!("tess_explore_gallery_a_{name}"));
    let dir_b = tmp.join(format!("tess_explore_gallery_b_{name}"));
    std::thread::scope(|s| {
        let ha = s.spawn(|| explore_run(&json_a, &csv_a, &dir_a).expect("explore run A succeeds"));
        let hb = s.spawn(|| explore_run(&json_b, &csv_b, &dir_b).expect("explore run B succeeds"));
        ha.join().expect("explore run A thread");
        hb.join().expect("explore run B thread");
    });
    assert_eq!(std::fs::read(&json_a).unwrap(), std::fs::read(&json_b).unwrap(), "JSON bytes");
    assert_eq!(std::fs::read(&csv_a).unwrap(), std::fs::read(&csv_b).unwrap(), "CSV bytes");
    let mut a_files: Vec<_> = std::fs::read_dir(&dir_a).unwrap().map(|e| e.unwrap().file_name()).collect();
    let mut b_files: Vec<_> = std::fs::read_dir(&dir_b).unwrap().map(|e| e.unwrap().file_name()).collect();
    a_files.sort();
    b_files.sort();
    assert_eq!(a_files, b_files, "gallery file sets match");
    assert!(!a_files.is_empty(), "gallery must write at least one SVG");
    for f in &a_files {
        assert_eq!(
            std::fs::read(dir_a.join(f)).unwrap(),
            std::fs::read(dir_b.join(f)).unwrap(),
            "gallery bytes for {:?}",
            f
        );
    }
    let _ = std::fs::remove_dir_all(&dir_a);
    let _ = std::fs::remove_dir_all(&dir_b);
    let _ = std::fs::remove_file(&json_a);
    let _ = std::fs::remove_file(&json_b);
    let _ = std::fs::remove_file(&csv_a);
    let _ = std::fs::remove_file(&csv_b);
}