//! IH5 (pgg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pgg, rectangular lattice, four aspects,
//! 6-vertex prototile, 4 edge orbits (S, J, J, S — S mirror-symmetric, J freeform). 5 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih5,
    id: "ih5-pgg-hexagon",
    name: "IH5 hexagon (pgg)",
    description: "IH5 incidence symbol\nKaplan isohedral template IH5 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pgg, rectangular lattice, four aspects, 6-vertex prototile, 4 edge orbits (S, \
                  J, J, S — S mirror-symmetric, J freeform). 5 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH5; pgg, 4 edge orbits (S, J, J, S)",
    prefix: "ih5",
    params: [
        ("p1", "ih5-p1", 1.0, 0.12239750492),
        ("p2", "ih5-p2", 1.0, 0.5),
        ("p3", "ih5-p3", 1.0, 0.225335752741),
        ("p4", "ih5-p4", 1.0, 0.225335752741),
        ("p5", "ih5-p5", 1.0, 0.5),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 90), ((1, "rev"), 160), ((2, "fwd"), 162), ((3, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ID", 8)])), (2, BTreeMap::from([("ID", 8)])), (3, BTreeMap::from([("ROT", 4)]))]),
        names: (ih5_covers_region, ih5_rotated_scaled, ih5_deterministic, ih5_covers_exactly_once, ih5_shared_edge_identity, ih5_aspect_symmetry, ih5_orbit_d_census, ih5_pinned_transcription_spot_check),
        extras: {
        },
    }
}
