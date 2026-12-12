//! IH9 (pgg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pgg, rectangular lattice, two aspects, 6-vertex
//! prototile, 2 edge orbits (S, J — S mirror-symmetric, J freeform). 3 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih9,
    id: "ih9-pgg-hexagon",
    name: "IH9 hexagon (pgg)",
    description: "IH9 incidence symbol\nKaplan isohedral template IH9 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pgg, rectangular lattice, two aspects, 6-vertex prototile, 2 edge orbits (S, J \
                  — S mirror-symmetric, J freeform). 3 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pgg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH9; pgg, 2 edge orbits (S, J)",
    prefix: "ih9",
    params: [
        ("p1", "ih9-p1", 1.0, 0.12239750492),
        ("p2", "ih9-p2", 1.0, 0.5),
        ("p3", "ih9-p3", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "fwd"), 162)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ID", 8)]))]),
        names: (ih9_covers_region, ih9_rotated_scaled, ih9_deterministic, ih9_covers_exactly_once, ih9_shared_edge_identity, ih9_aspect_symmetry, ih9_orbit_d_census, ih9_pinned_transcription_spot_check),
        extras: {
        },
    }
}
