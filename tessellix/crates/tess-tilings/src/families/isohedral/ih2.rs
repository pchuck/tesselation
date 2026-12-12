//! IH2 (pg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pg, rectangular lattice, two aspects, 6-vertex
//! prototile, 3 edge orbits (J, J, J — J freeform). 4 freeform parameter(s) pinned as exact
//! decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih2,
    id: "ih2-pg-hexagon",
    name: "IH2 hexagon (pg)",
    description: "IH2 incidence symbol\nKaplan isohedral template IH2 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pg, rectangular lattice, two aspects, 6-vertex prototile, 3 edge orbits (J, J, \
                  J — J freeform). 4 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::Pg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH2; pg, 3 J edge orbits",
    prefix: "ih2",
    params: [
        ("p1", "ih2-p1", 1.0, 0.12239750492),
        ("p2", "ih2-p2", 1.0, 0.5),
        ("p3", "ih2-p3", 1.0, 0.225335752741),
        ("p4", "ih2-p4", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 90), ((1, "rev"), 80), ((2, "fwd"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ID", 4)])), (2, BTreeMap::from([("ID", 4)]))]),
        names: (ih2_covers_region, ih2_rotated_scaled, ih2_deterministic, ih2_covers_exactly_once, ih2_shared_edge_identity, ih2_aspect_symmetry, ih2_orbit_d_census, ih2_pinned_transcription_spot_check),
        extras: {
        },
    }
}
