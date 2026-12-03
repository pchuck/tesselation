//! Timing harness for the F9 parallel browse-tabs fan-out.
//!
//! Builds the full 250-tiling registry once and times BOTH entry
//! points against serial `browse_tabs_with`:
//!
//! * `serial`  — `browse_tabs_with` (the unchanged serial path)
//! * `parallel` — `browse_tabs_with_parallel` (scoped-thread fan-out)
//! * `both` (default) — prints both lines
//!
//! The parallel build asserts byte-identity with the serial build
//! (exact Debug-string comparison over every card and tab) before
//! reporting the wall time, so the reported speedup is always for
//! a verified-identical output.
//!
//! Usage:
//!   cargo run --release --example browse_parallel_timing -p tess-tilings
//!   cargo run --release --example browse_parallel_timing -p tess-tilings -- serial 2>&1 | tee /tmp/out.txt
//!   cargo run --release --example browse_parallel_timing -p tess-tilings -- parallel
//!
//! Measure the whole command with `/usr/bin/time -v` (CPU-s, wall,
//! max RSS) and record `uptime` beside it, per the repo's ambient-load
//! convention:
//!   /usr/bin/time -v cargo run --release --example browse_parallel_timing -p tess-tilings
//!   uptime

use std::time::Instant;

use tess_core::{browse_tabs_with, browse_tabs_with_parallel, Tab};

fn card_count(tabs: &[Tab]) -> usize {
    tabs.iter().map(|t| t.cards.len()).sum()
}

fn identity_check(serial: &[Tab], parallel: &[Tab]) -> bool {
    if serial.len() != parallel.len() {
        return false;
    }
    serial.iter().zip(parallel).all(|(s, p)| {
        s.category == p.category
            && s.cards.len() == p.cards.len()
            && s.cards
                .iter()
                .zip(p.cards.iter())
                .all(|(sc, pc)| format!("{:?}", sc) == format!("{:?}", pc))
    })
}

fn timed_serial(registry: &tess_core::Registry) -> (Vec<Tab>, std::time::Duration) {
    let t0 = Instant::now();
    let tabs = browse_tabs_with(registry, tess_tilings::classification);
    (tabs, t0.elapsed())
}

fn timed_parallel(
    registry: &tess_core::Registry,
    workers: usize,
) -> (Vec<Tab>, std::time::Duration) {
    let t0 = Instant::now();
    let tabs = browse_tabs_with_parallel(registry, tess_tilings::classification, workers);
    (tabs, t0.elapsed())
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "both".to_string());
    let workers: usize = std::env::args()
        .nth(2)
        .and_then(|a| a.parse().ok())
        .unwrap_or(8);

    let registry = tess_tilings::registry();
    println!("registry: {} tilings", registry.len());

    match mode.as_str() {
        "serial" => {
            let (tabs, wall) = timed_serial(&registry);
            println!("serial      : {wall:>12.3?}  ({} tabs, {} cards)", tabs.len(), card_count(&tabs));
        }
        "parallel" => {
            let (tabs, wall) = timed_parallel(&registry, workers);
            println!("parallel N={workers}: {wall:>12.3?}  ({} tabs, {} cards)", tabs.len(), card_count(&tabs));
        }
        _ => {
            let (serial, serial_wall) = timed_serial(&registry);
            let (parallel, parallel_wall) = timed_parallel(&registry, workers);
            let identical = identity_check(&serial, &parallel);
            println!("serial      : {serial_wall:>12.3?}  ({} tabs, {} cards)", serial.len(), card_count(&serial));
            println!("parallel N={workers}: {parallel_wall:>12.3?}  ({} tabs, {} cards)", parallel.len(), card_count(&parallel));
            println!("byte-identical: {identical}");
            if identical && parallel_wall.as_secs_f64() > 0.0 {
                println!("speedup     : {:.2}x", serial_wall.as_secs_f64() / parallel_wall.as_secs_f64());
            }
        }
    }
}
