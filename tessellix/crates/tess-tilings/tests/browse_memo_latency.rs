//! M6 measurement: full-registry browse build latency, cold (the first
//! build in the process — the probe memo is empty, so every card pays
//! one bounded probe generation) vs warm (every later build — served
//! from the memo, zero probe generations). Ignored by default; run with
//!
//! ```sh
//! cargo test -p tess-tilings --test browse_memo_latency -- --ignored --nocapture
//! ```
//!
//! The warm build must be byte-identical to the cold build and orders
//! of magnitude faster: the probe generation is the only expensive part
//! of the build loop (`assemble_tabs` is grouping + stable sorts over
//! the registry), so a warm build that still paid the probes could not
//! be that much faster. The exact per-identity hit counts live in
//! tess-core's `browse::tests::memo_counts_are_exact_per_identity`
//! (tess-core's `#[cfg(test)]` counters are not visible across the crate
//! boundary; this binary measures the wall-clock consequence instead).
//!
//! Ordering note: the serial cold build must be the first build in the
//! process (the memo is process-wide), so the parallel measurement
//! below runs warm — the GUI's `start_tab_load` fan-out shape — and the
//! parallel cold cost is the historical ~36 CPU-s figure quoted in the
//! browse module docs (F9), not re-measured here.

use std::time::Instant;

use tess_core::{browse_tabs_with, browse_tabs_with_parallel, Tab};
use tess_tilings::{classification, registry};

/// Render a tab list to a comparable string (`Tab` carries no derived
/// `PartialEq`/`Debug`; every `CardMeta` field is rendered through its
/// `Debug`, in order).
fn render_tabs(tabs: &[Tab]) -> String {
    let mut out = String::new();
    for tab in tabs {
        out.push_str(&format!("{:?}[", tab.category));
        for (i, c) in tab.cards.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push_str(&format!("{c:?}"));
        }
        out.push_str("]\n");
    }
    out
}

#[test]
#[ignore = "measurement: full-registry browse cold/warm latency (M6 probe memo)"]
fn full_registry_browse_cold_vs_warm() {
    let reg = registry();
    let n = reg.len();
    let loadavg = std::fs::read_to_string("/proc/loadavg")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "<unavailable>".to_string());

    // --- serial path: cold (memo empty) then warm (memo saturated) ---
    let t0 = Instant::now();
    let cold = browse_tabs_with(&reg, classification);
    let cold_serial = t0.elapsed();

    let t1 = Instant::now();
    let warm = browse_tabs_with(&reg, classification);
    let warm_serial = t1.elapsed();

    // --- parallel path (the GUI's start_tab_load fan-out), warm ---
    let t2 = Instant::now();
    let warm_par = browse_tabs_with_parallel(&reg, classification, 8);
    let warm_parallel = t2.elapsed();

    // Identical schema: every rendered field of every card, in order.
    assert_eq!(
        render_tabs(&cold),
        render_tabs(&warm),
        "cold and warm serial builds must be byte-identical"
    );
    assert_eq!(
        render_tabs(&cold),
        render_tabs(&warm_par),
        "warm parallel build must be byte-identical to the cold serial build"
    );

    let card_total: usize = cold.iter().map(|t| t.cards.len()).sum();
    println!("loadavg: {loadavg}");
    println!("registry: {n} tilings, {card_total} cards (secondary memberships included)");
    println!("serial   cold: {cold_serial:?}   warm: {warm_serial:?}");
    println!(
        "serial   speedup: {:.0}x",
        cold_serial.as_secs_f64() / warm_serial.as_secs_f64()
    );
    println!("parallel warm (N=8): {warm_parallel:?}");

    // The memo must skip the probes entirely on a warm build: the probe
    // generation is the dominant cost of the build, so a warm build that
    // still paid them could not be 5x faster. (The measured ratio is
    // ~1000x — the memo turns a seconds-long build into a sort.)
    assert!(
        warm_serial < cold_serial / 5,
        "warm build {warm_serial:?} still looks like it paid the probes (cold {cold_serial:?})"
    );
}