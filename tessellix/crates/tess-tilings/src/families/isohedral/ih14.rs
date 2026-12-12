//! IH14 (cm hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group cm, centered lattice, one aspect, 6-vertex
//! prototile, 2 edge orbits (J, I — J freeform, I straight (baseline)). 2 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih14,
    id: "ih14-cm-hexagon",
    name: "IH14 hexagon (cm)",
    description: "IH14 incidence symbol\nKaplan isohedral template IH14 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  cm, centered lattice, one aspect, 6-vertex prototile, 2 edge orbits (J, I — J \
                  freeform, I straight (baseline)). 2 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH14; cm, 2 edge orbits (J, I)",
    prefix: "ih14",
    params: [
        ("p1", "ih14-p1", 1.0, 0.12239750492),
        ("p2", "ih14-p2", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "rev"), 32)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih14_covers_region, ih14_rotated_scaled, ih14_deterministic, ih14_covers_exactly_once, ih14_shared_edge_identity, ih14_aspect_symmetry, ih14_orbit_d_census, ih14_pinned_transcription_spot_check),
        extras: {
        },
    }
}
