//! IH3 (pg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pg, rectangular lattice, two aspects, 6-vertex
//! prototile, 3 edge orbits (J, J, J — J freeform). 4 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih3,
    id: "ih3-pg-hexagon",
    name: "IH3 hexagon (pg)",
    description: "IH3 incidence symbol\nKaplan isohedral template IH3 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pg, rectangular lattice, two aspects, 6-vertex prototile, 3 edge orbits (J, J, \
                  J — J freeform). 4 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::Pg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH3; pg, 3 J edge orbits",
    prefix: "ih3",
    params: [
        ("p1", "ih3-p1", 1.0, 0.12239750492),
        ("p2", "ih3-p2", 1.0, 0.5),
        ("p3", "ih3-p3", 1.0, 0.225335752741),
        ("p4", "ih3-p4", 1.0, 0.625),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 82), ((1, "rev"), 80), ((2, "fwd"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ID", 4)])), (2, BTreeMap::from([("ID", 4)]))]),
        names: (ih3_covers_region, ih3_rotated_scaled, ih3_deterministic, ih3_covers_exactly_once, ih3_shared_edge_identity, ih3_aspect_symmetry, ih3_orbit_d_census, ih3_pinned_transcription_spot_check),
        extras: {
        },
    }
}
