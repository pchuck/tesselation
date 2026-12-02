//! Darb-i-Imam Aperiodic Interleave — the medallion third layer for the
//! quasiperiodic girih star-and-cross substrate (`girih-quasiperiodic`) —
//! the first from-scratch experimental-pane posting (`exp-girih-qp-interleave`;
//! derivation brief `.scratch/pane-rebuild/PROTOTYPE-1-BRIEF.md`, banked
//! censuses in `.scratch/pane-rebuild/p1-build/REPORT.md`).
//!
//! # The derivation
//!
//! The substrate is Lu & Steinhardt's 3-prototile Darb-i-Imam
//! substitution (M18 lineage, [`crate::families::islamic::girih_qc`]):
//! decagon (seed 0), bobbin (seed 1), bow-tie (seed 2), unit-edge,
//! inflation 2φ³, aperiodic by substrate. Aperiodic by substrate means
//! no translational unit exists, so an ornament field fused
//! per-prototile is itself quasiperiodic — a structure no published
//! formula in the library renders.
//!
//! * **Medallion layer (the decagons, seed 0):** every decagon carries
//!   the **{10/3} Hankin rosette** — the chords `m_j → m_{(j+3) mod 10}`
//!   between the ten edge midpoints, a single 10-point weave. Chosen by
//!   banked census (RESEARCH STEP 2, report §2: k ∈ {2, 3, 4} at δ=60 —
//!   k=3 is the only step whose chord web is a single connected figure;
//!   k=2 is two disjoint pentagons, k=4 two disjoint pentagrams). Its
//!   contact angle at the edge midpoints is the tangent-chord angle
//!   arc/2 = 18·3 = 54°.
//! * **Interstitial secondary (seeds 1+2, the bobbins and bow-ties):**
//!   both prototiles are 6-gons (the bobbin convex, the bow-tie
//!   concave — census-verified; no convexity is needed because the
//!   star arms are cut at the first motif crossing or the tile
//!   boundary), so the declared secondary fires
//!   the operator-chosen figure ([`InterstitialSel`] via
//!   [`crate::medallion::weave::fused_weave_interstitial`]) over the
//!   interstice tiles only: `Plain { deg }` re-fires the generic PIC
//!   wall layer at `deg` on the interstices alone (the kept generic
//!   firing at the fused map's own δ already runs on them, so the
//!   parse layer's no-op trap refuses `plain:δ` by name), `Star { deg }`
//!   fires the 6-point Hankin star per interstice
//!   (`Motif::Star { n: 6, theta_deg: deg, s: 1 }` via
//!   [`crate::families::islamic::hankin_motifs::motif_segments`]). The
//!   brief's `Star5`/`Star8` census cells are inexpressible on these
//!   hexagons: `motif_segments` asserts `n == tile.len()` (= 6) — named
//!   behavior, banked in the report (RESEARCH STEP 4).
//! * **Bobbin/bow-tie medallion variant (censused, dropped):** giving
//!   the interstice hexagons their own medallion chords (the
//!   midpoint-step-2 {6/2} hexagram — the Hankin-contact analogue of
//!   the honeycomb tip-step) while suppressing them too was emitted
//!   and censused (RESEARCH STEP 3, report §3). It degenerates two
//!   ways against the shipped arrangement: (1) with the generic layer
//!   fully suppressed the fused map is δ-invariant — the identical
//!   6,238-wall / 3,056-path map at every δ (byte-identical renders
//!   at δ=54 and δ=60), so the card's δ law and its 54° anchor act on
//!   nothing; (2) at the legible density δ*=54 it is ~7× denser than
//!   the shipped med-only baseline (506,371 B / 3,056 paths vs
//!   71,379 B / 404) with a disjoint d-shape set (0 of 3,056 d's
//!   shared at δ=54 — the hexagram field does not blend into the 54°
//!   road regime; 628 of 3,056 shared at δ=60, where its interlace
//!   gate also fails on 676 unpaired crossings). The interstitial-only
//!   arrangement wins: the generic δ layer stays live, and the
//!   operator-chosen secondary (censused, `star:75`) rides it.
//!
//! Both emitters are pure and ordered (tile order → wall order);
//! derived from the **emitted** tile polygons, so the similarity
//! parameters (scale / rotation) carry the layer along with the faces.
//! Zero engine change: the secondary rides the same `extra` slice
//! through the same [`tess_core::strapwork::walls_layered`] call as the
//! primary rosette chords — the engine sees one fused layer.

use tess_core::geometry::Vec2;
use tess_core::strapwork::Wall;
use tess_core::tiling::Tile;

use crate::medallion::weave::InterstitialSel;

/// The censused rosette step of the decagon medallion figure: k = 3,
/// the {10/3} Hankin rosette (single 10-point weave; contact angle
/// 18·3 = 54° from the edge, tangent-chord = arc/2).
pub const DECAGON_ROSETTE_STEP: usize = 3;

/// The decagon chord figure for rosette step `k`: the ten walls
/// `m_j → m_{(j+k) mod 10}` between consecutive-pair edge midpoints of
/// the regular decagon `q` (10 vertices, any orientation — the figure
/// is similarity-invariant). Census vocabulary (the report's RESEARCH
/// STEP 2 sweeps this axis): k = 2 → two disjoint pentagons ({10/2});
/// k = 3 → the single {10/3} Hankin rosette (the shipped figure);
/// k = 4 → two disjoint pentagrams ({10/4}).
///
/// Pure and deterministic: `q`'s vertex order (midpoint order) → chord
/// order; no allocation beyond the returned slice.
pub fn decagon_chords(q: &[Vec2], k: usize) -> Vec<Wall> {
    assert_eq!(q.len(), 10, "decagon_chords: q must be a decagon (10 vertices)");
    assert!((1..=4).contains(&k), "decagon_chords: step k must be in 1..=4");
    let m: Vec<Vec2> = (0..10).map(|j| (q[j] + q[(j + 1) % 10]) * 0.5).collect();
    (0..10)
        .map(|j| Wall { a: m[j], b: m[(j + k) % 10] })
        .collect()
}

/// The medallion record layer over `tiles` (islamic expansion,
/// prototype 1): the {10/3} Hankin rosette chords inside every decagon
/// (seed 0), the hull tiles the weave row suppresses — every other
/// prototile carries no medallion (see the module docs for the
/// censused-and-dropped interstice-medallion variant).
///
/// Pure and ordered (tile order → chord order; the fused-map dedup
/// makes the final output permutation-independent, design §7 A5).
/// Derived from the **emitted** tile polygons, so the similarity
/// parameters (scale / rotation) carry the layer along with the faces,
/// exactly as
/// [`crate::families::islamic::dodecagon_hexagram_honeycomb::medallion_extra_walls`]
/// does.
pub fn medallion_extra_walls(tiles: &[Tile]) -> Vec<Wall> {
    let mut out = Vec::new();
    for t in tiles {
        let q = &t.poly.pts;
        if t.seed == 0 && q.len() == 10 {
            out.extend(decagon_chords(q, DECAGON_ROSETTE_STEP));
        }
    }
    out
}

/// The declared interstitial secondary layer (islamic expansion,
/// prototype 1): the seed-1 (bobbin) and seed-2 (bow-tie) interstices
/// of this composition, each carrying the *chosen* figure of
/// [`InterstitialSel`] — a parameter selected by the operator
/// (`--interstitial-weave`), never inferred from the fused map's
/// contact angle:
///
/// * `Plain { deg }` — the generic Hankin PIC wall layer re-fired at
///   contact angle `deg` over the interstice tiles alone. At
///   `deg == delta` (the fused map's contact angle) this is exactly
///   the implicit generic layer's contribution on the interstices (the
///   fused map's generic firing already runs on the kept seed-1/2
///   tiles), so the parse layer refuses that coincidence by name —
///   `on != off` stays provable.
/// * `Star { deg }` — the 6-point Hankin star per interstice hexagon
///   ([`crate::families::islamic::hankin_motifs::motif_segments`],
///   `Motif::Star { n: 6, theta_deg: deg, s: 1 }`); both interstice
///   prototiles are 6-gons, and the arms are cut at the first motif
///   crossing or the tile boundary, so every emitted segment lies
///   inside its tile.
///
/// Pure and ordered (tile order → segment order); derived from the
/// **emitted** tile polygons, so the similarity parameters (scale /
/// rotation) carry the layer along with the faces, exactly as
/// `medallion_extra_walls` does. The weave layer
/// (`crate::medallion::weave::fused_weave_interstitial`) fuses these
/// segments into the same `extra` slice as the primary rosette chords —
/// the engine sees one fused layer, zero engine change.
pub fn interstitial_walls(
    tiles: &[Tile],
    sel: InterstitialSel,
) -> Vec<Wall> {
    let interstices: Vec<Tile> = tiles
        .iter()
        .filter(|t| t.seed != 0)
        .cloned()
        .collect();
    match sel {
        InterstitialSel::Plain { deg } => tess_core::strapwork::walls(&interstices, deg),
        InterstitialSel::Star { deg } => interstices
            .iter()
            .flat_map(|t| {
                crate::families::islamic::hankin_motifs::motif_segments(
                    &t.poly.pts,
                    &crate::families::islamic::hankin_motifs::Motif::Star {
                        n: 6,
                        theta_deg: deg,
                        s: 1,
                    },
                )
            })
            .map(|(a, b)| Wall { a, b })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::geometry::BBox;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// A regular decagon (unit edge) at the origin, vertex 0 at angle 0.
    fn decagon(r: f64) -> Vec<Vec2> {
        (0..10)
            .map(|j| {
                let a = 2.0 * std::f64::consts::PI * j as f64 / 10.0;
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect()
    }

    /// A convex 6-gon (interstice stand-in), vertex 0 at angle 0.
    fn hexagon(r: f64) -> Vec<Vec2> {
        (0..6)
            .map(|j| {
                let a = 2.0 * std::f64::consts::PI * j as f64 / 6.0;
                Vec2::new(r * a.cos(), r * a.sin())
            })
            .collect()
    }

    fn tile(q: Vec<Vec2>, seed: u32) -> Tile {
        tile_at(q, seed, Vec2::ZERO)
    }

    /// The tile centered at `c` (the spatially separated census layout:
    /// containment checks below distinguish the decagon from the
    /// interstice hulls).
    fn tile_at(q: Vec<Vec2>, seed: u32, c: Vec2) -> Tile {
        Tile {
            family: tess_core::tiling::FamilyTag::None,
            reflected: false,
            proto: 0,
            seed,
            level: 0,
            poly: tess_core::geometry::Polygon::from_slice(&q).translated(c),
        }
    }

    // --- decagon_chords: the figure grammar -------------------------------

    #[test]
    fn decagon_chords_emit_ten_unique_chords_per_step() {
        let q = decagon(1.0);
        for k in 2..=4usize {
            let ws = decagon_chords(&q, k);
            assert_eq!(ws.len(), 10, "step {k}: ten chords");
            // No coincident (degenerate) walls.
            for w in &ws {
                assert!(w.a != w.b, "step {k}: coincident endpoint");
            }
            // Endpoint-canonical uniqueness: the unordered-pair multiset
            // has ten distinct entries (k ∉ {0, 5} mod 5 ⇒ no double
            // emission of the same chord).
            let mut seen: Vec<(Vec2, Vec2)> = ws
                .iter()
                .map(|w| {
                    let (a, b) = if w.a.x <= w.b.x || (w.a.x == w.b.x && w.a.y <= w.b.y) {
                        (w.a, w.b)
                    } else {
                        (w.b, w.a)
                    };
                    (a, b)
                })
                .collect();
            seen.sort_by(|p, q| {
                p.0
                    .x
                    .partial_cmp(&q.0.x)
                    .unwrap()
                    .then(p.0.y.partial_cmp(&q.0.y).unwrap())
                    .then(p.1.x.partial_cmp(&q.1.x).unwrap())
                    .then(p.1.y.partial_cmp(&q.1.y).unwrap())
            });
            seen.dedup();
            assert_eq!(seen.len(), 10, "step {k}: ten distinct chords");
        }
    }

    /// The {10/3} chord endpoints are edge midpoints (contact points —
    /// the Hankin-contact well-formedness the brief requires: every
    /// chord lands on the decagon edge-midpoint orbit), and the chord
    /// direction at m_j makes the tangent-chord angle 18·k with the
    /// edge (k=3 → 54°).
    #[test]
    fn decagon_chords_land_on_edge_midpoints_at_the_tangent_chord_angle() {
        for k in 2..=4usize {
            let q = decagon(1.0);
            let m: Vec<Vec2> = (0..10).map(|j| (q[j] + q[(j + 1) % 10]) * 0.5).collect();
            let ws = decagon_chords(&q, k);
            for (j, w) in ws.iter().enumerate() {
                for end in [w.a, w.b] {
                    assert!(m.iter().any(|p| (*p - end).length() < 1e-9), "chord off the midpoint orbit");
                }
                // Tangent-chord angle: the edge at m_j runs
                // q[j] → q[j+1]; the chord m_j → m_{j+k} makes arc/2
                // = 18k degrees with it (measured on the interior side).
                let edge = q[(j + 1) % 10] - q[j];
                let chord = w.b - w.a;
                let a = edge / edge.length();
                let b = chord / chord.length();
                let ang = a.dot(b).clamp(-1.0, 1.0).acos();
                let expect = std::f64::consts::PI * (k as f64) / 10.0; // 18k° in radians
                assert!(
                    (ang - expect).abs() < 1e-9,
                    "k={k} j={j}: tangent-chord angle off by {}",
                    (ang - expect).abs()
                );
            }
        }
    }

    // --- the emitters -------------------------------------------------------

    #[test]
    fn medallion_extra_walls_are_the_decagon_rosettes_only() {
        let tiles = vec![tile(decagon(1.0), 0), tile(hexagon(0.5), 1), tile(hexagon(0.4), 2)];
        let ws = medallion_extra_walls(&tiles);
        assert_eq!(ws.len(), 10, "one {{10/3}} rosette (10 chords) per decagon, none elsewhere");
        let q = &tiles[0].poly.pts;
        let m: Vec<Vec2> = (0..10).map(|j| (q[j] + q[(j + 1) % 10]) * 0.5).collect();
        for w in &ws {
            assert!(m.iter().any(|p| (*p - w.a).length() < 1e-9));
            assert!(m.iter().any(|p| (*p - w.b).length() < 1e-9));
        }
    }

    #[test]
    fn interstitial_walls_filter_the_non_decagon_seeds() {
        // Spatially separated: the decagon at the origin, the two
        // interstice hexagons at (±10, 0) — the containment checks
        // below can therefore distinguish the classes.
        let tiles = vec![
            tile(decagon(1.0), 0),
            tile_at(hexagon(0.5), 1, v2(10.0, 0.0)),
            tile_at(hexagon(0.4), 2, v2(-10.0, 0.0)),
        ];
        for sel in [
            InterstitialSel::Plain { deg: 45.0 },
            InterstitialSel::Star { deg: 60.0 },
        ] {
            let ws = interstitial_walls(&tiles, sel);
            // Every emitted wall endpoint lies inside one of the two
            // interstice hexagons (never on the decagon: the decagon's
            // hull is far from the (±10, 0) sites).
            assert!(!ws.is_empty(), "{sel:?}: non-empty on interstices");
            let hexes = [&tiles[1].poly.pts, &tiles[2].poly.pts];
            for w in &ws {
                for end in [w.a, w.b] {
                    assert!(
                        hexes
                            .iter()
                            .any(|h| tess_core::geometry::Polygon::from_slice(h).contains(end)),
                        "{sel:?}: endpoint ({}, {}) outside the interstice hulls",
                        end.x, end.y
                    );
                }
            }
        }
        // Suppression independence: the decagon contributes nothing.
        let ws0 = interstitial_walls(&[tile(decagon(1.0), 0)], InterstitialSel::Star { deg: 60.0 });
        assert!(ws0.is_empty(), "a decagon-only emission carries no secondary");
    }

    /// No coincident-wall degeneracies anywhere in the fused `extra`
    /// (the brief's RESEARCH STEP 5 correctness check at the emitter
    /// level): rosette chords are pairwise distinct, and no interstice
    /// figure segment coincides with another on the 1e-6 endpoint grid.
    #[test]
    fn no_coincident_degeneracies_in_the_fused_extra() {
        let q = decagon(1.0);
        let chords = decagon_chords(&q, DECAGON_ROSETTE_STEP);
        let mut seen: Vec<((i64, i64), (i64, i64))> = Vec::new();
        let key = |p: Vec2| ((p.x * 1e6).round() as i64, (p.y * 1e6).round() as i64);
        for w in &chords {
            let (ka, kb) = (key(w.a), key(w.b));
            let k = if ka <= kb { (ka, kb) } else { (kb, ka) };
            assert!(!seen.contains(&k), "coincident chord");
            seen.push(k);
        }
        let ws = interstitial_walls(
            &[tile(hexagon(0.5), 1), tile(hexagon(0.4), 2)],
            InterstitialSel::Star { deg: 60.0 },
        );
        let mut seen2: Vec<((i64, i64), (i64, i64))> = Vec::new();
        for w in &ws {
            let (ka, kb) = (key(w.a), key(w.b));
            let k = if ka <= kb { (ka, kb) } else { (kb, ka) };
            assert!(!seen2.contains(&k), "coincident interstice segment");
            seen2.push(k);
        }
    }

    // --- the substrate trio (unchanged generation, the layer rides on it) --

    /// The substrate trio (the layer rides on the unchanged generation):
    /// coverage, determinism, and rotated-scaled coverage at the
    /// substrate's own 18° lattice rotation.
    #[test]
    fn girih_qp_interleave_substrate_trio() {
        let reg = crate::registry();
        let t = reg
            .get("girih-quasiperiodic")
            .expect("girih-quasiperiodic registered");
        check_covers(t, "girih-quasiperiodic", BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)));
        check_det(t, "girih-quasiperiodic", BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)));
        check_rotated(
            t,
            "girih-quasiperiodic",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            1.5,
            18.0,
        );
    }
}
