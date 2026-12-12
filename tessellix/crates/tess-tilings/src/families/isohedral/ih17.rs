//! IH17 (cmm hexagon) — the 1-isohedral hexagon tiling on the V3.3.3.3.3.3 vertex config (net
//! [36], dual: the triangular), wallpaper group cmm, centered lattice, one aspect, 6-vertex
//! prototile, 2 edge orbits (I, S — I straight (baseline), S mirror-symmetric). 2 freeform
//! parameter(s) pinned as exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih17,
    id: "ih17-cmm-hexagon",
    name: "IH17 hexagon (cmm)",
    description: "IH17 incidence symbol\nKaplan isohedral template IH17 — the 1-isohedral hexagon tiling on the \
                  V3.3.3.3.3.3 vertex config (net [36], dual: the triangular), wallpaper group \
                  cmm, centered lattice, one aspect, 6-vertex prototile, 2 edge orbits (I, S — I \
                  straight (baseline), S mirror-symmetric). 2 freeform parameter(s) pinned as \
                  exact decimals of the fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH17; cmm, 2 edge orbits (I, S)",
    prefix: "ih17",
    params: [
        ("p1", "ih17-p1", 1.0, 0.12239750492),
        ("p2", "ih17-p2", 1.0, 0.225335752741),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 40), ((1, "rev"), 72)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 2)])), (1, BTreeMap::from([("ROT", 4)]))]),
        names: (ih17_covers_region, ih17_rotated_scaled, ih17_deterministic, ih17_covers_exactly_once, ih17_shared_edge_identity, ih17_aspect_symmetry, ih17_orbit_d_census, ih17_pinned_transcription_spot_check),
        extras: {
        },
    }
}
