//! IH15 (pmg hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group pmg, rectangular lattice, two aspects, 6-vertex
//! prototile, 3 edge orbits (S, I, S — S mirror-symmetric, I straight (baseline)). 3 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih15,
    id: "ih15-pmg-hexagon",
    name: "IH15 hexagon (pmg)",
    description: "IH15 incidence symbol\nKaplan isohedral template IH15 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  pmg, rectangular lattice, two aspects, 6-vertex prototile, 3 edge orbits (S, \
                  I, S — S mirror-symmetric, I straight (baseline)). 3 freeform parameter(s) \
                  pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH15; pmg, 3 edge orbits (S, I, S)",
    prefix: "ih15",
    params: [
        ("p1", "ih15-p1", 1.0, 0.12239750492),
        ("p2", "ih15-p2", 1.0, 0.225335752741),
        ("p3", "ih15-p3", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 90), ((1, "rev"), 80), ((2, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROFL", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih15_covers_region, ih15_rotated_scaled, ih15_deterministic, ih15_covers_exactly_once, ih15_shared_edge_identity, ih15_aspect_symmetry, ih15_orbit_d_census, ih15_pinned_transcription_spot_check),
        extras: {
        },
    }
}
