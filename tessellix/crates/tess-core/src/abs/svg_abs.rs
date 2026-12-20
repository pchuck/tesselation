//! The absolute-geometry SVG renderer (design S4,
//! DESIGN-ABSOLUTE-GEOMETRY.md:239-268).
//!
//! TRUE arcs only: every emitted edge is a real geodesic — a frame-circle
//! SVG `A` command, or (diameter geodesics, which have no finite circle)
//! a single straight chord `L`, never a multi-segment approximation.
//! L1 emits the face fills and the 36-arc wire layer; the join
//! elements (miter arms, offset arcs) are plan data verified by the
//! batteries but their render path is L4. The scaffolding IS the shared
//! [`crate::svg::svg_scaffold`] / [`crate::svg::svg_close`] output (viewBox
//! with the y-flip group, paper background), so abs renders sit in the
//! same viewer pipeline as engine renders.
//!
//! Paint: faces carry the chamber two-coloring (motion determinant sign,
//! D7) as the two face classes; the [`FacePaint`] scheme selects tones
//! through the shared [`crate::svg::face_paint_rgb`] law, exactly as the
//! decorated engine render does. The CLI passes the fixed
//! deterministic default [`ABS_DEFAULT_PAINT`] (documented in the USAGE
//! `--abs` row) — no paint flag ships at L1.

use crate::paint::{rgb, BACKGROUND, BORDER};
use crate::svg::FacePaint;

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
    let (pr, pg, pb) = rgb(BACKGROUND);
    let (br, bg_, bb) = rgb(BORDER);

    let mut s = String::with_capacity(1024);
    // Shared scaffold (R12 reuse): the same `<svg>` wrapper, y-flip group
    // and paper rect the engine renders emit.
    s.push_str(&crate::svg::svg_scaffold(bbox));
    // Face fills: the chamber two-coloring (parity = motion det sign) as
    // face classes 0/1, through the shared face-colour law (R12 reuse) —
    // the same tone table the decorated engine render uses.
    for f in &plan.faces {
        let cls = usize::from(f.parity);
        let (r, g, b) = crate::svg::face_paint_rgb(paint, u8::from(f.parity), (pr, pg, pb));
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
    s.push_str(crate::svg::svg_close());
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

    /// R12 reuse pin: the renderer's scaffold IS the shared
    /// [`crate::svg::svg_scaffold`] / [`crate::svg::svg_close`] output
    /// (byte equality, not just shape), and every emitted face fill equals
    /// the shared [`crate::svg::face_paint_rgb`] law for that face's
    /// parity — under every [`FacePaint`] scheme, not just the default.
    #[test]
    fn abs_render_reuses_shared_scaffold_and_face_law() {
        let bbox = wire_bbox();
        let plan = plan();
        let paper = rgb(BACKGROUND);
        for paint in [
            FacePaint::TwoTone,
            FacePaint::ThreeTone,
            FacePaint::ThreeToneInvert,
            FacePaint::ThreeToneMonoOchre,
        ] {
            let svg = render_svg_abs(&bbox, &plan, paint);
            // Scaffold: byte-equal prefix and suffix.
            assert!(
                svg.starts_with(&crate::svg::svg_scaffold(&bbox)),
                "paint {paint:?}: scaffold prefix drift"
            );
            assert!(
                svg.ends_with(crate::svg::svg_close()),
                "paint {paint:?}: scaffold suffix drift"
            );
            // Face layer: one fill per plan face, in plan order, each
            // equal to the shared law's output for the face's parity.
            let parts: Vec<&str> = svg.split("<path data-abs=\"face").collect();
            assert_eq!(
                parts.len(),
                plan.faces.len() + 1,
                "paint {paint:?}: one face segment per plan face"
            );
            for (i, f) in plan.faces.iter().enumerate() {
                let seg = parts[i + 1];
                let fill = seg.split("fill=\"rgb(").nth(1).unwrap();
                let rgb_txt = fill.split(')').next().unwrap();
                let expected = crate::svg::face_paint_rgb(paint, u8::from(f.parity), paper);
                let got: Vec<u8> = rgb_txt.split(',').map(|v| v.parse().unwrap()).collect();
                assert_eq!(
                    got,
                    vec![expected.0, expected.1, expected.2],
                    "paint {paint:?}, face {i} (parity {})",
                    f.parity
                );
            }
            // The last face segment also carries the wire-layer tail:
            // nothing face-shaped leaked after the final face.
            assert!(parts[plan.faces.len()].contains("data-abs=\"wire\""));
        }
    }
}
