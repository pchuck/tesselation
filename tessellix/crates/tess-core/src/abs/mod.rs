//! Absolute-geometry substrate (design DESIGN-ABSOLUTE-GEOMETRY.md, phase
//! L1): the [`AbsGeom`] metric surface with three model implementations
//! (Euclid — the engine's own arithmetic mirrored bit-for-bit, Spherical —
//! stereographic frame, Hyperbolic — Poincaré frame), the absolute-card
//! registry ([`cards`], D7), the sphere-33 worked card
//! ([`card_sphere33`]) and the true-arc SVG renderer
//! ([`svg_abs::render_svg_abs`], S4).
//!
//! Additive by construction: nothing outside this module changes existing
//! engine behavior (D9 off-state identity).

mod card_sphere33;
mod cards;
mod euclid;
mod geom;
mod hyperbolic;
mod spherical;
pub mod svg_abs;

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
