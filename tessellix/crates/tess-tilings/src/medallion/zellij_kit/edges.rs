//! The edge-semantics contract of the zellij kit (BRIEF §3.3).
//!
//! Each piece's edge key is `(length_class, orientation_class)`, exact
//! in-field: the squared length as a [`Kq16`] element of Q(√2) ⊂ K16,
//! the orientation as one of the four 45°-family classes (mod 180°).
//! Two pieces mate on an edge **iff their edge keys are equal** —
//! cross-multiplied in-field, no division, no floats.
//!
//! The kit's length classes that actually occur (all exact):
//!
//! | class | length | length² | where |
//! |---|---|---|---|
//! | leg | √2 − 1 | 3 − 2√2 | every star8 edge; every saft diagonal leg; every cross edge |
//! | long | 2 − √2 | 6 − 4√2 | saft long edges; square/rhombus/octagon edges |
//! | diamond-diagonal | s√2 | 12 − 8√2 | diamond edges |
//!
//! Orientation classes: `Deg0` (0°/180° lines), `Deg45`, `Deg90`
//! (0°/90°… i.e. vertical lines), `Deg135` — the 45°-family norm of
//! the 8-pt/45° skeleton family (Kaplan 2022 / Castéra 2010).

use std::cmp::Ordering;

use crate::medallion::monster::n16::Kq16;

use super::pieces::{length_sq, Pt};

/// An orientation class mod 180°, in the 45° family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Orientation {
    /// Horizontal lines (0°/180°).
    Deg0,
    /// Lines of slope +1 (45°).
    Deg45,
    /// Vertical lines (90°).
    Deg90,
    /// Lines of slope −1 (135°).
    Deg135,
}

/// An exact edge key: `(length², orientation)`.
#[derive(Clone, Copy, Debug)]
pub struct EdgeKey {
    /// The exact squared edge length (Q(√2) ⊂ K16, Kq16-carried).
    pub length_sq: Kq16,
    /// The orientation class (mod 180°).
    pub orientation: Orientation,
}

/// The exact edge key of the directed edge p → q.
///
/// Panics if the edge is not in the 45° family (a degenerate or
/// off-family edge is a kit bug, never a silent classification).
pub fn edge_key(p: Pt, q: Pt) -> EdgeKey {
    let dx = q.0.sub(p.0);
    let dy = q.1.sub(p.1);
    let l2 = length_sq((dx, dy));
    let orientation = if dx.sgn() == Ordering::Equal {
        // vertical edge
        assert!(dy.sgn() != Ordering::Equal, "edge_key: degenerate edge");
        Orientation::Deg90
    } else if dy.sgn() == Ordering::Equal {
        Orientation::Deg0
    } else {
        // diagonal: the 45° family requires |dx| == |dy| exactly
        assert!(
            dx.mul(dx).eq_x(dy.mul(dy)),
            "edge_key: edge not in the 45° family"
        );
        if dx.sgn() == dy.sgn() {
            Orientation::Deg45
        } else {
            Orientation::Deg135
        }
    };
    EdgeKey {
        length_sq: l2,
        orientation,
    }
}

/// The mating contract: two pieces mate on an edge iff their declared
/// edge keys are equal — length cross-multiplied exactly
/// ([`Kq16::eq_x`]), orientation by class equality.
#[inline]
pub fn mates(a: EdgeKey, b: EdgeKey) -> bool {
    a.length_sq.eq_x(b.length_sq) && a.orientation == b.orientation
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::medallion::zellij_kit::pieces::{q2, star8};

    #[test]
    fn star8_edges_all_mate_on_one_key() {
        // Every star8 edge has the same key: length² = 3 − 2√2, and the
        // four orientation classes appear exactly 4× each (REGION-SPIKE
        // §5 star invariant).
        let st = star8();
        let mut census = [0usize; 4];
        for (p, q) in st.edges() {
            let k = edge_key(p, q);
            assert!(
                k.length_sq.eq_x(q2(6, -4)),
                "star8 edge length² ≠ 3−2√2: {}",
                k.length_sq.fl()
            );
            census[match k.orientation {
                Orientation::Deg0 => 0,
                Orientation::Deg45 => 1,
                Orientation::Deg90 => 2,
                Orientation::Deg135 => 3,
            }] += 1;
        }
        assert_eq!(census, [4, 4, 4, 4]);
    }

    #[test]
    fn reversed_edge_has_same_key() {
        // The key is direction-independent (mates are undirected).
        let st = star8();
        let (p, q) = st.edges()[0];
        assert!(mates(edge_key(p, q), edge_key(q, p)));
    }
}