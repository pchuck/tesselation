//! AH-O-SP kit test — the honesty gate for the two registered SPACED
//! extended-ray cards (module `hankin_oct_field_sp`, engine entry
//! [`hankin::build_cells_ray_lines`]):
//!
//! - `ah-oct-sp-cb-50-70` — the spaced octagon CHECKERBOARD (θe 50/70),
//!   the 4.8.8 grid laid out at pitch p = L + g (L = 1+√2, gap band
//!   g = 0.25), two-colored by (m+n) mod 2, period ⟨(2p,0),(p,p)⟩.
//! - `ah-oct-sp-tri-50-70-50p0001` — the spaced TRICOLOR register
//!   (θe 50/70/50.0001, the ε-split of the refused exact (50,70,50)),
//!   3-colored by c(m,n) = (m+2n) mod 3, period ⟨(3p,0),(p,p)⟩.
//!
//! What this pins (all gates live; none optional):
//!
//! - **(a) Substrate + period-cell exactness.** p = 1+√2+0.25;
//!   |det| = 2p² / 3p²; lattice entries bit-exact.
//! - **(b) Orbit census + coverage.** 16 / 24 orbit faces; Σ orbit areas
//!   = |det| to ≤ 1e-13 relative (measured 1.001e-15 / 3.337e-16).
//! - **(c) Corner-count censuses.** cb {4:4, 8:10, 16:2};
//!   tri {4:6, 8:15, 16:3}.
//! - **(d) X-law kite inventory.** every four-gon face at an octagon–
//!   octagon band crossing realizes A(θa,θb) = g²/(cot θa + cot θb):
//!   cb 4/4 = A(50,70); tri exactly {A(50,70)×2, A(70,50.0001)×2,
//!   A(50,50.0001)×2} — all matched ≤ 1e-14 absolute.
//! - **(e) Never-clean @60.** δ=60 Fill REFUSES both cards at the honest
//!   odd-degree gate (measured 1744 / 1754 odd-degree vertices in the
//!   10×10 view).
//! - **(f) Determinism.** two renders byte-identical; SVG byte length and
//!   FNV-1a-64 pinned (measured run-3).
//! - **(g) Distinctness.** the spaced cards are well-separated from each
//!   other and from the landed checkerboard (measured 0.8551 / 0.9308 /
//!   0.9254 at 480 px; floor 0.2).
//! - **(h) Registration + declarations.** exact ids, names, and the
//!   MEASURED symmetry declarations (P4m/Square, Cm/CenteredRectangular).
//! - **(i) Measured symmetry (the key deliverable).** a grid-free
//!   data-driven scan (centroid-pair perpendicular bisectors, self-
//!   diameter axes, pair-solved quarter-turn centers, half-lattice-shift
//!   centers — matcher calibrated 16/16 on a synthetic p4m ornament and
//!   on the landed checkerboard) decided the wallpaper groups. This kit
//!   re-verifies the measured structure live with EXACT analytic
//!   candidates:
//!   - cb = p4m: mirrors in four families — vertical x ≡ (k+½)p − g/2,
//!     horizontal y ≡ (m+½)p − g/2, diagonals y − x ≡ 0 and
//!     x + y ≡ −g (mod p); quarter-turn centers ((k+½)p − g/2, (m+½)p −
//!     g/2) lie ON all four mirror families (mirror∘mirror = 4-fold —
//!     the p4m signature, not p4g); half-turns additionally at the
//!     edge-midpoint coset (ip − g/2, jp − g/2), quarter-turn-free there;
//!     translations = the construction lattice exactly (τ(p,0), τ(0,p),
//!     τ(p/2,±p/2) all FALSE — composing an axis mirror with τ(p,p)
//!     yields a glide, not a new mirror, so the band closes no finer
//!     translations).
//!   - tri = cm: ONE mirror family x + y ≡ −g (mod p) (the ±45°/±135°
//!     candidate encodings are the double-cover of one family); rotations
//!     ZERO everywhere tested; translations = the construction lattice
//!     exactly, including the centering vector (2p,−p); point group m on
//!     the centered-rectangular lattice {(x,y)p : x ≡ y (mod 3)} (rect
//!     basis ⟨(p,p),(3p,−3p)⟩ + center (2p,−p)) = wallpaper group Cm,
//!     the cm glide being mirror ∘ centering (glide length 3p/√2).
//!   - landed reference: the landed checkerboard card re-verifies as p4m
//!     on its parity lattice ⟨(2L,0),(L,L)⟩ with mirrors at the exact
//!     (k+½)L cosets (no gap shift), and — the discriminator that
//!     motivated the data-driven method — τ(L,0) measures FALSE: the
//!     parity lattice is NOT the axis-aligned square, which uniform-grid
//!     candidate scans miss.
// T-9 feature gate: the kit consumes the islamic family (hankin
// substrate modules + islamic-gated imports/cards) — islamic-only.
#![cfg(feature = "islamic")]

use tess_core::geometry::{BBox, Vec2};
use tess_core::params::{ParamId, ParamSet, ParamValue};
use tess_core::previews::fnv1a64;
use tess_core::strapwork::{Decoration, plan_decoration, walls};
use tess_core::tiling::{Query, Tile};
use tess_core::view::ColorMode;
use tess_core::Tiling;
use tess_tilings::families::islamic::hankin_oct_field::L;
use tess_tilings::families::islamic::hankin_oct_field_cb as landed_cb;
use tess_tilings::families::islamic::hankin_oct_field_sp::{
    ah_oct_sp_cb_50_70, ah_oct_sp_tri_50_70_50p0001, cells_cb, cells_tri, GAP, LATTICE_SP_CB,
    LATTICE_SP_TRI, PITCH, THETA_SP_CB, THETA_SP_TRI,
};
use tess_tilings::lattice::{Cell, ROTATION_ID, SCALE_ID};
use tess_tilings::registry;

// ---------------------------------------------------------------------------
// Shared helpers (mirror the AH-O-CB kit).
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
            partials.push(handle.join().expect("sp worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

fn tiles_of(t: &dyn Tiling) -> Vec<Tile> {
    let mut params = ParamSet::default_for(t.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    let r = region_480();
    let res = t.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused: {:?}", res.message);
    res.tiles
}

fn registry_tiles(id: &str) -> Vec<Tile> {
    let registry = registry();
    registry_tiles_in(&registry, id)
}

/// PERF helper: the same route over ONE shared registry build (registry
/// construction is the dominant per-call cost — it eagerly builds every
/// eager card's geometry). The values are identical: `registry()` is
/// deterministic.
fn registry_tiles_in(registry: &tess_core::Registry, id: &str) -> Vec<Tile> {
    let tiling = registry.get(id).expect("card registered");
    tiles_of(tiling)
}

/// The column card `ah-oct-col-50-70` rendered at an IN-CORRIDOR pair
/// (2026-12-16 re-pairing: the former (45°, 65°) probe — the removed
/// `ah-oct-col-45-65` register's pair — is RETIRED at card level with the
/// slider narrowing to the user-confirmed corridor envelope 48..57 ×
/// 68..72; the old register's geometry stays pinned at engine level by
/// the col kit's gates). PERF helper: the route runs over ONE shared
/// registry build.
fn col_tiles_at_in(registry: &tess_core::Registry, theta_a: f64, theta_b: f64) -> Vec<Tile> {
    let tiling = registry
        .get("ah-oct-col-50-70")
        .expect("merged parametric column card registered");
    let mut params = ParamSet::default_for(tiling.params());
    params.set(SCALE_ID, ParamValue::Float(1.0));
    params.set(ROTATION_ID, ParamValue::Angle(0.0));
    params.set(ParamId::new("theta_a"), ParamValue::Float(theta_a));
    params.set(ParamId::new("theta_b"), ParamValue::Float(theta_b));
    let r = region_480();
    let res = tiling.generate(&params, &Query { region: r });
    assert!(res.message.is_none(), "refused at (θa, θb) = ({theta_a}, {theta_b})");
    res.tiles
}

/// The pane's render through the EXACT CLI plain-export route.
fn bare_render(id: &str) -> String {
    let tiles = registry_tiles(id);
    let r = region_480();
    tess_core::svg::render_svg_with_options(&tiles, &r, ColorMode::Pattern, tess_core::svg::RenderOptions { walls: &[], highlight_supertiles: false, mirror: false, overlay: None, orbits: None, toggles: tess_core::svg::AperiodicToggles {
            highlight_reflected: false,
            large_tile_outline: false,
        }, marks: None, insets: None, ..Default::default() })
}

fn shoelace(pts: &[Vec2]) -> f64 {
    let mut a = 0.0;
    for i in 0..pts.len() {
        let p = pts[i];
        let q = pts[(i + 1) % pts.len()];
        a += p.x * q.y - q.x * p.y;
    }
    a.abs() / 2.0
}

/// The extended-field X-law: the area of the kite face at a band X-
/// crossing whose two owner rays carry contact angles θa, θb (engine
/// field angles; the ray directions are ±θ off the edge normal, so the
/// crossing kite has half-diagonals g/2·tan θa and g/2·tan θb into the
/// band of width g — summing the four right triangles gives the closed
/// form below, equivalent to g²/(cot θa + cot θb)).
fn x_law(ta: f64, tb: f64, g: f64) -> f64 {
    let ca = ta.to_radians().cos();
    let sa = ta.to_radians().sin();
    let cb = tb.to_radians().cos();
    let sb = tb.to_radians().sin();
    g * g / (ca / sa + cb / sb)
}

// ---------------------------------------------------------------------------
// (i) machinery — the measured-symmetry checker (lifted from the probe;
// QUIET dropped: the kit asserts exact candidates, never bulk-scans).
// ---------------------------------------------------------------------------

/// Does the isometry p ↦ lin·p + trans (lin given by COLUMNS) map the
/// orbit-face set onto itself up to lattice translation? For each face:
/// transform, snap the image centroid onto a representative centroid by a
/// lattice translate (residual ≤ 1e-12), then match vertices cyclically
/// in both orientations (squared tolerance 1e-14 — sub-tolerance
/// perturbations verify TRUE, supra-tolerance ones FALSE).
fn face_set_invariant(
    cells: &[Cell],
    lattice: [Vec2; 2],
    lin: [Vec2; 2], // columns of the 2x2 matrix
    trans: Vec2,
    label: &str,
) -> bool {
    let apply =
        |p: Vec2| Vec2::new(lin[0].x * p.x + lin[1].x * p.y, lin[0].y * p.x + lin[1].y * p.y) + trans;
    let det = lattice[0].cross(lattice[1]);
    for f in cells {
        let img: Vec<Vec2> = f.poly.pts.iter().map(|p| apply(*p)).collect();
        let icent = centroid(&img);
        let mut matched = false;
        'outer: for g in cells {
            // shift candidate: nearest lattice translate mapping g's
            // centroid onto the image centroid
            let raw = icent - centroid(&g.poly.pts);
            let a = (raw.cross(lattice[1]) / det).round();
            let b = (lattice[0].cross(raw) / det).round();
            let t = lattice[0] * a + lattice[1] * b;
            if (raw - t).dot(raw - t) > 1e-12 {
                continue;
            }
            if g.poly.pts.len() != img.len() {
                continue;
            }
            // vertex multiset match under cyclic alignment, both orientations
            for rev in [false, true] {
                let gi: Vec<Vec2> = if rev {
                    g.poly.pts.iter().rev().map(|p| *p + t).collect()
                } else {
                    g.poly.pts.iter().map(|p| *p + t).collect()
                };
                let m = img.len();
                for s in 0..m {
                    let mut ok = true;
                    for k in 0..m {
                        let d = img[k] - gi[(s + k) % m];
                        if d.dot(d) > 1e-14 {
                            ok = false;
                            break;
                        }
                    }
                    if ok {
                        matched = true;
                        break 'outer;
                    }
                }
            }
        }
        if !matched {
            eprintln!(
                "SP-KIT|sym {label}| face @({:.6},{:.6}) unmatched",
                apply(centroid(&f.poly.pts)).x,
                apply(centroid(&f.poly.pts)).y
            );
            return false;
        }
    }
    true
}

fn centroid(pts: &[Vec2]) -> Vec2 {
    let mut c = Vec2::ZERO;
    for p in pts {
        c = c + *p;
    }
    c / (pts.len() as f64)
}

/// Rotation by 90*k degrees about point cen.
fn rot(k: i32, cen: Vec2) -> ([Vec2; 2], Vec2) {
    let (s, c) = match ((k % 4) + 4) % 4 {
        0 => (0.0, 1.0),
        1 => (1.0, 0.0),
        2 => (0.0, -1.0),
        _ => (-1.0, 0.0),
    };
    // R = [[c, -s],[s, c]]; T = cen - R*cen
    let lin = [Vec2::new(c, s), Vec2::new(-s, c)];
    let rc = Vec2::new(cen.x * c - cen.y * s, cen.x * s + cen.y * c);
    (lin, cen - rc)
}

/// Mirror about the line through origin with direction angle `deg`
/// (CCW from +x), offset by `off` along the unit normal n = (−sin, cos):
/// the reflection across {p : p·n = off}.
fn mirror_dir(deg: f64, off: f64) -> ([Vec2; 2], Vec2) {
    let (s, c) = (deg.to_radians().sin(), deg.to_radians().cos());
    let n = Vec2::new(-s, c); // unit normal
    // linear part: I - 2 n n^T
    let lin = [
        Vec2::new(1.0 - 2.0 * n.x * n.x, -2.0 * n.x * n.y),
        Vec2::new(-2.0 * n.y * n.x, 1.0 - 2.0 * n.y * n.y),
    ];
    // translation: 2·off·n
    (lin, n * (2.0 * off))
}

/// Assert one isometry verdict with a readable label.
fn sym(cells: &[Cell], lattice: [Vec2; 2], iso: ([Vec2; 2], Vec2), want: bool, label: &str) {
    let got = face_set_invariant(cells, lattice, iso.0, iso.1, label);
    assert_eq!(got, want, "symmetry {label}: got {got}, want {want}");
}

// ---------------------------------------------------------------------------
// (a) Substrate + period-cell exactness
// ---------------------------------------------------------------------------

#[test]
fn spaced_substrate_and_period_cells_exact() {
    // p = L + g with L = 1+√2, g = 0.25.
    assert!((L - (1.0 + 2f64.sqrt())).abs() <= 1e-15, "L drifted: {L}");
    assert!((GAP - 0.25).abs() <= 1e-15, "gap drifted: {GAP}");
    assert!(
        (PITCH - (L + GAP)).abs() <= 1e-15,
        "pitch drifted: {PITCH} ≠ L + g"
    );
    // |det| = 2p² (cb) and 3p² (tri).
    let det_cb = LATTICE_SP_CB[0].cross(LATTICE_SP_CB[1]).abs();
    let det_tri = LATTICE_SP_TRI[0].cross(LATTICE_SP_TRI[1]).abs();
    assert!(
        (det_cb - 2.0 * PITCH * PITCH).abs() <= 3e-16 * det_cb,
        "cb |det| = {det_cb} ≠ 2p²"
    );
    assert!(
        (det_tri - 3.0 * PITCH * PITCH).abs() <= 3e-16 * det_tri,
        "tri |det| = {det_tri} ≠ 3p²"
    );
    // Lattice entries bit-exact against the closed forms.
    assert_eq!(LATTICE_SP_CB[0].x.to_bits(), (2.0 * PITCH).to_bits());
    assert_eq!(LATTICE_SP_CB[0].y.to_bits(), 0f64.to_bits());
    assert_eq!(LATTICE_SP_CB[1].x.to_bits(), PITCH.to_bits());
    assert_eq!(LATTICE_SP_CB[1].y.to_bits(), PITCH.to_bits());
    assert_eq!(LATTICE_SP_TRI[0].x.to_bits(), (3.0 * PITCH).to_bits());
    assert_eq!(LATTICE_SP_TRI[0].y.to_bits(), 0f64.to_bits());
    assert_eq!(LATTICE_SP_TRI[1].x.to_bits(), PITCH.to_bits());
    assert_eq!(LATTICE_SP_TRI[1].y.to_bits(), PITCH.to_bits());
    // The cb lattice is SQUARE: it contains the orthogonal equal-length
    // basis ⟨(p,p),(p,−p)⟩ ((p,−p) = b0 − b1).
    let u = LATTICE_SP_CB[1];
    let v = LATTICE_SP_CB[0] - LATTICE_SP_CB[1];
    assert!((u.dot(v)).abs() <= 1e-12 * PITCH * PITCH, "cb axes not orthogonal");
    assert!((u.length() - v.length()).abs() <= 1e-12 * PITCH, "cb axes not equal");
    // The tri lattice is CENTERED-RECTANGULAR but NOT primitive-
    // rectangular on the mirror axes: (p,p) ∈ lattice, (p,−p) ∉ lattice
    // (the half-integer coefficient a = 2/3), (2p,−p) = b0 − b1 ∈ lattice
    // (the centering vector).
    let pp = Vec2::new(PITCH, PITCH);
    let pm = Vec2::new(PITCH, -PITCH);
    let cen = LATTICE_SP_TRI[0] - LATTICE_SP_TRI[1]; // (2p, −p)
    assert!((pp.x - LATTICE_SP_TRI[1].x).abs() <= 1e-12, "(p,p) must be b1");
    assert!((cen.x - 2.0 * PITCH).abs() <= 1e-12 && (cen.y + PITCH).abs() <= 1e-12);
    // (p,−p) ∉ lattice: solving a·b0 + b·b1 = (p,−p) gives b = −1, a = 2/3.
    let det = LATTICE_SP_TRI[0].cross(LATTICE_SP_TRI[1]);
    let a = pm.cross(LATTICE_SP_TRI[1]) / det;
    let b = LATTICE_SP_TRI[0].cross(pm) / det;
    assert!((a - 2.0 / 3.0).abs() <= 1e-12 && (b + 1.0).abs() <= 1e-12, "(p,−p) coordinates drifted");
    assert!((a.round() - a).abs() > 0.1 || (b.round() - b).abs() > 0.1, "(p,−p) unexpectedly a lattice vector");
}

// ---------------------------------------------------------------------------
// (b) Orbit census + coverage
// ---------------------------------------------------------------------------

#[test]
fn spaced_orbit_census_and_coverage() {
    {
        let (cells, report) = cells_cb();
        assert!(report.complete, "sp-cb(50,70): pairing not COMPLETE");
        assert_eq!(cells.len(), 16, "sp-cb: expected 16 orbit faces");
        let det = LATTICE_SP_CB[0].cross(LATTICE_SP_CB[1]).abs();
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        assert!(
            (sum - det).abs() <= 1e-13 * det,
            "sp-cb: Σ orbit areas {sum} ≠ |det| {det} (rel {:.3e})",
            (sum - det) / det
        );
    }
    {
        let (cells, report) = cells_tri();
        assert!(report.complete, "sp-tri(50,70,50.0001): pairing not COMPLETE");
        assert_eq!(cells.len(), 24, "sp-tri: expected 24 orbit faces");
        let det = LATTICE_SP_TRI[0].cross(LATTICE_SP_TRI[1]).abs();
        let sum: f64 = cells.iter().map(|c| shoelace(&c.poly.pts)).sum();
        assert!(
            (sum - det).abs() <= 1e-13 * det,
            "sp-tri: Σ orbit areas {sum} ≠ |det| {det} (rel {:.3e})",
            (sum - det) / det
        );
    }
}

// ---------------------------------------------------------------------------
// (c) Corner-count censuses
// ---------------------------------------------------------------------------

#[test]
fn spaced_corner_histograms() {
    {
        let (cells, _) = cells_cb();
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        let want: std::collections::BTreeMap<usize, usize> =
            [(4usize, 4usize), (8, 10), (16, 2)].into_iter().collect();
        assert_eq!(hist, want, "sp-cb: corner histogram drifted");
    }
    {
        let (cells, _) = cells_tri();
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        let want: std::collections::BTreeMap<usize, usize> =
            [(4usize, 6usize), (8, 15), (16, 3)].into_iter().collect();
        assert_eq!(hist, want, "sp-tri: corner histogram drifted");
    }
}

// ---------------------------------------------------------------------------
// (d) X-law kite inventory (every four-gon realizes the closed form)
// ---------------------------------------------------------------------------

#[test]
fn spaced_x_law_kite_inventory() {
    let g = GAP;
    {
        // cb: the only mixed pair is (50,70) — all 4 four-gons match it.
        let a = x_law(THETA_SP_CB[0], THETA_SP_CB[1], g);
        let (cells, _) = cells_cb();
        let fours: Vec<f64> = cells
            .iter()
            .filter(|c| c.poly.pts.len() == 4)
            .map(|c| shoelace(&c.poly.pts))
            .collect();
        assert_eq!(fours.len(), 4, "sp-cb: expected exactly 4 four-gon kites");
        for (i, area) in fours.iter().enumerate() {
            assert!(
                (area - a).abs() <= 1e-14,
                "sp-cb: kite {i} area {area} ≠ X-law A(50,70) = {a} (diff {:.3e})",
                area - a
            );
        }
    }
    {
        // tri: the three mixed pairs each own exactly 2 of the 6 kites.
        let preds = [
            x_law(THETA_SP_TRI[0], THETA_SP_TRI[1], g), // A(50,70)
            x_law(THETA_SP_TRI[1], THETA_SP_TRI[2], g), // A(70,50.0001)
            x_law(THETA_SP_TRI[0], THETA_SP_TRI[2], g), // A(50,50.0001)
        ];
        let (cells, _) = cells_tri();
        let fours: Vec<f64> = cells
            .iter()
            .filter(|c| c.poly.pts.len() == 4)
            .map(|c| shoelace(&c.poly.pts))
            .collect();
        assert_eq!(fours.len(), 6, "sp-tri: expected exactly 6 four-gon kites");
        let mut counts = [0usize; 3];
        for (i, &area) in fours.iter().enumerate() {
            let best = preds
                .iter()
                .enumerate()
                .min_by(|(_, x), (_, y)| {
                    (**x - area)
                        .abs()
                        .partial_cmp(&(**y - area).abs())
                        .unwrap()
                })
                .unwrap()
                .0;
            assert!(
                (area - preds[best]).abs() <= 1e-14,
                "sp-tri: kite {i} area {area} matches no X-law prediction (best {best}, diff {:.3e})",
                area - preds[best]
            );
            counts[best] += 1;
        }
        assert_eq!(counts, [2, 2, 2], "sp-tri: X-law kite ownership drifted");
    }
}

// ---------------------------------------------------------------------------
// (e) Never-clean @60 gate
// ---------------------------------------------------------------------------

#[test]
fn spaced_cards_refuse_delta60_fill() {
    let region = BBox::new(Vec2::new(-5.0, -5.0), Vec2::new(5.0, 5.0));
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // probe (two eager builds). ONE shared registry build feeds the two
    // independent probes, which fan out on the scoped pool; every assert
    // stays inside its worker (a worker panic propagates through `scope`
    // with its original message).
    let registry = registry();
    par_map(&["ah-oct-sp-cb-50-70", "ah-oct-sp-tri-50-70-50p0001"], |id| {
        let tiles = {
            let tiling = registry.get(*id).unwrap();
            let params = ParamSet::default_for(tiling.params());
            tiling.generate(&params, &Query { region }).tiles
        };
        let wv = walls(&tiles, 60.0);
        let err = match plan_decoration(&wv, 0.1, Decoration::Fill, &region.padding(-1e-9)) {
            Err(e) => e,
            Ok(_) => panic!(
                "{id}@60: the generic-angle Eulerian census says Fill must refuse, not paint a silent 2-tone"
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
// (f) Determinism — byte-identical renders; byte/FNV pinned (run-3).
// ---------------------------------------------------------------------------

const RENDER_PINS: [(&str, usize, u64); 2] = [
    ("ah-oct-sp-cb-50-70", 137185, 0x7b258f4bfc91251a),
    ("ah-oct-sp-tri-50-70-50p0001", 135584, 0xd907d40f494b1358),
];

#[test]
fn spaced_determinism_byte_and_fnv_pins() {
    // PERF (test-only): the 4 renders are 4 INDEPENDENT full runs — each
    // `bare_render` rebuilds the registry (fresh card, fresh build, no
    // shared cache between calls), preserving the two-run gate's
    // independence per pin. They fan out on the scoped pool in order
    // [a0, b0, a1, b1]; the comparisons and pins stay on the main thread in
    // RENDER_PINS order, byte-identical to the serial sweep.
    let jobs: Vec<&str> = RENDER_PINS.iter().flat_map(|(id, _, _)| [*id, *id]).collect();
    let renders = par_map(&jobs, |id| bare_render(id));
    for (i, (id, bytes, fnv)) in RENDER_PINS.iter().enumerate() {
        let svg_a = &renders[2 * i];
        let svg_b = &renders[2 * i + 1];
        assert_eq!(svg_a, svg_b, "{id}: two renders diverge");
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

fn channels(c: u32) -> (u32, u32, u32) {
    ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF)
}

fn diff_fraction(a: &[u32], b: &[u32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut diff = 0usize;
    for (x, y) in a.iter().zip(b.iter()) {
        let (r1, g1, b1) = channels(*x);
        let (r2, g2, b2) = channels(*y);
        if (r1 as i32 - r2 as i32).unsigned_abs() > 10
            || (g1 as i32 - g2 as i32).unsigned_abs() > 10
            || (b1 as i32 - b2 as i32).unsigned_abs() > 10
        {
            diff += 1;
        }
    }
    diff as f64 / a.len() as f64
}

#[test]
fn spaced_distinctness_matrix() {
    let r = region_480();
    // PERF (test-only): the original sweep rebuilt the WHOLE registry per
    // raster (four eager builds — registry construction builds every eager
    // card's geometry). Every raster is a deterministic pure function of
    // its route, so all four fan out on the scoped pool over ONE shared
    // registry build (Send+Sync — the browse.rs precedent); the comparison
    // sections below run unchanged on the main thread in the original order
    // over byte-identical rasters. Build COUNT per route is identical to
    // the serial sweep.
    enum Job {
        Card(&'static str),
        Col(f64, f64),
    }
    let jobs = [
        Job::Card("ah-oct-sp-cb-50-70"),
        Job::Card("ah-oct-sp-tri-50-70-50p0001"),
        Job::Card("ah-oct-50-70"),
        // 2026-12-16 re-pairing: (57, 68) — a confirmed corridor closer
        // inside the declared range (the former (45, 65) probe retired
        // with the slider narrowing; see col_tiles_at_in's doc).
        Job::Col(57.0, 68.0),
    ];
    let registry = registry();
    let rasters: Vec<Vec<u32>> = par_map(&jobs, |job| match job {
        Job::Card(id) => raster_rgb(&registry_tiles_in(&registry, id), &r),
        Job::Col(a, b) => raster_rgb(&col_tiles_at_in(&registry, *a, *b), &r),
    });
    let spcb = &rasters[0];
    let sptri = &rasters[1];
    let landed = &rasters[2];
    let col = &rasters[3];

    let f_pair = diff_fraction(&spcb, &sptri);
    let f_cb = diff_fraction(&spcb, &landed);
    let f_tri = diff_fraction(&sptri, &landed);
    let f_col = diff_fraction(&spcb, &col);
    eprintln!(
        "spcb vs sptri {f_pair:.4}  spcb vs landed {f_cb:.4}  sptri vs landed {f_tri:.4}  spcb vs col@57/68 {f_col:.4}"
    );
    // Measured (run-3, for the former (45, 65) col probe): 0.8551 /
    // 0.9308 / 0.9254 / 0.9-ish — the spaced cards are genuine new
    // ornaments, not re-basings. Floor 0.2. The 2026-12-16 re-pairing
    // renders the column card at (θa, θb) = (57°, 68°) — a confirmed
    // corridor closer INSIDE the declared range — so the floor carries
    // over unchanged (re-measured live by this test).
    for (name, f) in [
        ("sp-cb vs sp-tri", f_pair),
        ("sp-cb vs landed cb(50,70)", f_cb),
        ("sp-tri vs landed cb(50,70)", f_tri),
        (
            "sp-cb vs column card @57/68 (in-corridor pair; the (45,65) probe retired 2026-12-16)",
            f_col,
        ),
    ] {
        assert!(f > 0.2, "{name} only {f:.4} (floor 0.2)");
    }
}

// ---------------------------------------------------------------------------
// (h) Registration + measured declarations.
// ---------------------------------------------------------------------------

#[test]
fn spaced_cards_registered_with_exact_declarations() {
    let reg = registry();
    // Registration + name through the registry (dyn Tiling).
    {
        let t = reg.get("ah-oct-sp-cb-50-70").unwrap_or_else(|| panic!("sp-cb not registered"));
        assert_eq!(
            t.name(),
            "Extended-ray Hankin θ-field on the spaced octagon checkerboard (50/70)",
            "sp-cb: registry name drifted"
        );
    }
    {
        let t = reg
            .get("ah-oct-sp-tri-50-70-50p0001")
            .unwrap_or_else(|| panic!("sp-tri not registered"));
        assert_eq!(
            t.name(),
            "Extended-ray Hankin θ-field on the spaced octagon tricolor kernel (50/70/50.0001)",
            "sp-tri: registry name drifted"
        );
    }
    // The MEASURED symmetry declarations, pinned on the concrete cards.
    let cb = ah_oct_sp_cb_50_70();
    assert_eq!(cb.id, "ah-oct-sp-cb-50-70");
    assert!(
        format!("{:?}", cb.group).contains("P4m"),
        "sp-cb: declared group {:?} ≠ P4m (measured)",
        cb.group
    );
    assert!(
        format!("{:?}", cb.lattice_kind).contains("Square"),
        "sp-cb: declared lattice kind {:?} ≠ Square (measured)",
        cb.lattice_kind
    );
    let tri = ah_oct_sp_tri_50_70_50p0001();
    assert_eq!(tri.id, "ah-oct-sp-tri-50-70-50p0001");
    assert!(
        format!("{:?}", tri.group).contains("Cm") && !format!("{:?}", tri.group).contains("Cmm"),
        "sp-tri: declared group {:?} ≠ Cm (measured)",
        tri.group
    );
    assert!(
        format!("{:?}", tri.lattice_kind).contains("CenteredRectangular"),
        "sp-tri: declared lattice kind {:?} ≠ CenteredRectangular (measured)",
        tri.lattice_kind
    );
}

// ---------------------------------------------------------------------------
// (i) MEASURED SYMMETRY — the kit re-verifies the data-driven verdicts
// live with exact analytic candidates.
// ---------------------------------------------------------------------------

/// sp-cb: p4m. The gap band shifts the axis mirror cosets to
/// (k+½)p − g/2 and puts the diagonal x+y family at −g (mod p); the
/// quarter-turn centers sit on ALL FOUR mirror families.
#[test]
fn measured_symmetry_sp_cb_is_p4m() {
    let (cells, _) = cells_cb();
    let p = PITCH;
    let g = GAP;
    let r2 = 2f64.sqrt();

    // -- Mirrors TRUE: the four families at measured in-window lines. --
    // vertical x = −(3.5p + g/2): deg 90 off = +(3.5p + g/2)
    sym(&cells, LATTICE_SP_CB, mirror_dir(90.0, 3.5 * p + g / 2.0), true, "cb vertical x=-(3.5p+g/2)");
    // horizontal y = −(1.5p + g/2): deg 0 off = −(1.5p + g/2)
    sym(&cells, LATTICE_SP_CB, mirror_dir(0.0, -(1.5 * p + g / 2.0)), true, "cb horizontal y=-(1.5p+g/2)");
    // diagonal y − x = 2p: deg 45 off = p√2
    sym(&cells, LATTICE_SP_CB, mirror_dir(45.0, p * r2), true, "cb diagonal y-x=2p");
    // diagonal x + y = −g: deg 135 off = g/√2
    sym(&cells, LATTICE_SP_CB, mirror_dir(135.0, g / r2), true, "cb diagonal x+y=-g");

    // -- Mirrors FALSE (supra-tolerance controls). --
    // The LANDED card's axis coset (no gap shift) is NOT a symmetry here:
    sym(&cells, LATTICE_SP_CB, mirror_dir(0.0, -1.5 * p), false, "cb horizontal y=-1.5p (landed position, off by g/2)");
    sym(&cells, LATTICE_SP_CB, mirror_dir(90.0, 3.5 * p), false, "cb vertical x=-3.5p (no gap shift)");
    // Perturbed off a true line by 0.05 (> the 1e-7/component matcher tol):
    sym(&cells, LATTICE_SP_CB, mirror_dir(45.0, p * r2 + 0.05), false, "cb diagonal perturbed +0.05");
    // The +g coset of the x+y family (measured family is −g only):
    sym(&cells, LATTICE_SP_CB, mirror_dir(135.0, -g / r2), false, "cb diagonal x+y=+g (wrong coset)");

    // -- Quarter-turns at the measured 4-fold centers, which lie on ALL
    //    FOUR mirror families: ((k+½)p − g/2, (m+½)p − g/2). --
    let c90 = Vec2::new(-(4.5 * p + g / 2.0), -(1.5 * p + g / 2.0));
    sym(&cells, LATTICE_SP_CB, rot(1, c90), true, "cb r90 at 4-fold center");
    sym(&cells, LATTICE_SP_CB, rot(3, c90), true, "cb r270 at 4-fold center");
    sym(&cells, LATTICE_SP_CB, rot(2, c90), true, "cb r180 at 4-fold center");
    // On-mirror checks (the p4m vs p4g discriminator), analytically:
    assert!((c90.x + (4.5 * p + g / 2.0)).abs() <= 1e-9, "4-fold x off the vertical mirror");
    assert!((c90.y + (1.5 * p + g / 2.0)).abs() <= 1e-9, "4-fold y off the horizontal mirror");
    assert!(((c90.y - c90.x) - 3.0 * p).abs() <= 1e-9, "4-fold off the y−x≡0 diagonal");
    assert!(((c90.x + c90.y) + 6.0 * p + g).abs() <= 1e-9, "4-fold off the x+y≡−g diagonal");

    // -- Half-turns additionally at the edge-midpoint coset
    //    (ip − g/2, jp − g/2), but NO quarter-turns there. --
    let c180 = Vec2::new(-(4.0 * p + g / 2.0), -(1.0 * p + g / 2.0));
    sym(&cells, LATTICE_SP_CB, rot(2, c180), true, "cb r180 at edge-midpoint coset");
    sym(&cells, LATTICE_SP_CB, rot(1, c180), false, "cb r90 at edge-midpoint coset (2-fold only)");

    // -- Translations: the construction lattice exactly. --
    let id = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)];
    let tr = |t: Vec2| (id, t);
    sym(&cells, LATTICE_SP_CB, tr(LATTICE_SP_CB[0]), true, "cb translate (2p,0)");
    sym(&cells, LATTICE_SP_CB, tr(LATTICE_SP_CB[1]), true, "cb translate (p,p)");
    sym(&cells, LATTICE_SP_CB, tr(Vec2::new(p, 0.0)), false, "cb translate (p,0) — no finer lattice");
    sym(&cells, LATTICE_SP_CB, tr(Vec2::new(0.0, p)), false, "cb translate (0,p) — no finer lattice");
    sym(&cells, LATTICE_SP_CB, tr(Vec2::new(p / 2.0, p / 2.0)), false, "cb translate (p/2,p/2)");
    sym(&cells, LATTICE_SP_CB, tr(Vec2::new(p / 2.0, -p / 2.0)), false, "cb translate (p/2,-p/2)");
}

/// sp-tri: cm. ONE mirror family x + y ≡ −g (mod p); rotations zero;
/// translations = the construction lattice including the centering
/// vector (2p,−p).
#[test]
fn measured_symmetry_sp_tri_is_cm() {
    let (cells, _) = cells_tri();
    let p = PITCH;
    let g = GAP;
    let r2 = 2f64.sqrt();

    // -- The single mirror family (two lines of it, plus the −45°
    //    re-encoding of the same line — the double-cover collapses). --
    sym(&cells, LATTICE_SP_TRI, mirror_dir(135.0, (4.0 * p + g) / r2), true, "tri mirror x+y=-4p-g");
    sym(&cells, LATTICE_SP_TRI, mirror_dir(135.0, (5.0 * p + g) / r2), true, "tri mirror x+y=-5p-g");
    sym(&cells, LATTICE_SP_TRI, mirror_dir(-45.0, -(4.0 * p + g) / r2), true, "tri mirror re-encoded at -45 (same line)");

    // -- FALSE: wrong coset, half-spacing, and the whole perpendicular
    //    direction (the y−x diagonal family is destroyed by the third
    //    color class). --
    sym(&cells, LATTICE_SP_TRI, mirror_dir(135.0, 0.0), false, "tri mirror x+y=0 (wrong coset)");
    sym(&cells, LATTICE_SP_TRI, mirror_dir(135.0, (g - p / 2.0) / r2), false, "tri mirror at half-spacing (wrong spacing)");
    sym(&cells, LATTICE_SP_TRI, mirror_dir(45.0, (4.0 * p + g) / r2), false, "tri mirror in perpendicular direction (absent family)");

    // -- Rotations: ZERO (the cm signature). --
    sym(&cells, LATTICE_SP_TRI, rot(2, Vec2::ZERO), false, "tri r180 at origin");
    sym(&cells, LATTICE_SP_TRI, rot(2, Vec2::new(2.0 * p, -p)), false, "tri r180 at centering endpoint");
    sym(&cells, LATTICE_SP_TRI, rot(2, Vec2::new(p, p)), false, "tri r180 at (p,p)");
    sym(&cells, LATTICE_SP_TRI, rot(1, Vec2::ZERO), false, "tri r90 at origin");

    // -- Translations: the construction lattice exactly, INCLUDING the
    //    centering vector (2p,−p) (the C in Cm). --
    let id = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)];
    let tr = |t: Vec2| (id, t);
    sym(&cells, LATTICE_SP_TRI, tr(LATTICE_SP_TRI[0]), true, "tri translate (3p,0)");
    sym(&cells, LATTICE_SP_TRI, tr(LATTICE_SP_TRI[1]), true, "tri translate (p,p)");
    sym(&cells, LATTICE_SP_TRI, tr(Vec2::new(2.0 * p, -p)), true, "tri translate (2p,-p) — the centering vector");
    sym(&cells, LATTICE_SP_TRI, tr(Vec2::new(p, 0.0)), false, "tri translate (p,0) — no finer lattice");
    sym(&cells, LATTICE_SP_TRI, tr(Vec2::new(0.0, p)), false, "tri translate (0,p) — no finer lattice");
    sym(&cells, LATTICE_SP_TRI, tr(Vec2::new(p, -p)), false, "tri translate (p,-p) — not in the ⟨3,1⟩ lattice");
    sym(&cells, LATTICE_SP_TRI, tr(Vec2::new(p / 2.0, p / 2.0)), false, "tri translate (p/2,p/2)");
}

/// The landed checkerboard card, re-verified as the p4m REFERENCE: mirrors
/// at the exact (k+½)L cosets (no gap shift), 4-fold centers at
/// ((k+½)L, (m+½)L), and — the discriminator that motivated the data-
/// driven method — τ(L,0) FALSE (the parity lattice ⟨(2L,0),(L,L)⟩ is not
/// the axis-aligned square).
#[test]
fn measured_symmetry_landed_cb_reference() {
    let (cells, _) = landed_cb::cells(50.0, 70.0);
    let lat = landed_cb::LATTICE_CB;
    let l = 1.0 + 2f64.sqrt();
    let r2 = 2f64.sqrt();

    // Lattice is the parity cell ⟨(2L,0),(L,L)⟩.
    assert!((lat[0].x - 2.0 * l).abs() <= 1e-12 && lat[0].y.abs() <= 1e-12);
    assert!((lat[1].x - l).abs() <= 1e-12 && (lat[1].y - l).abs() <= 1e-12);

    // Mirrors TRUE at the measured (k+½)L cosets.
    sym(&cells, lat, mirror_dir(0.0, -1.5 * l), true, "landed horizontal y=-1.5L");
    sym(&cells, lat, mirror_dir(90.0, -5.5 * l), true, "landed vertical x=5.5L");
    sym(&cells, lat, mirror_dir(45.0, l * r2), true, "landed diagonal y-x=2L");

    // Quarter-turns at the (half, half)L centers; half-turn also at the
    // mixed-parity lattice point (measured r180 coset).
    sym(&cells, lat, rot(1, Vec2::new(-4.5 * l, -1.5 * l)), true, "landed r90 at (-4.5,-1.5)L");
    sym(&cells, lat, rot(2, Vec2::new(-4.0 * l, -1.0 * l)), true, "landed r180 at (-4,-1)L");

    // Translations: parity lattice YES, axis-aligned square NO.
    let id = [Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)];
    let tr = |t: Vec2| (id, t);
    sym(&cells, lat, tr(lat[0]), true, "landed translate (2L,0)");
    sym(&cells, lat, tr(lat[1]), true, "landed translate (L,L)");
    sym(&cells, lat, tr(Vec2::new(l, 0.0)), false, "landed translate (L,0) — NOT a lattice vector (parity discriminator)");
    sym(&cells, lat, tr(Vec2::new(l / 2.0, 0.0)), false, "landed translate (L/2,0)");
}