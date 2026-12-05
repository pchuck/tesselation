//! AH-O-K kit test — the honesty gate for the two KAPLAN-register
//! shallow cards `ah-oct-k70` (θK 70° = engine θe 20°) and `ah-oct-k80`
//! (θK 80° = engine θe 10°), the extended-ray Hankin θ-field on the
//! orthogonal octagon grid closed through the engine's
//! interior-completeness entry [`hankin::build_cells_ray_lines_interior`]
//! (engine-rescue job 2026-12-04), plus the measured refusals that define
//! the boundary of what that gate rescues.
//!
//! The naming convention: the ENGINE labels in this family are field
//! angles θe; the Kaplan books label the same construction by the contact
//! angle θK = 90° − θe. `ah-oct-70`/`ah-oct-80` are θe 70/80 (narrow
//! ray-pair fans); `ah-oct-k70`/`ah-oct-k80` are θK 70/80 = θe 20/10 —
//! the shallow registers, splayed X crossings at every shared axis-edge
//! midpoint. The `k` prefix is what keeps the two registers from ever
//! being conflated on an id.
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
//! - **(e) Never-clean @60.** δ = 60 Fill REFUSES both cards with the
//!   honest odd-degree gate (lib.rs NEVER_CLEAN_60; duplicated live).
//! - **(f) Determinism.** two renders byte-identical; SVG byte length and
//!   FNV-1a-64 pinned.
//! - **(g) Distinctness.** k70/k80 vs their θe-70/80 namesakes (the two
//!   registers are complements, not near-duplicates: θe-label X crossings
//!   are narrow, Kaplan-label ones wide) and k70 vs k80.
//! - **(h) Registration.** exact ids and names.

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamSet, ParamValue};
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_tilings::families::islamic::hankin::{
    build_cells_ray_lines_interior, build_cells_ray_lines_with_budget,
};
use tess_tilings::lattice::Cell;
use tess_tilings::families::islamic::hankin_4_8_8::TILE_0;
use tess_tilings::families::islamic::hankin_oct_field::{
    L, LATTICE, THETA_K70, THETA_K80, cells_for_angle, cells_for_angle_shallow,
};
use tess_tilings::families::islamic::hankin_oct_field_cb::{LATTICE_CB, TILE_B};
use tess_tilings::lattice::{ROTATION_ID, SCALE_ID};

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O / AH-O-CB kits).
// ---------------------------------------------------------------------------

fn region_480() -> BBox {
    BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0))
}

fn registry_tiles(id: &str) -> Vec<Tile> {
    let registry = tess_tilings::registry();
    let tiling = registry.get(id).expect("card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Float(0.0));
    tiling.generate(&params, &Query { region: region_480() }).tiles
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
    for (id, theta, fp_pin, a16, a6, a8) in [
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
    ] {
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
    }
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
    for theta in [30.0f64, 45.0, 60.0, 70.0, 80.0] {
        let (default_cells, _) = cells_for_angle(theta);
        let (interior_cells, _) = build_cells_ray_lines_interior(t, &[theta], 0.0, LATTICE, 6);
        assert_eq!(
            fp(&default_cells),
            fp(&interior_cells),
            "θe {theta}: interior entry drifted from the default close the cards ship"
        );
    }
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 gate (live; mirrors the lib.rs NEVER_CLEAN_60 entry).
// ---------------------------------------------------------------------------

#[test]
fn cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    for id in ["ah-oct-k70", "ah-oct-k80"] {
        let tiles = {
            let registry = tess_tilings::registry();
            let tiling = registry.get(id).unwrap();
            let params = ParamSet::default_for(tiling.params());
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
    }
}

// ---------------------------------------------------------------------------
// (f) Determinism — byte-identical renders; byte/FNV pinned.
// ---------------------------------------------------------------------------

/// (id, byte length, FNV-1a-64) for the plain-export route, 480×480.
const RENDER_PINS: [(&str, usize, u64); 2] = [
    ("ah-oct-k70", 153082, 0x5dee641c579c7e44),
    ("ah-oct-k80", 153082, 0x99ea64f9afa7621c),
];

#[test]
fn determinism_byte_and_fnv_pins() {
    for (id, bytes, fnv) in RENDER_PINS {
        let svg_a = bare_render(id);
        let svg_b = bare_render(id);
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
        eprintln!("{id}: measured {} / {:#018x}", svg_a.len(), fnv1a64(svg_a.as_bytes()));
        assert_eq!(
            svg_a.len(),
            bytes,
            "{id}: rendered byte length {} ≠ pinned {}",
            svg_a.len(),
            bytes
        );
        assert_eq!(
            fnv1a64(svg_a.as_bytes()),
            fnv,
            "{id}: FNV-1a-64 {:#018x} ≠ pinned {:#018x}",
            fnv1a64(svg_a.as_bytes()),
            fnv
        );
    }
}

fn bare_render(id: &str) -> String {
    let tiles = registry_tiles(id);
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

#[test]
fn cards_registered_with_exact_names() {
    let registry = tess_tilings::registry();
    for (id, name) in [
        (
            "ah-oct-k70",
            "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 70)",
        ),
        (
            "ah-oct-k80",
            "Extended-ray Hankin θ-field on the orthogonal octagon grid, Kaplan register (θK 80)",
        ),
    ] {
        let t = registry.get(id).unwrap_or_else(|| panic!("{id} not registered"));
        assert_eq!(t.name(), name, "{id}: registry name drifted");
    }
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
    let k70 = raster_rgb(&registry_tiles("ah-oct-k70"), &r);
    let k80 = raster_rgb(&registry_tiles("ah-oct-k80"), &r);
    let u70 = raster_rgb(&registry_tiles("ah-oct-70"), &r);
    let u80 = raster_rgb(&registry_tiles("ah-oct-80"), &r);
    let u45 = raster_rgb(&registry_tiles("ah-oct-45"), &r);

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
