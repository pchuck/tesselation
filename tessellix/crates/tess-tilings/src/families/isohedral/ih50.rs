//! IH50 (pmg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmg, rectangular lattice, four aspects,
//! 4-vertex prototile, 3 edge orbits (J, I, S — J freeform, I straight (baseline), S
//! mirror-symmetric). 2 freeform parameter(s) pinned as exact decimals of the fitted Tactile
//! defaults.

isohedral_instance! {
    data_ih50,
    id: "ih50-pmg-quadrilateral",
    name: "IH50 quadrilateral (pmg)",
    description: "IH50 incidence symbol\nKaplan isohedral template IH50 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmg, \
                  rectangular lattice, four aspects, 4-vertex prototile, 3 edge orbits (J, I, S \
                  — J freeform, I straight (baseline), S mirror-symmetric). 2 freeform \
                  parameter(s) pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH50; pmg, 3 edge orbits (J, I, S)",
    prefix: "ih50",
    params: [
        ("p1", "ih50-p1", 1.0, 0.230769230769),
        ("p2", "ih50-p2", 1.0, 0.5),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 160), ((1, "fwd"), 100), ((2, "rev"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 8)])), (1, BTreeMap::from([("ROFL", 4)])), (2, BTreeMap::from([("ROT", 4)]))]),
        names: (ih50_covers_region, ih50_rotated_scaled, ih50_deterministic, ih50_covers_exactly_once, ih50_shared_edge_identity, ih50_aspect_symmetry, ih50_orbit_d_census, ih50_pinned_transcription_spot_check),
        extras: {
        },
    }
}
