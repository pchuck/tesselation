//! IH67 (cmm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group cmm, centered lattice, two aspects,
//! 4-vertex prototile, 3 edge orbits (S, I, I — S mirror-symmetric, I straight (baseline)). 2
//! freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih67,
    id: "ih67-cmm-quadrilateral",
    name: "IH67 quadrilateral (cmm)",
    description: "IH67 incidence symbol\nKaplan isohedral template IH67 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cmm, \
                  centered lattice, two aspects, 4-vertex prototile, 3 edge orbits (S, I, I — S \
                  mirror-symmetric, I straight (baseline)). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH67; cmm, 3 edge orbits (S, I, I)",
    prefix: "ih67",
    params: [
        ("p1", "ih67-p1", 1.0, 0.230769230769),
        ("p2", "ih67-p2", 1.0, 0.869565217391),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 82), ((1, "rev"), 40), ((2, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 2)])), (2, BTreeMap::from([("ROT", 2)]))]),
        names: (ih67_covers_region, ih67_rotated_scaled, ih67_deterministic, ih67_covers_exactly_once, ih67_shared_edge_identity, ih67_aspect_symmetry, ih67_orbit_d_census, ih67_pinned_transcription_spot_check),
        extras: {
        },
    }
}
