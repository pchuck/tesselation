use std::sync::OnceLock;

use tess_tilings::sweep::{run_sweep, REGION, SweepOutcome};

/// Shared, process-wide `run_sweep("square", REGION)` outcome.
/// The outcome is pure (registry + classification, no test state),
/// so every direct-`run_sweep` test shares it: the expensive
/// ~28 s sweep is paid once per test binary instead of once per
/// test. All consumers read it read-only.
static SHARED_OUTCOME: OnceLock<SweepOutcome> = OnceLock::new();

pub(crate) fn shared_outcome() -> &'static SweepOutcome {
    SHARED_OUTCOME.get_or_init(|| {
        let reg = tess_tilings::registry();
        let tiling = reg.get("square").expect("square registered");
        run_sweep(tiling, &REGION)
    })
}
