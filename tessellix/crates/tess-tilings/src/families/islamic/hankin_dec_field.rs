//! AH-DEC — "Girih decagon grid with extended rays": `ah-dec-20`,
//! `ah-dec-45`, `ah-dec-72` (FLAGSHIP) and `ah-dec-85` (Hankin θ-field,
//! extended rays, on the 10.6.10 girih-decagon substrate), plus the
//! M299 interior-gate rescue registers: the shallow Kaplan uniforms
//! `ah-dec-k75` / `ah-dec-k80` / `ah-dec-k85` (engine θe 15°/10°/5°)
//! on the primitive lattice, and the two-class checkerboard trio
//! `ah-dec-20-72` / `ah-dec-45-72` / `ah-dec-85-20` on the 2×
//! supercell ⟨2a₁, a₂⟩. The first
//! DECAGON θ-field cards: the registered `girih-decagon` prototile grid
//! (regular decagon + forced bowtie infill, `10.6.10`, wallpaper group
//! cmm, centered rectangular lattice) with every DECAGON edge midpoint
//! firing its two Hankin rays PLUS their colinear outward continuations
//! through the M295 extended-ray engine [`hankin::build_cells_ray_lines`]
//! — the bowtie cells stay silent (they fire no rays; the probe evidence
//! is that two-class emission pairs never close, the ah-oct convention).
//!
//! The construction is a pillar-3(b) creative composition on existing
//! machinery: the substrate table (registered `girih_decagon()`), the
//! extended-ray engine (M295) and the greedy pairing cost law are all
//! inherited; the NEW contributions are the θ-register choice on this
//! substrate, the decagon-only emission law, and the flagship θe = 72°
//! register, whose central face closes into a REGULAR DECAGON of side
//! sin 72° (the kit's exact-arithmetic gate). The checkerboard
//! (two-angle) register was probed on this substrate and genuinely
//! refuses — see "The two-angle ladder" below. Unproven: no published
//! validation exists for these cards.
//!
//! ## Substrate geometry (registered machinery — bit-reused, never copied)
//!
//! The regular girih decagon (ten unit edges, ten 144° angles) with its
//! forced concave bowtie infill, lattice span{ a₁, a₂ } = span{ (0,
//! −2(S72+S36)), (1/2+3·C36, S72+2·S36) } over K = Q(2cos 18°), where
//! C36 = cos 36°, S36 = sin 36°, S72 = sin 72°. `|det| = 2a³ − 5a/2`
//! with a = 2cos 18° = (φ/2)·√(10−2√5), which equals decagon-area +
//! bowtie-area exactly: 7.694208842938133 + 1.314327780297834 =
//! 9.008536623235967 (measured; the decagon alone is (5/2)·cot 18°,
//! side 1). Vertex figure 10.6.10: 144° + 72° + 144° = 360° at every
//! vertex. This module NEVER copies the tile table or the basis — it
//! borrows both from a local [`super::girih_decagon::girih_decagon`]
//! value inside [`cells_for_angle`] / [`card`], so bit-identity with the
//! registered substrate is structural (and the kit pins it).
//!
//! Measured edge adjacency of the decagon class (job probe): the decagon
//! shares exactly ONE edge with each of the translates +a₁, −a₁ and
//! +(a₁+a₂), and none with ±a₂ or +(a₁−a₂) — the 72° residue between
//! decagons is the bowtie's acute corner, and the bowtie occupies the
//! remaining edge contacts.
//!
//! ## The θ register and the label convention
//!
//! The engine's `theta_e_deg` is the ray angle measured from the edge
//! NORMAL (θe = 0 side-bisects; Kaplan's contact angle is θK = 90° − θe,
//! the convention every θ-field card in this register follows). The card
//! labels carry θe:
//!
//! | card | θe | θK = 90° − θe | orbit census |
//! |------|----|---------------|--------------|
//! | `ah-dec-20` | 20° | 70° | 8 orbits (family A) |
//! | `ah-dec-45` | 45° | 45° | 8 orbits (family A) |
//! | `ah-dec-72` | 72° | 18° | 9 orbits (FLAGSHIP — regular-decagon closure) |
//! | `ah-dec-85` | 85° | 5°  | 8 orbits (family C) |
//!
//! Measured orbit inventories (kit pins; angle runs in degrees, counts
//! = orbits per lattice cell):
//!
//! - **θe = 20 (family A, 8 orbits).** 4× hexagon {76°×2, 140°×3,
//!   148°×1} area 0.869454442283927; 2× hexagon {40°×3, 176°×1, 212°×2}
//!   area 0.118925221359717; 1× octagon {76°×2, 140°×4, 184°×2} area
//!   1.227686339364897; 1× 20-gon cog {2θe×10, (324°−2θe)×10} =
//!   {40°×10, 284°×10} area 4.065182072015932.
//! - **θe = 45 (family A, 8 orbits).** 4× hexagon {90°×3, 126°×2,
//!   198°×1} area 0.482583307333039; 2× hexagon {90°×3, 126°×1, 162°×2}
//!   area 0.252470400308965; 1× octagon {90°×4, 126°×2, 234°×2} area
//!   0.765960562215779; 1× 20-gon cog {90°×10, 234°×10} area
//!   5.807302031070095.
//! - **θe = 72 (FLAGSHIP, 9 orbits).** The central face is a REGULAR
//!   DECAGON: ten 144° angles, every side sin 72° = 0.9510565162951535
//!   (spread 3.3e-16 measured), area (5/2)·cot 18°·sin² 72° =
//!   6.959477277572542 (measured diff 2.7e-15). Its {10/3} girih
//!   rosette companions: 2× gnomon triangle {36°×2, 108°×1} area
//!   0.164290972537229, 4× kite {36°×3, 252°×1} area 0.203074810145566,
//!   2× hexagon {72°×1, 108°×2, 144°×3} area 0.454089080003352.
//! - **θe = 85 (family C, 8 orbits).** 2× quadrilateral {10°×2, 134°×1,
//!   206°×1} area 0.043779709375077; 4× hexagon {10°×3, 206°×2, 278°×1}
//!   area 0.062056629858616; 1× 12-gon {82°×4, 170°×6, 226°×2} area
//!   1.191217805970376; 1× 20-gon cog {154°×10, 170°×10} area
//!   7.481532879080974.
//!
//! All four registers close: the global pairing is COMPLETE at every
//! angle (every ray meets a ray), Σ orbit areas = |det| within 2 ulp
//! (measured: 1 / 2 / 1 / 0 ulp at θe = 20 / 45 / 72 / 85), and the
//! per-class scaffold report is COMPLETE with the decagon class at 20
//! rays / 10 pairs / 11 faces and an exact per-tile partition
//! (10 edges × 2 rays = 20 rays; the patch grows k = 3..=6 and an angle
//! that never closes would panic loudly, never silently bypassed).
//!
//! ## The shallow-register rescue (M299 interior gate — dec-probe2)
//!
//! The 19-point θe sweep on this substrate (job probe batteries)
//! originally recorded θe ∈ {5°, 10°, 15°} as refusals at the CLASS-A
//! pairing gate under the OLD global-completeness entry ("extended-ray
//! pairing incomplete at closing patch k = 3"), and θe = 36° as a
//! refusal at the CLASS-B orbit-exhaustion gate. The dec-probe2 battery
//! (2026-12-05, post-M299) re-probed θe = 5/10/15 through the
//! interior-completeness entry [`hankin::build_cells_ray_lines_interior`]
//! pinned at patch k = 3 (see [`cells_for_angle_shallow`]): ALL THREE
//! CLOSE — family-A anatomy (8 orbits: 6 hexagons + 1 octagon + 1
//! 20-gon cog), Σ = |det| within 0–1 ulp, content fingerprints stable
//! at every kmax in 3..=8. The old gate's strandings were rim-layer
//! artifacts: every stranded ray lived outside the inner ±(k−1) box.
//! The three shallow registers are therefore BUILT as the Kaplan-
//! register cards `ah-dec-k75` / `ah-dec-k80` / `ah-dec-k85` (θK =
//! 90° − θe = 75° / 80° / 85°), mirroring the landed
//! `ah-oct-k70`/`ah-oct-k80` pattern exactly. They extend the family-A
//! monotone ladder DOWN to θe = 5 (cog areas 4.0652 at θe = 20 →
//! 3.4774 / 2.7066 / 1.6323 at θe = 15 / 10 / 5, continuing the landed
//! bracket downward). θe = 36° remains a survey refusal (the budget
//! plateau of dec-probe2 Part 2) — not a card.
//!
//! ## The two-angle (checkerboard) ladder — rescued by the interior gate
//!
//! The octagon checkerboard register (ah-oct-50-70) motivated a
//! two-angle probe on this substrate: on the 2× supercell ⟨2a₁, a₂⟩
//! with class 0 = decagon at 0 and class 1 = decagon at +a₁ (a proper
//! 2-coloring of the decagon's measured edge adjacency along the
//! shared-edge directions +a₁/−a₁/+(a₁+a₂)), the five ordered pairs
//! cb(72,45), cb(45,72), cb(20,72), cb(72,20), cb(85,20) ALL refused
//! under the OLD global-completeness entry at the k = 3 closing patch
//! ("extended-ray pairing incomplete", measured via catch_unwind in the
//! dec-build job). The dec-probe2 battery re-probed all five through
//! the interior entry pinned at k = 3 (see [`cells_cb`]): ALL FIVE
//! CLOSE — scaffold COMPLETE on BOTH classes (20 rays / 10 pairs / 11
//! faces each, area_sum = tile_area = the regular-decagon area), Σ
//! witness vs 2|det| within 0–1 ulp.
//!
//! The order swaps are class-role relabelings of the same supercell
//! geometry: cb(20,72) ≡ cb(72,20) and cb(45,72) ≡ cb(72,45), measured
//! at the area/angle/histogram level (~1e-14 float noise — identical
//! corner histograms and angle censuses; the 2-fold center at the
//! class-shared edge swaps the two decagon positions — a congruence
//! between the orderings, not a self-symmetry of either). The ladder's 5
//! ordered pairs are therefore 3 distinct works: cb(20,72), cb(45,72),
//! cb(85,20). This module builds exactly those three, as
//! `ah-dec-20-72` / `ah-dec-45-72` / `ah-dec-85-20` (the kit pins the
//! order-swap congruence so swapped orderings can never be re-registered
//! as duplicates).
//!
//! FLAGSHIP honesty: the θe = 72 uniform's regular-decagon central face
//! does NOT survive two-angle mixing — no 10-gon of area 6.959477277573
//! exists in any cb geometry. The mixed field re-solves the 72-class
//! rosette around the 20/45-class cogs instead; the cb cards carry the
//! measured signature survivals instead (cog + gnomon/quad clusters —
//! dec-probe2 §5.2, spelled out per card below).
//!
//! ## Symmetry (cmm uniforms / pmm checkerboards — argument, not a
//! numerical probe)
//!
//! The UNIFORM cards (ah-dec-20/45/72/85, ah-dec-k75/k80/k85)
//! preserve the centered-rectangular lattice translations; the ray
//! law — two rays at ±θe about each decagon edge normal, extended to
//! the first meeting — is natural under every substrate isometry that
//! maps the decagon class to itself (an orthogonal map sends edge
//! midpoints to edge midpoints, edge normals to normals, and the ±θe
//! pair about a normal to the ±θe pair about the image normal). Every
//! cmm element of the registered girih-decagon (the two perpendicular
//! mirror families, the interleaved glides, the 2-fold centers) does
//! exactly that — the bowtie class is distinguishable from the decagon
//! class (concave hexagon vs convex decagon), so no element can mix
//! the classes. The global segment set maps to itself: the full cmm
//! of the substrate survives, and the uniform cards declare the
//! substrate's own group/lattice (Cmm / CenteredRectangular).
//! Consistent with the registered `girih-decagon` declaration (cmm,
//! centered lattice; the substrate's own probe `wp3.py` confirms no
//! further point-group elements).
//!
//! The CHECKERBOARDS declare **pmm on the rectangular supercell** —
//! the substrate's cmm declaration is measurably illegal there:
//! L_cb = ⟨2a₁, a₂⟩ carries the orthogonal basis u = 2a₁+a₂ ⊥ v = a₂
//! (measured 2026-12-05 in the dec-rescue worktree: u·v ≈ 1.8e-15,
//! |u|² = 24.79837387624884, |v|² = 13.090169943749476,
//! det(u,v) = 2|det_sub| exactly), so measured_kind is Rectangular
//! and the legality table admits only the rectangular groups. The
//! honest group, element by element: the translation group of the
//! two-colored pattern is exactly L_cb (a translation t preserves the
//! class assignment iff t ∈ L_cb; the coset-1 translations T_{a₁}∘g
//! swap the classes, and θa ≠ θb makes the per-class ray register a
//! class invariant). The point group is the substrate's full 2mm:
//! the lattice-preserving orthogonal maps are exactly {id, rot180,
//! m(36°), m(126°)} — the only lattice vectors of length |a₁| are
//! ±a₁ and ±(a₁+a₂), of length |a₂| only ±a₂ — and every one
//! preserves L_cb (m(36°): a₁ ↦ −a₁−a₂; m(126°): a₁ ↦ a₁+a₂; both
//! keep the a₁-coefficient's parity; rot180 trivially), hence the
//! coset 2-coloring. Each also maps the ray register N±θ to itself
//! for ANY θ (72° − N = N on the normal set N = {18°, 54°, 90°,
//! 126°, 162°} mod 180°), so no class-swapping element exists at any
//! θ pair; the mirror law is the uniform argument applied per class
//! (a mirror sends normal±θ to imageNormal∓θ — both fired rays — and
//! class-preservation keeps θ the class's own angle). The two
//! mirrors are pure reflections through the origin (a class-0
//! decagon center), meeting at the 2-fold center rot180 =
//! m(36°)∘m(126°): pmm attachment, not pmg/pgg (no glide-only
//! structure). Family precedent: `ah-col-35-60` declares pmm +
//! Rectangular on its two-class rectangular supercell.
//!
//! ## Never-clean at δ = 60 (measured)
//!
//! Like every generic-angle θ-field card, every register in this module
//! refuses the δ = 60 Fill plan with the honest odd-degree gate. The
//! deep four (θe = 20 / 45 / 72 / 85) measured 1425 / 1265 / 1040 /
//! 1478 odd vertices in the ±5 census region (dec-build job); the six
//! rescue registers measured 2026-12-05 in the dec-rescue worktree:
//! 1408 / 1410 / 1404 odd vertices at θe = 15 / 10 / 5
//! (`ah-dec-k75` / `k80` / `k85`) and 1762 / 1717 / 1780 odd vertices
//! at the checkerboard pairs (20,72) / (45,72) / (85,20). The
//! registered cards are recorded in the lib.rs NEVER_CLEAN_60 census
//! and gated live in the kit.
//!
//! ## Origin (honest label)
//!
//! Pillar-3 creative composition using existing machinery in
//! combination (user taxonomy (b)): the girih-decagon 10.6.10 substrate
//! table, the M295 extended-ray engine and the M299 interior gate are
//! inherited; the θ-register selection on this substrate, the decagon-only
//! emission law, the refusal-regime survey and the flagship θe = 72°
//! regular-decagon closure are this module's own contribution for the
//! four deep registers, and the interior-gate rescue registers add the
//! shallow-uniform Kaplan ladder (θe 15/10/5 — the family-A monotone
//! extension) and the 2× supercell checkerboard construction (the
//! ⟨2a₁, a₂⟩ two-class code, first coded here mirroring the octagon
//! checkerboard pattern), with the measured order-swap congruence
//! collapsing the ladder's five orderings to three works. Unproven: no
//! published validation exists for these cards.

use tess_core::TilingCategory;
use tess_core::geometry::Vec2;
use tess_core::symmetry::{LatticeKind, WallpaperGroup};
use tess_core::view::ColorMode;

use crate::hankin;
use crate::hankin::HankinReport;
use crate::lattice::{similarity_map, Cell, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};

use super::girih_decagon::girih_decagon;

/// Engine field angle of card `ah-dec-20` (θK = 70°).
pub const THETA_20: f64 = 20.0;
/// Engine field angle of card `ah-dec-45` (θK = 45°).
pub const THETA_45: f64 = 45.0;
/// Engine field angle of card `ah-dec-72` — the flagship register
/// (θK = 18°): the central face closes into a regular decagon of side
/// sin 72°.
pub const THETA_72: f64 = 72.0;
/// Engine field angle of card `ah-dec-85` (θK = 5°): the near-normal
/// register.
pub const THETA_85: f64 = 85.0;

/// Engine field angles of the interior-gate rescue uniforms — the
/// KAPLAN register: card `ah-dec-k75` carries its Kaplan contact angle
/// θK = 75°, i.e. engine θe = 90° − 75° = 15° (the `ah-oct-k70` /
/// `ah-oct-k80` label convention). All three refused under the OLD
/// global-completeness entry; the interior entry
/// [`cells_for_angle_shallow`] closes them at patch k = 3.
pub const THETA_K75: f64 = 15.0;
/// Engine field angle of card `ah-dec-k80` (θK = 80°).
pub const THETA_K80: f64 = 10.0;
/// Engine field angle of card `ah-dec-k85` (θK = 85°).
pub const THETA_K85: f64 = 5.0;

/// Class field angles (degrees) of card `ah-dec-20-72`:
/// `[class 0 (decagon at 0), class 1 (decagon at +a₁)]` = engine θe
/// (20°, 72°) = Kaplan contact θK (70°, 18°). The order-swapped
/// ordering cb(72,20) is the SAME geometry (class-role relabeling —
/// measured congruence, dec-probe2 §5.2) and is NOT a second card.
pub const THETA_CB_20_72: [f64; 2] = [20.0, 72.0];
/// Class field angles of card `ah-dec-45-72` (engine θe (45°, 72°) =
/// θK (45°, 18°); self-conjugate in the first slot).
pub const THETA_CB_45_72: [f64; 2] = [45.0, 72.0];
/// Class field angles of card `ah-dec-85-20` (engine θe (85°, 20°) =
/// θK (5°, 70°)).
pub const THETA_CB_85_20: [f64; 2] = [85.0, 20.0];

/// The substrate lattice, bit-identical to the registered girih-decagon
/// basis (borrowed from the registered machinery, never copied).
pub fn substrate_lattice() -> [Vec2; 2] {
    girih_decagon().lattice
}

/// Build the supercell cells from one engine field angle (degrees,
/// uniform over all decagon edges) via the EXTENDED-ray entry on the
/// REGISTERED girih-decagon substrate: the decagon class of
/// `girih_decagon()` (cells[0], seed 0) fires; the bowtie class
/// (cells[1], seed 1) stays silent. Every decagon edge midpoint's rays
/// continue across the substrate (and across the bowtie infill, which
/// fires no rays of its own) until they meet a ray from an adjacent
/// decagon, and the emitted cells are the faces of the global
/// arrangement merged one per lattice orbit, seeded by congruence
/// cluster. The returned [`HankinReport`] is the per-class scaffold
/// report (the classic per-tile pairing on the in-cell decagon).
pub fn cells_for_angle(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let base = girih_decagon();
    let tiles: &[&[Vec2]] = &[&base.cells[0].poly.pts];
    hankin::build_cells_ray_lines(tiles, &[theta_e_deg], 0.0, base.lattice)
}

fn card(
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let base = girih_decagon();
    let (cells, report) = cells_for_angle(theta_e);
    debug_assert!(
        report.complete,
        "hankin_dec_field: pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_dec_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: base.lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-DEC card `ah-dec-20`: the girih-decagon 10.6.10 grid with
/// every decagon edge midpoint's Hankin rays extended across the
/// substrate at engine field angle θ = 20° (θK = 70°, δ = 0). Family-A
/// orbit inventory: 8 orbits per cell (four {76,140,148} hexagons, two
/// {40,176,212} hexagons, one {76,140,184} octagon, one 20-gon cog
/// {40°×10, 284°×10}); Σ orbit areas = |det| = 2a³ − 5a/2 within 1 ulp.
pub fn ah_dec_20() -> LatticeTiling {
    card(
        THETA_20,
        "ah-dec-20",
        "Extended-ray Hankin θ-field on the girih decagon grid (20)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 20°, θK = 70°). Eight orbit faces per cell (four 76/140/148-hexagons 0.869454442283927, two 40/176/212-hexagons 0.118925221359717, one 76/140/184-octagon 1.227686339364897, one 20-gon cog 4.065182072015932); Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-45`: uniform θ = 45° (θK = 45°) — the
/// self-conjugate register. Family-A orbit inventory: 8 orbits per cell
/// (four {90,126,198} hexagons, two {90,126,162} hexagons, one
/// {90,126,234} octagon, one 20-gon cog {90°×10, 234°×10}).
pub fn ah_dec_45() -> LatticeTiling {
    card(
        THETA_45,
        "ah-dec-45",
        "Extended-ray Hankin θ-field on the girih decagon grid (45)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 45°, θK = 45° — the self-conjugate register). Eight orbit faces per cell (four 90/126/198-hexagons 0.482583307333039, two 90/126/162-hexagons 0.252470400308965, one 90/126/234-octagon 0.765960562215779, one 20-gon cog 5.807302031070095); Σ orbit areas = |det| within 2 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-72` — FLAGSHIP: uniform engine field angle
/// θ = 72° (θK = 18°). The central face closes into a REGULAR DECAGON
/// (ten 144° angles, every side sin 72°, area (5/2)·cot 18°·sin² 72°),
/// ringed by its {10/3} girih rosette companions: 2× gnomon triangle
/// {36,36,108}, 4× kite {36,36,36,252}, 2× hexagon {72,108,108,144,144,144}
/// — nine orbits per lattice cell.
pub fn ah_dec_72() -> LatticeTiling {
    card(
        THETA_72,
        "ah-dec-72",
        "Extended-ray Hankin θ-field on the girih decagon grid (72)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 72°, θK = 18°). FLAGSHIP register: the central face is a regular decagon (ten 144° angles, side sin 72° = 0.9510565162951535, area (5/2)cot18°·sin²72° = 6.959477277572542) ringed by its {10/3} girih rosette companions — 2× gnomon triangle {36,36,108} 0.164290972537229, 4× kite {36,36,36,252} 0.203074810145566, 2× hexagon {72,108,108,144,144,144} 0.454089080003352; nine orbit faces per cell, Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-85`: uniform θ = 85° (θK = 5°) — the
/// near-normal register. Family-C orbit inventory: 8 orbits per cell
/// (two {10,134,206} quadrilaterals, four {10,206,278} hexagons, one
/// {82,170,226} 12-gon, one 20-gon cog {154°×10, 170°×10}).
pub fn ah_dec_85() -> LatticeTiling {
    card(
        THETA_85,
        "ah-dec-85",
        "Extended-ray Hankin θ-field on the girih decagon grid (85)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0, uniform engine field angle θ = 85°, θK = 5° — the near-normal register). Eight orbit faces per cell (two 10/134/206-quadrilaterals 0.043779709375077, four 10/206/278-hexagons 0.062056629858616, one 82/170/226-12-gon 1.191217805970376, one 20-gon cog 7.481532879080974); Σ orbit areas = |det| exactly; scaffold 20/10/11 COMPLETE; cmm; never clean at δ=60.",
    )
}

/// Shallow (Kaplan-register) construction: the SAME ray law through the
/// engine's interior-completeness entry
/// ([`hankin::build_cells_ray_lines_interior`]) pinned at patch k = 3 on
/// the PRIMITIVE substrate lattice. Measured behavior (dec-probe2, kmax
/// sweep 3..=8): the orbit census closes EXACTLY at the first patch
/// (Σ = |det| within 0–1 ulp, eight family-A orbits, content fingerprints
/// stable at every kmax) and the only strandings under the OLD
/// global-completeness entry were a constant rim layer outside the
/// emitted-face box — a finite-box greedy artifact, not a geometric open
/// channel. At k = 3 the inner-box pairing is complete, so the gate
/// reduces to the exact witness identity (the M299 interior-gate
/// semantics, as landed for the octagon k-cards).
pub fn cells_for_angle_shallow(theta_e_deg: f64) -> (Vec<Cell>, HankinReport) {
    let base = girih_decagon();
    let tiles: &[&[Vec2]] = &[&base.cells[0].poly.pts];
    hankin::build_cells_ray_lines_interior(tiles, &[theta_e_deg], 0.0, base.lattice, 3)
}

fn card_shallow(
    theta_e: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let base = girih_decagon();
    let (cells, report) = cells_for_angle_shallow(theta_e);
    debug_assert!(
        report.complete,
        "hankin_dec_field: scaffold pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_dec_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: base.lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-DEC card `ah-dec-k75`: KAPLAN-register contact angle θK = 75°
/// (engine θe = 15°) on the girih-decagon 10.6.10 substrate — the
/// shallow register the OLD global-completeness gate refused (rim-layer
/// strandings while the orbit census closed exactly); the interior entry
/// closes it at patch k = 3 (dec-probe2). Family-A anatomy: 8 orbits per
/// cell (two sliver hexagons, four large hexagons, one octagon, one
/// 20-gon cog {30°×10, folded 66°×10}).
pub fn ah_dec_k75() -> LatticeTiling {
    card_shallow(
        THETA_K75,
        "ah-dec-k75",
        "Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (θK 75)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0) at the KAPLAN contact angle θK = 75° = engine field angle θe = 15°. Family-A orbit inventory: eight orbit faces per cell (two sliver hexagons 0.091724469364, four large hexagons 0.995394290341, one octagon 1.366085606302, one 20-gon cog {30°×10, 66°×10} 3.477424916844); Σ orbit areas = |det| within 0 ulp; scaffold 20/10/11 COMPLETE; cmm. The default global-completeness gate refuses this shallow register (a constant rim layer strands at the finite sampling box while the orbit census closes exactly); the card closes through the engine's interior-completeness entry at patch k = 3 (dec-probe2 battery). Never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-k80`: KAPLAN-register contact angle θK = 80°
/// (engine θe = 10°). Same interior-gate closure as [`ah_dec_k75`]; the
/// family-A ladder continues one step down (cog 2.7066, large hexagons
/// 1.1585).
pub fn ah_dec_k80() -> LatticeTiling {
    card_shallow(
        THETA_K80,
        "ah-dec-k80",
        "Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (θK 80)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0) at the KAPLAN contact angle θK = 80° = engine field angle θe = 10°. Family-A orbit inventory: eight orbit faces per cell (two sliver hexagons 0.063261670650, four large hexagons 1.158521778254, one octagon 1.541281563325, one 20-gon cog {20°×10, 56°×10} 2.706644605595); Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm. As with `ah-dec-k75`, the default global-completeness gate refuses the shallow register on rim-layer strandings while the orbit census closes exactly; the card closes through the engine's interior-completeness entry at patch k = 3 (dec-probe2 battery). Never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-k85`: KAPLAN-register contact angle θK = 85°
/// (engine θe = 5°) — the shallowest closed register on this substrate.
/// At θe = 5 the cog (1.6323) is briefly SMALLER than the octagon
/// (1.7777); they cross between θe 5 and 10.
pub fn ah_dec_k85() -> LatticeTiling {
    card_shallow(
        THETA_K85,
        "ah-dec-k85",
        "Extended-ray Hankin θ-field on the girih decagon grid, Kaplan register (θK 85)",
        "Girih decagon grid (10.6.10 substrate: regular side-1 decagons with forced bowtie infill on the centered rectangular lattice |det| = 2a³ − 5a/2, a = 2cos 18°) with every decagon edge midpoint's Hankin rays EXTENDED across the substrate (the bowtie cells fire no rays): each ray runs until it meets a ray of an adjacent decagon (global greedy pairing, no tile clipping, δ = 0) at the KAPLAN contact angle θK = 85° = engine field angle θe = 5° — the shallowest closed register on this substrate. Family-A orbit inventory: eight orbit faces per cell (two sliver hexagons 0.032937415260 — the thinnest faces of the dec-probe2 battery, four large hexagons 1.383170678676, one octagon 1.777723007958, one 20-gon cog {10°×10, 46°×10} 1.632256070056 — briefly smaller than the octagon, crossing between θe 5 and 10); Σ orbit areas = |det| within 1 ulp; scaffold 20/10/11 COMPLETE; cmm. As with `ah-dec-k75`, the default global-completeness gate refuses the shallow register on rim-layer strandings while the orbit census closes exactly; the card closes through the engine's interior-completeness entry at patch k = 3 (dec-probe2 battery). Never clean at δ=60.",
    )
}

/// The checkerboard supercell lattice ⟨2a₁, a₂⟩ of the registered
/// girih-decagon basis: one class-0 and one class-1 decagon per cell;
/// |det| = 2(2a³ − 5a/2) = 18.017073246471934 (two primitive cells).
/// Borrowed from the registered substrate — the ×2 doubling is an exact
/// f64 operation (power of two), so the supercell basis is bit-identical
/// to twice the substrate basis (the kit pins it).
pub fn cb_lattice() -> [Vec2; 2] {
    let [a1, a2] = girih_decagon().lattice;
    [a1 * 2.0, a2]
}

/// Build the checkerboard cells from the two class field angles
/// (`theta_a_deg` on class 0 = the substrate decagon at 0,
/// `theta_b_deg` on class 1 = the SAME decagon table translated by +a₁,
/// the dec-build documented 2-coloring of the measured edge adjacency
/// along the shared-edge directions), δ = 0, through the interior entry
/// pinned at patch k = 3 on the supercell lattice (dec-probe2: all five
/// ladder orderings close at k = 3 under this gate; all five refused
/// under the OLD global-completeness entry). The bowtie class stays
/// silent. Measured: scaffold COMPLETE on BOTH classes (20 rays / 10
/// pairs / 11 faces each, area_sum = tile_area = the regular-decagon
/// area 7.694208842938133), Σ witness vs 2|det| within 0–1 ulp.
pub fn cells_cb(theta_a_deg: f64, theta_b_deg: f64) -> (Vec<Cell>, HankinReport) {
    let base = girih_decagon();
    let [a1, a2] = base.lattice;
    let dec: &[Vec2] = &base.cells[0].poly.pts;
    let dec_b: Vec<Vec2> = dec.iter().map(|p| *p + a1).collect();
    let tiles: &[&[Vec2]] = &[dec, &dec_b[..]];
    let lattice = [a1 * 2.0, a2];
    hankin::build_cells_ray_lines_interior(tiles, &[theta_a_deg, theta_b_deg], 0.0, lattice, 3)
}

fn card_cb(
    theta_a_deg: f64,
    theta_b_deg: f64,
    id: &'static str,
    name: &'static str,
    description: &'static str,
) -> LatticeTiling {
    let (cells, report) = cells_cb(theta_a_deg, theta_b_deg);
    debug_assert!(
        report.complete,
        "hankin_dec_field: scaffold pairing incomplete for {id}"
    );
    debug_assert!(
        report
            .per_tile
            .iter()
            .all(|t| (t.area_sum - t.tile_area).abs() < 1e-9),
        "hankin_dec_field: face partition inexact for {id}"
    );
    LatticeTiling {
        id,
        name,
        description,
        lattice: cb_lattice(),
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Pmm,
        lattice_kind: LatticeKind::Rectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}

/// The AH-DEC card `ah-dec-20-72`: girih-decagon checkerboard on the 2×
/// rectangular supercell ⟨2a₁, a₂⟩, class 0 (decagon at 0) at engine θe = 20°
/// (θK 70°), class 1 (decagon at +a₁) at θe = 72° (θK 18°), δ = 0. The
/// "both registers whole" board: the densest anatomy (31 faces, 7 corner
/// species) with the θe = 20 family-A cog AND the θe = 72 gnomon
/// triangles both surviving at full supercell multiplicity.
pub fn ah_dec_20_72() -> LatticeTiling {
    card_cb(
        THETA_CB_20_72[0],
        THETA_CB_20_72[1],
        "ah-dec-20-72",
        "Extended-ray Hankin θ-field on the girih decagon checkerboard (20/72)",
        "Girih decagon checkerboard on the 2× rectangular supercell ⟨2a₁, a₂⟩ of the 10.6.10 substrate (|det| = 2(2a³ − 5a/2) = 18.017073246471934; one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell — the documented 2-coloring of the decagon's measured edge adjacency; the bowtie infill stays silent): class 0 fires at engine field angle θ = 20° (θK 70°), class 1 at θ = 72° (θK 18°), δ = 0, rays extended across the substrate (no tile clipping). Thirty-one orbit faces per supercell cell (8 triangles, 10 quadrilaterals, 6 pentagons, 4 hexagons, 1 octagon, 1 decagon, 1 icosagon); Σ orbit areas = |det| within 0 ulp; scaffold COMPLETE on both classes (20/10/11). Signature survivals of both registers at full supercell multiplicity: the θe = 20 family-A 20-gon cog 4.065182072016 (the ah-dec-20 cog pin) AND the θe = 72 gnomon-triangle area 0.164290972537 ×4 (the ah-dec-72 gnomon pin, 2 gnomons per primitive cell × 2 cells), plus a NEW decagon 0.767252822342. The order-swapped ordering cb(72,20) is the SAME geometry (class-role relabeling — measured congruence at the area/angle level) and is not a separate card. The θe = 72 uniform's flagship regular-decagon central face does NOT survive two-angle mixing. Closes through the engine's interior-completeness entry at patch k = 3 (the OLD global gate refuses all five ladder orderings); pmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-45-72`: class 0 at engine θe = 45° (θK 45°,
/// the self-conjugate register), class 1 at θe = 72° (θK 18°), δ = 0.
/// 32 faces; the 45-cog survives whole with only a partial retention of
/// the 72-class rosette companions (gnomons at half multiplicity).
pub fn ah_dec_45_72() -> LatticeTiling {
    card_cb(
        THETA_CB_45_72[0],
        THETA_CB_45_72[1],
        "ah-dec-45-72",
        "Extended-ray Hankin θ-field on the girih decagon checkerboard (45/72)",
        "Girih decagon checkerboard on the 2× rectangular supercell ⟨2a₁, a₂⟩ of the 10.6.10 substrate (|det| = 2(2a³ − 5a/2) = 18.017073246471934; one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell — the documented 2-coloring of the decagon's measured edge adjacency; the bowtie infill stays silent): class 0 fires at engine field angle θ = 45° (θK 45° — the self-conjugate register), class 1 at θ = 72° (θK 18°), δ = 0, rays extended across the substrate (no tile clipping). Thirty-two orbit faces per supercell cell (10 triangles, 14 quadrilaterals, 2 pentagons, 4 hexagons, 1 octagon, 1 icosagon); Σ orbit areas = |det| within 1 ulp; scaffold COMPLETE on both classes (20/10/11). Signature survivals: the θe = 45 family-A 20-gon cog 5.807302031070 (the ah-dec-45 cog pin) and the θe = 72 gnomon-triangle area 0.164290972537 ×2 — half the cb(20,72) multiplicity, the 72-class rosette companions only partially retained under mixing with 45; the largest non-cog face is an octagon 4.736067977500. The order-swapped ordering cb(72,45) is the SAME geometry (measured congruence) and is not a separate card. The θe = 72 uniform's flagship regular-decagon central face does NOT survive two-angle mixing — the mixed field re-solves the 72-class rosette around the 45-class cog. Closes through the engine's interior-completeness entry at patch k = 3; pmm; never clean at δ=60.",
    )
}

/// The AH-DEC card `ah-dec-85-20`: class 0 at engine θe = 85° (θK 5°),
/// class 1 at θe = 20° (θK 70°), δ = 0. The sparsest anatomy of the
/// ladder (24 faces) and the only ladder member touching the θe = 85
/// register: it carries the ah-dec-85 quad cluster and the ah-dec-20
/// octagon/cog, while the θe = 85 class's 154-cog is ABSENT (its faces
/// redistribute into the 20-class-dominated anatomy).
pub fn ah_dec_85_20() -> LatticeTiling {
    card_cb(
        THETA_CB_85_20[0],
        THETA_CB_85_20[1],
        "ah-dec-85-20",
        "Extended-ray Hankin θ-field on the girih decagon checkerboard (85/20)",
        "Girih decagon checkerboard on the 2× rectangular supercell ⟨2a₁, a₂⟩ of the 10.6.10 substrate (|det| = 2(2a³ − 5a/2) = 18.017073246471934; one class-0 decagon at 0 and one class-1 decagon translated by +a₁ per cell — the documented 2-coloring of the decagon's measured edge adjacency; the bowtie infill stays silent): class 0 fires at engine field angle θ = 85° (θK 5°), class 1 at θ = 20° (θK 70°), δ = 0, rays extended across the substrate (no tile clipping). Twenty-four orbit faces per supercell cell (10 quadrilaterals, 6 hexagons, 4 octagons, 2 decagons, 1 dodecagon, 1 icosagon) — the sparsest anatomy of the ladder; Σ orbit areas = |det| within 1 ulp; scaffold COMPLETE on both classes (20/10/11). Signature survivals: the θe = 20 family-A 20-gon cog 4.065182072016 AND the ah-dec-20 octagon 1.227686339365 AND the θe = 85 quadrilateral cluster 0.043779709375 ×8 (2× the ah-dec-85 quad pin at supercell multiplicity); a NEW dodecagon 0.641954801169 and two NEW decagons 0.989578556566. The θe = 85 class's 154-cog (area 7.481532879081) is ABSENT — its faces redistribute into the 20-class-dominated anatomy (the angle census carries the folded family-C signature 10.00°×20 / 154.00°×20). Closes through the engine's interior-completeness entry at patch k = 3; pmm; never clean at δ=60.",
    )
}

/// No-extension baseline (NOT a registered card): the SAME substrate and
/// angle run through the classic tile-clipped ray-face entry
/// ([`hankin::build_cells_ray_faces`], M290) — rays stop at the
/// substrate boundary. The kit renders it to `ah-dec-uniform-*.svg` as
/// the distinctness baseline: the extension across the substrate is the
/// differentiator it must show.
pub fn uniform_baseline(theta_e_deg: f64) -> LatticeTiling {
    let base = girih_decagon();
    let tiles: &[&[Vec2]] = &[&base.cells[0].poly.pts];
    let (cells, _report) =
        hankin::build_cells_ray_faces(tiles, &[theta_e_deg], 0.0, base.lattice);
    LatticeTiling {
        id: "ah-dec-uniform-baseline",
        name: "Uniform Hankin θ-field girih decagon grid (no extension)",
        description: "Classic tile-clipped (no cross-boundary extension) Hankin θ-field on the same 10.6.10 girih-decagon substrate at the given engine field angle — the kit's distinctness baseline, not a registered card.",
        lattice: base.lattice,
        cells,
        offset: Vec2::ZERO,
        group: WallpaperGroup::Cmm,
        lattice_kind: LatticeKind::CenteredRectangular,
        category: TilingCategory::Islamic,
        secondary: &[],
        seed_pattern: SeedPattern::Uniform,
        params: &SIMILARITY_PARAMS,
        make_map: similarity_map,
        color_mode: ColorMode::Pattern,
    }
}