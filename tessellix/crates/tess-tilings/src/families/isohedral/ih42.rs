//! IH42 (pm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex config
//! (net [44], dual: the square), wallpaper group pm, rectangular lattice, two aspects, 4-vertex
//! prototile, 3 edge orbits (J, I, I — J freeform, I straight (baseline)). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults (v2-searched pin).

isohedral_instance! {
    data_ih42,
    id: "ih42-pm-quadrilateral",
    name: "IH42 quadrilateral (pm)",
    description: "IH42 incidence symbol\nKaplan isohedral template IH42 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pm, \
                  rectangular lattice, two aspects, 4-vertex prototile, 3 edge orbits (J, I, I — \
                  J freeform, I straight (baseline)). 2 freeform parameter(s) pinned as exact \
                  decimals of the fitted Tactile defaults (v2-searched pin).",
    group: WallpaperGroup::Pm,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH42; pm, 3 edge orbits (J, I, I)",
    prefix: "ih42",
    params: [
        ("p1", "ih42-p1", 1.0, 0.355769230769),
        ("p2", "ih42-p2", 2.0, 1.125),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80), ((1, "fwd"), 50), ((2, "fwd"), 40)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 4)])), (1, BTreeMap::from([("ROFL", 2)])), (2, BTreeMap::from([("ROFL", 2)]))]),
        names: (ih42_covers_region, ih42_rotated_scaled, ih42_deterministic, ih42_covers_exactly_once, ih42_shared_edge_identity, ih42_aspect_symmetry, ih42_orbit_d_census, ih42_pinned_transcription_spot_check),
        extras: {
        },
    }
}
