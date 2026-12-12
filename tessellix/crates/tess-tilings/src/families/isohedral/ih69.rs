//! IH69 (pmg quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group pmg, rectangular lattice, two aspects,
//! 4-vertex prototile, 2 edge orbits (S, S — S mirror-symmetric). 2 freeform parameter(s)
//! pinned as exact decimals of the fitted Tactile defaults (v2-searched pin).

isohedral_instance! {
    data_ih69,
    id: "ih69-pmg-quadrilateral",
    name: "IH69 quadrilateral (pmg)",
    description: "IH69 incidence symbol\nKaplan isohedral template IH69 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group pmg, \
                  rectangular lattice, two aspects, 4-vertex prototile, 2 edge orbits (S, S — S \
                  mirror-symmetric). 2 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults (v2-searched pin).",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH69; pmg, 2 S edge orbits",
    prefix: "ih69",
    params: [
        ("p1", "ih69-p1", 1.0, 0.625),
        ("p2", "ih69-p2", 1.0, 0.727564102564),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 90), ((1, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih69_covers_region, ih69_rotated_scaled, ih69_deterministic, ih69_covers_exactly_once, ih69_shared_edge_identity, ih69_aspect_symmetry, ih69_orbit_d_census, ih69_pinned_transcription_spot_check),
        extras: {
        },
    }
}
