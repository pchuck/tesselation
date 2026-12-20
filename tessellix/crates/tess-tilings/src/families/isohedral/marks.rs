//! Per-tile identity marks (C4): the "copies map" overlay for the isohedral
//! cards.
//!
//! # What is drawn
//!
//! Every emitted copy of the prototile gets
//!
//! * one **aspect glyph** — a star of `aspect + 1` rays centred on the tile,
//!   spoke 0 along that aspect's own x-axis, stroked in the aspect class's
//!   color. The ray count names the class (aspect 0 → 1 ray, aspect 3 → 4
//!   rays); the orientation ties the glyph to the copy rather than to the
//!   page.
//! * one **edge-pair arrow per edge** — from the edge's chord midpoint
//!   toward the neighbour copy across that edge, with a single barb. Its
//!   color names the edge *orbit* (`sid`), so the two arrows that meet on a
//!   shared boundary always match, and the barb swings to the left when the
//!   pairing preserves orientation and to the right when it reverses it.
//!
//! # Where the numbers come from
//!
//! One source of truth: the same pinned [`TypeData`] the generator ran on.
//! [`build`] re-resolves the parameters ([`engine::resolve_params`], the
//! documented float→exact rule) and rebuilds the exact geometry, then reads
//!
//! * `TypeData::adj` — the `(aspect, di, dj, edge)` pairing quad: which copy
//!   sits across edge `k`, and which of its edges is matched;
//! * `TypeData::sid` — the edge-orbit index (the arrow color);
//! * `TypeData::ori` — the flip flags (the pairing's orientation reversal);
//! * the per-aspect base polygons — their centroids give the *exact*
//!   copy-to-copy offsets, so an arrow points at the neighbour's centroid by
//!   construction (a deliberate refinement of the recon sketch's
//!   `di·t1 + dj·t2 + (A_a′ − A_a)(0)`, which is an origin-to-origin offset
//!   and only coincides with the centroid direction when the two aspects
//!   share a linear part);
//! * the emitted polygon — centroid, edge chord midpoint, tile scale.
//!
//! Per-`(aspect, edge)` data is computed once (it is copy-invariant: the
//! copy transform is a translation composed with an isometry, so the
//! neighbour *direction* does not depend on `(i, j)`); per-tile data comes
//! straight from the polygon the generator emitted, which is already view
//! mapped. Deviations from "off" are therefore impossible in the direction
//! arithmetic — and [`tests::mark_arrows_track_the_emitted_neighbours`]
//! checks the arrow against the neighbour tile that is actually on screen.

use tess_core::geometry::Vec2;
use tess_core::params::{ParamId, ParamSet};
use tess_core::svg::{TileMark, TileMarkKind};
use tess_core::tiling::Tile;

use crate::lattice::similarity_map;

use super::engine;
use super::engine::TypeData;

/// Glyph stroke colors, indexed by aspect class (wrapping). Chosen from the
/// cool-to-warm end of the palette at full saturation: they sit *inside* a
/// tile fill, so they need body, and none of them repeats an existing
/// annotation accent (`svg::OVERLAY_*`, `svg::ORBIT_A`/`ORBIT_B`,
/// `svg::LARGE_TILE_ACCENT`, `svg::DECOR_*`).
pub const MARK_ASPECT_COLORS: [u32; 6] = [
    0x7C3AED, // violet
    0x1D4ED8, // blue
    0x0891B2, // cyan
    0x059669, // emerald
    0xB45309, // amber
    0xBE123C, // crimson
];

/// Edge-orbit arrow stroke colors, indexed by the orbit's rank in `sid`
/// (wrapping). Deliberately darker than [`MARK_ASPECT_COLORS`]: arrows cross
/// the grout, and the dark ink family stays distinguishable from the bright
/// grout-derived accents the composing flags (`--symmetry-overlay`,
/// `--vertex-orbits`, `--large-tile-outline`) paint.
pub const MARK_EDGE_COLORS: [u32; 4] = [
    0x111827, // ink
    0x9D174D, // dark magenta
    0x155E75, // dark teal
    0x3F6212, // dark olive
];

/// Glyph ray length as a factor of the tile's mean vertex radius.
const GLYPH_RAY: f64 = 0.42;
/// Half-shaft length of an edge arrow, same factor.
const ARROW_HALF: f64 = 0.22;
/// Barb length as a factor of the half-shaft.
const BARB: f64 = 0.6;
/// Barb opening: the barb leaves the arrowhead at ±150° from the shaft
/// direction, i.e. it trails back along the arrow like a fletching.
const BARB_ANGLE: f64 = 150.0 * std::f64::consts::PI / 180.0;

/// Signed-area centroid of a closed polygon (affine-equivariant, which is
/// what makes the neighbour offsets below exact); falls back to the vertex
/// mean when the polygon is degenerate (zero area). Delegates to the
/// canonical [`tess_core::geometry::centroid`] — the same law bit-for-bit
/// on every ring, degenerate included (the canonical helper's guards were
/// lifted from this body). The helper name is kept so call sites compile
/// unchanged; bit-identity is pinned by the unit test
/// `centroid_matches_canonical_geometry_bit_for_bit` in this module's
/// test module.
fn centroid(pts: &[Vec2]) -> Vec2 {
    tess_core::geometry::centroid(pts)
}

/// Mean distance from `c` to the polygon's vertices — the tile's radius,
/// which every mark size below scales by (so marks scale with zoom, like
/// the tiles themselves).
fn radius(pts: &[Vec2], c: Vec2) -> f64 {
    if pts.is_empty() {
        return 0.0;
    }
    pts.iter().map(|p| (*p - c).length()).sum::<f64>() / pts.len() as f64
}

/// The marks of the isohedral tiles of one view.
///
/// `params` must be the parameter set the tiles were generated with (the
/// view map is re-derived from it, exactly as `IhTiling::generate` does).
/// Tiles this engine did not emit — anything whose
/// [`family`](tess_core::tiling::Tile::family) is not
/// [`Isohedral`](tess_core::tiling::FamilyTag::Isohedral), an aspect index
/// outside the record, a polygon whose per-edge point counts do not add up —
/// are skipped rather than guessed at, so the overlay never draws a mark
/// whose identity it cannot name. The output order is deterministic: per
/// emitted tile, the glyph, then edges `0..nv`.
pub(crate) fn build(
    d: &TypeData,
    defaults: &[f64],
    ids: &[ParamId],
    params: &ParamSet,
    tiles: &[Tile],
) -> Vec<TileMark> {
    // Per-edge emitted point counts: the assembly (engine::tile_polygon)
    // skips each edge's first canon point, because the previous edge ends
    // exactly there.
    let counts: Vec<usize> = (0..d.nv).map(|k| d.curves[d.sid[k]].len() / 2 - 1).collect();
    if counts.iter().any(|&c| c == 0) {
        return Vec::new(); // a one-point edge orbit cannot carry a walkable span
    }
    let total: usize = counts.iter().sum();

    let p = engine::resolve_params(d, defaults, params, ids);
    let g = engine::build_geom(d, &p);
    let map = similarity_map(params);
    // The view map is a pure scale+rotation (`lattice::similarity_map`), so
    // `m` is its whole action on directions; `lin` states that explicitly
    // rather than relying on the (absent) translation cancelling.
    let lin = |v: Vec2| {
        Vec2::new(
            map.m[0][0] * v.x + map.m[0][1] * v.y,
            map.m[1][0] * v.x + map.m[1][1] * v.y,
        )
    };
    let unit = |v: Vec2| {
        let l = v.length();
        if l > 1e-12 {
            Vec2::new(v.x / l, v.y / l)
        } else {
            Vec2::ZERO
        }
    };

    // Base polygon centroid of every aspect, in *cell* coordinates (the
    // polygon `engine::tile_polygon` assembles, before the view map). A
    // copy of aspect `a` at lattice position (i, j) is that base polygon
    // translated by i·t1 + j·t2 and then view-mapped, and a centroid is
    // affine-equivariant, so the neighbour across edge k sits at the cell
    // offset `di·t1 + dj·t2 + (base[a′] − base[a])` — mapped once through
    // the view linear part below. (This is the exact statement of what the
    // arrow points along; the test battery re-derives it against the
    // emitted tiles.)
    let base: Vec<Vec2> = (0..d.na)
        .map(|a| centroid(&engine::tile_polygon(d, &g, &g.aspects[a]).pts))
        .collect();
    let t1 = Vec2::new(g.t1.0.to_f64(), g.t1.1.to_f64());
    let t2 = Vec2::new(g.t2.0.to_f64(), g.t2.1.to_f64());

    // Edge-orbit rank: `sid` numbers edge orbits sparsely (e.g. IH27 uses
    // orbits 0,1,2 across 5 edges); rank them by first occurrence so the
    // color index is dense and stable.
    let mut orbits: Vec<usize> = Vec::new();
    for k in 0..d.nv {
        if !orbits.contains(&d.sid[k]) {
            orbits.push(d.sid[k]);
        }
    }

    // Per-(aspect, edge) plan: copy-invariant, so computed once per view.
    let mut plans: Vec<Plan> = Vec::with_capacity(d.na * d.nv);
    for a in 0..d.na {
        for k in 0..d.nv {
            let (a2, di, dj, l) = d.adj[a * d.nv + k];
            let delta = t1 * (di as f64) + t2 * (dj as f64) + (base[a2] - base[a]);
            // Orientation reversal of the pairing: the edge map E_k carries
            // M_ORIENTS[fl, ro], so D = (T·E_k)⁻¹·(T′·E_l) reverses the plane
            // exactly when the two edges disagree on `fl` (engine.rs
            // `build_geom`, `pairing_d`).
            let reversed = d.ori[k].0 != d.ori[l].0;
            plans.push(Plan {
                dir: unit(lin(delta)),
                paired: l,
                reversed,
                orbit: orbits.iter().position(|s| *s == d.sid[k]).unwrap_or(0),
            });
        }
    }

    // Glyph frame per aspect: the image of the tile-local x-axis, i.e. the
    // aspect transform's first column (world = (a·x + b·y + e, c·x + d·y + f),
    // engine::build_geom), pushed through the view map. Rotating this frame
    // in world space reproduces the star the copy carries.
    let frames: Vec<Vec2> = (0..d.na)
        .map(|a| {
            let f = lin(Vec2::new(
                g.aspects[a].a.to_f64(),
                g.aspects[a].c.to_f64(),
            ));
            let u = unit(f);
            if u == Vec2::ZERO {
                Vec2::new(1.0, 0.0)
            } else {
                u
            }
        })
        .collect();

    let mut out = Vec::new();
    for tile in tiles {
        // The gate: `seed` is an aspect index only for this family.
        let Some(a) = engine::aspect_of(tile) else {
            continue;
        };
        if a >= d.na {
            continue; // seed outside the record: not this engine's tile
        }
        let pts = &tile.poly.pts;
        if pts.len() < 3 || pts.len() != total {
            continue; // not the point layout this record assembles
        }
        let c = centroid(pts);
        let r = radius(pts, c);
        if !c.x.is_finite() || !c.y.is_finite() || !(r > 1e-9) {
            continue;
        }

        // Aspect glyph: `a + 1` rays out of the centroid, walked as one
        // polyline (center → tip → center → …) so the mark stays a single
        // drawable, rasterizable polyline list.
        let rays = a + 1;
        let mut gp = Vec::with_capacity(2 * rays);
        for s in 0..rays {
            let dir = frames[a].rotated(std::f64::consts::TAU * (s as f64) / (rays as f64));
            gp.push(c);
            gp.push(c + dir * (GLYPH_RAY * r));
        }
        out.push(TileMark {
            aspect: a as u8,
            kind: TileMarkKind::Glyph,
            edge: u8::MAX,
            paired: u8::MAX,
            reversed: false,
            color: MARK_ASPECT_COLORS[a % MARK_ASPECT_COLORS.len()],
            pts: gp,
        });

        // Edge arrows. The polygon stores each edge's span without its first
        // canon point, so `pts[end(k)]` is the vertex v_{k+1} and the edge's
        // far vertex v_k is the previous span's end.
        let mut start = 0usize;
        let mut prev_end = pts.len() - 1;
        for k in 0..d.nv {
            let end = start + counts[k] - 1;
            let mid = Vec2::new(
                (pts[prev_end].x + pts[end].x) / 2.0,
                (pts[prev_end].y + pts[end].y) / 2.0,
            );
            prev_end = end;
            start += counts[k];

            let pl = &plans[a * d.nv + k];
            if pl.dir == Vec2::ZERO {
                continue; // degenerate copy offset: no direction to point in
            }
            let h = ARROW_HALF * r;
            let tail = mid - pl.dir * h;
            let head = mid + pl.dir * h;
            let side = if pl.reversed { -1.0 } else { 1.0 };
            let barb = head + pl.dir.rotated(side * BARB_ANGLE) * (BARB * h);
            out.push(TileMark {
                aspect: a as u8,
                kind: TileMarkKind::Pair,
                edge: k as u8,
                paired: pl.paired as u8,
                reversed: pl.reversed,
                color: MARK_EDGE_COLORS[pl.orbit % MARK_EDGE_COLORS.len()],
                pts: vec![tail, head, barb],
            });
        }
    }
    out
}

/// The resolved direction/pairing data of one `(aspect, edge)` slot
/// (precomputed per view; see [`build`]).
struct Plan {
    /// Unit world direction from a copy's centroid to its neighbour's.
    dir: Vec2,
    /// The neighbour's matched edge index.
    paired: usize,
    /// The pairing reverses orientation.
    reversed: bool,
    /// Dense rank of the edge's orbit among the record's `sid` values.
    orbit: usize,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use tess_core::geometry::BBox;
    use tess_core::params::ParamValue;
    use tess_core::tiling::{FamilyTag, Query, Tile, Tiling};

    use super::*;
    use crate::families::isohedral::instance::region;
    use crate::families::isohedral::{ih1, ih10, ih11, ih12, ih13, ih14, ih15, ih16, ih17, ih18, ih2, ih20, ih21, ih22, ih23, ih24, ih25, ih26, ih27, ih28, ih29, ih3, ih30, ih31, ih32, ih33, ih34, ih36, ih37, ih38, ih39, ih4, ih40, ih41, ih42, ih43, ih44, ih45, ih46, ih47, ih49, ih5, ih50, ih51, ih52, ih53, ih54, ih55, ih56, ih57, ih58, ih59, ih6, ih61, ih62, ih64, ih66, ih67, ih68, ih69, ih7, ih71, ih72, ih73, ih74, ih76, ih77, ih78, ih79, ih8, ih81, ih82, ih83, ih84, ih85, ih86, ih88, ih9, ih90, ih91, ih93};
    use crate::lattice::ROTATION_ID;

    /// One shipped card: its record, the shape parameters it declares, and
    /// the `Tiling` instance whose `generate` the marks are built from.
    struct Card {
        d: &'static TypeData,
        defaults: &'static [f64],
        ids: &'static [ParamId],
        tiling: &'static dyn Tiling,
    }

    /// All 81 shipped cards. `DATA`/`SHAPE_IDS`/`DEFAULTS` are private to
    /// each instance module, but the `Tiling` record carries all three as
    /// `&'static` fields, so reading them off the concrete const is the
    /// one honest path (the exact table the generator ran on).
    fn cards() -> Vec<Card> {
        vec![
            Card {
                d: ih1::TILING.data,
                defaults: ih1::TILING.defaults,
                ids: ih1::TILING.shape_ids,
                tiling: &ih1::TILING,
            },
            Card {
                d: ih2::TILING.data,
                defaults: ih2::TILING.defaults,
                ids: ih2::TILING.shape_ids,
                tiling: &ih2::TILING,
            },
            Card {
                d: ih3::TILING.data,
                defaults: ih3::TILING.defaults,
                ids: ih3::TILING.shape_ids,
                tiling: &ih3::TILING,
            },
            Card {
                d: ih4::TILING.data,
                defaults: ih4::TILING.defaults,
                ids: ih4::TILING.shape_ids,
                tiling: &ih4::TILING,
            },
            Card {
                d: ih5::TILING.data,
                defaults: ih5::TILING.defaults,
                ids: ih5::TILING.shape_ids,
                tiling: &ih5::TILING,
            },
            Card {
                d: ih6::TILING.data,
                defaults: ih6::TILING.defaults,
                ids: ih6::TILING.shape_ids,
                tiling: &ih6::TILING,
            },
            Card {
                d: ih7::TILING.data,
                defaults: ih7::TILING.defaults,
                ids: ih7::TILING.shape_ids,
                tiling: &ih7::TILING,
            },
            Card {
                d: ih8::TILING.data,
                defaults: ih8::TILING.defaults,
                ids: ih8::TILING.shape_ids,
                tiling: &ih8::TILING,
            },
            Card {
                d: ih9::TILING.data,
                defaults: ih9::TILING.defaults,
                ids: ih9::TILING.shape_ids,
                tiling: &ih9::TILING,
            },
            Card {
                d: ih10::TILING.data,
                defaults: ih10::TILING.defaults,
                ids: ih10::TILING.shape_ids,
                tiling: &ih10::TILING,
            },
            Card {
                d: ih11::TILING.data,
                defaults: ih11::TILING.defaults,
                ids: ih11::TILING.shape_ids,
                tiling: &ih11::TILING,
            },
            Card {
                d: ih12::TILING.data,
                defaults: ih12::TILING.defaults,
                ids: ih12::TILING.shape_ids,
                tiling: &ih12::TILING,
            },
            Card {
                d: ih13::TILING.data,
                defaults: ih13::TILING.defaults,
                ids: ih13::TILING.shape_ids,
                tiling: &ih13::TILING,
            },
            Card {
                d: ih14::TILING.data,
                defaults: ih14::TILING.defaults,
                ids: ih14::TILING.shape_ids,
                tiling: &ih14::TILING,
            },
            Card {
                d: ih15::TILING.data,
                defaults: ih15::TILING.defaults,
                ids: ih15::TILING.shape_ids,
                tiling: &ih15::TILING,
            },
            Card {
                d: ih16::TILING.data,
                defaults: ih16::TILING.defaults,
                ids: ih16::TILING.shape_ids,
                tiling: &ih16::TILING,
            },
            Card {
                d: ih17::TILING.data,
                defaults: ih17::TILING.defaults,
                ids: ih17::TILING.shape_ids,
                tiling: &ih17::TILING,
            },
            Card {
                d: ih18::TILING.data,
                defaults: ih18::TILING.defaults,
                ids: ih18::TILING.shape_ids,
                tiling: &ih18::TILING,
            },
            Card {
                d: ih20::TILING.data,
                defaults: ih20::TILING.defaults,
                ids: ih20::TILING.shape_ids,
                tiling: &ih20::TILING,
            },
            Card {
                d: ih21::TILING.data,
                defaults: ih21::TILING.defaults,
                ids: ih21::TILING.shape_ids,
                tiling: &ih21::TILING,
            },
            Card {
                d: ih22::TILING.data,
                defaults: ih22::TILING.defaults,
                ids: ih22::TILING.shape_ids,
                tiling: &ih22::TILING,
            },
            Card {
                d: ih23::TILING.data,
                defaults: ih23::TILING.defaults,
                ids: ih23::TILING.shape_ids,
                tiling: &ih23::TILING,
            },
            Card {
                d: ih24::TILING.data,
                defaults: ih24::TILING.defaults,
                ids: ih24::TILING.shape_ids,
                tiling: &ih24::TILING,
            },
            Card {
                d: ih25::TILING.data,
                defaults: ih25::TILING.defaults,
                ids: ih25::TILING.shape_ids,
                tiling: &ih25::TILING,
            },
            Card {
                d: ih26::TILING.data,
                defaults: ih26::TILING.defaults,
                ids: ih26::TILING.shape_ids,
                tiling: &ih26::TILING,
            },
            Card {
                d: ih27::TILING.data,
                defaults: ih27::TILING.defaults,
                ids: ih27::TILING.shape_ids,
                tiling: &ih27::TILING,
            },
            Card {
                d: ih28::TILING.data,
                defaults: ih28::TILING.defaults,
                ids: ih28::TILING.shape_ids,
                tiling: &ih28::TILING,
            },
            Card {
                d: ih29::TILING.data,
                defaults: ih29::TILING.defaults,
                ids: ih29::TILING.shape_ids,
                tiling: &ih29::TILING,
            },
            Card {
                d: ih30::TILING.data,
                defaults: ih30::TILING.defaults,
                ids: ih30::TILING.shape_ids,
                tiling: &ih30::TILING,
            },
            Card {
                d: ih31::TILING.data,
                defaults: ih31::TILING.defaults,
                ids: ih31::TILING.shape_ids,
                tiling: &ih31::TILING,
            },
            Card {
                d: ih32::TILING.data,
                defaults: ih32::TILING.defaults,
                ids: ih32::TILING.shape_ids,
                tiling: &ih32::TILING,
            },
            Card {
                d: ih33::TILING.data,
                defaults: ih33::TILING.defaults,
                ids: ih33::TILING.shape_ids,
                tiling: &ih33::TILING,
            },
            Card {
                d: ih34::TILING.data,
                defaults: ih34::TILING.defaults,
                ids: ih34::TILING.shape_ids,
                tiling: &ih34::TILING,
            },
            Card {
                d: ih36::TILING.data,
                defaults: ih36::TILING.defaults,
                ids: ih36::TILING.shape_ids,
                tiling: &ih36::TILING,
            },
            Card {
                d: ih37::TILING.data,
                defaults: ih37::TILING.defaults,
                ids: ih37::TILING.shape_ids,
                tiling: &ih37::TILING,
            },
            Card {
                d: ih38::TILING.data,
                defaults: ih38::TILING.defaults,
                ids: ih38::TILING.shape_ids,
                tiling: &ih38::TILING,
            },
            Card {
                d: ih39::TILING.data,
                defaults: ih39::TILING.defaults,
                ids: ih39::TILING.shape_ids,
                tiling: &ih39::TILING,
            },
            Card {
                d: ih40::TILING.data,
                defaults: ih40::TILING.defaults,
                ids: ih40::TILING.shape_ids,
                tiling: &ih40::TILING,
            },
            Card {
                d: ih41::TILING.data,
                defaults: ih41::TILING.defaults,
                ids: ih41::TILING.shape_ids,
                tiling: &ih41::TILING,
            },
            Card {
                d: ih42::TILING.data,
                defaults: ih42::TILING.defaults,
                ids: ih42::TILING.shape_ids,
                tiling: &ih42::TILING,
            },
            Card {
                d: ih43::TILING.data,
                defaults: ih43::TILING.defaults,
                ids: ih43::TILING.shape_ids,
                tiling: &ih43::TILING,
            },
            Card {
                d: ih44::TILING.data,
                defaults: ih44::TILING.defaults,
                ids: ih44::TILING.shape_ids,
                tiling: &ih44::TILING,
            },
            Card {
                d: ih45::TILING.data,
                defaults: ih45::TILING.defaults,
                ids: ih45::TILING.shape_ids,
                tiling: &ih45::TILING,
            },
            Card {
                d: ih46::TILING.data,
                defaults: ih46::TILING.defaults,
                ids: ih46::TILING.shape_ids,
                tiling: &ih46::TILING,
            },
            Card {
                d: ih47::TILING.data,
                defaults: ih47::TILING.defaults,
                ids: ih47::TILING.shape_ids,
                tiling: &ih47::TILING,
            },
            Card {
                d: ih49::TILING.data,
                defaults: ih49::TILING.defaults,
                ids: ih49::TILING.shape_ids,
                tiling: &ih49::TILING,
            },
            Card {
                d: ih50::TILING.data,
                defaults: ih50::TILING.defaults,
                ids: ih50::TILING.shape_ids,
                tiling: &ih50::TILING,
            },
            Card {
                d: ih51::TILING.data,
                defaults: ih51::TILING.defaults,
                ids: ih51::TILING.shape_ids,
                tiling: &ih51::TILING,
            },
            Card {
                d: ih52::TILING.data,
                defaults: ih52::TILING.defaults,
                ids: ih52::TILING.shape_ids,
                tiling: &ih52::TILING,
            },
            Card {
                d: ih53::TILING.data,
                defaults: ih53::TILING.defaults,
                ids: ih53::TILING.shape_ids,
                tiling: &ih53::TILING,
            },
            Card {
                d: ih54::TILING.data,
                defaults: ih54::TILING.defaults,
                ids: ih54::TILING.shape_ids,
                tiling: &ih54::TILING,
            },
            Card {
                d: ih55::TILING.data,
                defaults: ih55::TILING.defaults,
                ids: ih55::TILING.shape_ids,
                tiling: &ih55::TILING,
            },
            Card {
                d: ih56::TILING.data,
                defaults: ih56::TILING.defaults,
                ids: ih56::TILING.shape_ids,
                tiling: &ih56::TILING,
            },
            Card {
                d: ih57::TILING.data,
                defaults: ih57::TILING.defaults,
                ids: ih57::TILING.shape_ids,
                tiling: &ih57::TILING,
            },
            Card {
                d: ih58::TILING.data,
                defaults: ih58::TILING.defaults,
                ids: ih58::TILING.shape_ids,
                tiling: &ih58::TILING,
            },
            Card {
                d: ih59::TILING.data,
                defaults: ih59::TILING.defaults,
                ids: ih59::TILING.shape_ids,
                tiling: &ih59::TILING,
            },
            Card {
                d: ih61::TILING.data,
                defaults: ih61::TILING.defaults,
                ids: ih61::TILING.shape_ids,
                tiling: &ih61::TILING,
            },
            Card {
                d: ih62::TILING.data,
                defaults: ih62::TILING.defaults,
                ids: ih62::TILING.shape_ids,
                tiling: &ih62::TILING,
            },
            Card {
                d: ih64::TILING.data,
                defaults: ih64::TILING.defaults,
                ids: ih64::TILING.shape_ids,
                tiling: &ih64::TILING,
            },
            Card {
                d: ih66::TILING.data,
                defaults: ih66::TILING.defaults,
                ids: ih66::TILING.shape_ids,
                tiling: &ih66::TILING,
            },
            Card {
                d: ih67::TILING.data,
                defaults: ih67::TILING.defaults,
                ids: ih67::TILING.shape_ids,
                tiling: &ih67::TILING,
            },
            Card {
                d: ih68::TILING.data,
                defaults: ih68::TILING.defaults,
                ids: ih68::TILING.shape_ids,
                tiling: &ih68::TILING,
            },
            Card {
                d: ih69::TILING.data,
                defaults: ih69::TILING.defaults,
                ids: ih69::TILING.shape_ids,
                tiling: &ih69::TILING,
            },
            Card {
                d: ih71::TILING.data,
                defaults: ih71::TILING.defaults,
                ids: ih71::TILING.shape_ids,
                tiling: &ih71::TILING,
            },
            Card {
                d: ih72::TILING.data,
                defaults: ih72::TILING.defaults,
                ids: ih72::TILING.shape_ids,
                tiling: &ih72::TILING,
            },
            Card {
                d: ih73::TILING.data,
                defaults: ih73::TILING.defaults,
                ids: ih73::TILING.shape_ids,
                tiling: &ih73::TILING,
            },
            Card {
                d: ih74::TILING.data,
                defaults: ih74::TILING.defaults,
                ids: ih74::TILING.shape_ids,
                tiling: &ih74::TILING,
            },
            Card {
                d: ih76::TILING.data,
                defaults: ih76::TILING.defaults,
                ids: ih76::TILING.shape_ids,
                tiling: &ih76::TILING,
            },
            Card {
                d: ih77::TILING.data,
                defaults: ih77::TILING.defaults,
                ids: ih77::TILING.shape_ids,
                tiling: &ih77::TILING,
            },
            Card {
                d: ih78::TILING.data,
                defaults: ih78::TILING.defaults,
                ids: ih78::TILING.shape_ids,
                tiling: &ih78::TILING,
            },
            Card {
                d: ih79::TILING.data,
                defaults: ih79::TILING.defaults,
                ids: ih79::TILING.shape_ids,
                tiling: &ih79::TILING,
            },
            Card {
                d: ih81::TILING.data,
                defaults: ih81::TILING.defaults,
                ids: ih81::TILING.shape_ids,
                tiling: &ih81::TILING,
            },
            Card {
                d: ih82::TILING.data,
                defaults: ih82::TILING.defaults,
                ids: ih82::TILING.shape_ids,
                tiling: &ih82::TILING,
            },
            Card {
                d: ih83::TILING.data,
                defaults: ih83::TILING.defaults,
                ids: ih83::TILING.shape_ids,
                tiling: &ih83::TILING,
            },
            Card {
                d: ih84::TILING.data,
                defaults: ih84::TILING.defaults,
                ids: ih84::TILING.shape_ids,
                tiling: &ih84::TILING,
            },
            Card {
                d: ih85::TILING.data,
                defaults: ih85::TILING.defaults,
                ids: ih85::TILING.shape_ids,
                tiling: &ih85::TILING,
            },
            Card {
                d: ih86::TILING.data,
                defaults: ih86::TILING.defaults,
                ids: ih86::TILING.shape_ids,
                tiling: &ih86::TILING,
            },
            Card {
                d: ih88::TILING.data,
                defaults: ih88::TILING.defaults,
                ids: ih88::TILING.shape_ids,
                tiling: &ih88::TILING,
            },
            Card {
                d: ih90::TILING.data,
                defaults: ih90::TILING.defaults,
                ids: ih90::TILING.shape_ids,
                tiling: &ih90::TILING,
            },
            Card {
                d: ih91::TILING.data,
                defaults: ih91::TILING.defaults,
                ids: ih91::TILING.shape_ids,
                tiling: &ih91::TILING,
            },
            Card {
                d: ih93::TILING.data,
                defaults: ih93::TILING.defaults,
                ids: ih93::TILING.shape_ids,
                tiling: &ih93::TILING,
            },
        ]
    }

    /// Tiles of one card over `region` at default parameters, the marks
    /// built from exactly those tiles, and the parameters both used.
    fn marks_of(c: &Card, win: BBox) -> (Vec<Tile>, ParamSet, Vec<TileMark>) {
        let params = ParamSet::default_for(c.tiling.params());
        let r = c.tiling.generate(&params, &Query { region: win });
        assert!(
            r.message.is_none(),
            "{}: view refused: {:?}",
            c.tiling.id(),
            r.message
        );
        assert!(!r.tiles.is_empty(), "{}: no tiles", c.tiling.id());
        let m = build(c.d, c.defaults, c.ids, &params, &r.tiles);
        (r.tiles, params, m)
    }

    /// Census per card: every emitted tile carries exactly one aspect glyph
    /// and exactly `nv` edge arrows; the per-aspect glyph counts equal the
    /// per-aspect tile counts (the `seed` → aspect reading names every copy
    /// exactly, none invented); glyphs are equidistant-rayed stars with
    /// `aspect + 1` rays; arrows are tail-head-barb triples in edge order;
    /// every coordinate is finite. Also pins `(na, nv)` per card.
    #[test]
    fn mark_census_per_card() {
        let win = region(-4.0, -3.0, 6.0, 5.0);
        let mut census = Vec::new();
        for c in cards() {
            let (na, nv) = (c.d.na, c.d.nv);
            let (tiles, _, m) = marks_of(&c, win);
            let iso = tiles
                .iter()
                .filter(|tl| tl.family == FamilyTag::Isohedral)
                .count();
            assert_eq!(
                iso,
                tiles.len(),
                "{}: an IH card emitted an untagged tile",
                c.tiling.id()
            );
            assert!(iso >= 12, "{}: only {iso} tiles", c.tiling.id());

            let glyphs: Vec<&TileMark> = m
                .iter()
                .filter(|x| x.kind == TileMarkKind::Glyph)
                .collect();
            let pairs: Vec<&TileMark> = m
                .iter()
                .filter(|x| x.kind == TileMarkKind::Pair)
                .collect();
            assert_eq!(glyphs.len(), iso, "{}: one glyph per emitted tile", c.tiling.id());
            assert_eq!(pairs.len(), iso * nv, "{}: {nv} arrows per tile", c.tiling.id());
            assert_eq!(m.len(), iso * (nv + 1), "{}: total marks", c.tiling.id());

            // Glyph census == tile census, per aspect class.
            let mut tiles_a: BTreeMap<usize, usize> = BTreeMap::new();
            for tl in &tiles {
                *tiles_a.entry(engine::aspect_of(tl).unwrap()).or_default() += 1;
            }
            let mut glyphs_a: BTreeMap<usize, usize> = BTreeMap::new();
            for x in &glyphs {
                *glyphs_a.entry(x.aspect as usize).or_default() += 1;
            }
            assert_eq!(
                glyphs_a, tiles_a,
                "{}: glyph census != tile census",
                c.tiling.id()
            );
            for a in 0..na {
                assert!(
                    tiles_a.contains_key(&a),
                    "{}: aspect {a} absent from this window",
                    c.tiling.id()
                );
            }

            // Glyph geometry: `aspect + 1` equidistant rays walked out of
            // the centre; a glyph carries no edge slot.
            for x in &glyphs {
                let rays = x.aspect as usize + 1;
                assert_eq!(x.pts.len(), 2 * rays, "{}: glyph ray count", c.tiling.id());
                assert_eq!(x.edge, u8::MAX, "{}: a glyph carries an edge", c.tiling.id());
                let c0 = x.pts[0];
                let r0 = (x.pts[1] - c0).length();
                assert!(r0 > 0.0, "{}: collapsed glyph", c.tiling.id());
                for t in x.pts.iter().skip(1).step_by(2) {
                    assert!(
                        ((*t - c0).length() - r0).abs() < 1e-9 * r0,
                        "{}: glyph rays not equidistant",
                        c.tiling.id()
                    );
                }
            }

            // Document order and attributes: per tile, glyph then arrows
            // 0..nv, all naming that tile's aspect; each arrow names its
            // paired edge (u8::MAX never appears on a pair).
            for (i, tl) in tiles.iter().enumerate() {
                let base = i * (nv + 1);
                let g = &m[base];
                assert_eq!(g.kind, TileMarkKind::Glyph, "{}: slot {i} is a glyph", c.tiling.id());
                assert_eq!(
                    g.aspect as usize,
                    engine::aspect_of(tl).unwrap(),
                    "{}: glyph {i} names the wrong aspect",
                    c.tiling.id()
                );
                for k in 0..nv {
                    let p = &m[base + 1 + k];
                    assert_eq!(p.kind, TileMarkKind::Pair, "{}: arrow slot {k}", c.tiling.id());
                    assert_eq!(p.edge as usize, k, "{}: arrows out of edge order", c.tiling.id());
                    assert_eq!(p.aspect, g.aspect, "{}: arrow {k} of tile {i}", c.tiling.id(),);
                    assert_eq!(p.pts.len(), 3, "{}: an arrow is tail, head, barb", c.tiling.id());
                    assert!((p.paired as usize) < nv, "{}: paired edge out of range", c.tiling.id());
                }
            }
            for x in &m {
                assert!(
                    (x.aspect as usize) < na,
                    "{}: aspect {} out of range",
                    c.tiling.id(),
                    x.aspect
                );
                assert!(
                    x.pts.iter().all(|p| p.x.is_finite() && p.y.is_finite()),
                    "{}: non-finite mark point",
                    c.tiling.id()
                );
            }
            census.push((c.tiling.id(), na, nv, iso, m.len()));
        }
        // The per-card NA fact the deliverable pins: the per-aspect counts of all 81 cards.
        let na_only: Vec<usize> = census.iter().map(|x| x.1).collect();
        assert_eq!(na_only, vec![1, 2, 2, 2, 4, 4, 3, 1, 2, 1, 1, 1, 2, 1, 2, 3, 1, 1, 1, 6, 2, 2, 4, 4, 2, 4, 4, 4, 6, 6, 6, 3, 3, 3, 3, 6, 6, 6, 1, 2, 2, 2, 2, 2, 2, 4, 4, 4, 4, 4, 4, 4, 8, 1, 2, 2, 2, 1, 1, 2, 2, 1, 2, 4, 1, 2, 1, 1, 12, 4, 4, 8, 4, 2, 2, 4, 4, 6, 2, 2, 2]);
    }

    /// The table invariants the arrow model rests on, read straight from
    /// `TypeData` (the pairing the generator matched geometrically, and
    /// which the `pairing_d` battery cross-checks against the exact edge
    /// maps): paired edges share an orbit (`sid[k] == sid[l]` — the two
    /// ends of a shared boundary always carry one color), and the pairing
    /// is an involution with a negated lattice offset (the reciprocal
    /// arrow always exists).
    #[test]
    fn adjacency_pairing_invariants() {
        for c in cards() {
            let d = c.d;
            for a in 0..d.na {
                for k in 0..d.nv {
                    let (a2, di, dj, l) = d.adj[a * d.nv + k];
                    assert!(
                        a2 < d.na && l < d.nv,
                        "{}: adj quad out of range at ({a},{k})",
                        c.tiling.id()
                    );
                    assert_eq!(
                        d.sid[k], d.sid[l],
                        "{}: pairing ({a},{k}) → ({a2},{l}) crosses edge orbits",
                        c.tiling.id()
                    );
                    let (a3, di2, dj2, k2) = d.adj[a2 * d.nv + l];
                    assert_eq!(
                        (a3, di2, dj2, k2),
                        (a, -di, -dj, k),
                        "{}: pairing at ({a},{k}) is not an involution",
                        c.tiling.id()
                    );
                }
            }
        }
    }

    /// The adjacency table consumed through geometry, checked against the
    /// render itself: for every edge of every tile wholly inside the
    /// window, the arrow must point straight at the centroid of a really
    /// emitted tile of the aspect `adj` names (parallel to within 1e-9 of
    /// the offset), that tile's own arrow across the matched edge must
    /// point straight back, and the two ends must agree on color and on
    /// the reversal flag. This is what proves the `adj` quads — not just
    /// the arithmetic — are the source of the arrow directions.
    #[test]
    fn mark_arrows_point_at_the_emitted_neighbours() {
        // Windowed generously: the reciprocity check only exercises tiles
        // wholly inside the region, and IH29's pentagons tile it densely
        // enough that the border strip would otherwise dominate.
        let win = region(-8.0, -6.0, 10.0, 8.0);
        let mut both_reversals = [0usize; 2];
        for c in cards() {
            let nv = c.d.nv;
            let (tiles, _, m) = marks_of(&c, win);
            let cents: Vec<Vec2> = tiles.iter().map(|tl| centroid(&tl.poly.pts)).collect();
            let radii: Vec<f64> = tiles
                .iter()
                .enumerate()
                .map(|(i, tl)| radius(&tl.poly.pts, cents[i]))
                .collect();
            let scale = radii.iter().fold(1.0_f64, |a, &b| a.max(b));
            let mut by_aspect: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for (i, tl) in tiles.iter().enumerate() {
                by_aspect
                    .entry(engine::aspect_of(tl).unwrap())
                    .or_default()
                    .push(i);
            }

            let mut checked = 0usize;
            for (ti, tl) in tiles.iter().enumerate() {
                // The generator culls by the region, so only a tile wholly
                // inside it is guaranteed to have its neighbours emitted.
                let bb = tl.poly.aabb();
                if bb.min.x < win.min.x
                    || bb.max.x > win.max.x
                    || bb.min.y < win.min.y
                    || bb.max.y > win.max.y
                {
                    continue;
                }
                let a = engine::aspect_of(tl).unwrap();
                for k in 0..nv {
                    let (a2, _di, _dj, l) = c.d.adj[a * nv + k];
                    let ar = &m[ti * (nv + 1) + 1 + k];
                    assert_eq!(ar.edge as usize, k, "{}: arrow slot", c.tiling.id());
                    let shaft = ar.pts[1] - ar.pts[0];
                    let sl = shaft.length();
                    assert!(sl > 1e-9 * scale, "{}: zero-length arrow at ({ti},{k})", c.tiling.id());
                    let u = Vec2::new(shaft.x / sl, shaft.y / sl);

                    // Candidates: emitted copies of aspect a2 whose centre
                    // lies exactly along the arrow from this tile's centre.
                    let mut cands: Vec<usize> = by_aspect[&a2]
                        .iter()
                        .copied()
                        .filter(|&nn| {
                            let off = cents[nn] - cents[ti];
                            let d2 = off.length();
                            d2 > 1e-6 * scale && off.dot(u) > 0.0 && off.cross(u).abs() < 1e-9 * d2
                        })
                        .collect();
                    assert!(
                        !cands.is_empty(),
                        "{}: arrow ({ti},{k}) of aspect {a} points at no emitted tile of aspect {a2}",
                        c.tiling.id()
                    );
                    cands.sort_by_key(|&nn| {
                        ((cents[nn] - cents[ti]).length() * 1e9) as i64
                    });
                    let nn = cands[0];

                    // Reciprocity: the neighbour's arrow across its matched
                    // edge points straight back, one color, one reversal.
                    let back = &m[nn * (nv + 1) + 1 + l];
                    let bv = back.pts[1] - back.pts[0];
                    let cos = shaft.dot(bv) / (sl * bv.length());
                    assert!(
                        cos < -1.0 + 1e-9,
                        "{}: arrows ({ti},{k}) and ({nn},{l}) are not reciprocal (cos = {cos})",
                        c.tiling.id()
                    );
                    assert_eq!(
                        ar.color, back.color,
                        "{}: paired arrows ({ti},{k}) / ({nn},{l}) differ in color",
                        c.tiling.id()
                    );
                    assert_eq!(
                        ar.reversed, back.reversed,
                        "{}: reversal not symmetric across ({ti},{k})",
                        c.tiling.id()
                    );
                    assert_eq!(
                        back.paired as usize, k,
                        "{}: partner ({nn},{l}) names edge {}, expected {k}",
                        c.tiling.id(),
                        back.paired
                    );

                    // The barb trails back along the shaft, never forwards.
                    let barb = ar.pts[2] - ar.pts[1];
                    assert!(barb.length() > 1e-9 * scale, "{}: collapsed barb", c.tiling.id());
                    assert!(
                        barb.dot(u) < 0.0,
                        "{}: barb points forwards at ({ti},{k})",
                        c.tiling.id()
                    );
                    both_reversals[ar.reversed as usize] += 1;
                    checked += 1;
                }
            }
            assert!(
                checked > 20,
                "{}: only {checked} interior pairings exercised — widen the window",
                c.tiling.id()
            );
        }
        // Both orientation classes occur across the 81 cards (the color
        // and barb-side encoding is exercised both ways, not vacuous).
        assert!(
            both_reversals[0] > 0 && both_reversals[1] > 0,
            "reversal classes imbalanced: {both_reversals:?}"
        );
    }

    /// The marks live in the tiling, not in the page: a 90° view rotation
    /// quarter-turns every mark and preserves every length (the region is
    /// a square centred on the rotation origin, so both views emit the
    /// same copies), and the family gate holds: an untagged card's tiles —
    /// whose `seed` is a pattern seed — never produce marks, and the
    /// `Tiling::tile_marks` hook is empty there and full for an IH card.
    #[test]
    fn marks_follow_the_view_map_and_gate_on_family() {
        // 90°-symmetric window centred on the rotation origin.
        let win = region(-4.0, -4.0, 4.0, 4.0);
        let t = &ih7::TILING as &dyn Tiling;
        let params = ParamSet::default_for(t.params());
        let plain_tiles = t.generate(&params, &Query { region: win }).tiles;
        let plain = build(
            ih7::TILING.data,
            ih7::TILING.defaults,
            ih7::TILING.shape_ids,
            &params,
            &plain_tiles,
        );
        assert!(!plain.is_empty());

        let mut turned_params = ParamSet::default_for(t.params());
        turned_params.set(ROTATION_ID, ParamValue::Angle(90.0));
        let turned_tiles = t.generate(&turned_params, &Query { region: win }).tiles;
        let turned = build(
            ih7::TILING.data,
            ih7::TILING.defaults,
            ih7::TILING.shape_ids,
            &turned_params,
            &turned_tiles,
        );
        assert_eq!(
            plain.len(),
            turned.len(),
            "a quarter-turned symmetric view carries the same marks"
        );
        let len = |m: &TileMark| -> f64 { m.pts.windows(2).map(|w| (w[1] - w[0]).length()).sum() };
        for (a, b) in plain.iter().zip(&turned) {
            let la = len(a);
            let lb = len(b);
            assert!(
                (la - lb).abs() < 1e-9 * la.max(1.0),
                "{}: mark length drifted under rotation",
                a.kind.attr()
            );
            let va = a.pts[1] - a.pts[0];
            let vb = b.pts[1] - b.pts[0];
            let cos = va.dot(vb) / (va.length() * vb.length());
            assert!(
                cos.abs() < 1e-9,
                "{}: a 90° view must quarter-turn every mark (cos = {cos})",
                a.kind.attr()
            );
        }

        // The family gate: an untagged card's seeds are pattern seeds.
        let binding = crate::tests::test_registry();
        let sq = binding.get("square").expect("square card");
        let p2 = ParamSet::default_for(sq.params());
        let sq_tiles = sq
            .generate(&p2, &Query { region: region(-2.0, -2.0, 2.0, 2.0) })
            .tiles;
        assert!(!sq_tiles.is_empty());
        assert!(
            sq_tiles.iter().all(|tl| tl.family != FamilyTag::Isohedral),
            "the square grid must not be tagged isohedral"
        );
        assert!(
            build(
                ih7::TILING.data,
                ih7::TILING.defaults,
                ih7::TILING.shape_ids,
                &p2,
                &sq_tiles,
            )
            .is_empty(),
            "a square-grid tile must never be read as an isohedral copy"
        );
        // The trait hook itself: default-empty off-family, full on-family.
        assert!(
            sq.tile_marks(&sq_tiles, &p2).is_empty(),
            "the default hook renders no marks"
        );
        assert!(
            !t.tile_marks(&plain_tiles, &params).is_empty(),
            "the IH override renders marks"
        );
    }

    /// The gate itself: [`engine::aspect_of`] names an aspect for
    /// isohedral tiles and refuses every other family tag — including a
    /// seed value that would be a legal aspect index.
    #[test]
    fn aspect_of_gates_on_family() {
        let poly = tess_core::geometry::Polygon::new(vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(1.0, 0.0),
            Vec2::new(1.0, 1.0),
        ]);
        let mk = |family: FamilyTag, seed: u32| Tile {
            family,
            reflected: false,
            proto: 0,
            poly: poly.clone(),
            seed,
            level: 0,
        };
        assert_eq!(engine::aspect_of(&mk(FamilyTag::Isohedral, 3)), Some(3));
        assert_eq!(engine::aspect_of(&mk(FamilyTag::None, 3)), None);
        assert_eq!(engine::aspect_of(&mk(FamilyTag::Uniform, 0)), None);
        assert_eq!(engine::aspect_of(&mk(FamilyTag::Hat, 0)), None);
        assert_eq!(engine::aspect_of(&mk(FamilyTag::Andritz, 9)), None);
        assert_eq!(engine::aspect_of(&mk(FamilyTag::TwoUniform, 9)), None);
    }

    /// The pre-follow-up local `centroid` body, inlined verbatim for the
    /// bit-identity pin.
    fn legacy_centroid(pts: &[Vec2]) -> Vec2 {
        let n = pts.len();
        if n == 0 {
            return Vec2::ZERO;
        }
        let mut a2 = 0.0;
        let mut sx = 0.0;
        let mut sy = 0.0;
        for i in 0..n {
            let p = pts[i];
            let q = pts[(i + 1) % n];
            let cr = p.x * q.y - p.y * q.x;
            a2 += cr;
            sx += (p.x + q.x) * cr;
            sy += (p.y + q.y) * cr;
        }
        if !a2.is_finite() || a2.abs() < 1e-12 {
            let (mut mx, mut my) = (0.0, 0.0);
            for p in pts {
                mx += p.x;
                my += p.y;
            }
            return Vec2::new(mx / n as f64, my / n as f64);
        }
        Vec2::new(sx / (3.0 * a2), sy / (3.0 * a2))
    }

    /// `centroid` delegates to the canonical `tess_core::geometry::centroid`
    /// bit-for-bit — degenerate rings included (the old body carried the
    /// same guards) — over CCW/CW/concave/translated rings and the
    /// degenerate corner cases.
    #[test]
    fn centroid_matches_canonical_geometry_bit_for_bit() {
        let rings: Vec<Vec<[f64; 2]>> = vec![
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], // CCW square
            vec![[0.0, 0.0], [0.0, 1.0], [1.0, 0.0]],              // CW triangle
            vec![
                [0.0, 0.0],
                [2.0, 0.0],
                [2.0, 1.0],
                [1.0, 1.0],
                [1.0, 2.0],
                [0.0, 2.0],
            ], // concave L
            vec![[3.0, -4.0], [5.5, -4.0], [4.25, -1.5]], // translated triangle
            vec![[0.0, 0.0], [1.0, 0.0], [2.0, 0.0]],     // degenerate: collinear
            vec![[2.5, -1.5]],                            // one point
            vec![],                                       // empty
        ];
        for ring in rings {
            let pts: Vec<Vec2> = ring.iter().map(|[x, y]| Vec2::new(*x, *y)).collect();
            let got = centroid(&pts);
            let legacy = legacy_centroid(&pts);
            let canon = tess_core::geometry::centroid(&pts);
            assert_eq!(
                (got.x.to_bits(), got.y.to_bits()),
                (legacy.x.to_bits(), legacy.y.to_bits()),
                "centroid != legacy body on ring {ring:?}"
            );
            assert_eq!(
                (got.x.to_bits(), got.y.to_bits()),
                (canon.x.to_bits(), canon.y.to_bits()),
                "centroid != canonical geometry::centroid on ring {ring:?}"
            );
        }
    }
}

