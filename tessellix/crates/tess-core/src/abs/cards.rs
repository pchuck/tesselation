//! The absolute-card registry (design D7, DESIGN-ABSOLUTE-GEOMETRY.md:361-368).
//!
//! A separate registry from the engine's tiling registry: absolute cards
//! live in their own model geometry and never enter the built-in census,
//! the wallpaper classification or either front-end tab (D9 off-state
//! identity). The registry is a static slice; lookup is by id.

use super::card_sphere33::{CARD_ID, H_SEED};
use super::geom::Model;

/// One absolute-geometry card: registry identity plus the render defaults
/// the front end needs (offset, model, one-line description).
#[derive(Clone, Copy, Debug)]
pub struct AbsCard {
    /// Registry id (D7): `"sphere-33"`.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Model surface the card lives in.
    pub model: Model,
    /// Authored default offset h of the decoration join.
    pub h_default: f64,
    /// One-line honest description (unproven card, L1 seed).
    pub summary: &'static str,
}

/// The absolute-card registry. L1 landed one card; L2 appends hyp-45;
/// further cards append here.
pub fn abs_registry() -> &'static [AbsCard] {
    static CARDS: [AbsCard; 2] = [
        AbsCard {
            id: CARD_ID,
            name: "Sphere-33 (chamber tiling of the (2,3,3) reflection group)",
            model: Model::Spherical,
            h_default: H_SEED,
            summary: "24 spherical chambers, authored orientation (incenter at the \
                      frame origin), true-arc wire + theta-capped miter join; \
                      unproven card, seeded from the L1 oracle",
        },
        AbsCard {
            id: super::card_hyp45::CARD_ID,
            name: "Hyp-45 (finite patch of the regular hyperbolic {4,5} tiling)",
            model: Model::Hyperbolic,
            h_default: super::card_hyp45::H_SEED,
            summary: "257 Poincare squares at Dunham-BFS depth budget 5 (per depth \
                      1/4/12/28/64/148), 692-arc true wire with frontier cut \
                      reported, uncapped miter join in the plan; unproven card, \
                      seeded from the hyp_fill spike",
        },
    ];
    &CARDS
}

/// Registry lookup by id.
pub fn abs_registry_lookup(id: &str) -> Option<&'static AbsCard> {
    abs_registry().iter().find(|c| c.id == id)
}
