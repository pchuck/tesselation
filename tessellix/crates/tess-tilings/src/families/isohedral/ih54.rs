//! IH54 (cmm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group cmm, centered lattice, four aspects,
//! 4-vertex prototile, 4 edge orbits (I, I, I, S — I straight (baseline), S mirror-symmetric).
//! 2 freeform parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih54,
    id: "ih54-cmm-quadrilateral",
    name: "IH54 quadrilateral (cmm)",
    description: "IH54 incidence symbol\nKaplan isohedral template IH54 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cmm, \
                  centered lattice, four aspects, 4-vertex prototile, 4 edge orbits (I, I, I, S \
                  — I straight (baseline), S mirror-symmetric). 2 freeform parameter(s) pinned \
                  as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH54; cmm, 4 edge orbits (I, I, I, S)",
    prefix: "ih54",
    params: [
        ("p1", "ih54-p1", 1.0, 0.230769230769),
        ("p2", "ih54-p2", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "fwd"), 90), ((1, "fwd"), 72), ((2, "fwd"), 90), ((3, "rev"), 100)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROFL", 4)])), (1, BTreeMap::from([("ROFL", 4)])), (2, BTreeMap::from([("ROFL", 4)])), (3, BTreeMap::from([("ROT", 4)]))]),
        names: (ih54_covers_region, ih54_rotated_scaled, ih54_deterministic, ih54_covers_exactly_once, ih54_shared_edge_identity, ih54_aspect_symmetry, ih54_orbit_d_census, ih54_pinned_transcription_spot_check),
        extras: {
        },
    }
}
