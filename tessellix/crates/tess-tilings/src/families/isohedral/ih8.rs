//! IH8 (p2 hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p2, centered lattice, one aspect, 6-vertex
//! prototile, 3 edge orbits (S, S, S — S mirror-symmetric). 4 freeform parameter(s) pinned as
//! exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih8,
    id: "ih8-p2-hexagon",
    name: "IH8 hexagon (p2)",
    description: "IH8 incidence symbol\nKaplan isohedral template IH8 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p2, centered lattice, one aspect, 6-vertex prototile, 3 edge orbits (S, S, S — \
                  S mirror-symmetric). 4 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::P2,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH8; p2, 3 S edge orbits",
    prefix: "ih8",
    params: [
        ("p1", "ih8-p1", 1.0, 0.12239750492),
        ("p2", "ih8-p2", 1.0, 0.5),
        ("p3", "ih8-p3", 1.0, 0.143395479017),
        ("p4", "ih8-p4", 1.0, 0.625),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40), ((2, "rev"), 32)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)]))]),
        names: (ih8_covers_region, ih8_rotated_scaled, ih8_deterministic, ih8_covers_exactly_once, ih8_shared_edge_identity, ih8_aspect_symmetry, ih8_orbit_d_census, ih8_pinned_transcription_spot_check),
        extras: {
        },
    }
}
