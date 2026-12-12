//! IH1 (p1 hexagon) — the unconstrained 1-isohedral hexagon tiling:
//! generic (asymmetric) hexagon on the 6³ honeycomb net, three freeform
//! (J) edge orbits, wallpaper group p1. Pinned exact parameters
//! (3/20, 3/5, 1/5, 11/20); all coefficients rational (Q ⊂ Q(√3)).

isohedral_instance! {
    data_ih1,
    id: "ih1-p1-hexagon",
    name: "IH1 hexagon (p1)",
    description: "IH1 incidence symbol\nKaplan isohedral template IH1 — the unconstrained asymmetric \
                  hexagon tiling, wallpaper group p1, three freeform (J) edge orbits; incidence \
                  symbol over the 6³ honeycomb net with shaped edges as exact per-orbit polylines. \
                  The Pattern fill is uniform by construction: the p1 action has a single aspect, \
                  so every tile carries the same pattern index — the even fill is the mathematics, \
                  not a rendering gap.",
    group: WallpaperGroup::P1,
    lattice: LatticeKind::Oblique,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH1; p1, three J edge orbits",
    prefix: "ih1",
    params: [
        ("p1 (vertex A offset)", "ih1-p1", 1.0, 0.15),
        ("p2 (vertex B offset)", "ih1-p2", 1.0, 0.6),
        ("p3 (vertex C offset)", "ih1-p3", 1.0, 0.2),
        ("p4 (vertex D offset)", "ih1-p4", 1.0, 0.55),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-1.5, -1.5, 2.5, 2.0), 14, 11,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40), ((2, "rev"), 32)]),
        orbit: BTreeMap::from([
                (0, BTreeMap::from([("ID", 2)])),
                (1, BTreeMap::from([("ID", 2)])),
                (2, BTreeMap::from([("ID", 2)])),
            ]),
        names: (ih1_covers_region, ih1_rotated_scaled, ih1_deterministic, ih1_covers_exactly_once, ih1_shared_edge_identity, ih1_aspect_symmetry, ih1_orbit_d_census, ih1_pinned_transcription_spot_check),
        extras: {
        },
    }
}
