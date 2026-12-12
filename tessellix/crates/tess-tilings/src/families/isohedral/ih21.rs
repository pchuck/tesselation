//! IH21 (p6 pentagon) — the 1-isohedral pentagon tiling on the V3.3.3.3.6 vertex config (net
//! [34.6], dual: the snub trihexagonal), wallpaper group p6, hexagonal lattice, six aspects,
//! 5-vertex prototile, 3 edge orbits (S, J, J — S mirror-symmetric, J freeform). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih21,
    id: "ih21-p6-pentagon",
    name: "IH21 pentagon (p6)",
    description: "IH21 incidence symbol\nKaplan isohedral template IH21 — the 1-isohedral pentagon tiling on the \
                  V3.3.3.3.6 vertex config (net [34.6], dual: the snub trihexagonal), wallpaper \
                  group p6, hexagonal lattice, six aspects, 5-vertex prototile, 3 edge orbits \
                  (S, J, J — S mirror-symmetric, J freeform). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P6,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH21; p6, 3 edge orbits (S, J, J)",
    prefix: "ih21",
    params: [
        ("p1", "ih21-p1", 1.0, 0.104512294489),
        ("p2", "ih21-p2", 1.0, 0.65),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 112), ((1, "rev"), 224), ((2, "rev"), 300)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 6)])), (1, BTreeMap::from([("ID", 12)])), (2, BTreeMap::from([("ID", 12)]))]),
        names: (ih21_covers_region, ih21_rotated_scaled, ih21_deterministic, ih21_covers_exactly_once, ih21_shared_edge_identity, ih21_aspect_symmetry, ih21_orbit_d_census, ih21_pinned_transcription_spot_check),
        extras: {
        },
    }
}
