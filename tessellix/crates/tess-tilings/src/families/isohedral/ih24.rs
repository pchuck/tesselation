//! IH24 (pmg pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group pmg, rectangular lattice, four
//! aspects, 5-vertex prototile, 4 edge orbits (S, S, J, I — S mirror-symmetric, J freeform, I
//! straight (baseline)). 4 freeform parameter(s) pinned as exact decimals of the fitted Tactile
//! defaults.

isohedral_instance! {
    data_ih24,
    id: "ih24-pmg-pentagon",
    name: "IH24 pentagon (pmg)",
    description: "IH24 incidence symbol\nKaplan isohedral template IH24 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group pmg, rectangular lattice, four aspects, 5-vertex prototile, 4 \
                  edge orbits (S, S, J, I — S mirror-symmetric, J freeform, I straight \
                  (baseline)). 4 freeform parameter(s) pinned as exact decimals of the fitted \
                  Tactile defaults.",
    group: WallpaperGroup::Pmg,
    lattice: LatticeKind::Rectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH24; pmg, 4 edge orbits (S, S, J, I)",
    prefix: "ih24",
    params: [
        ("p1", "ih24-p1", 1.0, 0.230769230769),
        ("p2", "ih24-p2", 1.0, 0.5),
        ("p3", "ih24-p3", 1.0, 0.225335752741),
        ("p4", "ih24-p4", 1.0, 0.5),
    ],
    tests: {
        covers: (-8.0, -8.0, 10.0, 10.0),
        rotated: (-8.0, -8.0, 8.0, 8.0),
        det: (-8.0, -8.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 100), ((1, "rev"), 80), ((2, "rev"), 160), ((3, "fwd"), 90)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROT", 4)])), (2, BTreeMap::from([("ID", 8)])), (3, BTreeMap::from([("ROFL", 4)]))]),
        names: (ih24_covers_region, ih24_rotated_scaled, ih24_deterministic, ih24_covers_exactly_once, ih24_shared_edge_identity, ih24_aspect_symmetry, ih24_orbit_d_census, ih24_pinned_transcription_spot_check),
        extras: {
        },
    }
}
