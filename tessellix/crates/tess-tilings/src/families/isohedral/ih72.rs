//! IH72 (pmm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmm, rectangular lattice, one aspect,
//! 4-vertex prototile, 2 edge orbits (I, I — I straight (baseline)). 1 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih72,
    id: "ih72-pmm-quadrilateral",
    name: "IH72 quadrilateral (pmm)",
    description: "IH72 incidence symbol\nKaplan isohedral template IH72 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmm, \
                  rectangular lattice, one aspect, 4-vertex prototile, 2 edge orbits (I, I — I \
                  straight (baseline)). 1 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::Pmm,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH72; pmm, 2 I edge orbits",
    prefix: "ih72",
    params: [
        ("p1", "ih72-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 2)]))]),
        names: (ih72_covers_region, ih72_rotated_scaled, ih72_deterministic, ih72_covers_exactly_once, ih72_shared_edge_identity, ih72_aspect_symmetry, ih72_orbit_d_census, ih72_pinned_transcription_spot_check),
        extras: {
        },
    }
}
