//! IH12 (cm hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group cm, centered lattice, one aspect, 6-vertex
//! prototile, 2 edge orbits (U, J — U rotationally-paired, J freeform). 2 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih12,
    id: "ih12-cm-hexagon",
    name: "IH12 hexagon (cm)",
    description: "IH12 incidence symbol\nKaplan isohedral template IH12 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  cm, centered lattice, one aspect, 6-vertex prototile, 2 edge orbits (U, J — U \
                  rotationally-paired, J freeform). 2 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH12; cm, 2 edge orbits (U, J)",
    prefix: "ih12",
    params: [
        ("p1", "ih12-p1", 1.0, 0.12239750492),
        ("p2", "ih12-p2", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 2)])), (1, BTreeMap::from([("ID", 4)]))]),
        names: (ih12_covers_region, ih12_rotated_scaled, ih12_deterministic, ih12_covers_exactly_once, ih12_shared_edge_identity, ih12_aspect_symmetry, ih12_orbit_d_census, ih12_pinned_transcription_spot_check),
        extras: {
        },
    }
}
