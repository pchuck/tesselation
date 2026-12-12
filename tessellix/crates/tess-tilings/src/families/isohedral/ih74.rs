//! IH74 (cmm quadrilateral) — the 1-isohedral quadrilateral tiling on the V4.4.4.4 vertex
//! config (net [44], dual: the square), wallpaper group cmm, centered lattice, one aspect,
//! 4-vertex prototile, 1 edge orbit (S — S mirror-symmetric). 1 freeform parameter(s) pinned as
//! exact decimals of the fitted Tactile defaults.

isohedral_instance! {
    data_ih74,
    id: "ih74-cmm-quadrilateral",
    name: "IH74 quadrilateral (cmm)",
    description: "IH74 incidence symbol\nKaplan isohedral template IH74 — the 1-isohedral quadrilateral tiling on the \
                  V4.4.4.4 vertex config (net [44], dual: the square), wallpaper group cmm, \
                  centered lattice, one aspect, 4-vertex prototile, 1 edge orbit (S — S \
                  mirror-symmetric). 1 freeform parameter(s) pinned as exact decimals of the \
                  fitted Tactile defaults.",
    group: WallpaperGroup::Cmm,
    lattice: LatticeKind::CenteredRectangular,
    category: TilingCategory::Isohedral,
    secondary: &[TilingCategory::Laves],
    notes: "Kaplan IH74; cmm, 1 S edge orbit",
    prefix: "ih74",
    params: [
        ("p1", "ih74-p1", 1.0, 0.105263157895),
    ],
    tests: {
        covers: (-4.0, -3.0, 6.0, 5.0),
        rotated: (-6.0, -6.0, 6.0, 6.0),
        det: (-3.0, -3.0, 10.0, 10.0),
        exactly: (-2.0, -2.0, 4.0, 4.0), 15, 13,
        edge: BTreeMap::from([((0, "rev"), 80)]),
        orbit: BTreeMap::from([(0, BTreeMap::from([("ROT", 4)]))]),
        names: (ih74_covers_region, ih74_rotated_scaled, ih74_deterministic, ih74_covers_exactly_once, ih74_shared_edge_identity, ih74_aspect_symmetry, ih74_orbit_d_census, ih74_pinned_transcription_spot_check),
        extras: {
        },
    }
}
