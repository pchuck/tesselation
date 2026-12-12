//! IH16 (p31m hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group p31m, hexagonal lattice, three aspects,
//! 6-vertex prototile, 2 edge orbits (I, J — I straight (baseline), J freeform). 1 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih16,
    id: "ih16-p31m-hexagon",
    name: "IH16 hexagon (p31m)",
    description: "IH16 incidence symbol\nKaplan isohedral template IH16 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  p31m, hexagonal lattice, three aspects, 6-vertex prototile, 2 edge orbits (I, \
                  J — I straight (baseline), J freeform). 1 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH16; p31m, 2 edge orbits (I, J)",
    prefix: "ih16",
    params: [
        ("p1", "ih16-p1", 1.0, 0.216506350946),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 100), ((0, "rev"), 50), ((1, "fwd"), 152), ((1, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 6)])), (1, BTreeMap::from([("ID", 12)]))]),
        names: (ih16_covers_region, ih16_rotated_scaled, ih16_deterministic, ih16_covers_exactly_once, ih16_shared_edge_identity, ih16_aspect_symmetry, ih16_orbit_d_census, ih16_pinned_transcription_spot_check),
        extras: {
        },
    }
}
