//! T-5 per-family generate-latency guard + re-baselining measurement tool.
//!
//! The gate (`perf_all_families_warm_budget`): for each of the eleven
//! tiling families, build that family's family-scoped registry, fetch the
//! representative card, and time `generate` under the GUI's
//! regenerate-every-frame contract: one discarded cold call, then 3 warm
//! calls, median of 3 as the family's latency. Per-family caps follow
//! `.scratch/review-fixes/PERFAUDIT.md` §A.4 —
//! `max(25 ms floor, 50× measured warm-median)`, measured 2026-12-11 on
//! this box (debug build, default params): the 25 ms floor is ~20× the
//! worst fast-family median and absorbs loadavg spikes (observed
//! contention inflation ≤1.5× on individual samples at loadavg 24–58);
//! the 50× factor catches exactly T-5's target regression class
//! (quadratic cell tables, algorithmic blowups of 10–100×+) while
//! leaving ≥40× headroom on every family. Release builds only make these
//! faster (caps stay valid). If a median exceeds its cap, the family is
//! re-measured once with fresh 3 samples before being declared a
//! violation (one-retry rule: absorbs transient preemption without
//! hiding sustained regressions). All eleven families are measured
//! serially (no intra-binary thread contention); every violation is
//! collected and the test fails ONCE with the full table naming them.
//!
//! Lane: **on-demand / slow tier — deliberately NOT in
//! `scripts/fast_gate.sh`.** The islamic family's `register()` alone is
//! a ~2 min CPU operation (75 cards; PERFAUDIT.md §A.3 finding 3), and
//! latency numbers are contention-sensitive, so the binary is run by
//! hand — via `scripts/build_slot.sh` on this shared box — before
//! landing perf-sensitive changes (GUI frame path, generator core,
//! lattice culling):
//! `cargo test -p tess-tilings --test perf_guard`.
//!
//! The companion (`perf_all_families_latency_table`, `#[ignore]`) is the
//! re-baselining tool for new hardware (T-7 pattern: tool, not gate):
//! the same per-family measurement with NO assertion, printing
//! cold / warm-1 / median / min. Its warm-sample count matches the
//! audit baseline (median-of-7; PERFAUDIT.md §A.2) so new-hardware
//! numbers are directly comparable to the 2026-12-11 table. Run with
//! `cargo test -p tess-tilings --test perf_guard -- --ignored --nocapture`.
//!
//! std only, zero dev-deps. Representative cards and canonical regions
//! are the audit's table (PERFAUDIT.md §A.1/§A.3): each region is that
//! family's own suite `*_covers_region` BBox, default params (the
//! suites' explicit `SCALE_ID=1.0` settings equal the declared default);
//! tile counts 26–644, all far under `MAX_TILES = 250_000` — the audit
//! recorded no refusals, and `timed_generate` below asserts that stays
//! true (a refused frame is not a latency sample).

use std::time::Instant;
use tess_core::geometry::{BBox, Vec2};
use tess_core::params::ParamSet;
use tess_core::tiling::{Query, Tiling};
use tess_core::Registry;

/// One family's guard entry: the family-scoped registry builder, the
/// representative card id, the canonical region, and the warm-median cap
/// in ms.
struct FamilySpec {
    name: &'static str,
    register: fn(Registry) -> Registry,
    card: &'static str,
    region: BBox,
    cap_ms: f64,
}

/// The eleven families in chain order, with the audit's representative
/// cards, canonical regions and caps (PERFAUDIT.md §A.1, §A.4). Caps are
/// `max(25 ms floor, 50× measured warm-median)` over the 2026-12-11
/// baseline; all eleven families are default-on cargo features.
fn families() -> Vec<FamilySpec> {
    vec![
        FamilySpec {
            name: "uniform",
            register: tess_tilings::families::uniform::register,
            card: "square",
            region: BBox::new(Vec2::new(-3.0, -2.0), Vec2::new(17.0, 13.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "quasiperiodic",
            register: tess_tilings::families::quasiperiodic::register,
            card: "ammann-beenker",
            region: BBox::new(Vec2::new(-8.0, -6.0), Vec2::new(8.0, 6.0)),
            cap_ms: 50.0,
        },
        FamilySpec {
            name: "arrangements",
            register: tess_tilings::families::arrangements::register,
            card: "pinwheel",
            region: BBox::new(Vec2::new(-8.0, -6.0), Vec2::new(8.0, 6.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "pentagons",
            register: tess_tilings::families::pentagons::register,
            card: "pentagon-2",
            region: BBox::new(Vec2::new(-5.0, -4.0), Vec2::new(9.0, 8.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "laves",
            register: tess_tilings::families::laves::register,
            card: "cairo-pentagonal",
            region: BBox::new(Vec2::new(-4.0, -3.0), Vec2::new(14.0, 12.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "kuniform",
            register: tess_tilings::families::kuniform::register,
            card: "kuniform-p6m",
            region: BBox::new(Vec2::new(-4.0, -3.0), Vec2::new(14.0, 12.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "reptiles",
            register: tess_tilings::families::reptiles::register,
            card: "armchair",
            region: BBox::new(Vec2::new(-8.0, -6.0), Vec2::new(8.0, 6.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "aperiodic",
            register: tess_tilings::families::aperiodic::register,
            card: "hat",
            region: BBox::new(Vec2::new(-8.0, -6.0), Vec2::new(8.0, 6.0)),
            cap_ms: 50.0,
        },
        FamilySpec {
            name: "pavers",
            register: tess_tilings::families::pavers::register,
            card: "basketweave",
            region: BBox::new(Vec2::new(-3.0, -3.0), Vec2::new(11.0, 9.0)),
            cap_ms: 25.0,
        },
        FamilySpec {
            name: "islamic",
            register: tess_tilings::families::islamic::register,
            card: "star-cross",
            region: BBox::new(Vec2::new(-4.0, -3.0), Vec2::new(14.0, 12.0)),
            cap_ms: 50.0,
        },
        FamilySpec {
            name: "isohedral",
            register: tess_tilings::families::isohedral::register,
            card: "ih1-p1-hexagon",
            region: BBox::new(Vec2::new(-4.0, -3.0), Vec2::new(6.0, 5.0)),
            cap_ms: 3_500.0,
        },
    ]
}

/// One timed `generate` call in ms. A refusal (`message: Some`) is a
/// bug, not a latency sample — every canonical region is tile-safe
/// (audit tile counts 26–644 vs `MAX_TILES = 250_000`).
fn timed_generate(card: &dyn Tiling, params: &ParamSet, region: BBox) -> f64 {
    let start = Instant::now();
    let res = card.generate(params, &Query { region });
    let ms = start.elapsed().as_secs_f64() * 1e3;
    assert!(
        res.message.is_none(),
        "generate refused for {}: {:?} — region no longer tile-safe",
        card.id(),
        res.message,
    );
    ms
}

/// The card's default `ParamSet`; one discarded cold `generate`, then
/// `warm` warm `generate` calls in call order, all in ms.
fn measure(card: &dyn Tiling, region: BBox, warm: usize) -> (f64, Vec<f64>) {
    let params = ParamSet::default_for(card.params());
    let cold_ms = timed_generate(card, &params, region);
    let mut warm_ms = Vec::with_capacity(warm);
    for _ in 0..warm {
        warm_ms.push(timed_generate(card, &params, region));
    }
    (cold_ms, warm_ms)
}

fn median(xs: &[f64]) -> f64 {
    let mut sorted = xs.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    }
}

fn min_of(xs: &[f64]) -> f64 {
    xs.iter().copied().fold(f64::INFINITY, f64::min)
}

/// One family's row of the report/failure table.
struct Row {
    name: &'static str,
    card: &'static str,
    cold_ms: f64,
    warm1_ms: f64,
    median_ms: f64,
    min_ms: f64,
    cap_ms: f64,
    retried: bool,
    exceeded: bool,
}

/// The full table — every family's measured row (the failure payload
/// names each violating family).
fn table(rows: &[Row]) -> String {
    let mut out = String::from(
        "family        card               cold ms  warm-1 ms  median ms     min ms    cap ms  margin\n",
    );
    for r in rows {
        out.push_str(&format!(
            "{:<13} {:<18} {:>8.3} {:>9.3} {:>10.3} {:>9.3} {:>9.0} {:>6.0}x{}\n",
            r.name,
            r.card,
            r.cold_ms,
            r.warm1_ms,
            r.median_ms,
            r.min_ms,
            r.cap_ms,
            r.cap_ms / r.median_ms,
            if r.exceeded {
                if r.retried {
                    "  <-- OVER CAP (after retry)"
                } else {
                    "  <-- OVER CAP"
                }
            } else {
                ""
            },
        ));
    }
    out
}

/// The T-5 gate: per-family warm-generate budget (cap rule and lane in
/// the module docs). Serial loop over the eleven families; all
/// violations collected; fails once with the full table.
#[test]
fn perf_all_families_warm_budget() {
    const WARM_SAMPLES: usize = 3;

    let mut rows = Vec::new();
    let mut violations = Vec::new();

    for fam in families() {
        let registry = (fam.register)(Registry::new());
        let card = registry.get(fam.card).unwrap_or_else(|| {
            panic!(
                "perf guard: card {:?} missing from the {} family registry",
                fam.card, fam.name
            )
        });

        let (mut cold_ms, mut warm_ms) = measure(card, fam.region, WARM_SAMPLES);
        let mut median_ms = median(&warm_ms);
        let mut retried = false;
        if median_ms > fam.cap_ms {
            // One-retry rule: one fresh re-measurement before the
            // violation verdict — transient preemption must not fail
            // the gate, a sustained regression must.
            retried = true;
            (cold_ms, warm_ms) = measure(card, fam.region, WARM_SAMPLES);
            median_ms = median(&warm_ms);
        }

        let exceeded = median_ms > fam.cap_ms;
        if exceeded {
            violations.push(format!(
                "{}: warm median {:.3} ms > cap {:.0} ms{} (card {})",
                fam.name,
                median_ms,
                fam.cap_ms,
                if retried { " (after one retry)" } else { "" },
                fam.card,
            ));
        }
        rows.push(Row {
            name: fam.name,
            card: fam.card,
            cold_ms,
            warm1_ms: warm_ms[0],
            median_ms,
            min_ms: min_of(&warm_ms),
            cap_ms: fam.cap_ms,
            retried,
            exceeded,
        });
    }

    let tbl = table(&rows);
    if violations.is_empty() {
        println!("T-5 warm-generate budget OK:\n{tbl}");
    } else {
        panic!(
            "T-5 warm-generate budget: {} violation(s)\n\n{tbl}\nviolation detail:\n{}",
            violations.len(),
            violations.join("\n"),
        );
    }
}

/// Re-baselining tool (T-7 pattern: tool, not gate): the same
/// per-family measurement with NO assertion — prints cold / warm-1 /
/// median / min per family. Warm-sample count matches the audit
/// baseline (median-of-7; PERFAUDIT.md §A.2) so new-hardware numbers
/// are directly comparable to the 2026-12-11 table.
#[test]
#[ignore = "measurement: T-5 per-family generate latency table"]
fn perf_all_families_latency_table() {
    const WARM_SAMPLES: usize = 7;

    println!(
        "family        card               cold ms  warm-1 ms  median ms     min ms\n"
    );
    for fam in families() {
        let registry = (fam.register)(Registry::new());
        let card = registry.get(fam.card).unwrap_or_else(|| {
            panic!(
                "perf table: card {:?} missing from the {} family registry",
                fam.card, fam.name
            )
        });
        let (cold_ms, warm_ms) = measure(card, fam.region, WARM_SAMPLES);
        println!(
            "{:<13} {:<18} {:>8.3} {:>9.3} {:>10.3} {:>9.3}",
            fam.name,
            fam.card,
            cold_ms,
            warm_ms[0],
            median(&warm_ms),
            min_of(&warm_ms),
        );
    }
}