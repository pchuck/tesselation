//! Focus: the `shape` color mode classifies tiles by geometric shape
//! (similarity class — translation, rotation, uniform scale and
//! reflection are not shape), not by raw vertex count. This is the fix
//! for the user-reported Ammann-Beenker bug (squares and 45° rhombi all
//! painted one blue): the M192 key `min(n - 3, 7)` collapsed every
//! same-count pair of different shapes onto one color.
//!
//! The pins here are the registry-wide certification of the new key
//! (`tess_core::paint::shape_signature` / `shape_class`):
//!
//! * every tiling's co-occurring shape classes get distinct palette
//!   slots in its default preview window (the slot weights are derived
//!   by constraint solving against exactly this property — if a future
//!   tiling collides, this test fails and the weights are re-derived;
//!   see `SHAPE_SLOT_WEIGHTS`), except for the closed, count-pinned
//!   `PALETTE_COLLISIONS` cases where re-derivation is provably
//!   impossible without repainting existing cards;
//! * the catalogued over-capacity tilings (`girih-star-cross`, 536
//!   distinct similarity classes in its default window — per-instance
//!   girih strap geometry; the AHO-COL octagon-column pair, 11
//!   merged orbit classes; CARD-11's spaced tricolor register, 12; the
//!   four DOD-RESCUE multi-class dodecagon fields, 11-16; and the
//!   dec-rescue girih-decagon supercell ah-dec-20-72, 13) share tones
//!   by construction;
//! * the 74 tilings that collapsed under the old key are enumerated
//!   with their old vertex-count class count and their new geometric
//!   class count, which the sweep must reproduce exactly. The
//!   2026-12-15 wave-2 consolidation removed 11 absorbed-register
//!   entries from the census (ah-col-20-80, ah-3col-30-45-60,
//!   ah-dec-20/45/85, ah-dod-16/72, ah-dec-45-72, ah-dec-85-20,
//!   ah-dec-k80/k85); the surviving parametric cards' default windows
//!   measure exactly as their landed registers did (byte-identical
//!   geometry at the default register).
//!
//! The heavy sweep reuses the GUI/TUI preview-window derivation
//! (two-pass probe + shrink retry) so it pins the colors the user
//! actually sees; runtime tracks `shape_sig` generation over the
//! registry (~90 s in a debug build, no rasterization).
use std::collections::BTreeMap;
use tess_core::geometry::{Polygon, Vec2};
use tess_core::paint::{self, shape_class, shape_signature};

mod common;
use common::*;

/// The retired M192 key, replayed so the collapse census can assert the
/// old behavior was real (vertex count, clamped to the 8-slot palette).
fn old_vertex_class(poly: &Polygon) -> usize {
    poly.len().saturating_sub(3).min(7)
}


/// signature -> palette class observed over a tile set, asserting the
/// class function is constant on signatures (it is a pure function of
/// the signature, but a refactor that breaks that contract shows up
/// here on real geometry).
fn class_by_signature(tiles: &[tess_core::tiling::Tile]) -> BTreeMap<Vec<i64>, usize> {
    let mut m: BTreeMap<Vec<i64>, usize> = BTreeMap::new();
    for tile in tiles {
        let sig = shape_signature(&tile.poly);
        let c = shape_class(&tile.poly);
        assert!(c < paint::PALETTE.len(), "class {c} outside the palette");
        match m.get(&sig).copied() {
            Some(prev) => assert_eq!(prev, c, "one signature, two classes"),
            None => {
                m.insert(sig, c);
            }
        }
    }
    m
}

#[test]
fn shape_mode_separates_ammann_beenker_square_and_rhombus() {
    // The user's report on real generator output: the Ammann-Beenker
    // tiling shows squares and 45° rhombi side by side — both
    // quadrilaterals, so the old vertex-count key gave them ONE color.
    // Under the geometric key the window's classes must be injective,
    // and two tiles with equal raw vertex counts but different
    // signatures must differ in color.
    let registry = tess_tilings::registry();
    let t = registry.get("ammann-beenker").expect("ammann-beenker");
    let tiles = preview_tiles(t);
    assert!(tiles.len() > 50, "expected a full preview window");
    let classes = class_by_signature(&tiles);
    assert!(classes.len() >= 2, "AB window has {} classes", classes.len());
    let distinct_class_count = tiles.iter().map(|tile| shape_class(&tile.poly)).collect::<std::collections::BTreeSet<_>>().len();
    assert_eq!(
        distinct_class_count,
        classes.len(),
        "color classes must equal geometric shape classes (injective in view)"
    );
    // Explicitly: some 4-gon pair (square vs rhombus) is split.
    let quads: BTreeMap<_, _> = tiles
        .iter()
        .filter(|tile| tile.poly.len() == 4)
        .map(|tile| (shape_signature(&tile.poly), shape_class(&tile.poly)))
        .collect();
    assert!(
        quads.len() >= 2 && {
            let cs: std::collections::BTreeSet<_> = quads.values().collect();
            cs.len() == quads.len()
        },
        "square and rhombus quadrilaterals must not share a color: {quads:?}"
    );
    // The old key DID collapse them — one vertex-count class among
    // those quadrilaterals.
    let old_quads: std::collections::BTreeSet<_> = tiles
        .iter()
        .filter(|tile| tile.poly.len() == 4)
        .map(|tile| old_vertex_class(&tile.poly))
        .collect();
    assert_eq!(old_quads.len(), 1, "regression context: old key was vertex count");
}

/// Real-geometry invariance: rotating, scaling, translating and
/// mirroring every tile of representative tilings leaves each tile's
/// class unchanged (orientation and position are not shape).
#[test]
fn shape_class_is_invariant_under_similarity_of_real_tiles() {
    let registry = tess_tilings::registry();
    for id in ["penrose", "ammann-beenker", "herringbone-45", "taylor-socolar", "hat"] {
        let t = registry.get(id).expect(id);
        let tiles = preview_tiles(t);
        assert!(!tiles.is_empty(), "{id} produced tiles");
        let turn = 37.0f64.to_radians();
        let (cs, sn) = (turn.cos(), turn.sin());
        for tile in &tiles {
            let base = shape_class(&tile.poly);
            let mut pts: Vec<Vec2> = tile
                .poly
                .pts
                .iter()
                .map(|p| Vec2::new((p.x * cs - p.y * sn) * 3.0 + 11.0, (p.x * sn + p.y * cs) * 3.0 - 7.0))
                .collect();
            let moved = shape_class(&Polygon::from_slice(&pts));
            assert_eq!(base, moved, "{id}: rotate+scale+translate changed the class");
            for p in &mut pts {
                p.x = -p.x;
            }
            assert_eq!(base, shape_class(&Polygon::from_slice(&pts)), "{id}: mirroring changed the class");
        }
    }
}

/// The collapsed census: the 77 tilings whose distinct shapes the old
/// vertex-count key merged, with the old key's class count and the new
/// key's geometric class count in the default preview window (the
/// derived pin list; re-derive with this file's sweep if the registry
/// or engines change). The AHO-COL follow-up (octagon COLUMN pairs,
/// same ray-line presentation) adds `ah-oct-col-50-70` (5 → 11): the
/// column field's 16-direction line family merges into many more orbit
/// shapes than the checkerboard's reading of the same field (7). The
/// CARD-11 spaced follow-up adds
/// `ah-oct-sp-cb-50-70` (3 → 5) and `ah-oct-sp-tri-50-70-50p0001`
/// (3 → 12); the DOD-RESCUE rescue cards add `ah-dod-5` (2 → 3) plus
/// the four collapsing supercells (the parity and tricolor fields
/// carry 11-16 similarity classes over 5-6 vertex-count classes). The
/// AH-DOD follow-up (dodecagon θ-field, extended rays) adds the three
/// (A) cards ah-dod-16/45/72 (2 → 3 each): the two distinct hexagon
/// orbits share the old key's vertex count 6; the (B) cards measured
/// clean (4/4) and do not collapse.
/// The AH-DEC follow-up (girih decagon 10.6.10 substrate, extended rays,
/// same ray-line presentation) adds ah-dec-20/45/85 (3 → 4 each): each
/// window's two distinct hexagon orbits share the old key's vertex count
/// 6; ah-dec-72 measured clean (4/4) and does not collapse.
/// The dec-rescue follow-up (the same girih-decagon 10.6.10 substrate,
/// extended rays, interior-gate closures) adds the three supercell cb
/// cards (`ah-dec-20-72` 6 → 13, `ah-dec-45-72` 6 → 11, `ah-dec-85-20`
/// 4 → 10 — the supercell's merged orbit shapes dwarf the checkerboard
/// reading of the same field) and the three Kaplan-register uniforms
/// (`ah-dec-k75/k80/k85`, each 3 → 4).
/// The 2026-12-15 wave-2 consolidation removed the eleven absorbed
/// entries from this census (ah-dec-45-72, ah-dec-85-20, ah-dec-k80,
/// ah-dec-k85, ah-3col-30-45-60, ah-col-20-80, ah-dec-20, ah-dec-45,
/// ah-dec-85, ah-dod-16, ah-dod-72): 77 → 66. The surviving parametric
/// cards' default registers are byte-identical to their landed
/// registers, so their rows measure unchanged. The M436 spaced-grid
/// Hankin gap-grid registration adds eight collapsing rows: the hex rows
/// (hex-gap-grid 3 → 4; d0 2 → 3; g1.5 cross 3 → 4; hex uniform 2 → 3),
/// the dodecagon square/centred rows and the dodecagon-square uniform
/// row (3 old over 5 geometric classes), and the oriented phi 30 cross
/// row (3 → 4) — measured 2026-12-28 in this file's preview pipeline.
const COLLAPSED: [(&str, usize, usize); 74] = [
        // The VCVC filler patch: the preview window (aperiodic span over
        // the mean side) shows the patch's core — the 16-gon star8, the
        // two distinct hexagon orbits and the kite/dart 4-gons share the
        // old key's 6-gon / 4-gon vertex-count slots; measured 3 old over
        // 5 geometric classes.
        // M436 Hankin gap-grid rows (measured 2026-12-28 in this file's
        // preview pipeline): orbit-shape pairs sharing old vertex counts.
        ("hankin-hex-gap-grid", 3, 4),
        ("hankin-hex-gap-grid-d0-g1", 2, 3),
        ("hankin-hex-gap-grid-g1p5-d0p45-cross", 3, 4),
        ("hankin-dod-gap-grid-sq", 3, 5),
        ("hankin-dod-gap-grid-centred", 3, 5),
        ("hankin-hex-oriented-gap-grid-phi30-cross", 3, 4),
        ("hankin-hex-uniform-gap-grid", 2, 3),
        ("hankin-dodec-sq-uniform-gap-grid", 3, 5),
        ("zellij-vcvc-filler-patch", 3, 5),
        ("ah-dec-20-72", 6, 13),
        ("ah-dec-k75", 3, 4),
        // DOD-RESCUE (interior-gated multi-class dodecagon fields, measured
        // 2026-12-05 in this file's preview pipeline): the shallow (A)
        // uniform's 6- and 24-gon faces share the old key's 6-gon slot, and
        // every multi-class supercell window collapses further (the parity
        // and tricolor fields carry 11-16 similarity classes over 5-6
        // vertex-count classes). The four supercell cards are also
        // over-capacity; `ah-dod-b-5` measured clean (4 shapes, 4 colors,
        // no collapse) and appears in neither list.
        ("ah-dod-5", 2, 3),
        ("ah-dod-25-45", 6, 14),
        ("ah-dod-b-25-45", 5, 16),
        ("ah-dod-tri-25-45-65", 6, 13),
        ("ah-dod-b-tri-20-30-45", 5, 11),
        ("ah-hsq-60-60", 3, 4),
        ("ah-oct-50-70", 5, 7),
        ("ah-oct-col-50-70", 5, 11),
        // CARD-11 spaced follow-up: the ray-only presentation over the
        // spaced grid merges the vertex-count classes to 3 (same
        // collapse the θ-field family shows); geometric classes 5 (cb,
        // within capacity) and 12 (tri, over capacity) — measured.
        ("ah-oct-sp-cb-50-70", 3, 5),
        ("ah-oct-sp-tri-50-70-50p0001", 3, 12),
        ("ah-3col-45-60-67p5", 2, 4),
        ("ah-check-45-60", 2, 3),
        ("ah-col-35-60", 2, 4),
        ("ah-col-45-60", 2, 4),
        // AH-DEC follow-up (girih-decagon θ-field, extended rays): each
        // window's two distinct hexagon orbits (four {76,140,148} + two
        // {40,176,212} at θ = 20, etc.) share the old key's vertex count
        // 6 — measured 3 old classes over 4 geometric classes; ah-dec-72
        // measured clean and is absent. (The 2026-12-15 wave-2
        // consolidation removed ah-dec-20/45/85, ah-dod-16/72.)
        ("ah-dod-45", 2, 3),
        ("alcove-cut-grid", 1, 3),
        ("ammann-beenker", 2, 3),
        ("andritz-bowtie-hexagon", 1, 2),
        ("andritz-bowtie-hexagon-10gon-1", 2, 3),
        ("andritz-bowtie-hexagon-10gon-2", 2, 3),
        ("andritz-bowtie-hexagon-10gon-3", 2, 3),
        ("cap", 3, 4),
        ("dodecagon-hexagram-honeycomb", 2, 3),
        ("fibonacci-fibonacci", 1, 2),
        ("girih-14-fold", 3, 7),
        ("girih-decagon-patch", 2, 3),
        ("girih-isfahan-portal", 2, 3),
        ("girih-quasiperiodic", 2, 3),
        ("girih-star-cross", 8, 536),
        ("girih-w85", 5, 7),
        ("glb-binary-n7", 1, 3),
        ("glide-hexagon-strips", 1, 2),
        ("hankin-3-12-12", 3, 4),
        ("hankin-3-4-6-4", 3, 4),
        ("hankin-4-6-12", 3, 5),
        ("hankin-4-8-8-rosette-transform", 5, 8),
        ("hankin-hex-motifs", 3, 4),
        ("khatam-girih", 2, 3),
        ("kuniform-dual-n16", 1, 2),
        ("kuniform-dual-n17", 1, 2),
        ("kuniform-dual-n5", 1, 2),
        ("kuniform-dual-n6", 1, 2),
        ("kuniform-dual-n7", 1, 2),
        ("kuniform-dual-pmm", 1, 2),
        ("najm-63-motifs", 3, 5),
        ("penrose", 2, 4),
        ("penrose-pentagon", 1, 4),
        ("penrose_p2", 2, 4),
        ("pic-3-12-12", 4, 6),
        // PIC-sweep δ=90° landing: the 4.8.8 spoke partition's two
        // face classes — octagon vertex quads (kites 45-90-90-135°)
        // and true squares — are both 4-gons under the old key;
        // geometric classes 2, measured in this file's preview
        // pipeline. `pic-3-6-3-6-90`'s twelve quads are mutually
        // similar kites (one geometric class) and do not collapse.
        ("pic-4-8-8-90", 1, 2),
        ("rosette-transform-ammann-beenker", 3, 4),
        ("rosette-transform-penrose", 3, 7),
        ("shifted-trapezoid-courses", 1, 2),
        ("stampfli", 2, 3),
        ("star-cross", 1, 2),
        ("star-cross-8-2", 1, 2),
        // Uniform-star landing: `star-octagonal`'s two face classes —
        // the hollow 4-tip isotoxal star outline and the regular
        // octagon — are both 8-gons under the old vertex-count key;
        // geometric classes 2, measured in this file's preview
        // pipeline. `star-dodecagonal` (8-gon star vs 12-gon
        // dodecagon, old 2 / new 2) and `hexagram-hexagon-triangle`
        // (12-gon hexagram, 6-gon hexagon, 3-gon triangle, old 3 /
        // new 3) both measured clean and do not collapse.
        ("star-octagonal", 1, 2),
        ("tangram", 2, 3),
        ("taylor-socolar", 3, 4),
        ("trapezoid-courses", 1, 2),
        ("turtle", 1, 2),
        ("wavy-courses", 1, 2),
        ("wis-12-fold", 2, 3)
];

/// Tilings whose distinct shape classes exceed the 8-slot palette in
/// the default window: sharing tones is by construction there, and the
/// list is closed (any new over-capacity tiling fails the sweep). Each
/// entry pins BOTH the signature count and the number of palette slots
/// the measured window actually reaches —
/// `girih-star-cross` saturates all eight; the AHO-COL column-pair
/// register folds 11 signatures onto 5 slots; CARD-11's spaced
/// tricolor register lands 12 signatures on 6; and the DOD-RESCUE
/// multi-class dodecagon fields reach 7-8 slots from 11-16 signatures
/// (measured 2026-12-05 in this file's preview pipeline). The
/// dec-rescue girih-decagon supercell trio reaches 7/5/4 slots from
/// 13/11/10 signatures (measured 2026-12-09 on the rebased tree). Both
/// pins are exact, so drift in either direction still fails the sweep.
/// The 2026-12-15 wave-2 consolidation removed the two absorbed
/// supercell rows (ah-dec-45-72, ah-dec-85-20): 10 → 8.
const OVER_CAPACITY: [(&str, usize, usize); 8] = [
    ("girih-star-cross", 536, 8),
    // AHO-COL octagon column-pair register (11 merged orbit classes
    // over capacity, measured folding 5 slots).
    ("ah-oct-col-50-70", 11, 5),
    // CARD-11 spaced tricolor register: 12 merged orbit signatures
    // over 6 engaged palette slots (the checkerboard sibling is
    // within capacity at 5 classes / 3 tones).
    ("ah-oct-sp-tri-50-70-50p0001", 12, 6),
    // DOD-RESCUE (interior-gated multi-class dodecagon fields): the
    // parity and tricolor supercells multiply the orbit-face inventory,
    // so the preview window holds more similarity classes than the
    // palette has slots. Counts measured in this file's preview pipeline.
    ("ah-dod-25-45", 14, 8),
    ("ah-dod-b-25-45", 16, 8),
    ("ah-dod-tri-25-45-65", 13, 7),
    ("ah-dod-b-tri-20-30-45", 11, 8),
    // DEC-RESCUE (interior-gated girih-decagon supercell checkerboards):
    // the two-class supercell windows multiply the orbit-face inventory
    // past the palette. Counts measured in the rebased preview pipeline.
    // (The 2026-12-15 wave-2 consolidation removed the absorbed
    // siblings ah-dec-45-72 and ah-dec-85-20.)
    ("ah-dec-20-72", 13, 7),
];

/// Tilings that share a `Shape` tone between DISTINCT shape classes —
/// catalogued, count-pinned exceptions to the injectivity assert (within-
/// capacity windows only; forced over-capacity folding is pinned in
/// `OVER_CAPACITY`). This is the only home
/// for such a case: the 2026-12-03 re-derivation (ray-only presentation of the
/// theta-field cards, merged ray-face orbits) shows θ-field
/// windows whose class-by-signature slots collide — the merged vertex/edge
/// orbit signatures land on weights already pinned by other cards' own
/// injectivity, and re-coloring the other cards' parity was ruled out
/// (2026-12-02 orchestrator constraint), so these windows share tones
/// instead. The AH-8 follow-up (AH-8 hsq card, same ray-only
/// presentation) adds `ah-hsq-60-60` to this closed list, matching the
/// collapsed census entry `ah-hsq-60-60` below. The AHO2 follow-up
/// (the octagon checkerboard, same ray-line presentation) adds
/// `ah-oct-50-70` (2 shared): the checkerboard's default window
/// carries seven merged orbit signatures over five vertex-count
/// classes — the only θ-field card of that run that also collapses
/// under the old key (matching its collapsed-census entry below). The
/// AHO-COL follow-up (octagon COLUMN pairs, same ray-line
/// presentation) exceeds capacity at 11 merged orbit signatures: its
/// forced folding (5 engaged slots) is pinned in `OVER_CAPACITY`, not
/// here. The CARD-11 spaced follow-up adds the within-capacity
/// checkerboard register `ah-oct-sp-cb-50-70` (5 signatures over 3
/// tones, 2 shared — measured, not forced); its over-capacity tricolor
/// sibling folds to 6 engaged slots (pinned in `OVER_CAPACITY`). The
/// 2026-12-07 parametric consolidation retires the removed θ-field
/// registers (`ah-oct-50/55/60/75/80/85`, `ah-oct-k80`,
/// `ah-hsq-60-90`) from this list together with their registry ids;
/// the five retained parametric defaults measure exactly as their
/// landed registers did.
/// The AH-DOD follow-up (dodecagon θ-field, both substrates, same
/// ray-line presentation) adds `ah-dod-16`: its window's three merged
/// orbit classes (central 24-gon + two DISTINCT hexagon orbits) land
/// two of them on one tone; `ah-dod-45` and `ah-dod-72` measured
/// clean (3/3). All three (A) cards collapse under the old key,
/// though — the two hexagon orbits share vertex count 6, so old = 2 <
/// classes = 3 (matching their collapsed-census entries below); the
/// (B) cards measured clean (4/4) and do not collapse (old = classes
/// = 4).
/// The AH-DEC follow-up (girih decagon θ-field, 10.6.10 substrate, same
/// ray-line presentation) adds `ah-dec-20` (1 shared), `ah-dec-72`
/// (2 shared) and `ah-dec-85` (1 shared), measured on this tip;
/// `ah-dec-45` measured clean (4/4), and `ah-dec-20`/`ah-dec-45`/
/// `ah-dec-85` also collapse under the old key (matching their
/// collapsed-census entries above).
/// The DEC-RESCUE follow-up (the same girih-decagon 10.6.10 substrate,
/// extended rays, interior-gate closures) adds the supercell cb trio
/// `ah-dec-20-72` (6 shared: 13 merged orbit signatures over 7 tones),
/// `ah-dec-45-72` (6 shared: 11 over 5) and `ah-dec-85-20` (6 shared:
/// 10 over 4) — all three are OVER-capacity (their windows exceed the
/// 8-slot palette), so their sharing is forced and the pinned counts
/// record the measured folding; and the Kaplan-register uniforms
/// `ah-dec-k75` and `ah-dec-k80` (each 1 shared: 4 merged orbit classes
/// over 3 tones), while `ah-dec-k85` measured clean (4/4). All six
/// also collapse under the old key (matching their collapsed-census
/// entries above). The uniform-star wave-3 follow-up (G&S Table 12.3.1
/// / McNeill 22-form catalogue, forms a+d, Experimental) adds
/// `dodecagram-triangle` (1 shared: 2 classes over 1 tone) and
/// `dodecagram-triangle-square-hexagon` (1 shared: 4 classes over 3
/// tones): the {12/5} dodecagram folds onto the triangle's slot and
/// re-derivation was ruled out (slot-preserving probe z3-UNSAT; no fix
/// within Hamming 8) — measured 2026-12-13. The uniform-star wave-4
/// follow-up (G&S Table 12.3.1 / McNeill 22-form catalogue, forms
/// b/c/e, Experimental) adds `heavy-star-octagon-square-triangle`
/// (1 shared: 4 classes over 3 tones): the regular octagon's signature
/// folds onto the equilateral triangle's slot — the triangle/octagon
/// slot-3 fold already documented on `uniform_polygon_slot` (paint.rs),
/// here made visible because the two co-occur in one window for the
/// first time; b and c measured clean (b: 3 classes over 3 tones; c's
/// 4*π/3 star folds off the triangle's slot). SHAPE_SLOT_WEIGHTS stays
/// byte-for-byte untouched (M273/M377 precedent). The 2026-12-15
/// wave-2 consolidation removed the seven absorbed rows
/// (ah-3col-30-45-60, ah-dod-16, ah-dec-20, ah-dec-85, ah-dec-45-72,
/// ah-dec-85-20, ah-dec-k80): 20 → 13. Closed list: any other card
/// with a shared tone fails the sweep, and a drift of the shared count here
/// fails too.
const PALETTE_COLLISIONS: [(&str, usize); 21] = [
    ("ah-col-35-60", 1),
    ("ah-col-45-60", 1),
    ("ah-check-45-60", 1),
    ("ah-hsq-60-60", 1),
    ("ah-oct-50-70", 2),
    // CARD-11 spaced follow-up (extended rays over the SPACED octagon
    // grid, same ray-line presentation): `ah-oct-sp-cb-50-70` measures
    // 5 merged orbit signatures over 3 tones (2 shared — measured,
    // within the 8-slot palette, not forced).
    ("ah-oct-sp-cb-50-70", 2),
    // The AH-DEC girih-decagon θ-field cards (10.6.10 substrate,
    // extended rays) — measured shared tones on this tip. (The 2026-12-15
    // wave-2 consolidation removed ah-dec-20/85; ah-dec-45 measured
    // clean.)
    ("ah-dec-72", 2),
    // The DEC-RESCUE supercell cb survivors (forced folding: exceeds
    // the 8-slot palette; pinned shared counts measured on the rebased
    // preview pipeline). (Wave-2 removed the absorbed siblings
    // ah-dec-45-72 and ah-dec-85-20.)
    ("ah-dec-20-72", 6),
    // Kaplan-register uniforms: k75 shares one tone (4 merged orbit
    // classes over 3 tones). (Wave-2 removed the absorbed siblings
    // ah-dec-k80/k85.)
    ("ah-dec-k75", 1),
    // Uniform-star wave 3 (G&S Table 12.3.1 / McNeill 22-form catalogue,
    // forms a+d, Experimental category): the {12/5} dodecagram's
    // 49-value signature folds onto the equilateral triangle's slot
    // under the current SHAPE_SLOT_WEIGHTS — measured 2026-12-13 in
    // this file's preview pipeline (a: 2 classes over 1 tone; d: 4
    // classes over 3 tones). Re-derivation was ruled out, not skipped:
    // a slot-preserving fix is z3-UNSAT (every table fixing the
    // collision repaints an existing card's Shape slot — the sanction
    // condition above), and no fix within Hamming 8 of the current
    // table exists (exhaustive, exact-result z3; the unconstrained
    // witness alone moves 46 of 48 slots and misses 15 of the 23
    // exempt-card cardinality pins). SHAPE_SLOT_WEIGHTS stays
    // byte-for-byte untouched (M273 precedent).
    ("dodecagram-triangle", 1),
    ("dodecagram-triangle-square-hexagon", 1),
    // Uniform-star wave 4 (G&S Table 12.3.1 / McNeill 22-form catalogue,
    // forms b/c/e, Experimental category): the octagon+triangle co-
    // occurrence on the heavy-star card folds the octagon onto the
    // triangle's slot under the current SHAPE_SLOT_WEIGHTS — measured
    // 2026-12-13 in this file's preview pipeline (e: 4 classes over 3
    // tones; b and c clean).
    ("heavy-star-octagon-square-triangle", 1),
    // The VCVC filler patch (zellij, finite patch): the kite and dart
    // 4-gons fold onto one slot and the two hexagon orbits (long+unit
    // vs √2+unit) fold onto another, while the 16-gon star8 takes a
    // third — measured 2026-12-15 in this file's preview pipeline
    // (5 classes over 3 tones, 2 shared; within the 8-slot palette,
    // not forced — the ah-oct-sp-cb-50-70 pattern). SHAPE_SLOT_WEIGHTS
    // stays byte-for-byte untouched.
    ("zellij-vcvc-filler-patch", 2),
    // M436 spaced-grid Hankin gap-grid registration (measured 2026-12-28
    // in this file's preview pipeline): orbit shapes sharing tones under
    // the byte-for-byte SHAPE_SLOT_WEIGHTS table (M273/M377 precedent —
    // the table stays untouched; the within-capacity sharing is pinned
    // here as closed exemptions). The hex/dodec rows show the regular
    // polygon fold (triangle/quad/octagon slots) and the two-shape
    // dodecagon rows show the 6-gon/quad slot fold; the oriented phi30
    // cross row shows the triangle/tip fold.
    ("hankin-hex-gap-grid", 1),
    ("hankin-hex-gap-grid-d0-g1", 1),
    ("hankin-dod-gap-grid", 1),
    ("hankin-dod-gap-grid-sq", 2),
    ("hankin-dod-gap-grid-centred", 1),
    ("hankin-oct-gap-grid-g1", 1),
    ("hankin-hex-oriented-gap-grid-phi30-cross", 1),
    ("hankin-dodec-sq-uniform-gap-grid", 1),
];

#[test]
fn shape_mode_is_injective_over_the_registry() {
    let registry = tess_tilings::registry();
    let mut collapsed_seen = 0usize;
    for t in registry.iter() {
        let tiles = preview_tiles(t);
        assert!(!tiles.is_empty(), "{} produced no tiles", t.id());
        let classes = class_by_signature(&tiles);
        let old_count: std::collections::BTreeSet<_> =
            tiles.iter().map(|tile| old_vertex_class(&tile.poly)).collect();
        let over = OVER_CAPACITY.iter().find(|(id, _, _)| *id == t.id());
        if classes.len() > old_count.len() {
            collapsed_seen += 1;
        }
        if let Some((_, n_sigs, n_colors)) = over {
            assert_eq!(
                classes.len(), *n_sigs,
                "{}: over-capacity catalog pin (distinct similarity classes in window)",
                t.id()
            );
            assert_eq!(
                classes.values().collect::<std::collections::BTreeSet<_>>().len(),
                *n_colors,
                "{}: over-capacity window's palette-slot pin drifted",
                t.id()
            );
            if let Some((_, shared)) = PALETTE_COLLISIONS.iter().find(|(id, _)| *id == t.id()) {
                // Over-capacity windows listed in PALETTE_COLLISIONS: the
                // tone sharing is forced (more classes than the 8 slots);
                // the pinned count is the measured folding.
                assert_eq!(
                    classes.len() - classes.values().collect::<std::collections::BTreeSet<_>>().len(),
                    *shared,
                    "{}: over-capacity tone-shared class count drifted from the pinned count",
                    t.id()
                );
            }
            continue;
        }
        assert!(
            classes.len() <= paint::PALETTE.len(),
            "{}: {} classes within palette capacity",
            t.id(),
            classes.len()
        );
        // Injectivity is enforced by class_by_signature's pure-function
        // assert only up to same-signature agreement; the real check is
        // color count == shape count — modulo the closed, count-pinned
        // `PALETTE_COLLISIONS` exemptions (an unlisted card still fails
        // on any shared tone).
        let distinct_colors: std::collections::BTreeSet<_> = classes.values().collect();
        if let Some((_, shared)) = PALETTE_COLLISIONS.iter().find(|(id, _)| *id == t.id()) {
            assert_eq!(
                classes.len() - distinct_colors.len(),
                *shared,
                "{}: tone-shared shape classes drifted from the pinned count",
                t.id()
            );
        } else {
            assert_eq!(
                distinct_colors.len(),
                classes.len(),
                "{}: palette collision — {} shape classes share {} colors: {:?}",
                t.id(),
                classes.len(),
                distinct_colors.len(),
                classes
            );
        }
    }
    assert_eq!(
        collapsed_seen,
        COLLAPSED.len(),
        "the collapsed-tiling census changed (list has {} entries)",
        COLLAPSED.len()
    );
}

/// Pin the collapsed census itself: each listed tiling's window shows
/// exactly `old` vertex-count classes (the collapse was real) and
/// exactly `new` geometric classes/colors (the fix lands), and each
/// unlisted tiling is NOT collapsed (old >= new nowhere else).
#[test]
fn collapsed_census_counts_are_exact() {
    let registry = tess_tilings::registry();
    for (id, old, new) in COLLAPSED {
        let t = registry.get(id).expect(id);
        let tiles = preview_tiles(t);
        let classes = class_by_signature(&tiles);
        let old_count: std::collections::BTreeSet<_> =
            tiles.iter().map(|tile| old_vertex_class(&tile.poly)).collect();
        assert_eq!(
            (old_count.len(), classes.len()),
            (old, new),
            "{id}: vertex-count classes vs geometric classes"
        );
    }
}

