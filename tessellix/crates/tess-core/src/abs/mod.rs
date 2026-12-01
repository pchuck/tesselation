//! Absolute-geometry substrate (design DESIGN-ABSOLUTE-GEOMETRY.md, phases
//! L1–L3): the [`AbsGeom`] metric surface with three model implementations
//! (Euclid — the engine's own arithmetic mirrored bit-for-bit, Spherical —
//! stereographic frame, Hyperbolic — Poincaré frame), the absolute-card
//! registry ([`cards`], D7), the two worked cards — sphere-33 (chambers,
//! motion-table replication) and hyp-45 (the {4,5} Dunham-BFS patch,
//! [`replicate`]) — and the true-arc SVG renderer
//! ([`svg_abs::render_svg_abs`], S4).
//!
//! Additive by construction: nothing outside this module changes existing
//! engine behavior (D9 off-state identity).

mod card_hyp45;
mod card_sphere33;
mod cards;
mod euclid;
mod geom;
mod hyperbolic;
mod replicate;
mod spherical;
pub mod svg_abs;

pub use card_hyp45::{plan as hyp45_plan, wire_bbox as hyp45_wire_bbox, CARD_ID as HYP45_CARD_ID};
pub use card_sphere33::{
    element_stream, plan, plan_with_h, wire_bbox, CapRefusal, MOTIONS_CARD,
};
pub use cards::{abs_registry, abs_registry_lookup, AbsCard};
pub use euclid::Euclid;
pub use geom::{
    AbsGeom, AbsPlan, ArcAbs, Curve, FaceAbs, GeoRay, MiterAbs, Model, OffsetAbs, P,
};
pub use hyperbolic::Hyperbolic;
pub use spherical::Spherical;
