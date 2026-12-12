//! IH26 (cmm pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.4.4 vertex config (net
//! [33.42], dual: the elongated triangular), wallpaper group cmm, centered lattice, two
//! aspects, 5-vertex prototile, 3 edge orbits (S, I, I — S mirror-symmetric, I straight
//! (baseline)). 2 freeform parameter(s) pinned as exact decimals of the fitted Tactile
//! defaults.

isohedral_instance! {
    data_ih26,
    id: "ih26-cmm-pentagon",
    name: "IH26 pentagon (cmm)",
    description: "IH26 incidence symbol\nKaplan isohedral template IH26 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.4.4 vertex config (net [33.42], dual: the elongated triangular), \
                  wallpaper group cmm, centered lattice, two aspects, 5-vertex prototile, 3 edge \
                  orbits (S, I, I — S mirror-symmetric, I straight (baseline)). 2 freeform \
                  parameter(s) pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH26; cmm, 3 edge orbits (S, I, I)",
    prefix: "ih26",
    params: [
        ("p1", "ih26-p1", 1.0, 0.230769230769),
        ("p2", "ih26-p2", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 72), ((1, "rev"), 80), ((2, "rev"), 50)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)])), (1, BTreeMap::from([("ROFL", 4)])), (2, BTreeMap::from([("ROT", 2)]))]),
        names: (ih26_covers_region, ih26_rotated_scaled, ih26_deterministic, ih26_covers_exactly_once, ih26_shared_edge_identity, ih26_aspect_symmetry, ih26_orbit_d_census, ih26_pinned_transcription_spot_check),
        extras: {
        },
    }
}
