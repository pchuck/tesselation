//! The absolute-geometry SVG renderer (design S4,
//! DESIGN-ABSOLUTE-GEOMETRY.md:239-268).
//!
//! TRUE arcs only: every emitted edge is a real geodesic — a frame-circle
//! SVG `A` command, or (diameter geodesics, which have no finite circle)
//! a single straight chord `L`, never a multi-segment approximation.
//! L1 emits the face fills and the 36-arc wire layer; the join
//! elements (miter arms, offset arcs) are plan data verified by the
//! batteries but their render path is L4. The scaffolding matches
//! [`crate::svg::svg_scaffold`] byte-for-byte in shape (viewBox with the
//! y-flip group, paper background), so abs renders sit in the same viewer
//! pipeline as engine renders.
//!
//! Paint: faces carry the chamber two-coloring (motion determinant sign,
//! D7) as the two face classes; the [`FacePaint`] scheme selects tones
//! exactly as the decorated engine render does. The CLI passes the fixed
//! deterministic default [`ABS_DEFAULT_PAINT`] (documented in the USAGE
//! `--abs` row) — no paint flag ships at L1.

use crate::paint::{rgb, BACKGROUND, BORDER};
use crate::svg::{FacePaint, DECOR_BAND, DECOR_FACE_A, DECOR_FACE_B};

use super::card_sphere33::CARD_ID;
use super::geom::{AbsPlan, ArcAbs, FaceAbs, P};
use crate::geometry::BBox;

/// Default deterministic paint for `--abs` renders (USAGE row).
pub const ABS_DEFAULT_PAINT: FacePaint = FacePaint::TwoTone;

/// Wire stroke width (world units).
pub const ABS_WIRE_LW: f64 = 0.028;
/// Join stroke width (world units).
pub const ABS_JOIN_LW: f64 = 0.020;

/// The `A` command of one frame arc: `A rx ry rot large sweep x y`. In the
/// flipped-group user space (world coords, y up) the SVG positive sweep
/// direction is counterclockwise, matching the frame stream convention.
fn arc_cmd(arc: &ArcAbs) -> String {
    if arc.line {
        return format!("L {:.4} {:.4}", arc.b.x, arc.b.y);
    }
    let laf = if arc.span() > std::f64::consts::PI { 1 } else { 0 };
    let sweep = if arc.ccw { 1 } else { 0 };
    format!(
        "A {:.4} {:.4} 0 {} {} {:.4} {:.4}",
        arc.r, arc.r, laf, sweep, arc.b.x, arc.b.y
    )
}

fn move_cmd(p: P) -> String {
    format!("M {:.4} {:.4}", p.x, p.y)
}

/// One stroked arc element.
fn arc_path(tag: &str, arc: &ArcAbs, color: (u8, u8, u8), lw: f64) -> String {
    format!(
        r#"<path data-abs="{}" d="{} {}" fill="none" stroke="rgb({},{},{})" stroke-width="{:.4}" stroke-linecap="round"/>"#,
        tag,
        move_cmd(arc.a),
        arc_cmd(arc),
        color.0,
        color.1,
        color.2,
        lw
    )
}

/// The closed three-arc face path: three `M`/`A` segments, NO line
/// segments (the true-arc gate).
fn face_path(f: &FaceAbs) -> String {
    let mut d = move_cmd(f.verts[0]);
    for arc in &f.arcs {
        d.push(' ');
        d.push_str(&arc_cmd(arc));
    }
    d.push_str(" Z");
    d
}

/// Render an [`AbsPlan`] (see [`super::card_sphere33::plan`]) as a
/// standalone SVG: paper, two-tone face fills on true arcs, and the wire
/// layer. The join elements (miter arms, offset arcs) are computed and
/// battery-verified inside the plan, but their render path is L4 — they
/// are deliberately NOT emitted here (BRIEF §0 render-content pin).
pub fn render_svg_abs(bbox: &BBox, plan: &AbsPlan, paint: FacePaint) -> String {
    assert!(
        plan.card_id == CARD_ID || plan.card_id == super::card_hyp45::CARD_ID,
        "render_svg_abs: unknown abs card {}",
        plan.card_id
    );
    let w = bbox.size().x;
    let h = bbox.size().y;
    let (pr, pg, pb) = rgb(BACKGROUND);
    let (br, bg_, bb) = rgb(BORDER);
    let (wr, wg, wb) = rgb(DECOR_BAND);
    let (a_r, a_g, a_b) = rgb(DECOR_FACE_A);
    let (b_r, b_g, b_b) = rgb(DECOR_FACE_B);

    let mut s = String::with_capacity(1024);
    s.push_str(&format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w:.4} {h:.4}">"#
    ));
    // Maps world (x, y) -> svg (x - min.x, max.y - y).
    s.push_str(&format!(
        r#"<g transform="translate({:.4} {:.4}) scale(1 -1)">"#,
        -bbox.min.x, bbox.max.y
    ));
    s.push_str(&format!(
        r#"<rect x="{:.4}" y="{:.4}" width="{w:.4}" height="{h:.4}" fill="rgb({pr},{pg},{pb})"/>"#,
        bbox.min.x, bbox.min.y
    ));
    // Face fills: the chamber two-coloring (parity = motion det sign) as
    // face classes 0/1, same tone table as the decorated engine render.
    for f in &plan.faces {
        let cls = usize::from(f.parity);
        let (r, g, b) = match paint {
            FacePaint::TwoTone if cls == 0 => (a_r, a_g, a_b),
            FacePaint::TwoTone => (b_r, b_g, b_b),
            FacePaint::ThreeTone if cls == 0 => (a_r, a_g, a_b), // star (lapis)
            FacePaint::ThreeTone if cls == 1 => (wr, wg, wb),    // petal (ochre)
            FacePaint::ThreeTone => (pr, pg, pb),
            FacePaint::ThreeToneInvert if cls == 0 => (wr, wg, wb),
            FacePaint::ThreeToneInvert if cls == 1 => (a_r, a_g, a_b),
            FacePaint::ThreeToneInvert => (pr, pg, pb),
            FacePaint::ThreeToneMonoOchre if cls <= 1 => (wr, wg, wb),
            FacePaint::ThreeToneMonoOchre => (pr, pg, pb),
        };
        s.push_str(&format!(
            r#"<path data-abs="face{}" d="{}" fill="rgb({},{},{})"/>"#,
            cls,
            face_path(f),
            r,
            g,
            b
        ));
    }
    // Wire layer: 36 true arcs on their frame circles.
    for arc in &plan.wires {
        s.push_str(&arc_path("wire", arc, (br, bg_, bb), ABS_WIRE_LW));
    }
    // The join layer (miter arms, offset arcs) is L4 render scope: the
    // plan carries the battery-verified elements, the L1 renderer emits
    // nothing for them (BRIEF §0 render-content pin).
    s.push_str("</g></svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::super::card_sphere33::{element_stream, plan, wire_bbox};
    use super::*;

    /// The export census gate (BRIEF §5.3): the seed render carries exactly
    /// 24 face paths built of true `A` arc commands (zero `L` commands
    /// anywhere in the face layer) plus 36 wire arcs — and NO join
    /// elements: the M/O decoration render is L4 (BRIEF §0), so the L1
    /// SVG emits zero `miter`/`offset` paths while the plan still carries
    /// the 144 verified arms and 72 verified offset arcs. The bbox is the
    /// analytic wire bbox.
    #[test]
    fn abs_render_census_true_arcs() {
        let bbox = wire_bbox();
        let plan = plan();
        // Plan scope: the join elements exist and are complete (the
        // oracle battery verifies their geometry; the renderer must not
        // drop them from the plan, only from the emit).
        assert_eq!(plan.miters.len(), 72, "72 corner miters in the plan");
        assert_eq!(
            plan.miters.iter().map(|m| m.arms.len()).sum::<usize>(),
            144,
            "144 miter arms in the plan"
        );
        assert_eq!(plan.offsets.len(), 72, "72 offset arcs in the plan");
        let svg = render_svg_abs(&bbox, &plan, ABS_DEFAULT_PAINT);
        // Parse the emitted path data (programmatic, not eyeballed).
        let mut faces = 0;
        let mut face_arcs = 0;
        let mut face_lines = 0;
        let mut wires = 0;
        let mut miters = 0;
        let mut offsets = 0;
        for seg in svg.split("<path ") {
            let Some(rest) = seg.strip_prefix("data-abs=\"") else {
                continue;
            };
            let tag = rest.split('"').next().unwrap();
            let d = seg.split("d=\"").nth(1).unwrap().split('"').next().unwrap();
            let n_arcs = d.matches('A').count();
            let n_lines = d.matches('L').count();
            match tag {
                "face0" | "face1" => {
                    faces += 1;
                    face_arcs += n_arcs;
                    face_lines += n_lines;
                }
                "wire" => {
                    wires += 1;
                    assert_eq!((n_arcs, n_lines), (1, 0), "wire arc not true");
                }
                "miter" => {
                    miters += 1;
                }
                "offset" => {
                    offsets += 1;
                }
                other => panic!("unknown data-abs tag {other}"),
            }
        }
        assert_eq!(faces, 24);
        assert_eq!(face_arcs, 72, "each face: 3 true arcs");
        assert_eq!(face_lines, 0, "polyline wall leaked into the face layer");
        assert_eq!(wires, 36);
        assert_eq!(miters, 0, "decoration render is L4 — no miter emit at L1");
        assert_eq!(offsets, 0, "decoration render is L4 — no offset emit at L1");
        // bbox = analytic wire bbox within 1e-12 of the closed forms
        // (BRIEF §3 / oracle WIRE-BBOX pins).
        let s10 = 10.0f64.sqrt();
        let s5 = 5.0f64.sqrt();
        assert!((bbox.min.x + (3.0 + s10)).abs() < 1e-12);
        assert!((bbox.max.x - (2.0 + s10)).abs() < 1e-12);
        assert!((bbox.max.y - (s5 + s10)).abs() < 1e-12);
        assert!((bbox.min.y + (s5 + s10)).abs() < 1e-12);
    }

    /// Determinism gate: two renders byte-identical (also pins the stream
    /// determinism through the plan).
    #[test]
    fn abs_render_deterministic_bytes() {
        let a = render_svg_abs(&wire_bbox(), &plan(), ABS_DEFAULT_PAINT);
        let b = render_svg_abs(&wire_bbox(), &plan(), ABS_DEFAULT_PAINT);
        assert_eq!(a, b);
        // The plan flows from the stream; the stream too is stable.
        assert_eq!(element_stream(), element_stream());
    }
}
