//! AH-O-K kit test — the honesty gate for the merged parametric
//! KAPLAN-register card `ah-oct-k70` (θK 70° = engine θe 20°), the
//! extended-ray Hankin θ-field on the orthogonal octagon grid closed
//! through the engine's interior-completeness entry
//! [`hankin::build_cells_ray_lines_interior`] (engine-rescue job
//! 2026-12-04), plus the measured refusals that define the boundary of what
//! that gate rescues.
//!
//! The 2026-12-06 consolidation merged the two shallow registers into ONE
//! card: `ah-oct-k70`'s Kaplan contact angle `theta_k` is editable over
//! 70..80 in 10° steps, so the removed `ah-oct-k80` (θK 80° = engine θe
//! 10°) is this card at θK = 80° — gate (f) pins its landed digest through
//! the parameter.
//!
//! The naming convention: the ENGINE labels in this family are field
//! angles θe; the Kaplan books label the same construction by the contact
//! angle θK = 90° − θe. The former `ah-oct-70`/`ah-oct-80` were θe 70/80
//! (narrow ray-pair fans, now grid angles of the `ah-oct-25` card); the
//! `k` prefix is what keeps the two conventions from ever being conflated.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Closure + census.** At θe = 20/10 the interior entry closes:
//!   scaffold pairing COMPLETE, six orbit faces per lattice cell, Σ orbit
//!   areas = |det| = (1+√2)² to ≤ 1e-12 relative, corner multiset
//!   `{6:4, 8:1, 16:1}`, face-area inventory pinned (16-gon / 4 × 6-gon /
//!   8-gon), content fingerprint pinned bit-for-bit, emission rerun-stable.
//! - **(b) The DEFAULT entry still refuses** θe = 20/10 with the verbatim
//!   panic `hankin: extended-ray pairing incomplete at closing patch k = 3`
//!   (the rim-layer strandings that motivated the interior gate; the
//!   default gate's behavior is unchanged for every field that closed
//!   before this engine edit).
//! - **(c) The interior entry never rescues an open channel.** The six
//!   refused checkerboard fields — θe (40,20)/(20,40) [the k50-70 pair],
//!   (60,20) [k30-70], (20,10) [k70-80], (45,25)/(25,45) [the k45-65
//!   pair] — panic with the verbatim final-budget message
//!   `hankin: ray-line orbits never closed to |det| within k = 3` under
//!   the interior entry AND under the default budget entry: their orbit
//!   census is structurally short of |det| (Σ stable at k = 3..8 with a
//!   deficit of 0.87–1.85; (60,20) runs away entirely — engine-rescue
//!   probe log), no finite patch closes them, and no gate here papers
//!   over that.
//! - **(d) Zero drift.** On every uniform register that closed under the
//!   DEFAULT gate (θe 30/45/60/70/80), the interior entry reproduces the
//!   default cell emission bit-for-bit — the landed cards' renders ride
//!   this equality.
//! - **(e) Never-clean @60.** δ = 60 Fill REFUSES the card at both grid
//!   angles with the honest odd-degree gate (lib.rs NEVER_CLEAN_60;
//!   duplicated live).
//! - **(f) Determinism + register reachability.** two renders
//!   byte-identical; SVG byte length and FNV-1a-64 pinned to BOTH former
//!   registers' landed digests, produced through the card's `theta_k`
//!   parameter (measured 2026-12-07: both reproduce exactly).
//! - **(g) Distinctness.** the card at θK 70/80 vs their θe-70/80
//!   namesakes on the uniform card (the two registers are complements, not
//!   near-duplicates: θe-label X crossings are narrow, Kaplan-label ones
//!   wide) and θK 70 vs 80.
//! - **(h) Registration + parameter surface.** exact id and name, the
//!   `theta_k` spec (bounds/step/default/label, declared after scale and
//!   rotation), sensitivity, bound clamping and non-finite fallback, the
//!   honest refusal contract and cache behavior.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamKind, ParamSet, ParamValue};
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin::{
    build_cells_ray_lines_interior, build_cells_ray_lines_with_budget,
};
use tess_tilings::lattice::Cell;
use tess_tilings::families::islamic::hankin_4_8_8::TILE_0;
use tess_tilings::families::islamic::hankin_oct_field::{
    L, LATTICE, THETA_K70, THETA_K80, cells_for_angle, cells_for_angle_shallow,
};
use tess_tilings::families::islamic::hankin_oct_field_cb::{LATTICE_CB, TILE_B};
use tess_tilings::families::islamic::ah_param::{self, REFUSAL_MESSAGE, THETA_K_ID};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O / AH-O-CB kits).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

/// The fixed, small fan-out for the scoped parallelism below (brief: 4–6
/// threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index. Every routed render/raster here is a pure
/// function of its shared immutable inputs (the engine builders keep no
/// shared mutable state), so per-item results are deterministic and the
/// pair loops, pins, and floors below see byte-identical input. A worker
/// panic propagates through `scope` with its original message, exactly like
/// the serial loop's panic would.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("kaplan worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// Tiles of the merged parametric Kaplan card at contact angle `theta_k` —
/// the geometry of the removed register of that θK (70 or 80). Gate (f)
/// pins both landed digests through this route.
fn tiles_at_theta_k(theta_k: f64) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    tiles_at_theta_k_in(&registry, theta_k)
}

/// PERF helper: the same route over ONE shared registry build (registry
/// construction is the dominant per-call cost — it eagerly builds every
/// eager card's geometry). The values are identical: `tess_tilings::
/// registry()` is deterministic.
fn tiles_at_theta_k_in(registry: &tess_core::Registry, theta_k: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-k70")
        .expect("merged parametric Kaplan card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Float(0.0));
    params.set(THETA_K_ID, ParamValue::Float(theta_k));
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(res.message.is_none(), "refused at θK = {theta_k}");
    res.tiles
}

/// Tiles of the merged UNIFORM card at engine field angle `theta_e` (the
/// former `ah-oct-*` θe registers, for the complement comparison in (g)).
/// PERF helper: the route runs over ONE shared registry build.
fn tiles_uniform_at_in(registry: &tess_core::Registry, theta_e: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-25")
        .expect("merged parametric uniform card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Float(0.0));
    params.set(
        tess_tilings::families::islamic::ah_param::THETA_ID,
        ParamValue::Float(theta_e),
    );
    let res = tiling.generate(&params, &Query { region: region_480() });
    assert!(res.message.is_none(), "refused at θe = {theta_e}");
    res.tiles
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut a = 0.0;
    for i in 0..n {
        let p = pts[i];
        let q = pts[(i + 1) % n];
        a += p.x * q.y - q.x * p.y;
    }
    a * 0.5
}

/// Quantized content fingerprint (seed + vertex count + 1e-7-quantized
/// coordinates), FNV-1a-64 reduced mod 2^61−1 — same construction as the
/// engine's interior-gate tests.
fn fp(cells: &[Cell]) -> u64 {
    const MOD: u64 = (1 << 61) - 1;
    let mut h: u64 = 0xcbf29ce484222325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x100000001b3);
    };
    for c in cells {
        mix(c.seed as u64);
        mix(c.poly.pts.len() as u64);
        for p in &c.poly.pts {
            mix((p.x * 1e7).round() as i64 as u64);
            mix((p.y * 1e7).round() as i64 as u64);
        }
    }
    h & MOD
}

/// Run `f` with the panic hook silenced and return the panic message.
fn panic_message(f: impl FnOnce() + std::panic::UnwindSafe) -> String {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let r = std::panic::catch_unwind(f);
    std::panic::set_hook(prev);
    match r {
        Ok(()) => panic!("expected a loud refusal, got Ok"),
        Err(e) => e
            .downcast_ref::<String>()
            .cloned()
            .unwrap_or_else(|| "<non-string panic payload>".to_string()),
    }
}

// ---------------------------------------------------------------------------
// (a) Closure + census through the interior-completeness entry.
// ---------------------------------------------------------------------------

#[test]
fn k_cards_close_with_exact_census() {
    let det = L * L; // |det| of the square lattice = 3 + 2√2
    // PERF (test-only): the two angle builds are independent engine runs —
    // scoped-pool fan-out; every census/fingerprint assert stays inside its
    // worker (a worker panic propagates through `scope` with its original
    // message). The rerun inside each worker keeps its own fresh build —
    // the two-run independence is preserved per angle.
    par_map(
        &[
            (
                "ah-oct-k70",
                THETA_K70,
                830360209349399312u64,
                2.258340201,
                0.825810188,
                0.266846171,
            ),
            (
                "ah-oct-k80",
                THETA_K80,
                1180173396682506840,
                1.441699451,
                1.059207861,
                0.149896231,
            ),
        ],
        |&(id, theta, fp_pin, a16, a6, a8)| {
            let (cells, report) = cells_for_angle_shallow(theta);
            assert!(report.complete, "{id}: scaffold pairing not COMPLETE");
            assert_eq!(cells.len(), 6, "{id}: expected 6 orbit faces");
            let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
            assert!(
                (sum - det).abs() <= 1e-12 * det,
                "{id}: Σ {sum} ≠ |det| {det}"
            );
            // Corner multiset {6:4, 8:1, 16:1}.
            let mut corners: Vec<usize> = cells.iter().map(|c| c.poly.pts.len()).collect();
            corners.sort_unstable();
            assert_eq!(corners, vec![6, 6, 6, 6, 8, 16], "{id}: corner multiset");
            // Area inventory: one 16-gon, four axis hexagons (equal), one 8-gon.
            let area_of = |n: usize| -> Vec<f64> {
                let mut v: Vec<f64> = cells
                    .iter()
                    .filter(|c| c.poly.pts.len() == n)
                    .map(|c| c.poly.area())
                    .collect();
                v.sort_by(|a, b| a.total_cmp(b));
                v
            };
            let big = area_of(16);
            let hex = area_of(6);
            let oct = area_of(8);
            assert!(
                (big[0] - a16).abs() < 1e-6,
                "{id}: 16-gon area {} ≠ pinned {a16}",
                big[0]
            );
            assert_eq!(hex.len(), 4, "{id}: four axis hexagons");
            for a in &hex {
                assert!(
                    (a - a6).abs() < 1e-6,
                    "{id}: hexagon area {a} ≠ pinned {a6} (four equal orbits)"
                );
            }
            assert!(
                (oct[0] - a8).abs() < 1e-6,
                "{id}: gap 8-gon area {} ≠ pinned {a8}",
                oct[0]
            );
            // Bit-for-bit emission + fingerprint pin.
            let again = cells_for_angle_shallow(theta);
            assert_eq!(fp(&cells), fp(&again.0), "{id}: emission drifted on rerun");
            assert_eq!(fp(&cells), fp_pin, "{id}: content fingerprint drifted");
        },
    );
}

// ---------------------------------------------------------------------------
// (b) The DEFAULT entry still refuses the shallow registers (verbatim).
// ---------------------------------------------------------------------------

#[test]
fn default_entry_still_refuses_the_shallow_registers() {
    for (theta, label) in [(THETA_K70, "θe 20 (θK 70)"), (THETA_K80, "θe 10 (θK 80)")] {
        let msg = panic_message(move || {
            let _ = cells_for_angle(theta);
        });
        assert_eq!(
            msg,
            "hankin: extended-ray pairing incomplete at closing patch k = 3",
            "{label}: default-gate refusal drifted from the verbatim message"
        );
    }
}

// ---------------------------------------------------------------------------
// (c) The interior entry never rescues an open channel (verbatim).
// ---------------------------------------------------------------------------

#[test]
fn interior_entry_still_refuses_the_open_checkerboard_channels() {
    let t: &[&[Vec2]] = &[&TILE_0[..], &TILE_B[..]];
    // The six refused Kaplan-complement checkerboards (measured engine-
    // rescue probe: Σ orbit areas bit-stable across k = 3..8, short of
    // |det| by 0.87–1.85; (60,20)/(20,60) runaway growth).
    for (ta, tb, card) in [
        (40.0, 20.0, "k50-70 reading"),
        (20.0, 40.0, "k50-70 swap"),
        (60.0, 20.0, "k30-70 reading"),
        (20.0, 10.0, "k70-80 reading"),
        (45.0, 25.0, "k45-65 reading"),
        (25.0, 45.0, "k45-65 swap"),
    ] {
        let msg = panic_message(move || {
            let _ = build_cells_ray_lines_interior(t, &[ta, tb], 0.0, LATTICE_CB, 3);
        });
        assert_eq!(
            msg,
            "hankin: ray-line orbits never closed to |det| within k = 3",
            "cb({ta},{tb}) [{card}]: interior-gate refusal drifted"
        );
        // And the DEFAULT gate (same budget) refuses identically — the
        // interior entry did not introduce the refusal, it never removes one.
        let msg = panic_message(move || {
            let _ = build_cells_ray_lines_with_budget(t, &[ta, tb], 0.0, LATTICE_CB, 3);
        });
        assert_eq!(
            msg,
            "hankin: ray-line orbits never closed to |det| within k = 3",
            "cb({ta},{tb}) [{card}]: default budget refusal drifted"
        );
    }
}

// ---------------------------------------------------------------------------
// (d) Zero drift — the interior entry reproduces every landed default close.
// ---------------------------------------------------------------------------

#[test]
fn interior_entry_reproduces_landed_uniform_closes() {
    let t: &[&[Vec2]] = &[&TILE_0[..]];
    // PERF (test-only): the five angle pairs are independent engine runs —
    // scoped-pool fan-out; the fingerprint comparison stays inside its
    // worker (a worker panic propagates through `scope` with its original
    // message).
    par_map(&[30.0f64, 45.0, 60.0, 70.0, 80.0], |&theta| {
        let (default_cells, _) = cells_for_angle(theta);
        let (interior_cells, _) = build_cells_ray_lines_interior(t, &[theta], 0.0, LATTICE, 6);
        assert_eq!(
            fp(&default_cells),
            fp(&interior_cells),
            "θe {theta}: interior entry drifted from the default close the cards ship"
        );
    });
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry).
// ---------------------------------------------------------------------------

#[test]
fn cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    let registry = tess_tilings::registry();
    let tiling = registry
        .get("ah-oct-k70")
        .expect("merged parametric Kaplan card registered");
    // PERF (test-only): the two probes are independent engine runs over the
    // shared card — scoped-pool fan-out; every assert stays inside its
    // worker (a worker panic propagates through `scope` with its original
    // message).
    par_map(&[("ah-oct-k70", 70.0f64), ("ah-oct-k80 (θK = 80)", 80.0)], |&(id, theta_k)| {
        let tiles = {
            let mut params = ParamSet::default_for(tiling.params());
            params.set(THETA_K_ID, ParamValue::Float(theta_k));
            tiling.generate(&params, &Query { region }).tiles
        };
        let wv = walls(&tiles, 60.0);
        let err = match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
            Err(e) => e,
            Ok(_) => panic!(
                "{id}@60: the never-clean census says Fill must refuse, not paint a silent 2-tone"
            ),
        };
        let msg = err.to_string();
        assert!(
            msg.starts_with("decoration 'fill' precondition failed: "),
            "{id}@60: not the named DecorationError: {msg}"
        );
        assert!(
            msg.contains("odd-degree vertex/vertices inside the view"),
            "{id}@60: wrong gate kind (expected odd-degree): {msg}"
        );
    });
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

/// (label, θK, byte length, FNV-1a-64) for the plain-export route,
/// 480×480: the landed digests of BOTH former Kaplan registers (the
/// removed `ah-oct-k80` included), reproduced on the merged card through
/// its `theta_k` parameter (measured 2026-12-07: exact).
const RENDER_PINS: [(&str, f64, usize, u64); 2] = [
    ("ah-oct-k70", 70.0, 153082, 0x5dee641c579c7e44),
    ("ah-oct-k80 (θK = 80)", 80.0, 153082, 0x99ea64f9afa7621c),
];

#[test]
fn determinism_byte_and_fnv_pins() {
    // PERF (test-only): the 4 renders are 4 INDEPENDENT full runs — each
    // `bare_render_k` rebuilds the registry (fresh card, fresh build, no
    // shared cache between calls), preserving the two-run gate's
    // independence per pin. They fan out on the scoped pool in order
    // [a0, b0, a1, b1]; the comparisons and pins stay on the main thread in
    // RENDER_PINS order, byte-identical to the serial sweep.
    let jobs: Vec<f64> = RENDER_PINS
        .iter()
        .flat_map(|(_, th, _, _)| [*th, *th])
        .collect();
    let renders = par_map(&jobs, |&theta_k| bare_render_k(theta_k));
    for (i, (id, _, bytes, fnv)) in RENDER_PINS.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        eprintln!("{id}: measured {} / {:#018x}", svg_a.len(), fnv1a64(svg_a.as_bytes()));
        assert_eq!(
            svg_a.len(),
            *bytes,
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            bytes
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            *fnv,
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            fnv
        );
    }
}

/// The EXACT CLI plain-export route on an explicit tile set.
fn render_plain(tiles: &[Tile]) -> String {
    let r = region_480();
    tess_core::svg::render_svg_with_walls_orbits_aperiodic_marks_insets(
        &tiles,
        &r,
        ColorMode::Pattern,
        &[],
        false,
        false,
        None,
        None,
        tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        },
        None,
        None,
    )
}

/// The plain-export route of the merged Kaplan card at `theta_k`.
fn bare_render_k(theta_k: f64) -> String {
    render_plain(&tiles_at_theta_k(theta_k))
}

/// Geometry digest of a tile set (quantized vertices, FNV-1a-64) — the
/// cheap sensitivity check for the parameter gates.
fn tiles_digest(tiles: &[Tile]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for t in tiles {
        h ^= tiles.len() as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
        for p in &t.poly.pts {
            for v in [p.x, p.y] {
                h ^= (v * 1e9).round() as i64 as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    h
}

fn fnv1a64(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data {
        h ^= *b as u64;
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

// ---------------------------------------------------------------------------
// (h) Registration pins.
// ---------------------------------------------------------------------------

/// The merged card's registry name (docs H1 pins the same string).
const K_CARD_NAME: &str = "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (parametric θK, default 70°)";

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    let t = registry
        .get("ah-oct-k70")
        .expect("ah-oct-k70 not registered");
    assert_eq!(t.name(), K_CARD_NAME, "ah-oct-k70: registry name drifted");
    // The 2026-12-06 consolidation removed `ah-oct-k80`; its geometry is
    // this card at θK = 80° (digest pinned in gate (f)).
    assert!(
        registry.get("ah-oct-k80").is_none(),
        "ah-oct-k80: removed register must not be registered"
    );
}

// ---------------------------------------------------------------------------
// (g) Distinctness — 480×480 raster, per-pixel channel diff > 10.
// ---------------------------------------------------------------------------

fn raster_rgb(tiles: &[Tile], r: &BBox) -> Vec<u32> {
    let palette = [0u8, 1, 2, 3, 4, 5, 6, 7];
    let out = tess_core::raster::raster(tiles, r, 480, 480, ColorMode::Pattern, &palette);
    let mut rgb = Vec::with_capacity(480 * 480);
    for y in 0..480u32 {
        for x in 0..480u32 {
            let v = out.at(x, y);
            let col = match v {
                tess_core::raster::BORDER => 0x1E1E2Eu32,
                tess_core::raster::GAP => 0x282A3Au32,
                tess_core::raster::OUTLINE => 0x1E1E2Eu32,
                v if v <= 7 => tess_core::paint::PALETTE[v as usize],
                _ => tess_core::paint::PALETTE[7],
            };
            rgb.push(col);
        }
    }
    rgb
}

fn diff_fraction(a: &[u32], b: &[u32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut diff = 0usize;
    for (x, y) in a.iter().zip(b) {
        let dr = ((x >> 16) as i32 - (y >> 16) as i32).abs();
        let dg = (((x >> 8) & 0xFF) as i32 - ((y >> 8) & 0xFF) as i32).abs();
        let db = ((x & 0xFF) as i32 - (y & 0xFF) as i32).abs();
        if dr > 10 || dg > 10 || db > 10 {
            diff += 1;
        }
    }
    diff as f64 / a.len() as f64
}

#[test]
fn distinctness_matrix() {
    let r = region_480();
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // raster (five eager builds — registry construction builds every eager
    // card's geometry). Every raster is a deterministic pure function of
    // its route, so all five fan out on the scoped pool over ONE shared
    // registry build (Send+Sync — the browse.rs precedent); the comparison
    // sections below run unchanged on the main thread in the original order
    // over byte-identical rasters. Build COUNT per route is identical to
    // the serial sweep.
    enum Job {
        K(f64),
        U(f64),
    }
    let jobs = [
        Job::K(70.0),
        Job::K(80.0),
        // The θe-label namesakes: former registers, now angles of the
        // uniform card (measured identical to the removed registers'
        // rasters).
        Job::U(70.0),
        Job::U(80.0),
        Job::U(45.0),
    ];
    let registry = tess_tilings::registry();
    let rasters: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::K(theta_k) => raster_rgb(&tiles_at_theta_k_in(&registry, *theta_k), &r),
        Job::U(theta_e) => raster_rgb(&tiles_uniform_at_in(&registry, *theta_e), &r),
    });
    let k70 = &rasters[0];
    let k80 = &rasters[1];
    let u70 = &rasters[2];
    let u80 = &rasters[3];
    let u45 = &rasters[4];

    let f_k70_k80 = diff_fraction(&k70, &k80);
    let f_k70_u70 = diff_fraction(&k70, &u70);
    let f_k80_u80 = diff_fraction(&k80, &u80);
    let f_k70_u45 = diff_fraction(&k70, &u45);
    eprintln!(
        "k70 vs k80 {f_k70_k80:.4}  k70 vs u70 {f_k70_u70:.4}  \
         k80 vs u80 {f_k80_u80:.4}  k70 vs u45 {f_k70_u45:.4}"
    );
    // The Kaplan register is NOT a near-duplicate of the θe-label
    // register: at θe 20/10 the ray lines cross in wide X's at every
    // shared axis midpoint while θe 70/80 runs near-normal narrow fans,
    // so the strap layouts separate broadly (measured values pinned at
    // floors below). k70 vs k80 is the tightest pair (the shallowest two
    // registers, both splayed) — calibrated floor like the u70/u80 pair
    // in the cb kit.
    // Measured (480×480, channel-diff > 10): k70 vs k80 0.2534, k70 vs
    // ah-oct-70 0.5159, k80 vs ah-oct-80 0.7525, k70 vs ah-oct-45 0.6448.
    for (name, f, floor) in [
        ("k70 vs k80", f_k70_k80, 0.20),
        ("k70 vs ah-oct-70", f_k70_u70, 0.50),
        ("k80 vs ah-oct-80", f_k80_u80, 0.70),
        ("k70 vs ah-oct-45", f_k70_u45, 0.60),
    ] {
        assert!(f > floor, "{name} only {f:.4} (floor {floor:.4})");
    }
}

// ---------------------------------------------------------------------------
// (i) Parameter surface of the merged Kaplan card (2026-12-06 consolidation).
// ---------------------------------------------------------------------------

/// A small window: the arrangement is a full-plane build, an 8×8 view
/// exercises the same cells at a fraction of the render cost.
fn region_small() -> BBox {
    BBox::new(Vec2::new(-4.0, -4.0), Vec2::new(4.0, 4.0))
}

/// One card-level query at contact angle `theta_k` (direct card
/// construction — no registry, so the parameter gates stay cheap).
fn query_theta_k(t: &ah_param::AhParamCard, theta_k: f64) -> tess_core::TilingResult {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Float(0.0));
    params.set(THETA_K_ID, ParamValue::Float(theta_k));
    t.generate(&params, &Query { region: region_small() })
}

#[test]
fn theta_k_spec_is_declared_after_scale_and_rotation() {
    let card = ah_param::ah_oct_k70();
    let ids: Vec<&str> = card.params().iter().map(|s| s.id.as_str()).collect();
    assert_eq!(
        ids,
        ["scale", "rotation", "theta_k"],
        "spec order: scale, rotation, then the angle parameter"
    );
    let spec = card
        .params()
        .iter()
        .find(|s| s.id == THETA_K_ID)
        .expect("theta_k spec");
    assert_eq!(spec.label, "θK (Kaplan contact angle, deg)");
    match spec.kind {
        ParamKind::Float {
            min,
            max,
            step,
            default,
        } => {
            assert!(
                (min - 70.0).abs() < 1e-12 && (max - 80.0).abs() < 1e-12,
                "theta_k range {min}..{max} ≠ 70..80 (the two landed registers)"
            );
            assert!(
                (step - 10.0).abs() < 1e-12,
                "theta_k step {step} ≠ 10"
            );
            assert!(
                (default - 70.0).abs() < 1e-12,
                "theta_k default {default} ≠ 70 (the landed register)"
            );
        }
        other => panic!("theta_k spec is {other:?}, not Float"),
    }
}

#[test]
fn param_sensitivity_and_refusal() {
    let card = ah_param::ah_oct_k70();

    // Sensitivity: the two grid angles (the landed registers) and the
    // off-grid midpoint all give distinct geometry.
    let mut seen: Vec<(f64, u64)> = Vec::new();
    for tk in [70.0f64, 75.0, 80.0] {
        let res = query_theta_k(&card, tk);
        assert!(
            res.message.is_none(),
            "θK = {tk}: the measured register grid must close, got {:?}",
            res.message
        );
        let d = tiles_digest(&res.tiles);
        if let Some((prev, _)) = seen.iter().find(|(_, p)| *p == d) {
            panic!("θK = {tk} reproduces the geometry digest of θK = {prev}");
        }
        seen.push((tk, d));
    }

    // Bound clamping and the non-finite fallback (`ParamSet::float` does
    // not clamp; the card does, against the spec bounds).
    let d70 = tiles_digest(&query_theta_k(&card, 70.0).tiles);
    let d80 = tiles_digest(&query_theta_k(&card, 80.0).tiles);
    assert_eq!(
        tiles_digest(&query_theta_k(&card, 40.0).tiles),
        d70,
        "θK = 40 must clamp to the 70° edge"
    );
    assert_eq!(
        tiles_digest(&query_theta_k(&card, 120.0).tiles),
        d80,
        "θK = 120 must clamp to the 80° edge"
    );
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            tiles_digest(&query_theta_k(&card, bad).tiles),
            d70,
            "non-finite θK = {bad} must fall back to the spec default 70°"
        );
    }

    // Refusal contract: the shallow family closes at every θK in the
    // declared range (measured 2026-12-07), so no in-range refusal is
    // reachable at THIS card; where the engine's interior gate does trip
    // the card answers with zero tiles, the named message and the lattice
    // — pinned live on the column and orthogonal-hexagon cards (kits
    // `hankin_oct_field_col`, `hankin_hex_field_ah8`).
    assert_eq!(
        REFUSAL_MESSAGE,
        "θ-field register refused closure at this angle — measured registers only; see doc",
        "the named refusal message drifted"
    );
}

#[test]
fn never_panics_over_a_coarse_angle_grid() {
    // The declared range at 2.5° steps plus out-of-range probes: every
    // query returns (tiles, no message) or (zero tiles, the named message)
    // — the engine's closure panic never escapes the card.
    let card = ah_param::ah_oct_k70();
    let angles = [
        60.0f64, 65.0, 70.0, 72.5, 75.0, 77.5, 80.0, 85.0, 95.0, f64::NAN,
    ];
    for tk in angles {
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            query_theta_k(&card, tk)
        }))
        .unwrap_or_else(|_| panic!("θK = {tk}: the card let a panic escape"));
        match &res.message {
            None => assert!(!res.tiles.is_empty(), "θK = {tk}: closed with no tiles"),
            Some(m) => {
                assert!(res.tiles.is_empty(), "θK = {tk}: refusal with tiles");
                assert_eq!(*m, REFUSAL_MESSAGE, "θK = {tk}: unnamed refusal");
                assert!(res.periodic.is_some(), "θK = {tk}: lattice lost");
            }
        }
    }
}

#[test]
fn angle_cache_builds_once_per_angle() {
    let card = ah_param::ah_oct_k70();
    assert_eq!(card.cache_len(), 0, "fresh card has an empty cache");
    query_theta_k(&card, 75.0);
    assert_eq!(card.cache_len(), 1, "first build caches one angle");
    query_theta_k(&card, 75.0);
    assert_eq!(card.cache_len(), 1, "a repeated angle must not rebuild");
    query_theta_k(&card, 80.0);
    assert_eq!(card.cache_len(), 2, "a new angle adds one entry");
    let a = tiles_digest(&query_theta_k(&card, 80.0).tiles);
    let fresh = ah_param::ah_oct_k70();
    let b = tiles_digest(&query_theta_k(&fresh, 80.0).tiles);
    assert_eq!(a, b, "the cached render differs from a fresh build");
}
