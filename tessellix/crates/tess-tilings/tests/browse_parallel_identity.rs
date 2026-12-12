//! Byte-identity tests: `browse_tabs_with_parallel` (the scoped-thread
//! fan-out) must produce a byte-identical `Vec<Tab>` to the serial
//! `browse_tabs_with` — the two entry points share the same private
//! grouping/sort tail, so they cannot drift.
//!
//! `Tab`/`CardMeta` carry no derived `PartialEq`, so equality here is
//! exact Debug-string comparison over every rendered field plus
//! structural checks (tab count, category order, card counts).
// T-9 feature gate: imports uniform + pentagons + arrangements family
// cards — honest union of the three.
#![cfg(all(feature = "uniform", feature = "pentagons", feature = "arrangements"))]

use tess_core::{browse_tabs_with, browse_tabs_with_parallel, Registry, Tab};

use tess_tilings::classification;
use tess_tilings::families::arrangements::pinwheel::PinwheelTiling;
use tess_tilings::families::arrangements::pythagorean::PythagoreanTiling;
use tess_tilings::families::arrangements::windmill::spec as windmill_spec;
use tess_tilings::families::pentagons::pentagon1::spec as pentagon1_spec;
use tess_tilings::families::pentagons::pentagon2::spec as pentagon2_spec;
use tess_tilings::families::pentagons::pentagon3::spec as pentagon3_spec;
use tess_tilings::families::uniform::archimedean::{rhombitrihexagonal, snub_square, truncated_square};
use tess_tilings::families::uniform::hexagon::spec as hexagon_spec;
use tess_tilings::families::uniform::square::spec as square_spec;
use tess_tilings::families::uniform::triangle::spec as triangle_spec;

/// Structural + exact equality of the two tab lists. Panic messages
/// name the context (e.g. "N=8 full registry") for the failing case.
fn assert_same_tabs(serial: &[Tab], parallel: &[Tab], context: &str) {
    assert_eq!(serial.len(), parallel.len(), "{context}: tab count");
    for (s, p) in serial.iter().zip(parallel) {
        assert_eq!(s.category, p.category, "{context}: category order");
        assert_eq!(
            s.cards.len(),
            p.cards.len(),
            "{context}: {} card count",
            s.category
        );
        for (sc, pc) in s.cards.iter().zip(p.cards.iter()) {
            assert_eq!(
                format!("{:?}", sc),
                format!("{:?}", pc),
                "{context}: card {:?} differs",
                sc.id
            );
        }
    }
}

/// A small stress registry: 12 built-in tilings across the uniform,
/// pentagon, windmill/pinwheel/pythagorean and archimedean families.
fn small_registry() -> Registry {
    let r = Registry::new()
        .register(square_spec())
        .register(hexagon_spec())
        .register(triangle_spec())
        .register(truncated_square())
        .register(rhombitrihexagonal())
        .register(snub_square())
        .register(pentagon1_spec())
        .register(pentagon2_spec())
        .register(pentagon3_spec())
        .register(windmill_spec())
        .register(PinwheelTiling)
        .register(PythagoreanTiling);
    assert_eq!(r.len(), 12, "stress registry must be exactly 12 built-ins");
    r
}

#[test]
fn full_registry_serial_vs_parallel() {
    // Full registry (249 tilings): serial 1x, parallel 3x (N=8).
    let registry = tess_tilings::registry();
    let serial = browse_tabs_with(&registry, classification);
    for rep in 0..3 {
        let parallel = browse_tabs_with_parallel(&registry, classification, 8);
        assert_same_tabs(&serial, &parallel, &format!("full registry N=8 rep {rep}"));
    }
    // N = 1 (degenerate fan-out), N = 2 and N = 8 all match serial.
    for workers in [1, 2, 8] {
        let parallel = browse_tabs_with_parallel(&registry, classification, workers);
        assert_same_tabs(&serial, &parallel, &format!("full registry N={workers}"));
    }
}

#[test]
fn small_registry_stress_repeated_n8() {
    // Small registry (12 tilings): serial 1x, then 10 reps of N=8.
    let registry = small_registry();
    let serial = browse_tabs_with(&registry, classification);
    for rep in 0..10 {
        let parallel = browse_tabs_with_parallel(&registry, classification, 8);
        assert_same_tabs(&serial, &parallel, &format!("stress N=8 rep {rep}"));
    }
}

#[test]
fn small_registry_n1_n8_identical_to_serial() {
    // Worker-count independence on the small registry: N=1, N=2, N=8
    // and N=64 (more workers than cards) all equal serial.
    let registry = small_registry();
    let serial = browse_tabs_with(&registry, classification);
    for workers in [1, 2, 8, 64] {
        let parallel = browse_tabs_with_parallel(&registry, classification, workers);
        assert_same_tabs(&serial, &parallel, &format!("stress N={workers}"));
    }
}

#[test]
fn empty_registry_matches_serial() {
    let registry = Registry::new();
    let serial = browse_tabs_with(&registry, classification);
    let parallel = browse_tabs_with_parallel(&registry, classification, 8);
    assert_same_tabs(&serial, &parallel, "empty registry N=8");
    assert!(serial.iter().all(|t| t.cards.is_empty()), "empty registry yields empty tabs");
}
