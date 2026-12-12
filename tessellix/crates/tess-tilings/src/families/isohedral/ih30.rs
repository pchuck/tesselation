//! IH30 (p31m quadrilateral) — the 1-isohedral quadrilateral tiling on the V3.4.6.4 vertex
//! config (net [3.4.6.4], dual: the rhombitrihexagonal), wallpaper group p31m, hexagonal
//! lattice, six aspects, 4-vertex prototile, 3 edge orbits (J, I, I — J freeform, I straight
//! (baseline)). 1 freeform parameter(s) pinned as exact decimals of the fitted Tactile
//! defaults.

isohedral_instance! {
    data_ih30,
    id: "ih30-p31m-quadrilateral",
    name: "IH30 quadrilateral (p31m)",
    description: "IH30 incidence symbol\nKaplan isohedral template IH30 — the 1-isohedral quadrilateral tiling on the \
                  V3.4.6.4 vertex config (net [3.4.6.4], dual: the rhombitrihexagonal), \
                  wallpaper group p31m, hexagonal lattice, six aspects, 4-vertex prototile, 3 \
                  edge orbits (J, I, I — J freeform, I straight (baseline)). 1 freeform \
                  parameter(s) pinned as exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::P31m,
    lattice: LatticeKind::Hexagonal,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH30; p31m, 3 edge orbits (J, I, I)",
    prefix: "ih30",
    params: [
        ("p1", "ih30-p1", 1.0, 0.230769230769),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 300), ((1, "fwd"), 130), ((2, "fwd"), 130)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ID", 12)])), (1, BTreeMap::from([("ROFL", 6)])), (2, BTreeMap::from([("ROFL", 6)]))]),
        names: (ih30_covers_region, ih30_rotated_scaled, ih30_deterministic, ih30_covers_exactly_once, ih30_shared_edge_identity, ih30_aspect_symmetry, ih30_orbit_d_census, ih30_pinned_transcription_spot_check),
        extras: {
        },
    }
}
