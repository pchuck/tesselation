//! Islamic family: Islamic-geometric constructions: hexagram, zellige, girih family,
//! PIC/hankin contact-ray engines and their substrate tables, khatam, najm
//!
//! Owned here: module declarations, `register` (the family's registry
//! slice, in within-tab order), `classification` arms, the family's
//! lattice-culling entries and the family census pin. The family doc is
//! `docs/families/islamic.md`.

use tess_core::Registry;
use tess_core::classify::{TilingClass, FAMILY_ISLAMIC, FAMILY_NONPERIODIC, FAMILY_QUASIPERIODIC};

use crate::classify::{hankin_pic, hankin_greedy};
use crate::lattice::LatticeTiling;

pub mod hexagram;
pub mod zellige;
pub mod star_cross_8_2;
pub mod girih;
pub mod girih_bowtie;
pub mod girih_decagon;
pub mod girih_pentagon;
pub mod girih_rhombus;
pub mod girih_qc;
pub mod girih_qc_weave;
pub mod girih_decagon_patch;
pub mod girih_isfahan_portal;
pub mod zellij_star8_saft_patch;
pub mod zellij_vcvc_filler_patch;
pub mod andritz_bowtie_hexagon;
pub mod andritz_bowtie_hexagon_10gon_1;
pub mod andritz_bowtie_hexagon_10gon_2;
pub mod andritz_bowtie_hexagon_10gon_3;
pub mod girih_sc;
pub mod girih_w85;
pub mod pic_4_8_8;
pub mod pic_3_6_3_6;
pub mod pic_3_12_12;
pub mod pic_4_8_8_90;
pub mod pic_3_6_3_6_90;
pub mod pic_square_45;
pub mod hankin;
/// Parametric θ-field cards: the consolidated θ-field registers
/// (wave 1: 2026-12-06 directive; wave 2: 2026-12-15 directive — see
/// the module doc for the full merge map) with their contact angles
/// exposed as editable parameters; the wrapper reuses the field
/// modules' measured builders.
pub mod ah_param;
pub mod hankin_motifs;
pub mod hankin_4_8_8;
pub mod hankin_4_6_12;
pub mod hankin_4_8_8_rosette_transform;
pub mod hankin_hex;
/// Spaced-grid Hankin gap-grid prototype constructors (engine-facing
/// modules; the sixteen registered cards live in `hankin_gap_grid_cards`).
pub mod hankin_gap_grid;
/// Spaced-dodecagon Hankin gap-grid prototype constructors.
pub mod hankin_gap_grid_dodec;
/// Spaced-octagon Hankin gap-grid prototype constructor.
pub mod hankin_gap_grid_oct;
/// Oriented spaced-hexagon Hankin gap-grid prototype constructors.
pub mod hankin_gap_grid_oriented;
/// Frontier uniform-member Hankin gap-grid prototype constructors.
pub mod hankin_gap_grid_uniform;
/// Registered spaced-grid Hankin gap-grid cards (16 Experimental-primary,
/// Islamic-family cards from the `.scratch/hankin-gap-grid/` experiment).
pub mod hankin_gap_grid_cards;
pub mod hankin_hex_field;
pub mod hankin_3_12_12;
pub mod hankin_square_two_point;
pub mod hankin_3_6_3_6;
pub mod hankin_3_4_6_4;
pub mod hankin_3_3_3_4_4;
pub mod hankin_3_3_4_3_4;
pub mod hankin_4_8_8_motifs;
pub mod hankin_hex_motifs;
pub mod hankin_hex_field_ah5;
pub mod hankin_hex_field_ah6;
pub mod hankin_hex_field_ah7;
pub mod hankin_hex_field_ah8;
pub mod hankin_oct_field;
pub mod hankin_oct_field_cb;
pub mod hankin_oct_field_col;
pub mod hankin_oct_field_sp;
pub mod hankin_dod_field;
pub mod hankin_dod_rescue;
pub mod hankin_dec_field;
pub mod khatam_girih;
pub mod dodecagon_hexagram_honeycomb;
pub mod najm;
pub mod najm_63_motifs;
pub mod rosette_transform;
// T-9 feature gate: the card consumes `families::quasiperiodic::penrose::
// PenroseTiling` (cross-family coupling — see the module's substrate
// docs), so it exists only when both features are on. Under default
// features the registration below is unchanged.
#[cfg(feature = "quasiperiodic")]
pub mod rosette_transform_penrose;
// Same T-9 cross-family coupling gate: this card consumes
// `families::quasiperiodic::ammann_beenker::AmmannBeenkerTiling`, so it
// exists only when both features are on.
#[cfg(feature = "quasiperiodic")]
pub mod rosette_transform_ammann_beenker;
// Ungated: the trihexagonal rosette card consumes only the islamic
// engine (`rosette_transform`) and the lattice machinery — no
// cross-family coupling, so no feature gate (the hankin_4_8_8_
// rosette_transform precedent for engine-only rosette cards).
pub mod rosette_transform_trihexagonal;

// The family's constructor-result type, its table constructors and
// its registry dispatch — generated from one declaration by
// `family_built!` (review R7): the enum lets one table carry all
// three constructor shapes without changing any constructor's
// semantics.
family_built! {
    /// The family's constructor-result type — the [`TILINGS`] table stores
    /// constructor fn pointers, and this family mixes three constructor
    /// shapes: the 56 lattice cards are [`LatticeTiling`] data tables; the
    /// 14 direct unit-struct cards and the fifteen [`ah_param`] θ-field cards
    /// implement `Tiling` directly (no lattice table). The enum lets one
    /// table carry all of them without changing any constructor's
    /// semantics: one variant per concrete payload type, exactly as each
    /// constructor produces it — no `Box<dyn Tiling>`, no tess-core API
    /// change (the pentagons/arrangements precedent, extended to this
    /// family's three-shape mix).
    pub(crate) enum Built {
        /// A periodic lattice data table (the 56 lattice cards).
        Lattice(LatticeTiling),
        /// The zellige star-and-cross card (unit struct, {8/3}).
        StarCross(zellige::StarCrossTiling),
        /// The {8/2} star-and-cross sibling card (unit struct).
        StarCross82(star_cross_8_2::StarCross82Tiling),
        /// The hexagram card (unit struct).
        Hexagram(hexagram::HexagramTiling),
        /// The girih quasiperiodic card (unit struct, Darb-i Imam).
        GirihQuasiperiodic(girih_qc::GirihQuasiperiodicTiling),
        /// The girih decagon finite-patch card (unit struct).
        GirihDecagonPatch(girih_decagon_patch::GirihDecagonPatchTiling),
        /// The girih Isfahan portal finite-patch card (unit struct).
        GirihIsfahanPortal(girih_isfahan_portal::GirihIsfahanPortalTiling),
        /// The zellij star8+saft finite-patch card (unit struct).
        ZellijStar8SaftPatch(zellij_star8_saft_patch::ZellijStar8SaftPatchTiling),
        /// The zellij VCVC filler finite-patch card (unit struct).
        ZellijVcvcFillerPatch(zellij_vcvc_filler_patch::ZellijVcvcFillerPatchTiling),
        /// A parametric θ-field card (one of the fifteen [`ah_param`] cards).
        AhParam(ah_param::AhParamCard),
        /// The andritz bowtie-hexagon card (unit struct).
        AndritzBowtieHexagon(andritz_bowtie_hexagon::AndritzBowtieHexagonTiling),
        /// The andritz bowtie-hexagon 10-gon-1 card (unit struct).
        AndritzBowtieHexagon10gon1(andritz_bowtie_hexagon_10gon_1::AndritzBowtieHexagon10gon1Tiling),
        /// The andritz bowtie-hexagon 10-gon-2 card (unit struct).
        AndritzBowtieHexagon10gon2(andritz_bowtie_hexagon_10gon_2::AndritzBowtieHexagon10gon2Tiling),
        /// The andritz bowtie-hexagon 10-gon-3 card (unit struct).
        AndritzBowtieHexagon10gon3(andritz_bowtie_hexagon_10gon_3::AndritzBowtieHexagon10gon3Tiling),
        /// T-9: the Penrose rosette-transform card (unit struct).
        #[cfg(feature = "quasiperiodic")]
        RosetteTransformPenrose(rosette_transform_penrose::RosetteTransformPenroseTiling),
        /// Fig. 3.42d: the Ammann–Beenker rosette-transform card (unit struct).
        #[cfg(feature = "quasiperiodic")]
        RosetteTransformAmmannBeenker(
            rosette_transform_ammann_beenker::RosetteTransformAmmannBeenkerTiling,
        ),
    }

    // The table constructors — one per entry, one line each,
    // wrapping the module's constructor into the `Built` shape
    // (the table itself holds no ids or order beyond `TILINGS`:
    // adding a tiling means adding one variant, one wrapper and
    // one `TILINGS` row).
    wrappers: {
        fn built_star_cross() = StarCross(zellige::StarCrossTiling);
        fn built_star_cross_8_2() = StarCross82(star_cross_8_2::StarCross82Tiling);
        fn built_hexagram() = Hexagram(hexagram::HexagramTiling);
        fn built_khatam_girih() = Lattice(khatam_girih::khatam_girih());
        fn built_dodecagon_hexagram_honeycomb() = Lattice(dodecagon_hexagram_honeycomb::dodecagon_hexagram_honeycomb());
        fn built_girih_w85() = Lattice(girih_w85::girih_w85());
        fn built_girih_shesh_band() = Lattice(girih::girih_shesh_band());
        fn built_girih_star_cross() = Lattice(girih_sc::girih_star_cross());
        fn built_girih_bowtie() = Lattice(girih_bowtie::girih_bowtie());
        fn built_girih_decagon() = Lattice(girih_decagon::girih_decagon());
        fn built_girih_pentagon() = Lattice(girih_pentagon::girih_pentagon());
        fn built_girih_rhombus() = Lattice(girih_rhombus::girih_rhombus());
        fn built_girih_quasiperiodic() = GirihQuasiperiodic(girih_qc::GirihQuasiperiodicTiling);
        fn built_girih_decagon_patch() = GirihDecagonPatch(girih_decagon_patch::GirihDecagonPatchTiling);
        fn built_girih_isfahan_portal() = GirihIsfahanPortal(girih_isfahan_portal::GirihIsfahanPortalTiling);
        fn built_zellij_star8_saft_patch() = ZellijStar8SaftPatch(zellij_star8_saft_patch::ZellijStar8SaftPatchTiling);
        fn built_zellij_vcvc_filler_patch() = ZellijVcvcFillerPatch(zellij_vcvc_filler_patch::ZellijVcvcFillerPatchTiling);
        fn built_pic_4_8_8() = Lattice(pic_4_8_8::pic_4_8_8());
        fn built_pic_3_6_3_6() = Lattice(pic_3_6_3_6::pic_3_6_3_6());
        fn built_pic_3_12_12() = Lattice(pic_3_12_12::pic_3_12_12());
        fn built_pic_4_8_8_90() = Lattice(pic_4_8_8_90::pic_4_8_8_90());
        fn built_pic_3_6_3_6_90() = Lattice(pic_3_6_3_6_90::pic_3_6_3_6_90());
        fn built_pic_square_45() = Lattice(pic_square_45::pic_square_45());
        fn built_hankin_4_8_8_rosette() = Lattice(hankin_4_8_8::hankin_4_8_8_rosette());
        fn built_hankin_4_6_12() = Lattice(hankin_4_6_12::hankin_4_6_12());
        fn built_hankin_3_12_12() = Lattice(hankin_3_12_12::hankin_3_12_12());
        fn built_hankin_3_6_3_6() = Lattice(hankin_3_6_3_6::hankin_3_6_3_6());
        fn built_hankin_3_4_6_4() = Lattice(hankin_3_4_6_4::hankin_3_4_6_4());
        fn built_hankin_3_3_3_4_4() = Lattice(hankin_3_3_3_4_4::hankin_3_3_3_4_4());
        fn built_hankin_3_3_4_3_4() = Lattice(hankin_3_3_4_3_4::hankin_3_3_4_3_4());
        fn built_hankin_hex_two_point() = Lattice(hankin_hex::hankin_hex_two_point());
        fn built_hankin_square_two_point() = Lattice(hankin_square_two_point::hankin_square_two_point());
        fn built_hankin_4_8_8_rosette_transform() = Lattice(hankin_4_8_8_rosette_transform::hankin_4_8_8_rosette_transform());
        fn built_hankin_4_8_8_motifs() = Lattice(hankin_4_8_8_motifs::hankin_4_8_8_motifs());
        fn built_hankin_hex_motifs() = Lattice(hankin_hex_motifs::hankin_hex_motifs());
        fn built_ah_col_35_60() = AhParam(ah_param::ah_col_35_60());
        fn built_ah_3col_45_60_67p5() = AhParam(ah_param::ah_3col_45_60_67p5());
        fn built_ah_col_45_60() = AhParam(ah_param::ah_col_45_60());
        fn built_ah_check_45_60() = AhParam(ah_param::ah_check_45_60());
        fn built_ah_hsq_60_60() = AhParam(ah_param::ah_hsq_60_60());
        fn built_ah_oct_50_70() = AhParam(ah_param::ah_oct_50_70());
        fn built_ah_oct_k70() = AhParam(ah_param::ah_oct_k70());
        fn built_ah_oct_25() = AhParam(ah_param::ah_oct_25());
        fn built_ah_oct_col_50_70() = AhParam(ah_param::ah_oct_col_50_70());
        fn built_ah_oct_sp_cb_50_70() = Lattice(hankin_oct_field_sp::ah_oct_sp_cb_50_70());
        fn built_ah_oct_sp_tri_50_70_50p0001() = Lattice(hankin_oct_field_sp::ah_oct_sp_tri_50_70_50p0001());
        fn built_ah_dod_5() = AhParam(ah_param::ah_dod_5());
        fn built_ah_dod_b_5() = Lattice(hankin_dod_rescue::ah_dod_b_5());
        fn built_ah_dod_25_45() = Lattice(hankin_dod_rescue::ah_dod_25_45());
        fn built_ah_dod_b_25_45() = Lattice(hankin_dod_rescue::ah_dod_b_25_45());
        fn built_ah_dod_tri_25_45_65() = Lattice(hankin_dod_rescue::ah_dod_tri_25_45_65());
        fn built_ah_dod_b_tri_20_30_45() = Lattice(hankin_dod_rescue::ah_dod_b_tri_20_30_45());
        fn built_ah_dod_45() = AhParam(ah_param::ah_dod_45());
        fn built_ah_dod_b_45() = AhParam(ah_param::ah_dod_b_45());
        fn built_ah_dec_72() = AhParam(ah_param::ah_dec_72());
        fn built_ah_dec_20_72() = AhParam(ah_param::ah_dec_20_72());
        fn built_ah_dec_k75() = AhParam(ah_param::ah_dec_k75());
        fn built_najm_63_2e_0_3e_ac() = Lattice(najm::najm_63_2e_0_3e_ac());
        fn built_najm_44_3e_0_0_a() = Lattice(najm::najm_44_3e_0_0_a());
        fn built_najm_44_2e_0_3e_ac() = Lattice(najm::najm_44_2e_0_3e_ac());
        fn built_najm_63_3v_0_3e_ac() = Lattice(najm::najm_63_3v_0_3e_ac());
        fn built_najm_63_motifs() = Lattice(najm_63_motifs::najm_63_motifs());
        fn built_andritz_bowtie_hexagon() = AndritzBowtieHexagon(andritz_bowtie_hexagon::AndritzBowtieHexagonTiling);
        fn built_andritz_bowtie_hexagon_10gon_1() = AndritzBowtieHexagon10gon1(andritz_bowtie_hexagon_10gon_1::AndritzBowtieHexagon10gon1Tiling);
        fn built_andritz_bowtie_hexagon_10gon_2() = AndritzBowtieHexagon10gon2(andritz_bowtie_hexagon_10gon_2::AndritzBowtieHexagon10gon2Tiling);
        fn built_andritz_bowtie_hexagon_10gon_3() = AndritzBowtieHexagon10gon3(andritz_bowtie_hexagon_10gon_3::AndritzBowtieHexagon10gon3Tiling);
        #[cfg(feature = "quasiperiodic")]
        fn built_rosette_transform_penrose() = RosetteTransformPenrose(rosette_transform_penrose::RosetteTransformPenroseTiling);
        #[cfg(feature = "quasiperiodic")]
        fn built_rosette_transform_ammann_beenker() = RosetteTransformAmmannBeenker(rosette_transform_ammann_beenker::RosetteTransformAmmannBeenkerTiling);
        fn built_rosette_transform_trihexagonal() = Lattice(rosette_transform_trihexagonal::rosette_transform_trihexagonal());
        fn built_hankin_hex_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_hex_gap_grid());
        fn built_hankin_hex_gap_grid_d0() = Lattice(hankin_gap_grid_cards::hankin_hex_gap_grid_d0());
        fn built_hankin_hex_gap_grid_g1p5_cross() = Lattice(hankin_gap_grid_cards::hankin_hex_gap_grid_g1p5_cross());
        fn built_hankin_dod_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_dod_gap_grid());
        fn built_hankin_dod_gap_grid_sq() = Lattice(hankin_gap_grid_cards::hankin_dod_gap_grid_square());
        fn built_hankin_dod_gap_grid_tri_g1() = Lattice(hankin_gap_grid_cards::hankin_dod_gap_grid_tri_g1());
        fn built_hankin_dod_gap_grid_centred() = Lattice(hankin_gap_grid_cards::hankin_dod_gap_grid_centred());
        fn built_hankin_oct_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_oct_gap_grid());
        fn built_hankin_oct_gap_grid_g1() = Lattice(hankin_gap_grid_cards::hankin_oct_gap_grid_g1());
        fn built_hankin_hex_oriented_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_hex_oriented_gap_grid());
        fn built_hankin_hex_oriented_gap_grid_phi25() = Lattice(hankin_gap_grid_cards::hankin_hex_oriented_gap_grid_phi25());
        fn built_hankin_hex_oriented_gap_grid_phi30_cross() = Lattice(hankin_gap_grid_cards::hankin_hex_oriented_gap_grid_phi30_cross());
        fn built_hankin_hex_uniform_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_hex_uniform_gap_grid());
        fn built_hankin_oct_uniform_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_oct_uniform_gap_grid());
        fn built_hankin_dodec_tri_uniform_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_dodec_tri_uniform_gap_grid());
        fn built_hankin_dodec_sq_uniform_gap_grid() = Lattice(hankin_gap_grid_cards::hankin_dodec_sq_uniform_gap_grid());
    }

    register: for (_, _, make) in TILINGS binding make;
}

/// The family's tilings — the single source of truth for the family.
///
/// Each entry is `(registry id, lattice-culling label, constructor)`:
///
/// - `register` calls every constructor in this order, so registration
///   order is the table's order (the within-tab order the UIs render).
///   The historical section runs are preserved verbatim (the per-row
///   comments carry the consolidation provenance).
/// - the census derives its expected id set from column 0.
/// - the label column is the lattice-culling message key for the 40
///   members that carry a `LatticeTiling` table — two labels differ from
///   their ids (`girih` ← girih-shesh-band, `girih-sc` ← girih-star-cross).
///   The 29 non-lattice members (the 14 direct unit-struct cards plus the
///   fifteen [`ah_param`] θ-field cards) carry their id as a placeholder:
///   they are outside the lattice subset, so the label is never read. The
///   subset itself is pinned by `LATTICE_ORDER` (historical order,
///   not register order — see its doc).
///
/// This is the uniform `TILINGS` const-array pattern adapted for a
/// heap-bearing value type: [`LatticeTiling`] holds a `Vec<Cell>`, so it
/// cannot be built in a `const` context — the table stores constructor
/// `fn` pointers (which are const values) and each consumer calls them.
/// The previous shape listed the same ids three times (`register`,
/// `lattice_tilings()`, census `IDS`) plus a hard-coded count; only the
/// count remains hand-edited now (review X1). This family additionally
/// mixes three constructor shapes (lattice data tables, direct unit
/// structs, [`ah_param`] θ-field cards), so the constructor column
/// returns [`Built`].
pub(crate) const TILINGS: &[(&str, &str, fn() -> Built)] = &[
    ("star-cross", "star-cross", built_star_cross),
    ("star-cross-8-2", "star-cross-8-2", built_star_cross_8_2),
    ("hexagram", "hexagram", built_hexagram),
    ("khatam-girih", "khatam-girih", built_khatam_girih),
    ("dodecagon-hexagram-honeycomb", "dodecagon-hexagram-honeycomb", built_dodecagon_hexagram_honeycomb),
    ("girih-w85", "girih-w85", built_girih_w85),
    ("girih-shesh-band", "girih", built_girih_shesh_band),
    ("girih-star-cross", "girih-sc", built_girih_star_cross),
    ("girih-bowtie", "girih-bowtie", built_girih_bowtie),
    ("girih-decagon", "girih-decagon", built_girih_decagon),
    ("girih-pentagon", "girih-pentagon", built_girih_pentagon),
    ("girih-rhombus", "girih-rhombus", built_girih_rhombus),
    ("girih-quasiperiodic", "girih-quasiperiodic", built_girih_quasiperiodic),
    ("girih-decagon-patch", "girih-decagon-patch", built_girih_decagon_patch),
    // The second documented two-level girih panel (frontier job
    // girih-ls07): the Friday Mosque of Isfahan NW-iwan portal band as
    // reconstructed in LS07's supplementary figure S7B — a staggered
    // 14-large-tile strip infilled with the certified closed clusters.
    ("girih-isfahan-portal", "girih-isfahan-portal", built_girih_isfahan_portal),
    // The 22h(a) zellij piece-library foundation's one rendered
    // example region (BRIEF §4/ODM-4): the exact 8-point star + 8
    // safts finite patch, registered beside its girih finite-patch
    // precedent.
    ("zellij-star8-saft-patch", "zellij-star8-saft-patch", built_zellij_star8_saft_patch),
    // The second rendered region of the 22h(a) zellij piece library:
    // Kaplan's published GenerativeZellij filler VCVC:0 (key VCVC,
    // cluster 0), lattice-snapped to exact Q(sqrt2) — registered
    // beside its star8+saft finite-patch precedent.
    ("zellij-vcvc-filler-patch", "zellij-vcvc-filler-patch", built_zellij_vcvc_filler_patch),
    ("pic-4-8-8", "pic-4-8-8", built_pic_4_8_8),
    ("pic-3-6-3-6", "pic-3-6-3-6", built_pic_3_6_3_6),
    ("pic-3-12-12", "pic-3-12-12", built_pic_3_12_12),
    ("pic-4-8-8-90", "pic-4-8-8-90", built_pic_4_8_8_90),
    ("pic-3-6-3-6-90", "pic-3-6-3-6-90", built_pic_3_6_3_6_90),
    ("pic-square-45", "pic-square-45", built_pic_square_45),
    ("hankin-4-8-8-rosette", "hankin-4-8-8-rosette", built_hankin_4_8_8_rosette),
    ("hankin-4-6-12", "hankin-4-6-12", built_hankin_4_6_12),
    ("hankin-3-12-12", "hankin-3-12-12", built_hankin_3_12_12),
    ("hankin-3-6-3-6", "hankin-3-6-3-6", built_hankin_3_6_3_6),
    ("hankin-3-4-6-4", "hankin-3-4-6-4", built_hankin_3_4_6_4),
    ("hankin-3-3-3-4-4", "hankin-3-3-3-4-4", built_hankin_3_3_3_4_4),
    ("hankin-3-3-4-3-4", "hankin-3-3-4-3-4", built_hankin_3_3_4_3_4),
    ("hankin-hex-two-point", "hankin-hex-two-point", built_hankin_hex_two_point),
    ("hankin-square-two-point", "hankin-square-two-point", built_hankin_square_two_point),
    ("hankin-4-8-8-rosette-transform", "hankin-4-8-8-rosette-transform", built_hankin_4_8_8_rosette_transform),
    ("hankin-4-8-8-motifs", "hankin-4-8-8-motifs", built_hankin_4_8_8_motifs),
    ("hankin-hex-motifs", "hankin-hex-motifs", built_hankin_hex_motifs),
    // The mid-column pair (ah-col-20-80, the former ah5 card) merged
    // into ah-col-35-60 (2026-12-15 directive): both cards shared the
    // one ah6 ray-only construction, differing only in baked angles;
    // the removed ah-col-20-80 geometry is reachable at the parametric
    // card's θK 20°/80°.
    ("ah-col-35-60", "ah-col-35-60", built_ah_col_35_60),
    // The θ-field cards are §3 (Hankin greedy inference) constructions:
    // they register at the END of the §3 run (before the §4 najm block)
    // so the Islamic tab keeps its contiguous section runs.
    // ah-3col-30-45-60 merged into ah-3col-45-60-67p5 and ah-col-30-60
    // into ah-col-45-60 (2026-12-15 directive): the removed registers'
    // geometries are reachable at the parametric cards' grid angles
    // (30/45/60 and 30/60).
    ("ah-3col-45-60-67p5", "ah-3col-45-60-67p5", built_ah_3col_45_60_67p5),
    ("ah-col-45-60", "ah-col-45-60", built_ah_col_45_60),
    ("ah-check-45-60", "ah-check-45-60", built_ah_check_45_60),
    ("ah-hsq-60-60", "ah-hsq-60-60", built_ah_hsq_60_60),
    ("ah-oct-50-70", "ah-oct-50-70", built_ah_oct_50_70),
    // The uniform θ ladder (13 registers) and the two Kaplan-register
    // cards were consolidated (2026-12-06 directive) into the two
    // parametric cards below — θ/θK are editable parameters and the
    // removed register geometries (ah-oct-30..85, ah-oct-k80) stay
    // reachable at the merged cards' grid angles. The retained
    // positions keep the tab order of the §3 run.
    ("ah-oct-k70", "ah-oct-k70", built_ah_oct_k70),
    ("ah-oct-25", "ah-oct-25", built_ah_oct_25),
    // The octagon COLUMN-pair cards (octagon grid two-colored by
    // the vertical-column parity m mod 2) — consolidated 2026-12-06
    // into one parametric card (θa/θb editable; the removed
    // ah-oct-col-45-65 geometry is reachable at θa = 45°, θb = 65°)
    // — the §3 run's last member, after the uniform block and
    // before the §4 najm block, keeping the section runs contiguous.
    ("ah-oct-col-50-70", "ah-oct-col-50-70", built_ah_oct_col_50_70),
    // The two SPACED octagon-field cards (interstitial gap width
    // g = 0.25; USER DIRECTIVE #3 interstitial-program closers) —
    // the §3 run's final two members, after the column-pair block
    // and before the §4 najm block, keeping the section runs
    // contiguous (census `lattice_tilings()` order matches).
    ("ah-oct-sp-cb-50-70", "ah-oct-sp-cb-50-70", built_ah_oct_sp_cb_50_70),
    ("ah-oct-sp-tri-50-70-50p0001", "ah-oct-sp-tri-50-70-50p0001", built_ah_oct_sp_tri_50_70_50p0001),
    // The interior-gated dodecagon rescue cards (§3 Hankin greedy
    // inference on the two uniform dodecagon substrates, shallow and
    // class-resolved fields) continue the §3 run.
    ("ah-dod-5", "ah-dod-5", built_ah_dod_5),
    ("ah-dod-b-5", "ah-dod-b-5", built_ah_dod_b_5),
    ("ah-dod-25-45", "ah-dod-25-45", built_ah_dod_25_45),
    ("ah-dod-b-25-45", "ah-dod-b-25-45", built_ah_dod_b_25_45),
    ("ah-dod-tri-25-45-65", "ah-dod-tri-25-45-65", built_ah_dod_tri_25_45_65),
    ("ah-dod-b-tri-20-30-45", "ah-dod-b-tri-20-30-45", built_ah_dod_b_tri_20_30_45),
    // The extended-ray dodecagon θ-field cards (hankin_dod_field:
    // ah-dod-45 on 3.12.12, ah-dod-b-45 on 4.6.12, DOD-ONLY midpoint
    // policy through build_cells_ray_lines) continue the §3 run after
    // the interior-gated rescue block, before the §4 najm block.
    // ah-dod-16/72 merged into ah-dod-45 and ah-dod-b-16 into ah-dod-b-45
    // (2026-12-15 directive): the removed registers' geometries are
    // reachable at the parametric cards' θ = 16°/72° (and 16°).
    ("ah-dod-45", "ah-dod-45", built_ah_dod_45),
    ("ah-dod-b-45", "ah-dod-b-45", built_ah_dod_b_45),
    // The AH-DEC girih-decagon θ-field cards (module hankin_dec_field)
    // continue the §3 run after the extended-ray dodecagon block,
    // before the §4 najm block (the original build anchored after
    // ah-oct-50-70; the consolidated §3 tail has grown since).
    // ah-dec-20/45/85 merged into ah-dec-72 (2026-12-15 directive): the
    // removed registers' geometries are reachable at the parametric
    // card's θ = 20°/45°/85°.
    ("ah-dec-72", "ah-dec-72", built_ah_dec_72),
    // The AH-DEC RESCUE cards (interior-gate shallow Kaplan uniform
    // ah-dec-k75 + the cb supercell checkerboard ah-dec-20-72) are the
    // §3 run's tail — placed at the END of §3 after the node-2 dec
    // block, before the §4 najm block. The original build anchored after
    // ah-oct-k80, which the M306 consolidation (2026-12-06 directive)
    // REMOVED into the parametric ah-oct-k70 card; ah-dec-45-72/85-20
    // merged into ah-dec-20-72 and ah-dec-k80/k85 into ah-dec-k75
    // (2026-12-15 directive) — the removed registers' geometries are
    // reachable at the parametric cards' grid angles.
    ("ah-dec-20-72", "ah-dec-20-72", built_ah_dec_20_72),
    ("ah-dec-k75", "ah-dec-k75", built_ah_dec_k75),
    ("najm-63-2e-0-3e-ac", "najm-63-2e-0-3e-ac", built_najm_63_2e_0_3e_ac),
    ("najm-44-3e-0-0-a", "najm-44-3e-0-0-a", built_najm_44_3e_0_0_a),
    ("najm-44-2e-0-3e-ac", "najm-44-2e-0-3e-ac", built_najm_44_2e_0_3e_ac),
    ("najm-63-3v-0-3e-ac", "najm-63-3v-0-3e-ac", built_najm_63_3v_0_3e_ac),
    ("najm-63-motifs", "najm-63-motifs", built_najm_63_motifs),
    ("andritz-bowtie-hexagon", "andritz-bowtie-hexagon", built_andritz_bowtie_hexagon),
    ("andritz-bowtie-hexagon-10gon-1", "andritz-bowtie-hexagon-10gon-1", built_andritz_bowtie_hexagon_10gon_1),
    ("andritz-bowtie-hexagon-10gon-2", "andritz-bowtie-hexagon-10gon-2", built_andritz_bowtie_hexagon_10gon_2),
    ("andritz-bowtie-hexagon-10gon-3", "andritz-bowtie-hexagon-10gon-3", built_andritz_bowtie_hexagon_10gon_3),
    // T-9: card module is quasiperiodic-gated (see the mod decl above);
    // cfg-block pattern per `families::classify_into`.
    #[cfg(feature = "quasiperiodic")]
    ("rosette-transform-penrose", "rosette-transform-penrose", built_rosette_transform_penrose),
    // Fig. 3.42d: the 4-D-lattice half of the §22 rosette-transform
    // residual, sibling of the row above (same module gate).
    #[cfg(feature = "quasiperiodic")]
    ("rosette-transform-ammann-beenker", "rosette-transform-ammann-beenker", built_rosette_transform_ammann_beenker),
    // Kaplan §3.8 rosette map on the periodic 3.6.3.6 substrate — the
    // periodic sibling of the two rows above. No cross-family coupling
    // (the substrate table is local), so ungated; Experimental-primary
    // staging (M371 lane): family Islamic, tab Experimental.
    ("rosette-transform-trihexagonal", "rosette-transform-trihexagonal", built_rosette_transform_trihexagonal),
    // Spaced-grid Hankin gap-grid cards (2026-12-28 visual-evaluation
    // candidates from the `.scratch/hankin-gap-grid/` experiment):
    // sixteen Experimental-primary, Islamic-family cards built through the
    // additive outward-only gap-grid entry `hankin::build_cells_outward_gap_grid`.
    // All sixteen are LatticeTiling tables and are listed in LATTICE_ORDER.
    ("hankin-hex-gap-grid", "hankin-hex-gap-grid", built_hankin_hex_gap_grid),
    ("hankin-hex-gap-grid-d0-g1", "hankin-hex-gap-grid-d0-g1", built_hankin_hex_gap_grid_d0),
    ("hankin-hex-gap-grid-g1p5-d0p45-cross", "hankin-hex-gap-grid-g1p5-d0p45-cross", built_hankin_hex_gap_grid_g1p5_cross),
    ("hankin-dod-gap-grid", "hankin-dod-gap-grid", built_hankin_dod_gap_grid),
    ("hankin-dod-gap-grid-sq", "hankin-dod-gap-grid-sq", built_hankin_dod_gap_grid_sq),
    ("hankin-dod-gap-grid-tri-g1", "hankin-dod-gap-grid-tri-g1", built_hankin_dod_gap_grid_tri_g1),
    ("hankin-dod-gap-grid-centred", "hankin-dod-gap-grid-centred", built_hankin_dod_gap_grid_centred),
    ("hankin-oct-gap-grid", "hankin-oct-gap-grid", built_hankin_oct_gap_grid),
    ("hankin-oct-gap-grid-g1", "hankin-oct-gap-grid-g1", built_hankin_oct_gap_grid_g1),
    ("hankin-hex-oriented-gap-grid", "hankin-hex-oriented-gap-grid", built_hankin_hex_oriented_gap_grid),
    ("hankin-hex-oriented-gap-grid-phi25", "hankin-hex-oriented-gap-grid-phi25", built_hankin_hex_oriented_gap_grid_phi25),
    ("hankin-hex-oriented-gap-grid-phi30-cross", "hankin-hex-oriented-gap-grid-phi30-cross", built_hankin_hex_oriented_gap_grid_phi30_cross),
    ("hankin-hex-uniform-gap-grid", "hankin-hex-uniform-gap-grid", built_hankin_hex_uniform_gap_grid),
    ("hankin-oct-uniform-gap-grid", "hankin-oct-uniform-gap-grid", built_hankin_oct_uniform_gap_grid),
    ("hankin-dodec-tri-uniform-gap-grid", "hankin-dodec-tri-uniform-gap-grid", built_hankin_dodec_tri_uniform_gap_grid),
    ("hankin-dodec-sq-uniform-gap-grid", "hankin-dodec-sq-uniform-gap-grid", built_hankin_dodec_sq_uniform_gap_grid),
];

/// The family's classification arms (see `crate::classify` for the
/// composer and the shared constructor helpers).
pub(crate) fn classification(id: &str) -> Option<TilingClass> {
    // Arms are verbatim from the pre-split table (they yield
    // `TilingClass`); an unknown id returns None so the composer can
    // fall through to later families.
    Some(match id {
        "star-cross" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("star-and-cross"),
            star_type: Some("{8/3}"),
            tile_set: Some("octagram stars + concave crosses"),
            ..TilingClass::EMPTY
        },
        // The A4 "implement both" sibling: star-cross above is the
        // {8/3} reading — a measured-ornamental one-parameter family
        // whose decimal tile data stands under the M35 measurement
        // exception. This card is the classical {8/2} two-square
        // compound: exact Q(√2) geometry, rigid (no shape parameter).
        "star-cross-8-2" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("star-and-cross"),
            star_type: Some("{8/2}"),
            tile_set: Some("two-square octagram stars + 90°-pointed concave crosses"),
            ..TilingClass::EMPTY
        },
        "girih-shesh-band" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih strapwork"),
            tile_set: Some("shesh-band hexagon"),
            vertex_config: Some("6.6.6"),
            ..TilingClass::EMPTY
        },
        "girih-bowtie" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih prototile tiling"),
            tile_set: Some("girih bowtie (concave hexagon)"),
            ..TilingClass::EMPTY
        },
        "girih-decagon" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih prototile tiling"),
            tile_set: Some("girih decagon + bowtie infill"),
            vertex_config: Some("10.6.10"),
            ..TilingClass::EMPTY
        },
        "girih-pentagon" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih prototile tiling"),
            tile_set: Some("girih pentagon + hexagon + rhombus infill"),
            vertex_config: Some("5.5.4.4"),
            ..TilingClass::EMPTY
        },
        "girih-rhombus" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih prototile tiling"),
            tile_set: Some("girih rhombus"),
            ..TilingClass::EMPTY
        },
        "girih-star-cross" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih strapwork"),
            tile_set: Some("10-pointed star and cross"),
            star_type: Some("{10/3}"),
            ..TilingClass::EMPTY
        },
        "girih-w85" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Wichmann panel data"),
            tile_set: Some("12-pointed star interlace"),
            ..TilingClass::EMPTY
        },
        "girih-quasiperiodic" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("Darb-i Imam"),
            inflation: Some("2φ³"),
            point_order: Some(10),
            prototiles: Some(3),
            translational: Some("quasiperiodic"),
            ..TilingClass::EMPTY
        },
        "girih-decagon-patch" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_NONPERIODIC],
            method: Some("Darb-i Imam substitution (finite patch)"),
            inflation: Some("2φ³"),
            point_order: Some(10),
            prototiles: Some(3),
            tile_set: Some("girih decagon + bow-tie closed-cluster infill"),
            source: Some("Lu & Steinhardt"),
            year: Some("2007"),
            // "finite patch (non-periodic)" so the Nonperiodic-tab card
            // line states the finite-patch character while satisfying
            // the tess-tui invariant that a group-less card names its
            // translational character (review E17/A12).
            translational: Some("finite patch (non-periodic)"),
            ..TilingClass::EMPTY
        },
        "girih-isfahan-portal" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_NONPERIODIC],
            // Same certified two-level girih (Darb-i Imam) machinery as
            // the decagon-patch precedent — the §2 section key maps on
            // this exact method string — with the panel layout taken
            // from LS07's supplementary figure S7B (Isfahan NW-iwan
            // portal band).
            method: Some("Darb-i Imam substitution (finite patch)"),
            inflation: Some("2φ³"),
            point_order: Some(10),
            prototiles: Some(3),
            tile_set: Some("girih decagon + bow-tie closed-cluster infill"),
            source: Some("Lu & Steinhardt"),
            year: Some("2007"),
            // "finite patch (non-periodic)" so the Nonperiodic-tab card
            // line states the finite-patch character while satisfying
            // the tess-tui invariant that a group-less card names its
            // translational character (the girih-decagon-patch precedent).
            translational: Some("finite patch (non-periodic)"),
            ..TilingClass::EMPTY
        },
        "zellij-star8-saft-patch" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_NONPERIODIC],
            method: Some("8-point star + saft piece assembly (finite patch)"),
            prototiles: Some(2),
            tile_set: Some("8-point star + saft hexagons"),
            source: Some("Kaplan 2022; Castéra 2010"),
            year: Some("2022; 2010"),
            // "finite patch (non-periodic)" so the Nonperiodic-tab card
            // line states the finite-patch character while satisfying
            // the tess-tui invariant that a group-less card names its
            // translational character (the girih-decagon-patch precedent).
            translational: Some("finite patch (non-periodic)"),
            ..TilingClass::EMPTY
        },
        "zellij-vcvc-filler-patch" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_NONPERIODIC],
            method: Some("GenerativeZellij VCVC filler assembly (finite patch)"),
            prototiles: Some(5),
            tile_set: Some("8-point stars + hexagon/kite/dart fillers"),
            source: Some("Kaplan 2022 (GenerativeZellij VCVC library)"),
            year: Some("2022"),
            // "finite patch (non-periodic)" so the Nonperiodic-tab card
            // line states the finite-patch character while satisfying
            // the tess-tui invariant that a group-less card names its
            // translational character (the girih-decagon-patch precedent).
            translational: Some("finite patch (non-periodic)"),
            ..TilingClass::EMPTY
        },
        "andritz-bowtie-hexagon" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("σ-frame walk"),
            inflation: Some("φ²"),
            point_order: Some(10),
            prototiles: Some(2),
            translational: Some("quasiperiodic"),
            ..TilingClass::EMPTY
        },
        "andritz-bowtie-hexagon-10gon-1" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("σ-frame walk"),
            inflation: Some("φ²"),
            point_order: Some(10),
            prototiles: Some(3),
            translational: Some("quasiperiodic"),
            ..TilingClass::EMPTY
        },
        "andritz-bowtie-hexagon-10gon-2" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("σ-frame walk"),
            inflation: Some("3 + 2φ"),
            point_order: Some(10),
            prototiles: Some(3),
            translational: Some("quasiperiodic"),
            ..TilingClass::EMPTY
        },
        "andritz-bowtie-hexagon-10gon-3" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("σ-frame walk"),
            inflation: Some("φ⁴"),
            point_order: Some(10),
            prototiles: Some(3),
            translational: Some("quasiperiodic"),
            ..TilingClass::EMPTY
        },
        "pic-4-8-8" => hankin_pic("4.8.8", "θK 45°"),
        "pic-3-6-3-6" => hankin_pic("3.6.3.6", "θK 60°"),
        "pic-3-12-12" => hankin_pic("3.12.12", "θK 60°"),
        "pic-4-8-8-90" => hankin_pic("4.8.8", "θK 90°"),
        "pic-3-6-3-6-90" => hankin_pic("3.6.3.6", "θK 90°"),
        "pic-square-45" => hankin_pic("4.4.4.4", "θK 45°"),
        // M385 δ-register refusals (exact battery, `.scratch/pic-continuation/`):
        // the M170 leaderboard's rank-8 truncated-square δ=45° resolves onto
        // `pic-4-8-8` at similarity ratio EXACTLY 1 (wall orbit set == card
        // edge orbit set 28/28 over Q(√2); V/E/F 14/28/14; p4m) and rank-13
        // trihexagonal δ=60° onto `pic-3-6-3-6` at ratio exactly 1 (24/24
        // over Q(√3); V/E/F 12/24/12; p6m) — per the M175/M380 precedent a
        // δ reading that resolves onto a registered tiling owes no card.
        // Next genuinely un-landed envelope candidate: rank 21
        // (truncated-hexagonal δ=60°, score 27.7).
        "hankin-4-8-8-rosette" => hankin_greedy("4.8.8", "θK 67.5°", &[]),
        "hankin-4-6-12" => hankin_greedy("4.6.12", "θK 60°", &[]),
        "hankin-hex-two-point" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Kaplan two-point"),
            base_tiling: Some("6.6.6"),
            contact_angle: Some("θK 45°, δ = 1/2"),
            ..TilingClass::EMPTY
        },
        "hankin-square-two-point" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Kaplan two-point"),
            base_tiling: Some("4.4.4.4"),
            contact_angle: Some("θK 45°, δ = 1/2"),
            ..TilingClass::EMPTY
        },
        "hankin-4-8-8-rosette-transform" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("rosette transform + Hankin inference"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θK 45°"),
            ..TilingClass::EMPTY
        },
        "hankin-3-6-3-6" => hankin_greedy("3.6.3.6", "θK 60°", &["{6/2}"]),
        "hankin-3-4-6-4" => hankin_greedy("3.4.6.4", "θK 60°", &["{6/2}"]),
        "hankin-3-3-3-4-4" => hankin_greedy("3.3.3.4.4", "θK 60°", &[]),
        "hankin-3-3-4-3-4" => hankin_greedy("3.3.4.3.4", "θK 60°", &[]),
        "hankin-3-12-12" => hankin_greedy("3.12.12", "θK 45°", &[]),
        // θ-field cards (avenue B): the greedy engine at a per-class
        // contact angle over a coloring of the 6³ substrate — the
        // method is still greedy inference, one angle per hexagon class.
        "ah-3col-45-60-67p5" => hankin_greedy(
            "6.6.6",
            "θK triple editable 0..90 (7.5° grid), defaults 45°/60°/67.5°, δ = 0",
            &["{6/2}"],
        ),
        "ah-col-45-60" => hankin_greedy(
            "6.6.6",
            "θK pair editable 0..90 (5° grid), defaults 45°/60°, δ = 0",
            &["{6/2}"],
        ),
        "hankin-4-8-8-motifs" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Kaplan §3.5 motif library"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θE 22.5° s 3; extended 67.5° s 2"),
            ..TilingClass::EMPTY
        },
        "hankin-hex-motifs" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Kaplan §3.5 motif library"),
            base_tiling: Some("6.6.6"),
            contact_angle: Some("θE 30° s 2; extended 60° s 1"),
            ..TilingClass::EMPTY
        },
        "ah-col-35-60" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (two-angle column alternation)"),
            base_tiling: Some("6.6.6"),
            contact_angle: Some("θK pair editable 0..90 (5° grid), defaults 35°/60°, δ = 0"),
            ..TilingClass::EMPTY
        },
        "ah-check-45-60" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (tricolor two-tone checkerboard)"),
            base_tiling: Some("6.6.6"),
            contact_angle: Some("θK island/ring editable 0..90 (5° grid), defaults 45°/60°, δ = 0 (tricolor two-tone)"),
            ..TilingClass::EMPTY
        },
        "ah-hsq-60-60" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (hexagon + complementary square)"),
            base_tiling: Some("6.6.6"),
            contact_angle: Some("θK hexagon/square editable 0..90 (5° grid), defaults 60°/60°, δ = 0"),
            ..TilingClass::EMPTY
        },
        "ah-oct-50-70" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (octagon checkerboard, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θa/θb editable 48..57 / 68..72 (1° grid, measured closing corridor, narrowed 2026-12-16), defaults 50°/70° by class, δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-oct-k70" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (orthogonal octagon grid, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θK editable 70..80 (θe = 90° − θK), default θK 70° = θe 20°, δ = 0 (extended rays, Kaplan register)"),
            ..TilingClass::EMPTY
        },
        "ah-oct-25" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (orthogonal octagon grid, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θ editable 25..85 (5° grid), default θ 25°, δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-oct-col-50-70" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (octagon column pairs, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θe_a/θe_b editable 48..57 / 68..72 (1° grid, measured closing corridor, narrowed 2026-12-16), defaults 50°/70° (θK = 90° − θe); δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-oct-sp-cb-50-70" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (spaced octagon checkerboard, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θe 50°/70° by class (θK 40°/20° = 90° − θe); δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-oct-sp-tri-50-70-50p0001" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (spaced octagon tricolor kernel, extended rays)"),
            base_tiling: Some("4.8.8"),
            contact_angle: Some("θe 50°/70°/50.0001° by class (θK 40°/20°/39.9999° = 90° − θe); δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-5" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon substrate, interior-gated extended rays)"),
            base_tiling: Some("3.12.12"),
            contact_angle: Some("θ editable 0.5..90 (0.5° grid, measured interior-gate corridor; sole refusal at 60.0), default 5°, δ = 0 (extended rays, interior gate; θK = 85°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-b-5" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon substrate, interior-gated extended rays)"),
            base_tiling: Some("4.6.12"),
            contact_angle: Some("θe 5°, δ = 0 (extended rays, interior gate; θK = 85°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-25-45" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon parity supercell, two classes)"),
            base_tiling: Some("3.12.12"),
            contact_angle: Some("θe 25°/45° by parity class, δ = 0 (extended rays, interior gate; θK = 65°/45°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-b-25-45" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon parity supercell, two classes)"),
            base_tiling: Some("4.6.12"),
            contact_angle: Some("θe 25°/45° by parity class, δ = 0 (extended rays, interior gate; θK = 65°/45°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-tri-25-45-65" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon tricolor supercell, three classes)"),
            base_tiling: Some("3.12.12"),
            contact_angle: Some("θe 25°/45°/65° by tricolor class, δ = 0 (extended rays, interior gate; θK = 65°/45°/25°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-b-tri-20-30-45" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (dodecagon tricolor supercell, three classes)"),
            base_tiling: Some("4.6.12"),
            contact_angle: Some("θe 20°/30°/45° by tricolor class, δ = 0 (extended rays, interior gate; θK = 70°/60°/45°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-45" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (truncated-hexagonal 3.12.12 dodecagon substrate, extended rays)"),
            base_tiling: Some("3.12.12"),
            contact_angle: Some("θ editable 16..85 (1° grid, sole refusal at 60.0), default 45°, δ = 0 (extended rays; θK = 45°)"),
            ..TilingClass::EMPTY
        },
        "ah-dod-b-45" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (great-rhombitrihexagonal 4.6.12 dodecagon substrate, extended rays)"),
            base_tiling: Some("4.6.12"),
            contact_angle: Some("θ editable 16..50 (1° grid), default 45°, δ = 0 (extended rays; θK = 45°)"),
            ..TilingClass::EMPTY
        },
        "ah-dec-72" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (girih decagon 10.6.10 substrate, extended rays)"),
            base_tiling: Some("10.6.10"),
            contact_angle: Some("θ editable 20..85 (1° grid, sole refusal at 36.0), default 72°, δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-dec-20-72" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (girih decagon checkerboard, extended rays)"),
            base_tiling: Some("10.6.10"),
            contact_angle: Some("θe pair editable 20..85 (1° grid, asymmetric closing corridor), defaults 20°/72° by class (θK 70°/18°), δ = 0 (extended rays)"),
            ..TilingClass::EMPTY
        },
        "ah-dec-k75" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Hankin θ-field (girih decagon grid, extended rays)"),
            base_tiling: Some("10.6.10"),
            contact_angle: Some("θK editable 75..85 (2.5° grid), default θK 75° = θe 15°, δ = 0 (extended rays, Kaplan register)"),
            ..TilingClass::EMPTY
        },
        "khatam-girih" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("girih decomposition"),
            star_type: Some("{8/3}"),
            tile_set: Some("kissing khatam star-and-cross"),
            ..TilingClass::EMPTY
        },
        "dodecagon-hexagram-honeycomb" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("medallion composition on a periodic net (24d)"),
            base_tiling: Some("6.6.6"),
            star_type: Some("{6/2}"),
            tile_set: Some("dodecagon + hexagram + interstice hexagon"),
            ..TilingClass::EMPTY
        },
        "najm-63-2e-0-3e-ac" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Najm template"),
            base_tiling: Some("[6,3]; 2e, 0, 3e (AC)"),
            tile_set: Some("dodecagon + enneagon substrate"),
            ..TilingClass::EMPTY
        },
        "najm-63-motifs" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Kaplan §3.5 motif library"),
            base_tiling: Some("[6,3]; 2e, 0, 3e (AC)"),
            contact_angle: Some("rosette θE 15° s 3; star θE 35° s 2"),
            tile_set: Some("dodecagon + enneagon substrate"),
            ..TilingClass::EMPTY
        },
        "najm-44-3e-0-0-a" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Najm template"),
            base_tiling: Some("[4,4]; 3e, 0, 0 (A)"),
            tile_set: Some("dodecagon + concave 4-point stars"),
            ..TilingClass::EMPTY
        },
        "najm-44-2e-0-3e-ac" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Najm template"),
            base_tiling: Some("[4,4]; 2e, 0, 3e (AC)"),
            tile_set: Some("octagon + dodecagon + concave hexagon fillers"),
            ..TilingClass::EMPTY
        },
        "najm-63-3v-0-3e-ac" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("Najm template"),
            base_tiling: Some("[6,3]; 3v, 0, 3e (AC)"),
            tile_set: Some("18-gon + enneagon + concave octagon fillers"),
            ..TilingClass::EMPTY
        },
        "hexagram" => TilingClass {
            // The name and description already carry "{6/2}"; the
            // schema adds nothing here and the card falls back to its
            // description fragment.
            families: &[FAMILY_ISLAMIC],
            ..TilingClass::EMPTY
        },
        // SURVEY §22 residual, Fig. 3.42b — the rosette transform of the
        // 5-D lattice (Penrose P3). A girih-quasiperiodic-pattern card:
        // the substrate is the P3 rhomb tiling, the decoration is
        // Kaplan's rule-2 bisector map per rhomb. The card is group-less
        // (aperiodic), so the tess-tui invariant that a group-less card
        // names its translational character is satisfied by naming it
        // "quasiperiodic" (the girih-quasiperiodic precedent).
        "rosette-transform-penrose" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("rosette transform (Kaplan §3.8, rule 2)"),
            point_order: Some(5),
            translational: Some("quasiperiodic"),
            source: Some("Kaplan"),
            year: Some("2010"),
            base_tiling: Some("Penrose P3 (5-D lattice)"),
            inflation: Some("φ (substrate)"),
            ..TilingClass::EMPTY
        },
        // SURVEY §22 residual, Fig. 3.42d — the rosette transform of the
        // 4-D lattice (Ammann–Beenker A5). The sibling of the card above:
        // same Kaplan rule-2 decoration, different substrate shape set
        // (unit square + 45° rhombus, inflation 1+√2), and the identical
        // `method` string so the tess-gui `islamic_section_key` routes it
        // to the same section as its sibling.
        "rosette-transform-ammann-beenker" => TilingClass {
            families: &[FAMILY_ISLAMIC, FAMILY_QUASIPERIODIC],
            method: Some("rosette transform (Kaplan §3.8, rule 2)"),
            point_order: Some(8),
            translational: Some("quasiperiodic"),
            source: Some("Kaplan"),
            year: Some("2010"),
            base_tiling: Some("Ammann-Beenker (A5) (4-D lattice)"),
            inflation: Some("1+√2 (substrate)"),
            ..TilingClass::EMPTY
        },
        // Kaplan §3.8 rosette map on the periodic trihexagonal
        // (3.6.3.6) substrate — the periodic sibling of the two cards
        // above. Both rules fire on this substrate (hexagon → rule 1,
        // triangles → rule 2), so the method string carries no rule
        // suffix; `islamic_section_key` matches no §3 Hankin arm on it
        // and routes it (like its siblings) to the §1 Classic bucket.
        // Experimental-primary staging (M371 lane): the Islamic family
        // claim is unchanged.
        "rosette-transform-trihexagonal" => TilingClass {
            families: &[FAMILY_ISLAMIC],
            method: Some("rosette transform (Kaplan §3.8)"),
            base_tiling: Some("3.6.3.6"),
            ..TilingClass::EMPTY
        },
        // Spaced-grid Hankin gap-grid cards (16 Experimental-primary,
        // Islamic-family cards; all route to the §3 Hankin constructions
        // section via the "Hankin greedy inference" method). Each is a
        // class-b creative composition using the additive outward-only
        // gap-grid entry, unproven pending visual evaluation.
        "hankin-hex-gap-grid" => hankin_greedy("6.6.6 (spaced, gap 1)", "θe 45°, δ = 0.25 cross", &[]),
        "hankin-hex-gap-grid-d0-g1" => hankin_greedy("6.6.6 (spaced, gap 1)", "θe 57.526341°, δ = 0", &[]),
        // The three P1 placeholder cards: the Experimental staging tab
        // hides a P1 group as the nonperiodic placeholder (browse.rs
        // card_meta_with), so their symmetry line states the periodic
        // translational character instead of rendering empty.
        "hankin-hex-gap-grid-g1p5-d0p45-cross" => TilingClass {
            translational: Some("periodic"),
            ..hankin_greedy("6.6.6 (spaced, gap 1.5)", "θe 56.970432°, δ = 0.45 cross", &[])
        },
        "hankin-dod-gap-grid" => hankin_greedy("12-gon (spaced, triangular, gap 0.6)", "θe 45°, δ = 0", &[]),
        "hankin-dod-gap-grid-sq" => hankin_greedy("12-gon (spaced, square, gap 0.6)", "θe 45°, δ = 0", &[]),
        "hankin-dod-gap-grid-tri-g1" => TilingClass {
            translational: Some("periodic"),
            ..hankin_greedy("12-gon (spaced, triangular, gap 1)", "θe 51.638034°, δ = 0", &[])
        },
        "hankin-dod-gap-grid-centred" => hankin_greedy("12-gon (spaced, centred-square, vertex gap 0.6)", "θe 40°, δ = 0", &[]),
        "hankin-oct-gap-grid" => hankin_greedy("4.8.8 octagon grid (spaced, gap 0.25)", "θe 45°, δ = 0", &[]),
        "hankin-oct-gap-grid-g1" => TilingClass {
            translational: Some("periodic"),
            ..hankin_greedy("4.8.8 octagon grid (spaced, gap 1)", "θe 45°, δ = 0", &[])
        },
        "hankin-hex-oriented-gap-grid" => hankin_greedy("6.6.6 (spaced, φ 20°)", "θe 61.2°, δ = 0", &[]),
        "hankin-hex-oriented-gap-grid-phi25" => hankin_greedy("6.6.6 (spaced, φ 25°)", "θe 60.3°, δ = 0", &[]),
        "hankin-hex-oriented-gap-grid-phi30-cross" => hankin_greedy("6.6.6 (spaced, φ 30°)", "θe 39°, δ = 0.25 cross", &[]),
        "hankin-hex-uniform-gap-grid" => hankin_greedy("6.6.6 (spaced, gap 0.5)", "θe 45°, δ = 0", &[]),
        "hankin-oct-uniform-gap-grid" => hankin_greedy("4.8.8 octagon grid (spaced, gap 0.5)", "θe 45°, δ = 0", &[]),
        "hankin-dodec-tri-uniform-gap-grid" => hankin_greedy("12-gon (spaced, triangular, gap 0.5)", "θe 45°, δ = 0", &[]),
        "hankin-dodec-sq-uniform-gap-grid" => hankin_greedy("12-gon (spaced, square, gap 0.5)", "θe 45°, δ = 0", &[]),
        _ => return None,
    })
}

/// The family's lattice-culling membership and order: the ids of the
/// [`TILINGS`] rows that carry a `LatticeTiling` table (56 — the roster
/// is feature-invariant: the two gated rosette rows are outside it), in
/// the order the pre-X1 `lattice_tilings()` listed them.
///
/// Why a hand-pinned order list rather than the pentagons/arrangements
/// `LATTICE_EXCLUDED` or the uniform/pavers filter-over-`TILINGS`
/// shape: this family's lattice subset is neither a simple exclusion
/// nor in register order — the non-table members carry no lattice
/// table: the 14 direct unit-struct cards — among them the
/// two feature-gated T-9 rosette cards — and the fifteen [`ah_param`]
/// θ-field cards (the five wave-1 cards plus the ten wave-2
/// consolidations), whose generate delegates to a temporary
/// `LatticeTiling` (coverage proven in the field kits); two labels
/// differ from their ids (`girih`, `girih-sc`); and the historical
/// order is section-grouped (girih block, pic block, khatam/dodecagon,
/// the §3 hankin run, the ah field cards, the §4 najm block). The label
/// is the message key the shared `lattice_culling_tests` battery uses —
/// preserved byte-for-byte. The census test pins this list against
/// [`TILINGS`] in both directions (no stale id, no duplicate, strict
/// subset, and every `Built::Lattice` row present), so it cannot go
/// stale silently. Only the test-side consumers (the lattice-culling
/// entries and the census pin) read it — the `allow(dead_code)` keeps
/// the 0-warning bar outside `cfg(test)` (the pentagons/arrangements
/// `LATTICE_EXCLUDED` precedent).
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const LATTICE_ORDER: &[&str] = &[
    "girih-shesh-band",
    "girih-bowtie",
    "girih-decagon",
    "girih-pentagon",
    "girih-rhombus",
    "girih-star-cross",
    "girih-w85",
    "pic-4-8-8",
    "pic-3-6-3-6",
    "pic-3-12-12",
    "pic-4-8-8-90",
    "pic-3-6-3-6-90",
    "pic-square-45",
    "khatam-girih",
    "dodecagon-hexagram-honeycomb",
    "hankin-4-8-8-rosette",
    "hankin-4-6-12",
    "hankin-hex-two-point",
    "hankin-3-12-12",
    "hankin-square-two-point",
    "hankin-4-8-8-rosette-transform",
    "hankin-3-6-3-6",
    "hankin-3-4-6-4",
    "hankin-3-3-3-4-4",
    "hankin-3-3-4-3-4",
    "hankin-4-8-8-motifs",
    "hankin-hex-motifs",
    "najm-63-motifs",
    "najm-63-2e-0-3e-ac",
    "najm-44-3e-0-0-a",
    "najm-44-2e-0-3e-ac",
    "najm-63-3v-0-3e-ac",
    "ah-oct-sp-cb-50-70",
    "ah-oct-sp-tri-50-70-50p0001",
    "ah-dod-b-5",
    "ah-dod-25-45",
    "ah-dod-b-25-45",
    "ah-dod-tri-25-45-65",
    "ah-dod-b-tri-20-30-45",
    "rosette-transform-trihexagonal",
    "hankin-hex-gap-grid",
    "hankin-hex-gap-grid-d0-g1",
    "hankin-hex-gap-grid-g1p5-d0p45-cross",
    "hankin-dod-gap-grid",
    "hankin-dod-gap-grid-sq",
    "hankin-dod-gap-grid-tri-g1",
    "hankin-dod-gap-grid-centred",
    "hankin-oct-gap-grid",
    "hankin-oct-gap-grid-g1",
    "hankin-hex-oriented-gap-grid",
    "hankin-hex-oriented-gap-grid-phi25",
    "hankin-hex-oriented-gap-grid-phi30-cross",
    "hankin-hex-uniform-gap-grid",
    "hankin-oct-uniform-gap-grid",
    "hankin-dodec-tri-uniform-gap-grid",
    "hankin-dodec-sq-uniform-gap-grid",
];

/// This family's entries for the global lattice-culling cross-check
/// (`lattice_culling_tests` in `lib.rs`), derived from [`TILINGS`]
/// (columns 1 and 2) in [`LATTICE_ORDER`] order — labels and
/// constructors come from the table; only membership/order is pinned
/// above (see the [`LATTICE_ORDER`] doc for why this family cannot use
/// the simpler patterns).
#[cfg(test)]
pub(crate) fn lattice_tilings() -> Vec<(&'static str, LatticeTiling)> {
    LATTICE_ORDER
        .iter()
        .map(|id| {
            let (_, label, make) = *TILINGS
                .iter()
                .find(|(t, _, _)| *t == *id)
                .unwrap_or_else(|| panic!("islamic lattice order carries unknown id {id}"));
            match make() {
                Built::Lattice(t) => (label, t),
                _ => unreachable!(
                    "id {id} carries no lattice table but is listed in LATTICE_ORDER"
                ),
            }
        })
        .collect()
}

#[cfg(test)]
mod census {
    use super::*;
    use std::collections::BTreeSet;

    /// The family's registry ids, by construction also its
    /// classification arm ids, derived from [`TILINGS`] column 0 (one
    /// source of truth). Only the count below is hand-edited: update it
    /// alongside any membership change. This test fails on drift in
    /// either direction — a tiling registered but not classified, or
    /// classified but not registered — and on a duplicated table id.
    ///
    /// The hand-written IDS this replaces listed the ids in a historical
    /// classification-arm-like order — neither register order nor
    /// lattice order; the census only ever consumed IDS as a set
    /// (membership) plus an arm-existence loop, never in order, so
    /// deriving it in register order changes nothing observable (the
    /// pavers M353 / arrangements M356 precedent).
    #[test]
    fn family_census_matches() {
        let r = register(Registry::new());
        // T-9: rosette-transform-penrose and rosette-transform-ammann-
        // beenker register only with quasiperiodic on (cross-family
        // substrate coupling), so the census count tracks the feature
        // pair; under default features (quasiperiodic on) this is 85
        // (the ungated rosette-transform-trihexagonal and
        // zellij-vcvc-filler-patch cards count in both configurations).
        #[cfg(feature = "quasiperiodic")]
        const EXPECTED_LEN: usize = 85;
        #[cfg(not(feature = "quasiperiodic"))]
        const EXPECTED_LEN: usize = 83;
        assert_eq!(
            r.len(),
            EXPECTED_LEN,
            "islamic family census — update when adding a tiling to this family"
        );
        let ids: Vec<&str> = TILINGS.iter().map(|(id, _, _)| *id).collect();
        assert_eq!(
            r.len(),
            ids.len(),
            "islamic family census: register() len vs TILINGS len"
        );
        let have: BTreeSet<&str> = r.iter().map(|t| t.id()).collect();
        let want: BTreeSet<&str> = ids.iter().copied().collect();
        assert_eq!(
            have, want,
            "islamic family membership drift: register() vs TILINGS"
        );
        assert_eq!(
            want.len(),
            ids.len(),
            "islamic family census: TILINGS carries a duplicated id"
        );
        for id in &ids {
            assert!(
                classification(id).is_some(),
                "{id} has no classification arm in this family"
            );
        }
        // The lattice subset is a historical-order selection, not an
        // exclusion list (see the LATTICE_ORDER doc), so these guards
        // pin it against TILINGS in both directions: no stale id, no
        // duplicate, strict subset, and every Built::Lattice row present
        // (arrangements' LATTICE_EXCLUDED guards, adapted).
        for id in LATTICE_ORDER {
            assert!(
                want.contains(id),
                "islamic census: LATTICE_ORDER carries stale id {id} (not a TILINGS id)"
            );
        }
        let lattice_ids: BTreeSet<&str> = LATTICE_ORDER.iter().copied().collect();
        assert_eq!(
            lattice_ids.len(),
            LATTICE_ORDER.len(),
            "islamic census: LATTICE_ORDER carries a duplicated id"
        );
        assert!(
            LATTICE_ORDER.len() < ids.len(),
            "islamic census: LATTICE_ORDER must be a strict subset of the TILINGS ids"
        );
        // Both directions over the table itself: a row whose constructor
        // yields a LatticeTiling must be in LATTICE_ORDER (and vice
        // versa — the stale check above), so the lattice battery can
        // never silently lose or gain an entry.
        for (id, _, make) in TILINGS {
            let is_lattice = matches!(make(), Built::Lattice(_));
            assert_eq!(
                is_lattice,
                LATTICE_ORDER.contains(id),
                "islamic census: {id} lattice-table membership disagrees between TILINGS and LATTICE_ORDER"
            );
        }
    }
}

#[cfg(test)]
mod zellige_tests {
    use crate::tests::{check_coverage, check_covers, check_det, check_rotated};
    use crate::zellige;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tiling};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn star_cross_covers_region() {
        check_covers(
            &zellige::StarCrossTiling,
            "{8/3}",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn star_cross_rotated_scaled() {
        check_rotated(
            &zellige::StarCrossTiling,
            "{8/3}(rot22.5,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            22.5,
        );
    }

    #[test]
    fn star_cross_deterministic() {
        check_det(
            &zellige::StarCrossTiling,
            "{8/3}",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    /// The star-radius parameter must produce a valid, gap-free tiling at
    /// the kissing default AND at gapped radii (the cross grows from a
    /// 16-gon to a 20-gon as the gap opens).
    #[test]
    fn star_cross_gap_family() {
        let t = zellige::StarCrossTiling;
        for radius in [0.45_f64, 0.3, 0.15] {
            let mut p = ParamSet::default_for(t.params());
            p.set(
                zellige::STAR_RADIUS_ID,
                tess_core::params::ParamValue::Float(radius),
            );
            check_coverage(
                &t,
                &format!("{{8/3}}(r={radius})"),
                &p,
                BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
            );
        }
    }

    /// Review A4 asked which polygram the shipped star actually is: the
    /// classic star-and-cross is sometimes drawn as the `{8/2}` compound
    /// of two overlaid squares. The emitted star answers the question
    /// directly, and the discriminator is the density: for `{8/n}` the
    /// outline joins tip `i` to tip `i + n`, so in a `{8/3}` star the
    /// notch between two consecutive tips is the crossing of the skip-3
    /// chords — the notch lies exactly on the line through tips `i` and
    /// `i + 3`, and measurably off the skip-2 line through `i` and
    /// `i + 2` that the two-square construction would give. Equivalently
    /// (and cross-checked here) the notch/tip radius ratio is
    /// √((2−√2)/2) = 0.541196… for `{8/3}` against cos(π/4)/cos(π/8) =
    /// 0.765368… for the `{8/2}` outline, and the tip apex angle is the
    /// `{8/3}` vertex angle π(8 − 2·3)/8 = 45° (the `{8/2}` compound
    /// closes at 90°). Pinned at the kissing default and at a gapped
    /// radius: the whole one-parameter family keeps the density.
    #[test]
    fn star_cross_star_is_the_8_3_octagram_not_the_8_2_compound() {
        use std::f64::consts::{FRAC_PI_4, PI};

        // Notch/tip radius ratio of the `{8/3}` octagram outline
        // (the crossing of the skip-3 chords): √((2−√2)/2).
        let r83: f64 = ((2.0 - 2.0f64.sqrt()) / 2.0).sqrt(); // 0.541196…
        // Notch/tip radius ratio of the `{8/2}` two-square outline:
        // cos(π/4)/cos(π/8).
        let r82: f64 = (FRAC_PI_4).cos() / (PI / 8.0).cos(); // 0.765368…
        assert!(
            (r83 - 0.5411961001461969).abs() <= 1e-12 && (r82 - 0.7653668647301796).abs() <= 1e-12,
            "the two ratios must be the documented constants"
        );

        let t = zellige::StarCrossTiling;
        for radius in [0.5_f64, 0.3] {
            let mut p = ParamSet::default_for(t.params());
            p.set(
                zellige::STAR_RADIUS_ID,
                tess_core::params::ParamValue::Float(radius),
            );
            let r = t.generate(
                &p,
                &Query {
                    region: BBox::new(v2(-1.5, -1.5), v2(2.5, 2.5)),
                },
            );
            // The star is the 16-gon whose vertex mean lands on the
            // lattice point (0, 0); crosses centre on cell centres.
            let mean = |pts: &Vec<Vec2>| {
                let s: Vec2 = pts.iter().fold(Vec2::new(0.0, 0.0), |a, p| a + *p);
                s * (1.0 / pts.len() as f64)
            };
            let star = r
                .tiles
                .iter()
                .map(|tile| &tile.poly.pts)
                .filter(|pts| pts.len() == 16)
                .min_by(|a, b| mean(a).length().total_cmp(&mean(b).length()))
                .expect("a 16-gon star centred near the origin")
                .clone();

            let c = mean(&star);
            let rad = |q: Vec2| (q - c).length();
            let rmax = star.iter().map(|q| rad(*q)).fold(f64::MIN, f64::max);
            let rmin = star.iter().map(|q| rad(*q)).fold(f64::MAX, f64::min);
            let tips: Vec<Vec2> = star
                .iter()
                .copied()
                .filter(|q| rad(*q) > (rmax + rmin) / 2.0)
                .collect();
            let notches: Vec<Vec2> = star
                .iter()
                .copied()
                .filter(|q| rad(*q) <= (rmax + rmin) / 2.0)
                .collect();
            assert_eq!(tips.len(), 8, "r={radius}: star must have 8 tips");
            assert_eq!(notches.len(), 8, "r={radius}: star must have 8 notches");
            assert!(
                (rmax - radius).abs() <= 1e-12,
                "r={radius}: tip radius {rmax} != the star_radius parameter"
            );

            // The radius-ratio form of the same discriminator.
            let ratio = rmin / rmax;
            assert!(
                (ratio - r83).abs() <= 1e-12,
                "r={radius}: notch/tip ratio {ratio} is not the {{8/3}} crossing ratio {r83}"
            );
            assert!(
                (ratio - r82).abs() > 0.2,
                "r={radius}: notch/tip ratio {ratio} would be the {{8/2}} two-square outline"
            );

            // Density test, index-free: every notch is the crossing of
            // two skip-3 chords (perpendicular distance 0 from a tip→tip+3
            // segment), while the nearest skip-2 chord (the two-square
            // rule) stays a macroscopic distance away.
            let line_dist = |a: Vec2, b: Vec2, q: Vec2| -> f64 {
                let e = b - a;
                let s = (q - a).dot(e) / e.dot(e);
                if s < -0.01 || s > 1.01 {
                    return f64::INFINITY;
                }
                e.cross(q - a).abs() / e.length()
            };
            for (k, notch) in notches.iter().enumerate() {
                let d3 = (0..8)
                    .map(|i| line_dist(tips[i], tips[(i + 3) % 8], *notch))
                    .fold(f64::INFINITY, f64::min);
                let d2 = (0..8)
                    .map(|i| line_dist(tips[i], tips[(i + 2) % 8], *notch))
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    d3 <= 1e-12 * radius.max(1.0),
                    "r={radius}: notch {k} is off every skip-3 chord by {d3} — not {{8/3}}"
                );
                assert!(
                    d2 >= 0.1 * radius,
                    "r={radius}: notch {k} sits on a skip-2 chord (d2 = {d2}) — that is {{8/2}}"
                );
            }

            // Apex test: the angle of each tip between its two adjacent
            // notches is the {8/3} vertex angle π(8 − 2·3)/8 = π/4.
            for (k, &tip) in tips.iter().enumerate() {
                let mut ordered = notches.clone();
                ordered.sort_by(|p, q| {
                    ((*p - tip).length()).total_cmp(&(*q - tip).length())
                });
                let ds: Vec<f64> = ordered.iter().map(|n| (*n - tip).length()).collect();
                let (a, b) = (ordered[0] - tip, ordered[1] - tip);
                let apex = (a.dot(b) / (a.length() * b.length())).clamp(-1.0, 1.0).acos();
                assert!(
                    (apex - FRAC_PI_4).abs() <= 1e-12,
                    "r={radius}: tip {k} apex angle {apex} != π/4 (the {{8/3}} vertex angle)"
                );
                // and the two adjacent notches are the equidistant nearest
                // pair (the star is a regular 8-pointed star).
                assert!(
                    (ds[0] - ds[1]).abs() <= 1e-12 && (ds[1] - ds[2]).abs() > 1e-9,
                    "r={radius}: tip {k} adjacency not the two equidistant notches ({ds:?})"
                );
            }
        }
    }
}

#[cfg(test)]
mod hexagram_tests {
    use crate::tests::{check_coverage, check_covers, check_det, check_rotated};
    use crate::hexagram;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::{Query, Tiling};

    /// √3 (a local const: `std::f64::consts::SQRT_3` is unstable in
    /// this toolchain — the `more_float_constants` gate).
    const SQRT_3: f64 = 1.7320508075688773;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn hexagram_covers_region() {
        check_covers(
            &hexagram::HexagramTiling,
            "hexagram",
            BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
        );
    }

    #[test]
    fn hexagram_rotated_scaled() {
        check_rotated(
            &hexagram::HexagramTiling,
            "hexagram(rot22.5,scale0.7)",
            BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)),
            0.7,
            22.5,
        );
    }

    #[test]
    fn hexagram_deterministic() {
        check_det(
            &hexagram::HexagramTiling,
            "hexagram",
            BBox::new(v2(-3.0, -3.0), v2(10.0, 10.0)),
        );
    }

    /// The star tip radius parameter must produce a valid, gap-free
    /// tiling at the kissing default, at the critical T = 1/3 (tips
    /// land on the Voronoi-vertex ring), at gapped radii, and at the
    /// wide-gap floor.
    #[test]
    fn hexagram_gap_family() {
        let t = hexagram::HexagramTiling;
        for radius in [0.5_f64, 1.0 / 3.0, 0.45, 0.3, 0.15] {
            let mut p = ParamSet::default_for(t.params());
            p.set(hexagram::STAR_RADIUS_ID, ParamValue::Float(radius));
            check_coverage(
                &t,
                &format!("hexagram(r={radius})"),
                &p,
                BBox::new(v2(-4.0, -3.0), v2(14.0, 12.0)),
            );
        }
    }

    /// p6m generator probe on the generated output: for each generator
    /// (60-degree about a star center, 120-degree about the two
    /// hexagon centers C1, C2, mirror y -> -y, mirror in the a2 line),
    /// the exact image of every interior emitted star must equal an
    /// emitted star as a vertex set. "Interior" means centroid in
    /// [-8, 8]^2 — the image of every interior lattice point stays
    /// well inside the 16x16 view, so its image star is always
    /// emitted, even though it may itself sit outside the interior
    /// box (e.g. rot60 of P(3,9) = (-3, 10.4)); the lookup therefore
    /// runs over ALL emitted stars. The per-cell emission is not
    /// generator-invariant as a tile set (a generator maps the cell
    /// basis {a1,a2} to a skewed GL(2,Z) basis), but the interstice
    /// is the complement of the star layer, so preserving the star
    /// layer setwise preserves the whole tiling.
    #[test]
    fn hexagram_group_symmetry() {
        fn rot60(v: Vec2) -> Vec2 {
            // 60-degree rotation: [[1/2, -sqrt3/2], [sqrt3/2, 1/2]]
            v2(0.5 * v.x - 0.5 * SQRT_3 * v.y, 0.5 * SQRT_3 * v.x + 0.5 * v.y)
        }
        fn rot120(v: Vec2) -> Vec2 {
            // 120-degree rotation: [[-1/2, -sqrt3/2], [sqrt3/2, -1/2]]
            v2(-0.5 * v.x - 0.5 * SQRT_3 * v.y, 0.5 * SQRT_3 * v.x - 0.5 * v.y)
        }

        for radius in [0.5_f64, 0.3] {
            let tiling = hexagram::HexagramTiling;
            let mut p = ParamSet::default_for(tiling.params());
            p.set(hexagram::STAR_RADIUS_ID, ParamValue::Float(radius));
            let region = BBox::new(v2(-16.0, -16.0), v2(16.0, 16.0));
            let r = tiling.generate(&p, &Query { region });
            assert!(
                r.message.is_none(),
                "hexagram(r={radius}): {msg}",
                msg = r.message.unwrap_or("")
            );

            let centroid = |pts: &[Vec2]| {
                let c = pts.iter().fold(Vec2::ZERO, |acc, v| acc + *v);
                c / pts.len() as f64
            };
            // All emitted stars (proto 1), with centroids; the probe
            // runs over the interior subset (centroid in [±8]²) but
            // matches images against every emitted star.
            let stars: Vec<Vec<Vec2>> = r
                .tiles
                .iter()
                .filter(|tl| tl.proto == 1)
                .map(|tl| tl.poly.pts.clone())
                .collect();
            let centroids: Vec<Vec2> = stars.iter().map(|pts| centroid(pts)).collect();
            let interior: Vec<usize> = centroids
                .iter()
                .enumerate()
                .filter(|(_, c)| c.x.abs() < 8.0 && c.y.abs() < 8.0)
                .map(|(i, _)| i)
                .collect();
            assert!(!interior.is_empty(), "hexagram(r={radius}): no interior stars");

            let gens: [Box<dyn Fn(Vec2) -> Vec2>; 5] = [
                Box::new(rot60),
                Box::new(move |v: Vec2| {
                    let c1 = v2(0.5, SQRT_3 / 6.0);
                    c1 + rot120(v - c1)
                }),
                Box::new(move |v: Vec2| {
                    let c2 = v2(1.0, SQRT_3 / 3.0);
                    c2 + rot120(v - c2)
                }),
                Box::new(|v: Vec2| v2(v.x, -v.y)),
                Box::new(|v: Vec2| {
                    // reflection in the a2 line (60-degree axis)
                    v2(
                        -0.5 * v.x + 0.5 * SQRT_3 * v.y,
                        0.5 * SQRT_3 * v.x + 0.5 * v.y,
                    )
                }),
            ];
            for (gi, g) in gens.iter().enumerate() {
                for &si in &interior {
                    let s = &stars[si];
                    let img: Vec<Vec2> = s.iter().map(|v| g(*v)).collect();
                    let ic = centroid(&img);
                    let mut found = false;
                    for (oi, o) in stars.iter().enumerate() {
                        if (centroids[oi] - ic).length() > 1e-6 {
                            continue;
                        }
                        let mut ok = o.len() == img.len();
                        for v in &img {
                            if !o.iter().any(|w| (*v - *w).length() < 1e-9) {
                                ok = false;
                                break;
                            }
                        }
                        assert!(
                            ok,
                            "hexagram(r={radius}): generator {gi} does not map star to an emitted star"
                        );
                        found = true;
                        break;
                    }
                    assert!(
                        found,
                        "hexagram(r={radius}): generator {gi} image star not in emitted set"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod girih_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::girih;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::tiling::{Query, Tiling};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn girih_shesh_band_covers_region() {
        check_covers(
            &girih::girih_shesh_band(),
            "girih-shesh-band",
            BBox::new(v2(-8.0, -6.0), v2(16.0, 14.0)),
        );
    }

    #[test]
    fn girih_shesh_band_rotated_scaled() {
        check_rotated(
            &girih::girih_shesh_band(),
            "girih-shesh-band(rot30,scale0.7)",
            BBox::new(v2(-12.0, -12.0), v2(12.0, 12.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn girih_shesh_band_deterministic() {
        check_det(
            &girih::girih_shesh_band(),
            "girih-shesh-band",
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }

    /// M112: single-tile-per-cell, single orbit — the shipped seed is
    /// the decorative `SeedPattern::Checker` lattice parity, so a
    /// bounded view must show both parities (seeds stay in {0, 1}).
    #[test]
    fn girih_shesh_band_seed_is_decorative_checkerboard() {
        let t = girih::girih_shesh_band();
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region: BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0)) });
        assert!(r.message.is_none(), "{:?}", r.message);
        let mut seen = [false; 2];
        for tile in &r.tiles {
            assert!(tile.seed < 2, "checkerboard seed must stay in {{0, 1}}");
            seen[tile.seed as usize] = true;
        }
        assert!(seen[0] && seen[1], "both lattice-parity classes must appear");
    }
}

#[cfg(test)]
mod girih_sc_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::girih_sc;
    use tess_core::geometry::{BBox, Vec2};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn girih_star_cross_covers_region() {
        check_covers(
            &girih_sc::girih_star_cross(),
            "girih-star-cross",
            BBox::new(v2(-30.0, -35.0), v2(85.0, 55.0)),
        );
    }

    #[test]
    fn girih_star_cross_rotated_scaled() {
        check_rotated(
            &girih_sc::girih_star_cross(),
            "girih-star-cross(rot30,scale0.7)",
            BBox::new(v2(-20.0, -20.0), v2(20.0, 20.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn girih_star_cross_deterministic() {
        check_det(
            &girih_sc::girih_star_cross(),
            "girih-star-cross",
            BBox::new(v2(-15.0, -15.0), v2(40.0, 30.0)),
        );
    }
}

#[cfg(test)]
mod khatam_girih_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::khatam_girih;
    use tess_core::geometry::{BBox, Vec2};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn khatam_girih_covers_region() {
        check_covers(
            &khatam_girih::khatam_girih(),
            "khatam-girih",
            BBox::new(v2(-2.5, -1.5), v2(3.5, 2.5)),
        );
    }

    #[test]
    fn khatam_girih_rotated_scaled() {
        check_rotated(
            &khatam_girih::khatam_girih(),
            "khatam-girih(rot30,scale0.7)",
            BBox::new(v2(-3.0, -3.0), v2(3.0, 3.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn khatam_girih_deterministic() {
        check_det(
            &khatam_girih::khatam_girih(),
            "khatam-girih",
            BBox::new(v2(-2.0, -2.0), v2(3.0, 3.0)),
        );
    }
}

#[cfg(test)]
mod girih_qc_tests {
    use crate::tests::{check_coverage, check_deterministic};
    use crate::girih_qc::GirihQuasiperiodicTiling;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Unit scale (the substitution geometry is defined at unit edges).
    fn params1() -> ParamSet {
        let t = GirihQuasiperiodicTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        p
    }

    /// Standard coverage: the depth-2 lineage covers a disk of radius
    /// ≈ 111.3 around the seed decagon, so a ±8 view is comfortably
    /// inside the frozen core.  `check_coverage` verifies culling,
    /// point sampling and exact clipped-area equality (no gaps, no
    /// overlaps).
    #[test]
    fn girih_qc_covers_region() {
        let t = GirihQuasiperiodicTiling;
        check_coverage(
            &t,
            "girih-qc",
            &params1(),
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    /// Seeded coverage generalizes across anchor regions: off-origin
    /// views served at deeper depth (3) are covered exactly too.
    #[test]
    fn girih_qc_covers_distant_views() {
        let t = GirihQuasiperiodicTiling;
        let p = params1();
        for (cx, cy, w, h) in [
            (47.3, -91.2, 20.0, 20.0),
            (-300.0, 220.0, 25.0, 25.0),
            (500.0, 300.0, 25.0, 25.0),
        ] {
            check_coverage(
                &t,
                "girih-qc",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    /// Coverage must survive a non-axis-aligned scale + rotation.
    #[test]
    fn girih_qc_rotated_scaled() {
        let t = GirihQuasiperiodicTiling;
        let mut p = params1();
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(0.7));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(30.0));
        check_coverage(
            &t,
            "girih-qc(rot30,scale0.7)",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn girih_qc_deterministic() {
        let t = GirihQuasiperiodicTiling;
        check_deterministic(
            &t,
            "girih-qc",
            &params1(),
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }
}

#[cfg(test)]
mod andritz_bowtie_hexagon_tests {
    use crate::families::islamic::andritz_bowtie_hexagon::AndritzBowtieHexagonTiling;
    use crate::tests::{check_coverage, check_deterministic};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Unit scale (the walk geometry is defined at unit edges).
    fn params1() -> ParamSet {
        let t = AndritzBowtieHexagonTiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        p
    }

    /// Standard coverage near the origin (the walk fixed point sits at
    /// ≈ (19.56, −5.83); `check_coverage` verifies culling, point
    /// sampling and exact clipped-area equality — no gaps, no overlaps).
    #[test]
    fn andritz_bowtie_hexagon_covers_region() {
        let t = AndritzBowtieHexagonTiling;
        check_coverage(
            &t,
            "andritz-bowtie-hexagon",
            &params1(),
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    /// Coverage generalizes across anchor regions: off-origin views
    /// served at deeper BFS levels are covered exactly too (the sweep
    /// is region-filtered through the σ⁻¹ preimage box chain).
    #[test]
    fn andritz_bowtie_hexagon_covers_distant_views() {
        let t = AndritzBowtieHexagonTiling;
        let p = params1();
        for (cx, cy, w, h) in [(60.0, -30.0, 8.0, 8.0), (150.0, 80.0, 6.0, 6.0)] {
            check_coverage(
                &t,
                "andritz-bowtie-hexagon",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    /// Coverage must survive a non-axis-aligned scale + rotation.
    #[test]
    fn andritz_bowtie_hexagon_rotated_scaled() {
        let t = AndritzBowtieHexagonTiling;
        let mut p = params1();
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(0.7));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(30.0));
        check_coverage(
            &t,
            "andritz-bowtie-hexagon(rot30,scale0.7)",
            &p,
            BBox::new(v2(-8.0, -6.0), v2(8.0, 6.0)),
        );
    }

    #[test]
    fn andritz_bowtie_hexagon_deterministic() {
        let t = AndritzBowtieHexagonTiling;
        check_deterministic(
            &t,
            "andritz-bowtie-hexagon",
            &params1(),
            BBox::new(v2(-10.0, -10.0), v2(10.0, 10.0)),
        );
    }
}

#[cfg(test)]
mod andritz_bowtie_hexagon_10gon_1_tests {
    use crate::families::islamic::andritz_bowtie_hexagon_10gon_1::AndritzBowtieHexagon10gon1Tiling;
    use crate::tests::{check_coverage, check_deterministic};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Unit scale (the walk geometry is defined at unit edges).
    fn params1() -> ParamSet {
        let t = AndritzBowtieHexagon10gon1Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        p
    }

    /// Standard coverage near the walk's fixed point (o ≈ (16.14,
    /// −7.47)); `check_coverage` verifies culling, point sampling and
    /// exact clipped-area equality — no gaps, no overlaps.
    #[test]
    fn andritz_bowtie_hexagon_10gon_1_covers_region() {
        let t = AndritzBowtieHexagon10gon1Tiling;
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-1",
            &params1(),
            BBox::new(v2(8.0, -14.0), v2(24.0, -2.0)),
        );
    }

    /// Coverage generalizes across anchor regions: off-origin views
    /// served at deeper BFS levels are covered exactly too (the sweep
    /// is region-filtered through the σ⁻¹ preimage box chain).
    #[test]
    fn andritz_bowtie_hexagon_10gon_1_covers_distant_views() {
        let t = AndritzBowtieHexagon10gon1Tiling;
        let p = params1();
        for (cx, cy, w, h) in [(70.0, -40.0, 8.0, 8.0), (150.0, 90.0, 6.0, 6.0)] {
            check_coverage(
                &t,
                "andritz-bowtie-hexagon-10gon-1",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    /// Coverage must survive a non-axis-aligned scale + rotation.
    #[test]
    fn andritz_bowtie_hexagon_10gon_1_rotated_scaled() {
        let t = AndritzBowtieHexagon10gon1Tiling;
        let mut p = params1();
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(0.7));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(30.0));
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-1(rot30,scale0.7)",
            &p,
            BBox::new(v2(8.0, -14.0), v2(24.0, -2.0)),
        );
    }

    #[test]
    fn andritz_bowtie_hexagon_10gon_1_deterministic() {
        let t = AndritzBowtieHexagon10gon1Tiling;
        check_deterministic(
            &t,
            "andritz-bowtie-hexagon-10gon-1",
            &params1(),
            BBox::new(v2(6.0, -18.0), v2(26.0, 2.0)),
        );
    }
}

#[cfg(test)]
mod andritz_bowtie_hexagon_10gon_2_tests {
    use crate::families::islamic::andritz_bowtie_hexagon_10gon_2::AndritzBowtieHexagon10gon2Tiling;
    use crate::tests::{check_coverage, check_deterministic};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Unit scale (the walk geometry is defined at unit edges).
    fn params1() -> ParamSet {
        let t = AndritzBowtieHexagon10gon2Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        p
    }

    /// Standard coverage near the walk's fixed point (o ≈ (1.31,
    /// 6.36)); `check_coverage` verifies culling, point sampling and
    /// exact clipped-area equality — no gaps, no overlaps.
    #[test]
    fn andritz_bowtie_hexagon_10gon_2_covers_region() {
        let t = AndritzBowtieHexagon10gon2Tiling;
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-2",
            &params1(),
            BBox::new(v2(-6.0, -1.0), v2(7.0, 12.0)),
        );
    }

    /// Coverage generalizes across anchor regions: off-origin views
    /// served at deeper BFS levels are covered exactly too (the sweep
    /// is region-filtered through the σ⁻¹ preimage box chain).
    #[test]
    fn andritz_bowtie_hexagon_10gon_2_covers_distant_views() {
        let t = AndritzBowtieHexagon10gon2Tiling;
        let p = params1();
        for (cx, cy, w, h) in [(70.0, -40.0, 8.0, 8.0), (150.0, 90.0, 6.0, 6.0)] {
            check_coverage(
                &t,
                "andritz-bowtie-hexagon-10gon-2",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    /// Coverage must survive a non-axis-aligned scale + rotation.
    #[test]
    fn andritz_bowtie_hexagon_10gon_2_rotated_scaled() {
        let t = AndritzBowtieHexagon10gon2Tiling;
        let mut p = params1();
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(0.7));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(30.0));
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-2(rot30,scale0.7)",
            &p,
            BBox::new(v2(-6.0, -1.0), v2(7.0, 12.0)),
        );
    }

    #[test]
    fn andritz_bowtie_hexagon_10gon_2_deterministic() {
        let t = AndritzBowtieHexagon10gon2Tiling;
        check_deterministic(
            &t,
            "andritz-bowtie-hexagon-10gon-2",
            &params1(),
            BBox::new(v2(-9.0, -12.0), v2(12.0, 22.0)),
        );
    }
}

#[cfg(test)]
mod andritz_bowtie_hexagon_10gon_3_tests {
    use crate::families::islamic::andritz_bowtie_hexagon_10gon_3::AndritzBowtieHexagon10gon3Tiling;
    use crate::tests::{check_coverage, check_deterministic};
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::{ParamSet, ParamValue};
    use tess_core::tiling::Tiling;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Unit scale (the walk geometry is defined at unit edges).
    fn params1() -> ParamSet {
        let t = AndritzBowtieHexagon10gon3Tiling;
        let mut p = ParamSet::default_for(t.params());
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(1.0));
        p
    }

    /// Standard coverage near the walk's fixed point (o ≈ (13.71,
    /// −6.88), served at BFS level 1); `check_coverage` verifies
    /// culling, point sampling and exact clipped-area equality — no
    /// gaps, no overlaps.
    #[test]
    fn andritz_bowtie_hexagon_10gon_3_covers_region() {
        let t = AndritzBowtieHexagon10gon3Tiling;
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-3",
            &params1(),
            BBox::new(v2(6.0, -14.0), v2(21.0, 1.0)),
        );
    }

    /// Coverage generalizes across anchor regions: off-origin views
    /// served at deeper BFS levels are covered exactly too (the sweep
    /// is region-filtered through the σ⁻¹ preimage box chain).
    #[test]
    fn andritz_bowtie_hexagon_10gon_3_covers_distant_views() {
        let t = AndritzBowtieHexagon10gon3Tiling;
        let p = params1();
        for (cx, cy, w, h) in [(80.0, 40.0, 8.0, 8.0), (150.0, 90.0, 6.0, 6.0)] {
            check_coverage(
                &t,
                "andritz-bowtie-hexagon-10gon-3",
                &p,
                BBox::new(v2(cx - w, cy - h), v2(cx + w, cy + h)),
            );
        }
    }

    /// Coverage must survive a non-axis-aligned scale + rotation.
    #[test]
    fn andritz_bowtie_hexagon_10gon_3_rotated_scaled() {
        let t = AndritzBowtieHexagon10gon3Tiling;
        let mut p = params1();
        p.set(crate::lattice::SCALE_ID, ParamValue::Float(0.7));
        p.set(crate::lattice::ROTATION_ID, ParamValue::Angle(30.0));
        check_coverage(
            &t,
            "andritz-bowtie-hexagon-10gon-3(rot30,scale0.7)",
            &p,
            BBox::new(v2(6.0, -14.0), v2(21.0, 1.0)),
        );
    }

    #[test]
    fn andritz_bowtie_hexagon_10gon_3_deterministic() {
        let t = AndritzBowtieHexagon10gon3Tiling;
        check_deterministic(
            &t,
            "andritz-bowtie-hexagon-10gon-3",
            &params1(),
            BBox::new(v2(3.0, -17.0), v2(24.0, 4.0)),
        );
    }
}

#[cfg(test)]
mod girih_w85_tests {
    use super::girih_w85::{girih_w85, s3, L, STRAP_W};
    use crate::lattice::LatticeTiling;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn girih_w85_covers_region() {
        check_covers(
            &girih_w85(),
            "girih-w85",
            BBox::new(v2(-120.0, -90.0), v2(560.0, 420.0)),
        );
    }

    #[test]
    fn girih_w85_rotated_scaled() {
        check_rotated(
            &girih_w85(),
            "girih-w85(rot30,scale0.7)",
            BBox::new(v2(-150.0, -120.0), v2(520.0, 400.0)),
            0.7,
            30.0,
        );
    }

    #[test]
    fn girih_w85_deterministic() {
        check_det(
            &girih_w85(),
            "girih-w85",
            BBox::new(v2(-100.0, -100.0), v2(600.0, 400.0)),
        );
    }

    /// Vertex-figure census of the shipped cell: 42 tiles on the hexagonal
    /// lattice with Σ areas = |det| exactly (Q(√3) identity verified in the
    /// spike), the exact star identities, and every interior angle a
    /// multiple of 30°.
    #[test]
    fn girih_w85_unit_structure() {
        let t = girih_w85();
        assert_eq!(t.cells.len(), 42, "42 tiles per primitive cell");
        let mut counts = [0usize; 7];
        for c in &t.cells {
            counts[c.seed as usize] += 1;
        }
        assert_eq!(
            counts, [1, 12, 6, 2, 3, 6, 12],
            "seed census: star 1, kite 12, pentagon 6, triangle 2, rectangle 3, quad 6, ink hexagon 12"
        );
        // Hexagonal lattice: |a2| = L, 60° between, det = L²√3/2.
        assert_eq!(t.lattice[0], Vec2::new(L, 0.0), "a1 = (L, 0)");
        let det = t.lattice[0].cross(t.lattice[1]);
        assert!((det - L * L * s3() / 2.0).abs() < 1e-9, "det = L²√3/2");
        assert!((t.lattice[1].length() - L).abs() < 1e-9, "|a2| = L");
        // Exact area identity: Σ cells == |det| (verified at 0 error in
        // Fraction-Q(√3) arithmetic in the Python spike).
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!(
            (sum - det).abs() < 1e-7,
            "cell areas {sum} must sum to |det| = {det}"
        );
        // Star identities at the origin-centred 24-gon.
        let d = L / 4.0 - STRAP_W / 2.0; // 66.48
        let star = &t.cells[0];
        assert_eq!(star.seed, 0);
        let n = star.poly.len();
        assert_eq!(n, 24, "the 12-pointed star is a 24-gon");
        let edge = d * (1.0 - 1.0 / s3());
        for i in 0..n {
            let p = star.poly.pts[i];
            let q = star.poly.pts[(i + 1) % n];
            let r = (q - p).length();
            assert!((r - edge).abs() < 1e-9, "star edge {r} ≠ d(1−1/√3) = {edge}");
            let want = if i % 2 == 0 { d * 2.0f64.sqrt() } else { 2.0 * d / s3() };
            assert!(
                (p.length() - want).abs() < 1e-9,
                "vertex {i} radius {} ≠ {want}",
                p.length()
            );
        }
        // Every interior angle of every cell is a multiple of 30°.
        for c in &t.cells {
            let k = c.poly.len();
            for i in 0..k {
                let p0 = c.poly.pts[(i + k - 1) % k];
                let p1 = c.poly.pts[i];
                let p2 = c.poly.pts[(i + 1) % k];
                let (e1, e2) = (p1 - p0, p2 - p1);
                let turn = e1.cross(e2).atan2(e1.dot(e2)).to_degrees();
                let interior = 180.0 - turn; // CCW cells: reflex joints give interior > 180
                let u = (interior / 30.0).round();
                assert!(
                    u > 0.0 && u < 12.0 && (interior - 30.0 * u).abs() < 1e-6,
                    "cell angle {interior}° is not a multiple of 30°"
                );
            }
        }
    }

    /// A candidate symmetry acting on world points.
    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Does the transformed image of one table cell equal a table cell
    /// translated by an exact integer lattice combination? (Float version of
    /// the exact-Q(√3) membership test from the spike.)
    fn image_is_a_tile(t: &LatticeTiling, pts: &[Vec2], f: impl Fn(Vec2) -> Vec2) -> bool {
        let det = t.lattice[0].cross(t.lattice[1]);
        for cand in &t.cells {
            let n = cand.poly.len();
            if n != pts.len() {
                continue;
            }
            for sh in 0..n {
                let d = cand.poly.pts[sh] - f(pts[0]);
                let i = d.cross(t.lattice[1]) / det;
                let j = t.lattice[0].cross(d) / det;
                if (i - i.round()).abs() > 1e-6 || (j - j.round()).abs() > 1e-6 {
                    continue;
                }
                let off = t.lattice[0] * i.round() + t.lattice[1] * j.round();
                if (0..n).all(|k| (f(pts[k]) + off - cand.poly.pts[(sh + k) % n]).length() < 1e-7)
                {
                    return true;
                }
            }
        }
        false
    }

    /// Wallpaper group p6, positively and negatively pinned on the exact
    /// table: 6-fold rotations at the star centres (lattice points), 2-fold
    /// rotations at the midpoints of all three lattice-edge classes, 3-fold
    /// rotations at (a1+a2)/3 and 2(a1+a2)/3 — and *no* 30° rotations and
    /// *no* mirrors (the over/under interlace is chiral; Wichmann's *632 is
    /// the motif without the ink partition).
    #[test]
    fn girih_w85_symmetry_is_p6() {
        let t = girih_w85();
        let s = s3() / 2.0;
        let rot = |deg: f64, c: Vec2| {
            let (cc, ss) = match deg {
                30.0 => (s3() / 2.0, 0.5),
                60.0 => (0.5, s),
                120.0 => (-0.5, s),
                180.0 => (-1.0, 0.0),
                _ => unreachable!(),
            };
            move |q: Vec2| {
                let d = q - c;
                v2(c.x + cc * d.x - ss * d.y, c.y + ss * d.x + cc * d.y)
            }
        };
        let mirror = |deg: f64| {
            // reflection in the line through the origin at angle `deg`:
            // matrix [[cos 2a, sin 2a], [sin 2a, −cos 2a]]
            let (cc, ss) = match deg {
                0.0 => (1.0, 0.0),
                30.0 => (0.5, s),
                60.0 => (-0.5, s),
                90.0 => (-1.0, 0.0),
                _ => unreachable!(),
            };
            move |q: Vec2| v2(cc * q.x + ss * q.y, ss * q.x - cc * q.y)
        };
        let a1 = t.lattice[0];
        let a2 = t.lattice[1];
        // Positive generators.
        for (deg, c, label) in [
            (60.0, v2(0.0, 0.0), "rot60 @ star centre (0,0)"),
            (60.0, a1, "rot60 @ star centre a1"),
            (120.0, (a1 + a2) * (1.0 / 3.0), "rot120 @ (a1+a2)/3"),
            (120.0, (a1 + a2) * (2.0 / 3.0), "rot120 @ 2(a1+a2)/3"),
            (180.0, a1 * 0.5, "rot180 @ a1/2"),
            (180.0, a2 * 0.5, "rot180 @ a2/2"),
            (180.0, (a1 + a2) * 0.5, "rot180 @ (a1+a2)/2"),
        ] {
            let f = rot(deg, c);
            for cell in &t.cells {
                assert!(
                    image_is_a_tile(&t, &cell.poly.pts, f),
                    "{label} must preserve the tiling (cell seed {} fails)",
                    cell.seed
                );
            }
        }
        // Negative candidates: 30° rotations and every mirror class fail.
        // (If any mirror existed anywhere, composing with the 6-fold
        // rotations would put one through a star centre in one of the
        // tested axis classes — p6m is the only wallpaper group properly
        // containing p6.)
        let mid = a1 * 0.5;
        let m30mid = {
            let m = mirror(30.0);
            move |q: Vec2| m(q - mid) + mid
        };
        let negatives: Vec<(&str, Isometry)> = vec![
            ("rot30 @ star centre", Box::new(rot(30.0, v2(0.0, 0.0)))),
            ("rot30 @ a1/2", Box::new(rot(30.0, mid))),
            ("mirror 0° @ star", Box::new(mirror(0.0))),
            ("mirror 30° @ star", Box::new(mirror(30.0))),
            ("mirror 60° @ star", Box::new(mirror(60.0))),
            ("mirror 90° @ star", Box::new(mirror(90.0))),
            ("mirror 30° @ a1/2", Box::new(m30mid)),
        ];
        for (label, f) in &negatives {
            let fails = t
                .cells
                .iter()
                .filter(|cell| !image_is_a_tile(&t, &cell.poly.pts, f))
                .count();
            assert!(
                fails > 0,
                "{label} must NOT be a symmetry (a chiral interlace has none)"
            );
        }
    }

    #[test]
    fn girih_w85_symmetry_metadata() {
        let t = girih_w85();
        assert_eq!(t.id, "girih-w85");
        assert_eq!(t.group, WallpaperGroup::P6);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_4_8_8_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_4_8_8::pic_4_8_8;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    const RT2: f64 = core::f64::consts::SQRT_2;
    const A: f64 = 1.0 + RT2;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Is `k` an exact member of the (1/4)·Z[√2] surd grid? Exhaustive
    /// over the table's bounded range; distinct q representatives differ
    /// by √2 ≫ 1e-9, so the decision is exact here.
    fn on_quarter_surd_grid(k: f64) -> bool {
        let k4 = 4.0 * k;
        (-60..=60).any(|q| {
            let p = k4 - q as f64 * RT2;
            (p - p.round()).abs() < 1e-9
        })
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation (integer multiples of the basis vectors). With
    /// all coordinates on the (1/4)·Z[√2] grid the nearest non-lattice
    /// offset is ≥ √2/4 ≈ 0.35, so the 1e-9 tolerance cannot blur a
    /// genuine near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                let (mx, my) = (d.x / A, d.y / A);
                if (mx - mx.round()).abs() > 1e-9 || (my - my.round()).abs() > 1e-9 {
                    continue;
                }
                let shift = v2(mx.round() * A, my.round() * A);
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    #[test]
    fn pic_4_8_8_covers_region() {
        check_covers(
            &pic_4_8_8(),
            "pic-4-8-8",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_4_8_8_rotated_scaled() {
        check_rotated(
            &pic_4_8_8(),
            "pic-4-8-8(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_4_8_8_deterministic() {
        check_det(
            &pic_4_8_8(),
            "pic-4-8-8",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_4_8_8_unit_structure() {
        let t = pic_4_8_8();
        assert_eq!(t.cells.len(), 14);
        let by_seed = |s: u32| t.cells.iter().filter(|c| c.seed == s).count();
        assert_eq!(
            (by_seed(0), by_seed(1), by_seed(2), by_seed(3)),
            (1, 1, 4, 8),
            "orbit census: octagon, small square, 4 houses, 8 star tips"
        );

        // Exact Q(√2) construction: every coordinate is a (1/4)·Z[√2] surd.
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_quarter_surd_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_quarter_surd_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| — exact over Q(√2) (spike):
        // (1+√2) + 1/2 + 4(1/8+√2/4) + 8(1/8) = 3+2√2 = (1+√2)².
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - A * A).abs() < 1e-12);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Octagon (seed 0): regular, side √2/2, centred on the octagon
        // centre (A/2, A/2).
        let oct = t.cells.iter().find(|c| c.seed == 0).unwrap();
        let v = &oct.poly.pts;
        assert_eq!(v.len(), 8);
        for i in 0..v.len() {
            let side = norm(sub(v[(i + 1) % 8], v[i]));
            assert!((side - RT2 / 2.0).abs() < 1e-12, "octagon side {side}");
        }
        let cen = v.iter().fold(Vec2::ZERO, |a, p| a + *p);
        assert!(norm(sub(cen / 8.0, v2(A / 2.0, A / 2.0))) < 1e-12);
        assert!((oct.poly.area() - A).abs() < 1e-12, "octagon area = 1+√2");

        // Small square (seed 1): side √2/2 (the [±√2/4]² khatam centre),
        // centred on the origin.
        let sq = t.cells.iter().find(|c| c.seed == 1).unwrap();
        let v = &sq.poly.pts;
        assert_eq!(v.len(), 4);
        for i in 0..4 {
            let side = norm(sub(v[(i + 1) % 4], v[i]));
            assert!((side - RT2 / 2.0).abs() < 1e-12, "square side {side}");
        }
        assert!((sq.poly.area() - 0.5).abs() < 1e-12, "square area = 1/2");

        // House pentagons (seed 2): area 1/8 + √2/4 each.
        let mut houses = 0;
        for c in t.cells.iter().filter(|c| c.seed == 2) {
            assert_eq!(c.poly.pts.len(), 5);
            assert!((c.poly.area() - (0.125 + RT2 / 4.0)).abs() < 1e-12);
            houses += 1;
        }
        assert_eq!(houses, 4);

        // Star tips (seed 3): isosceles right triangles, legs 1/2, area
        // exactly 1/8 — the octagram arm caps between the two overlaid
        // squares and the substrate walls.
        for c in t.cells.iter().filter(|c| c.seed == 3) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 3);
            assert!((c.poly.area() - 0.125).abs() < 1e-12, "tip area = 1/8");
            let right = (0..3).any(|i| {
                let e1 = sub(v[(i + 1) % 3], v[i]);
                let e2 = sub(v[(i + 2) % 3], v[i]);
                let dot = e1.x * e2.x + e1.y * e2.y;
                let l1 = e1.x * e1.x + e1.y * e1.y;
                let l2 = e2.x * e2.x + e2.y * e2.y;
                dot.abs() < 1e-12 && (l1 - 0.25).abs() < 1e-12 && (l2 - 0.25).abs() < 1e-12
            });
            assert!(right, "the tip is a right isosceles triangle with legs 1/2");
        }

        // Every interior angle is a multiple of 45° (Hankin contacts at
        // δ = 45° produce only 45°, 90° and 135° corners — the spike's
        // census).
        for c in &t.cells {
            let v = &c.poly.pts;
            let n = v.len();
            for i in 0..n {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                let ang = (e1.x * e2.y - e1.y * e2.x)
                    .abs()
                    .atan2(e1.x * e2.x + e1.y * e2.y);
                let k = (ang / std::f64::consts::FRAC_PI_4).round();
                assert!(
                    k >= 1.0 && (ang - k * std::f64::consts::FRAC_PI_4).abs() < 1e-9,
                    "angle {ang} at {:?} is not a multiple of 45°",
                    v[i]
                );
            }
        }
    }

    #[test]
    fn pic_4_8_8_symmetry_is_p4m() {
        let t = pic_4_8_8();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. All
        // matrices are exact integer/reflection maps (no trig).
        let c = v2(A / 2.0, A / 2.0); // octagon centre
        let e1 = v2(A / 2.0, 0.0); // octagon-octagon contact
        let e2 = v2(0.0, A / 2.0); // substrate-edge contact
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot90 @ substrate square centre", Box::new(|p| v2(-p.y, p.x))),
            (
                "rot90 @ octagon centre",
                Box::new(move |p| {
                    let d = sub(p, c);
                    v2(c.x - d.y, c.y + d.x)
                }),
            ),
            (
                "rot180 @ octagon-octagon contact",
                Box::new(move |p| v2(2.0 * e1.x - p.x, 2.0 * e1.y - p.y)),
            ),
            (
                "rot180 @ square-square contact",
                Box::new(move |p| v2(2.0 * e2.x - p.x, 2.0 * e2.y - p.y)),
            ),
            ("mirror y = 0", Box::new(|p| v2(p.x, -p.y))),
            ("mirror x = 0", Box::new(|p| v2(-p.x, p.y))),
            ("mirror y = A/2", Box::new(move |p| v2(p.x, 2.0 * c.y - p.y))),
            ("mirror y = x", Box::new(|p| v2(p.y, p.x))),
            ("mirror y = -x", Box::new(|p| v2(-p.y, -p.x))),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p4m — a quarter-
        // step rotation off the centres, a half-step twirl on a cell edge
        // line and a glide reflection must all fail on some face.
        let q = v2(A / 4.0, A / 4.0);
        let negatives: Vec<(&str, Isometry)> = vec![
            (
                "rot90 @ (A/4, A/4)",
                Box::new(move |p| {
                    let d = sub(p, q);
                    v2(q.x - d.y, q.y + d.x)
                }),
            ),
            (
                "rot180 @ (A/4, 0)",
                Box::new(move |p| v2(2.0 * q.x - p.x, -p.y)),
            ),
            ("glide (A/2, A/2−y)", Box::new(move |p| v2(p.x + A / 2.0, 2.0 * q.y - p.y))),
        ];
        for (label, f) in &negatives {
            let fails = faces.iter().filter(|face| !image_is_a_face(&t, face, f)).count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_4_8_8_symmetry_metadata() {
        let t = pic_4_8_8();
        assert_eq!(t.id, "pic-4-8-8");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_3_6_3_6_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_3_6_3_6::pic_3_6_3_6;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    /// √3 — `2·(√3/2)`, the substrate's apothem constant doubled (exact in
    /// f64); `consts::SQRT_3` is unstable at this crate's MSRV.
    const RT3: f64 = 2.0 * 0.866_025_403_784_438_6;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Rotation by 60°k about `c`, as an exact matrix in Q(√3) (no trig).
    fn rot(c: Vec2, k: usize) -> Isometry {
        let (co, si): (f64, f64) = match k % 6 {
            0 => (1.0, 0.0),
            1 => (0.5, RT3 / 2.0),
            2 => (-0.5, RT3 / 2.0),
            3 => (-1.0, 0.0),
            4 => (-0.5, -RT3 / 2.0),
            _ => (0.5, -RT3 / 2.0),
        };
        Box::new(move |p| {
            let d = sub(p, c);
            v2(c.x + co * d.x - si * d.y, c.y + si * d.x + co * d.y)
        })
    }

    /// Reflection in the line through `c` with unit direction `(u, w)`.
    fn refl(c: Vec2, u: f64, w: f64) -> Isometry {
        Box::new(move |p| {
            let d = sub(p, c);
            let pr = 2.0 * (u * d.x + w * d.y);
            v2(c.x + pr * u - d.x, c.y + pr * w - d.y)
        })
    }

    /// Is `k` an exact member of the (1/4)·Z[√3] surd grid? Exhaustive over
    /// the table's bounded range; for |q| ≤ 60 the closest q√3 gets to an
    /// integer is 97 − 56√3 ≈ 5.1e-3 ≫ 1e-9, so the decision is exact here.
    fn on_quarter_surd_grid(k: f64) -> bool {
        let k4 = 4.0 * k;
        (-60..=60).any(|q| {
            let p = k4 - q as f64 * RT3;
            (p - p.round()).abs() < 1e-9
        })
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation `m·(2,0) + n·(1,√3)`. Table vertices live on the
    /// (1/4)·Z × (√3/4)·Z grid, whose lattice coordinates are multiples of
    /// 1/8 and 1/4, so the nearest non-lattice offset is ≈ 0.25 world units
    /// and the 1e-9 tolerance cannot blur a genuine near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                // d = m·(2,0) + n·(1,√3)  ⟹  n = d.y/√3, m = (d.x − n)/2
                let n = d.y / RT3;
                let m = (d.x - n) / 2.0;
                if (m - m.round()).abs() > 1e-9 || (n - n.round()).abs() > 1e-9 {
                    continue;
                }
                let (mi, ni) = (m.round(), n.round());
                let shift = v2(2.0 * mi + ni, ni * RT3);
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    #[test]
    fn pic_3_6_3_6_covers_region() {
        check_covers(
            &pic_3_6_3_6(),
            "pic-3-6-3-6",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_3_6_3_6_rotated_scaled() {
        check_rotated(
            &pic_3_6_3_6(),
            "pic-3-6-3-6(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_3_6_3_6_deterministic() {
        check_det(
            &pic_3_6_3_6(),
            "pic-3-6-3-6",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_3_6_3_6_unit_structure() {
        let t = pic_3_6_3_6();
        assert_eq!(t.cells.len(), 12);
        let by_seed = |s: u32| t.cells.iter().filter(|c| c.seed == s).count();
        assert_eq!(
            (by_seed(0), by_seed(1), by_seed(2)),
            (4, 6, 2),
            "orbit census: 4 hexagram-core hexagons, 6 hexagram tips, 2 midsegment triangles"
        );

        // Exact Q(√3) construction: every coordinate is a (1/4)·Z[√3] surd.
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_quarter_surd_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_quarter_surd_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| — exact over Q(√3) (spike):
        // 4·(3√3/8) + 8·(√3/16) = 3√3/2 + √3/2 = 2√3.
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 2.0 * RT3).abs() < 1e-12, "det = 2√3, got {det}");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Seed 0 — four regular hexagons of side 1/2 (the hexagram cores),
        // centred on the substrate hexagon centre and on the three
        // hexagon–hexagon contacts.
        let mut centres: Vec<(f64, f64)> = Vec::new();
        for c in t.cells.iter().filter(|c| c.seed == 0) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 6);
            for i in 0..6 {
                let side = norm(sub(v[(i + 1) % 6], v[i]));
                assert!((side - 0.5).abs() < 1e-12, "hexagon side {side}");
            }
            assert!(
                (c.poly.area() - 3.0 * RT3 / 8.0).abs() < 1e-12,
                "hexagon area = 3√3/8"
            );
            let cen = v.iter().fold(Vec2::ZERO, |a, p| a + *p);
            let cen = cen / 6.0;
            centres.push((cen.x, cen.y));
        }
        let want = [
            (0.0, 0.0),
            (1.0, 0.0),
            (0.5, RT3 / 2.0),
            (1.5, RT3 / 2.0),
        ];
        for w in want {
            assert!(
                centres.iter().any(|c| norm(sub(v2(c.0, c.1), v2(w.0, w.1))) < 1e-12),
                "no hexagram core centred on {:?}",
                w
            );
        }
        assert_eq!(centres.len(), 4);

        // Seeds 1 and 2 — eight equilateral triangles of side 1/2 and area
        // √3/16: the six hexagram arms and the two midsegment cuts.
        for c in t.cells.iter().filter(|c| c.seed != 0) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 3);
            for i in 0..3 {
                let side = norm(sub(v[(i + 1) % 3], v[i]));
                assert!((side - 0.5).abs() < 1e-12, "triangle side {side}");
            }
            assert!(
                (c.poly.area() - RT3 / 16.0).abs() < 1e-12,
                "triangle area = √3/16"
            );
        }
        // The tip apexes ride the six edge midpoints of the substrate hexagon
        // at O (circumradius 1, apothem √3/2) — the hexagram's arms.
        let m_ids = [(0.75, RT3 / 4.0), (0.0, RT3 / 2.0), (-0.75, RT3 / 4.0),
                     (-0.75, -RT3 / 4.0), (0.0, -RT3 / 2.0), (0.75, -RT3 / 4.0)];
        for m in m_ids {
            let hit = t.cells.iter().filter(|c| c.seed == 1).any(|c| {
                c.poly
                    .pts
                    .iter()
                    .any(|p| norm(sub(*p, v2(m.0, m.1))) < 1e-12)
            });
            assert!(hit, "no hexagram tip apex on the midpoint {:?}", m);
        }

        // Every interior angle is 60° or 120° — the sixfold engine at
        // δ = 60° produces only those two corners (the spike's census:
        // {60, 120} and nothing else).
        for c in &t.cells {
            let v = &c.poly.pts;
            let n = v.len();
            for i in 0..n {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                let ang = (e1.x * e2.y - e1.y * e2.x)
                    .abs()
                    .atan2(e1.x * e2.x + e1.y * e2.y);
                let k = (ang / std::f64::consts::FRAC_PI_6).round();
                assert!(
                    (ang - k * std::f64::consts::FRAC_PI_6).abs() < 1e-9,
                    "angle {ang} at {:?} is not a multiple of 30°",
                    v[i]
                );
                assert!(
                    (ang - std::f64::consts::FRAC_PI_3).abs() < 1e-9
                        || (ang - 2.0 * std::f64::consts::FRAC_PI_3).abs() < 1e-9,
                    "angle {ang} at {:?} is neither 60° nor 120°",
                    v[i]
                );
            }
        }
    }

    #[test]
    fn pic_3_6_3_6_symmetry_is_p6m() {
        let t = pic_3_6_3_6();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. Every centre
        // and axis below is an exact Q(√3) point and every map an exact
        // Q(√3) matrix (no trig).
        let o = v2(0.0, 0.0); // hexagon centre
        let w = v2(1.0, 0.0); // hexagon–hexagon contact
        let tri = v2(1.0, RT3 / 3.0); // substrate triangle centre
        let p0 = v2(0.5, 0.0); // wall midline point
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot60 @ hexagon centre", rot(o, 1)),
            ("rot60 @ hexagon-hexagon contact", rot(w, 1)),
            ("rot120 @ substrate triangle centre", rot(tri, 2)),
            ("rot180 @ midline point", rot(p0, 3)),
            ("mirror y = 0", refl(o, 1.0, 0.0)),
            ("mirror x = 0", refl(o, 0.0, 1.0)),
            ("mirror y = √3", refl(v2(0.0, RT3), 1.0, 0.0)),
            ("mirror x = 2", refl(v2(2.0, 0.0), 0.0, 1.0)),
            ("mirror at 60° through O", refl(o, 0.5, RT3 / 2.0)),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p6m — a right-angle
        // turn on the sixfold centre, a sixfold turn on the threefold centre,
        // a half turn off the 2-fold sites and a mirror between two mirror
        // lines must all fail on some face.
        let negatives: Vec<(&str, Isometry)> = vec![
            ("rot90 @ hexagon centre", Box::new(|p| v2(-p.y, p.x))),
            ("rot60 @ substrate triangle centre", rot(tri, 1)),
            (
                "rot180 @ (3/8, √3/8)",
                Box::new(|p| v2(0.75 - p.x, RT3 / 4.0 - p.y)),
            ),
            ("mirror y = √3/4", refl(v2(0.0, RT3 / 4.0), 1.0, 0.0)),
        ];
        for (label, f) in &negatives {
            let fails = faces.iter().filter(|face| !image_is_a_face(&t, face, f)).count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_3_6_3_6_symmetry_metadata() {
        let t = pic_3_6_3_6();
        assert_eq!(t.id, "pic-3-6-3-6");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_3_12_12_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_3_12_12::pic_3_12_12;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    /// √3 — `2·(√3/2)`, the substrate's apothem constant doubled (exact in
    /// f64); `consts::SQRT_3` is unstable at this crate's MSRV.
    const RT3: f64 = 2.0 * 0.866_025_403_784_438_6;
    /// The lattice basis (the 3.12.12 substrate's own translations):
    /// `a1 = (3/2+√3, 1+√3/2)`, `a2 = (0, 2+√3)`.
    const A1X: f64 = 1.5 + RT3;
    const A1Y: f64 = 1.0 + RT3 / 2.0;
    const A2Y: f64 = 2.0 + RT3;
    /// Substrate dodecagon apothem `1 + √3/2`.
    const RAP: f64 = 1.0 + RT3 / 2.0;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    fn cross(a: Vec2, b: Vec2) -> f64 {
        a.x * b.y - a.y * b.x
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Rotation by 60°·k about `c`, as an exact matrix in Q(√3) (no trig).
    fn rot(c: Vec2, k: usize) -> Isometry {
        let (co, si): (f64, f64) = match k % 6 {
            0 => (1.0, 0.0),
            1 => (0.5, RT3 / 2.0),
            2 => (-0.5, RT3 / 2.0),
            3 => (-1.0, 0.0),
            4 => (-0.5, -RT3 / 2.0),
            _ => (0.5, -RT3 / 2.0),
        };
        Box::new(move |p| {
            let d = sub(p, c);
            v2(c.x + co * d.x - si * d.y, c.y + si * d.x + co * d.y)
        })
    }

    /// Rotation by 30° about `c`; cos 30° = √3/2 and sin 30° = 1/2, so this
    /// too is exact over Q(√3). Used as a negative probe.
    fn rot30(c: Vec2) -> Isometry {
        Box::new(move |p| {
            let d = sub(p, c);
            v2(
                c.x + RT3 / 2.0 * d.x - 0.5 * d.y,
                c.y + 0.5 * d.x + RT3 / 2.0 * d.y,
            )
        })
    }

    /// Reflection in the line through `c` with unit direction `(u, w)`.
    fn refl(c: Vec2, u: f64, w: f64) -> Isometry {
        Box::new(move |p| {
            let d = sub(p, c);
            let pr = 2.0 * (u * d.x + w * d.y);
            v2(c.x + pr * u - d.x, c.y + pr * w - d.y)
        })
    }

    /// Is `k` an exact member of the (1/24)·Z[√3] surd grid? Exhaustive over
    /// the table's bounded numerators (|p| ≤ 33, |q| ≤ 18): for q ≠ Q the gap
    /// `|P + (Q−q)√3| ≥ 1/(|P| + |Q−q|√3) ≈ 7.5e-3`, so the 1e-9 decision is
    /// exact here — no near-miss can be rounded into a hit.
    fn on_twentyfourth_surd_grid(k: f64) -> bool {
        let k24 = 24.0 * k;
        (-60..=60).any(|q| {
            let p = k24 - q as f64 * RT3;
            (p - p.round()).abs() < 1e-9
        })
    }

    /// Every corner angle of a face, rounded to the 30° lattice; asserts
    /// outright that no corner falls off that lattice.
    fn corners(v: &[Vec2]) -> Vec<u32> {
        let n = v.len();
        (0..n)
            .map(|i| {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                let a = cross(e1, e2).abs().atan2(e1.x * e2.x + e1.y * e2.y);
                let k = (a / std::f64::consts::FRAC_PI_6).round();
                assert!(
                    (a - k * std::f64::consts::FRAC_PI_6).abs() < 1e-9,
                    "corner {a} at {:?} is not a multiple of 30°",
                    v[i]
                );
                (k * 30.0) as u32
            })
            .collect()
    }

    /// The 12 vertices of the substrate dodecagon centred at `c`: the vertex
    /// `(1 + √3/2, 1/2)` turned through 30°·k — all exact Q(√3) points.
    fn dodecagon_vertices(c: Vec2) -> Vec<Vec2> {
        let (co, si) = (RT3 / 2.0, 0.5);
        let mut p = v2(RAP, 0.5);
        let mut out = Vec::with_capacity(12);
        for _ in 0..12 {
            out.push(c + p);
            p = v2(co * p.x - si * p.y, si * p.x + co * p.y);
        }
        out
    }

    /// The 3.12.12 vertices (one triangle + two dodecagons each) around the
    /// origin: the vertices of the dodecagons on the nearby lattice points.
    fn substrate_vertices() -> Vec<Vec2> {
        let mut out: Vec<Vec2> = Vec::new();
        for m in -2..=2i32 {
            for n in -2..=2i32 {
                let c = v2(m as f64 * A1X, m as f64 * A1Y + n as f64 * A2Y);
                for p in dodecagon_vertices(c) {
                    if !out.iter().any(|q| norm(sub(*q, p)) < 1e-9) {
                        out.push(p);
                    }
                }
            }
        }
        out
    }

    /// Strict containment in a convex face (every face of this partition is
    /// convex: the corner census stops at 150°).
    fn strictly_inside(p: Vec2, v: &[Vec2]) -> bool {
        let n = v.len();
        let s: Vec<f64> = (0..n)
            .map(|i| cross(sub(v[(i + 1) % n], v[i]), sub(p, v[i])))
            .collect();
        s.iter().all(|c| *c > 1e-9) || s.iter().all(|c| *c < -1e-9)
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation `m·a1 + n·a2`. Table vertices live on
    /// `(1/24)·Z[√3]`, so a lattice coordinate of a difference is
    /// `((12Q−6P) + (4P−6Q)√3)/72`; with the table's numerators bounded by
    /// 33 and 18, a non-lattice offset is at least ≈ 8e-6 away — three orders
    /// of magnitude above the 1e-9 tolerance, which therefore cannot blur a
    /// genuine near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                // d = m·(3/2+√3, 1+√3/2) + n·(0, 2+√3)
                let m = d.x / A1X;
                let n = (d.y - m * A1Y) / A2Y;
                if (m - m.round()).abs() > 1e-9 || (n - n.round()).abs() > 1e-9 {
                    continue;
                }
                let (mi, ni) = (m.round(), n.round());
                let shift = v2(mi * A1X, mi * A1Y + ni * A2Y);
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    #[test]
    fn pic_3_12_12_covers_region() {
        check_covers(
            &pic_3_12_12(),
            "pic-3-12-12",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_3_12_12_rotated_scaled() {
        check_rotated(
            &pic_3_12_12(),
            "pic-3-12-12(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_3_12_12_deterministic() {
        check_det(
            &pic_3_12_12(),
            "pic-3-12-12",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_3_12_12_unit_structure() {
        let t = pic_3_12_12();
        assert_eq!(t.cells.len(), 45);
        let by_seed = |s: u32| t.cells.iter().filter(|c| c.seed == s).count();
        assert_eq!(
            (by_seed(0), by_seed(1), by_seed(2), by_seed(3), by_seed(4), by_seed(5)),
            (1, 6, 12, 2, 12, 12),
            "orbit census: rosette core, 6 vertex pentagons, 12 band quads, \
             2 medial triangles, 12 inner quads, 12 star notches"
        );

        // Exact Q(√3) construction: every coordinate is a (1/24)·Z[√3] surd.
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_twentyfourth_surd_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_twentyfourth_surd_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| — exact over Q(√3) (spike):
        // (3/2+3√3/4) + 6·(3/8+3√3/16) + 12·(1/8+√3/12) + 2·(√3/16)
        //   + 12·(1/16+√3/48) + 12·(√3/48) = 6 + 7√3/2.
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!(
            (det - (6.0 + 3.5 * RT3)).abs() < 1e-12,
            "det = 6 + 7√3/2, got {det}"
        );
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Seed 0 — one regular dodecagon of side 1/2 (the {12/4} star core)
        // centred on the substrate dodecagon at O.
        let cores: Vec<_> = t.cells.iter().filter(|c| c.seed == 0).collect();
        assert_eq!(cores.len(), 1);
        let v = &cores[0].poly.pts;
        assert_eq!(v.len(), 12);
        for i in 0..12 {
            let side = norm(sub(v[(i + 1) % 12], v[i]));
            assert!((side - 0.5).abs() < 1e-12, "core side {side}");
        }
        assert!(
            (cores[0].poly.area() - (1.5 + 0.75 * RT3)).abs() < 1e-12,
            "core area = 3/2 + 3√3/4"
        );
        let cen = v.iter().fold(Vec2::ZERO, |a, p| a + *p) / 12.0;
        assert!(norm(cen) < 1e-12, "core centred on O, got {cen}");
        assert_eq!(corners(v), vec![150; 12]);

        // Seed 1 — the six vertex pentagons: four long chords of length
        // ℓ = √(1/4+√3/8) plus the short midsegment side of length 1/2, and
        // each wraps exactly one 3.12.12 vertex.
        let subs = substrate_vertices();
        let mut wrapped = 0;
        for c in t.cells.iter().filter(|c| c.seed == 1) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 5);
            let ell = (0.25 + RT3 / 8.0).sqrt();
            let sides: Vec<f64> = (0..5)
                .map(|i| norm(sub(v[(i + 1) % 5], v[i])))
                .collect();
            let shorts = sides.iter().filter(|s| (**s - 0.5).abs() < 1e-12).count();
            let longs = sides.iter().filter(|s| (**s - ell).abs() < 1e-12).count();
            assert_eq!((shorts, longs), (1, 4), "pentagon sides {sides:?}");
            assert!(
                (c.poly.area() - (0.375 + 0.1875 * RT3)).abs() < 1e-12,
                "pentagon area = 3/8 + 3√3/16"
            );
            assert_eq!(
                {
                    let mut got = corners(v);
                    got.sort_unstable();
                    got
                },
                vec![90, 90, 120, 120, 120]
            );
            wrapped += subs.iter().filter(|p| strictly_inside(**p, v)).count();
        }
        assert_eq!(wrapped, 6, "one 3.12.12 vertex wrapped per pentagon");

        // Seeds 2, 4 — the two quadrilateral orbits (band quads with sides
        // ℓ, ℓ, m, m and inner quads with sides √3/6, √3/6, m, m, where
        // m = √(1/12+√3/24)).
        let m = (1.0 / 12.0 + RT3 / 24.0).sqrt();
        let ell = (0.25 + RT3 / 8.0).sqrt();
        for (seed, area, angles) in [(2u32, 0.125 + RT3 / 12.0, vec![60, 90, 90, 120]),
                                     (4, 1.0 / 16.0 + RT3 / 48.0, vec![60, 60, 90, 150])]
        {
            for c in t.cells.iter().filter(|c| c.seed == seed) {
                let v = &c.poly.pts;
                assert_eq!(v.len(), 4);
                let sides: Vec<f64> = (0..4)
                    .map(|i| norm(sub(v[(i + 1) % 4], v[i])))
                    .collect();
                let two = |s: f64| sides.iter().filter(|x| (**x - s).abs() < 1e-12).count();
                if seed == 2 {
                    assert_eq!((two(ell), two(m)), (2, 2), "band quad sides {sides:?}");
                } else {
                    assert_eq!((two(RT3 / 6.0), two(m)), (2, 2), "inner quad sides {sides:?}");
                }
                let mut got = corners(v);
                got.sort_unstable();
                assert_eq!(got, angles);
                assert!(
                    (c.poly.area() - area).abs() < 1e-12,
                    "seed {seed} quad area"
                );
            }
        }

        // Seed 3 — the midsegment medial triangle of each substrate triangle:
        // equilateral of side 1/2, area √3/16, centred on a substrate
        // triangle centre (1 + 2√3/3, 0) modulo the lattice.
        for c in t.cells.iter().filter(|c| c.seed == 3) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 3);
            for i in 0..3 {
                let side = norm(sub(v[(i + 1) % 3], v[i]));
                assert!((side - 0.5).abs() < 1e-12, "medial side {side}");
            }
            assert!(
                (c.poly.area() - RT3 / 16.0).abs() < 1e-12,
                "medial area = √3/16"
            );
            let cen = v.iter().fold(Vec2::ZERO, |a, p| a + *p) / 3.0;
            let hit = [-1.0, 1.0].iter().any(|s| {
                let w = v2(s * (1.0 + 2.0 * RT3 / 3.0), 0.0);
                let d = sub(cen, w);
                let m = d.x / A1X;
                let n = (d.y - m * A1Y) / A2Y;
                (m - m.round()).abs() < 1e-9 && (n - n.round()).abs() < 1e-9
            });
            assert!(hit, "medial triangle off a substrate triangle centre: {cen}");
        }

        // Seed 5 — the twelve star notches: isosceles triangles with two
        // chords of √3/6 against a 1/2 base, corners 30°/120°/30°.
        for c in t.cells.iter().filter(|c| c.seed == 5) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 3);
            let sides: Vec<f64> = (0..3)
                .map(|i| norm(sub(v[(i + 1) % 3], v[i])))
                .collect();
            let two = sides.iter().filter(|s| (**s - RT3 / 6.0).abs() < 1e-12).count();
            let base = sides.iter().filter(|s| (**s - 0.5).abs() < 1e-12).count();
            assert_eq!((two, base), (2, 1), "notch sides {sides:?}");
            assert!(
                (c.poly.area() - RT3 / 48.0).abs() < 1e-12,
                "notch area = √3/48"
            );
            let mut got = corners(v);
            got.sort_unstable();
            assert_eq!(got, vec![30, 30, 120]);
        }

        // No face contains a substrate vertex except the six pentagons: the
        // rosette pieces stay inside their own dodecagon and the medial
        // triangles inside their own triangle.
        for c in t.cells.iter().filter(|c| c.seed != 1) {
            let n = subs.iter().filter(|p| strictly_inside(**p, &c.poly.pts)).count();
            assert_eq!(n, 0, "seed {} face holds a substrate vertex", c.seed);
        }
    }

    #[test]
    fn pic_3_12_12_symmetry_is_p6m() {
        let t = pic_3_12_12();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. Every centre
        // and axis below is an exact Q(√3) point and every map an exact
        // Q(√3) matrix (no trig).
        let o = v2(0.0, 0.0); // substrate dodecagon centre
        let tri = v2(1.0 + 2.0 * RT3 / 3.0, 0.0); // substrate triangle centre
        let m1 = v2(RAP * RT3 / 2.0, RAP / 2.0); // dodecagon-dodecagon midpoint
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot60 @ dodecagon centre", rot(o, 1)),
            ("rot120 @ dodecagon centre", rot(o, 2)),
            ("rot180 @ dodecagon centre", rot(o, 3)),
            ("rot120 @ substrate triangle centre", rot(tri, 2)),
            ("rot180 @ dodecagon-dodecagon midpoint", rot(m1, 3)),
            ("mirror y = 0", refl(o, 1.0, 0.0)),
            ("mirror x = 0", refl(o, 0.0, 1.0)),
            ("mirror at 30° through O", refl(o, RT3 / 2.0, 0.5)),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p6m — a 30° or 90°
        // turn on the sixfold centre, a sixfold turn on the threefold centre,
        // half turns on the wrong sites and a mirror between two mirror lines
        // must all fail on some face.
        let m0 = v2(RAP, 0.0); // dodecagon-triangle midpoint
        let vert = v2(RAP, 0.5); // a 3.12.12 vertex
        let negatives: Vec<(&str, Isometry)> = vec![
            ("rot30 @ dodecagon centre", rot30(o)),
            ("rot90 @ dodecagon centre", Box::new(|p| v2(-p.y, p.x))),
            ("rot60 @ substrate triangle centre", rot(tri, 1)),
            ("rot180 @ dodecagon-triangle midpoint", rot(m0, 3)),
            ("rot180 @ substrate vertex", rot(vert, 3)),
            ("mirror y = √3/2", refl(v2(0.0, RT3 / 2.0), 1.0, 0.0)),
            ("mirror x = 1", refl(v2(1.0, 0.0), 0.0, 1.0)),
        ];
        for (label, f) in &negatives {
            let fails = faces
                .iter()
                .filter(|face| !image_is_a_face(&t, face, f))
                .count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_3_12_12_symmetry_metadata() {
        let t = pic_3_12_12();
        assert_eq!(t.id, "pic-3-12-12");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_4_8_8_90_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_4_8_8_90::pic_4_8_8_90;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    const RT2: f64 = core::f64::consts::SQRT_2;
    const A: f64 = 1.0 + RT2;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Is `k` an exact member of the (1/4)·Z[√2] surd grid? Exhaustive
    /// over the table's bounded range; distinct q representatives differ
    /// by √2 ≫ 1e-9, so the decision is exact here.
    fn on_quarter_surd_grid(k: f64) -> bool {
        let k4 = 4.0 * k;
        (-60..=60).any(|q| {
            let p = k4 - q as f64 * RT2;
            (p - p.round()).abs() < 1e-9
        })
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation (integer multiples of the basis vectors). With
    /// all coordinates on the (1/4)·Z[√2] grid the nearest non-lattice
    /// offset is ≥ √2/4 ≈ 0.35, so the 1e-9 tolerance cannot blur a
    /// genuine near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                let (mx, my) = (d.x / A, d.y / A);
                if (mx - mx.round()).abs() > 1e-9 || (my - my.round()).abs() > 1e-9 {
                    continue;
                }
                let shift = v2(mx.round() * A, my.round() * A);
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    /// Interior angles of the polygon in degrees, at each vertex in order.
    fn angles_deg(v: &[Vec2]) -> Vec<f64> {
        let n = v.len();
        (0..n)
            .map(|i| {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                (e1.x * e2.y - e1.y * e2.x)
                    .abs()
                    .atan2(e1.x * e2.x + e1.y * e2.y)
                    .to_degrees()
            })
            .collect()
    }

    #[test]
    fn pic_4_8_8_90_covers_region() {
        check_covers(
            &pic_4_8_8_90(),
            "pic-4-8-8-90",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_4_8_8_90_rotated_scaled() {
        check_rotated(
            &pic_4_8_8_90(),
            "pic-4-8-8-90(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_4_8_8_90_deterministic() {
        check_det(
            &pic_4_8_8_90(),
            "pic-4-8-8-90",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_4_8_8_90_unit_structure() {
        let t = pic_4_8_8_90();
        assert_eq!(t.cells.len(), 12);
        let by_seed = |s: u32| t.cells.iter().filter(|c| c.seed == s).count();
        assert_eq!(
            (by_seed(0), by_seed(1)),
            (8, 4),
            "orbit census: 8 octagon vertex quads + 4 square vertex quads"
        );

        // Exact Q(√2) construction: every coordinate is a (1/4)·Z[√2] surd.
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_quarter_surd_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_quarter_surd_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| — exact over Q(√2) (spike):
        // 8·(1+√2)/4 + 4·(1/4) = 2+2√2+1 = 3+2√2 = (1+√2)².
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - A * A).abs() < 1e-12);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Seed 0 — octagon vertex quads: kites with sides (A/2 spoke, 1/2
        // half-edge, 1/2, A/2), angles {45°, 90°, 90°, 135°}, all sharing
        // the octagon centre (A/2, A/2). Area (1+√2)/4 each.
        let c0 = v2(A / 2.0, A / 2.0);
        for c in t.cells.iter().filter(|c| c.seed == 0) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 4);
            assert!(
                (c.poly.area() - (1.0 + RT2) / 4.0).abs() < 1e-12,
                "octagon quad area = (1+√2)/4"
            );
            assert!(
                v.iter().any(|p| norm(sub(*p, c0)) < 1e-12),
                "octagon quad missing the centre vertex"
            );
            let mut sides: Vec<f64> = (0..4).map(|i| norm(sub(v[(i + 1) % 4], v[i]))).collect();
            sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(sides[0], 0.5) && near(sides[1], 0.5) && near(sides[2], A / 2.0) && near(sides[3], A / 2.0),
                "octagon quad sides {sides:?} ≠ [1/2, 1/2, A/2, A/2]"
            );
            let mut ang = angles_deg(v);
            ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(ang[0], 45.0) && near(ang[1], 90.0) && near(ang[2], 90.0) && near(ang[3], 135.0),
                "octagon quad angles {ang:?} ≠ [45, 90, 90, 135]"
            );
        }

        // Seed 1 — square vertex quads: true squares of side 1/2 (area
        // 1/4), all sharing the substrate-square centre (0, 0).
        for c in t.cells.iter().filter(|c| c.seed == 1) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 4);
            assert!((c.poly.area() - 0.25).abs() < 1e-12, "square quad area = 1/4");
            assert!(
                v.iter().any(|p| norm(*p) < 1e-12),
                "square quad missing the origin vertex"
            );
            for i in 0..4 {
                assert!(near(norm(sub(v[(i + 1) % 4], v[i])), 0.5), "square quad side");
            }
            for a in angles_deg(v) {
                assert!(near(a, 90.0), "square quad angle {a}");
            }
        }

        // Corner census: exactly {45°, 90°, 135°} over all 48 corners —
        // the δ = 90° spoke partition's spike census.
        let mut census = [0usize; 3];
        for c in &t.cells {
            for a in angles_deg(&c.poly.pts) {
                if near(a, 45.0) {
                    census[0] += 1;
                } else if near(a, 90.0) {
                    census[1] += 1;
                } else {
                    assert!(near(a, 135.0), "angle {a} outside {{45, 90, 135}}");
                    census[2] += 1;
                }
            }
        }
        assert_eq!(census, [8, 32, 8], "corner census 45/90/135");
    }

    #[test]
    fn pic_4_8_8_90_symmetry_is_p4m() {
        let t = pic_4_8_8_90();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. All
        // matrices are exact integer/reflection maps (no trig). The probe
        // set mirrors the δ = 45° sibling's and was verified face-by-face
        // in exact Q(√2) arithmetic by the spike.
        let c = v2(A / 2.0, A / 2.0); // octagon centre
        let e1 = v2(A / 2.0, 0.0); // octagon-edge midpoint (vertical wall)
        let e2 = v2(0.0, A / 2.0); // octagon-edge midpoint (horizontal wall)
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot90 @ substrate square centre", Box::new(|p| v2(-p.y, p.x))),
            (
                "rot90 @ octagon centre",
                Box::new(move |p| {
                    let d = sub(p, c);
                    v2(c.x - d.y, c.y + d.x)
                }),
            ),
            (
                "rot180 @ octagon-edge midpoint (A/2, 0)",
                Box::new(move |p| v2(2.0 * e1.x - p.x, 2.0 * e1.y - p.y)),
            ),
            (
                "rot180 @ octagon-edge midpoint (0, A/2)",
                Box::new(move |p| v2(2.0 * e2.x - p.x, 2.0 * e2.y - p.y)),
            ),
            ("mirror y = 0", Box::new(|p| v2(p.x, -p.y))),
            ("mirror x = 0", Box::new(|p| v2(-p.x, p.y))),
            ("mirror y = A/2", Box::new(move |p| v2(p.x, 2.0 * c.y - p.y))),
            ("mirror x = A/2", Box::new(move |p| v2(2.0 * c.x - p.x, p.y))),
            ("mirror y = x", Box::new(|p| v2(p.y, p.x))),
            ("mirror y = -x", Box::new(|p| v2(-p.y, -p.x))),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p4m — a quarter-
        // step rotation off the centres, a half-step twirl on a cell edge
        // line and a glide reflection must all fail on some face.
        let q = v2(A / 4.0, A / 4.0);
        let negatives: Vec<(&str, Isometry)> = vec![
            (
                "rot90 @ (A/4, A/4)",
                Box::new(move |p| {
                    let d = sub(p, q);
                    v2(q.x - d.y, q.y + d.x)
                }),
            ),
            (
                "rot180 @ (A/4, 0)",
                Box::new(move |p| v2(2.0 * q.x - p.x, -p.y)),
            ),
            ("glide (A/2, A/2−y)", Box::new(move |p| v2(p.x + A / 2.0, 2.0 * q.y - p.y))),
        ];
        for (label, f) in &negatives {
            let fails = faces.iter().filter(|face| !image_is_a_face(&t, face, f)).count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_4_8_8_90_symmetry_metadata() {
        let t = pic_4_8_8_90();
        assert_eq!(t.id, "pic-4-8-8-90");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_3_6_3_6_90_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_3_6_3_6_90::pic_3_6_3_6_90;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    /// √3 — `2·(√3/2)`, the substrate's apothem constant doubled (exact in
    /// f64); `consts::SQRT_3` is unstable at this crate's MSRV.
    const RT3: f64 = 2.0 * 0.866_025_403_784_438_6;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Rotation by 60°k about `c`, as an exact matrix in Q(√3) (no trig).
    fn rot(c: Vec2, k: usize) -> Isometry {
        let (co, si): (f64, f64) = match k % 6 {
            0 => (1.0, 0.0),
            1 => (0.5, RT3 / 2.0),
            2 => (-0.5, RT3 / 2.0),
            3 => (-1.0, 0.0),
            4 => (-0.5, -RT3 / 2.0),
            _ => (0.5, -RT3 / 2.0),
        };
        Box::new(move |p| {
            let d = sub(p, c);
            v2(c.x + co * d.x - si * d.y, c.y + si * d.x + co * d.y)
        })
    }

    /// Reflection in the line through `c` with unit direction `(u, w)`.
    fn refl(c: Vec2, u: f64, w: f64) -> Isometry {
        Box::new(move |p| {
            let d = sub(p, c);
            let pr = 2.0 * (u * d.x + w * d.y);
            v2(c.x + pr * u - d.x, c.y + pr * w - d.y)
        })
    }

    /// Is `k` an exact member of the (1/12)·Z[√3] surd grid? Exhaustive
    /// over the table's bounded range; for |q| ≤ 24 the closest q√3 gets
    /// to an integer is |11√3 − 19| ≈ 0.053 ≫ 1e-9, so the decision is
    /// exact here.
    fn on_twelfth_surd_grid(k: f64) -> bool {
        let k12 = 12.0 * k;
        (-24..=24).any(|q| {
            let p = k12 - q as f64 * RT3;
            (p - p.round()).abs() < 1e-9
        })
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation `m·(2,0) + n·(1,√3)`. Table vertices live on the
    /// (1/12)·Z × (√3/12)·Z grid, whose lattice coordinates are multiples
    /// of 1/24 and 1/12, so the nearest non-lattice offset is ≥ 1/24 ≈
    /// 0.042 world units and the 1e-9 tolerance cannot blur a genuine
    /// near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                // d = m·(2,0) + n·(1,√3)  ⟹  n = d.y/√3, m = (d.x − n)/2
                let n = d.y / RT3;
                let m = (d.x - n) / 2.0;
                if (m - m.round()).abs() > 1e-9 || (n - n.round()).abs() > 1e-9 {
                    continue;
                }
                let (mi, ni) = (m.round(), n.round());
                let shift = v2(2.0 * mi + ni, ni * RT3);
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    /// Interior angles of the polygon in degrees, at each vertex in order.
    fn angles_deg(v: &[Vec2]) -> Vec<f64> {
        let n = v.len();
        (0..n)
            .map(|i| {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                (e1.x * e2.y - e1.y * e2.x)
                    .abs()
                    .atan2(e1.x * e2.x + e1.y * e2.y)
                    .to_degrees()
            })
            .collect()
    }

    #[test]
    fn pic_3_6_3_6_90_covers_region() {
        check_covers(
            &pic_3_6_3_6_90(),
            "pic-3-6-3-6-90",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_3_6_3_6_90_rotated_scaled() {
        check_rotated(
            &pic_3_6_3_6_90(),
            "pic-3-6-3-6-90(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_3_6_3_6_90_deterministic() {
        check_det(
            &pic_3_6_3_6_90(),
            "pic-3-6-3-6-90",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_3_6_3_6_90_unit_structure() {
        let t = pic_3_6_3_6_90();
        assert_eq!(t.cells.len(), 12);
        let by_seed = |s: u32| t.cells.iter().filter(|c| c.seed == s).count();
        assert_eq!(
            (by_seed(0), by_seed(1)),
            (6, 6),
            "orbit census: 6 hexagon vertex quads + 6 triangle vertex quads"
        );

        // Exact Q(√3) construction: every coordinate is a (1/12)·Z[√3] surd
        // (the /12 grid is the least common denominator of the triangle
        // centroids' /3 and the edge midpoints' /4 — module header).
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_twelfth_surd_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_twelfth_surd_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| — exact over Q(√3) (spike):
        // 6·(√3/4) + 6·(√3/12) = 3√3/2 + √3/2 = 2√3.
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 2.0 * RT3).abs() < 1e-12, "det = 2√3, got {det}");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Seed 0 — hexagon vertex quads: kites with sides (√3/2 apothem
        // spoke, 1/2 half-edge, 1/2, √3/2), angles {60°, 90°, 90°, 120°},
        // all sharing the hexagon centre O. Area √3/4 each.
        let o = v2(0.0, 0.0);
        for c in t.cells.iter().filter(|c| c.seed == 0) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 4);
            assert!((c.poly.area() - RT3 / 4.0).abs() < 1e-12, "hexagon quad area = √3/4");
            assert!(
                v.iter().any(|p| norm(sub(*p, o)) < 1e-12),
                "hexagon quad missing the centre vertex"
            );
            let mut sides: Vec<f64> = (0..4).map(|i| norm(sub(v[(i + 1) % 4], v[i]))).collect();
            sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(sides[0], 0.5) && near(sides[1], 0.5) && near(sides[2], RT3 / 2.0) && near(sides[3], RT3 / 2.0),
                "hexagon quad sides {sides:?} ≠ [1/2, 1/2, √3/2, √3/2]"
            );
            let mut ang = angles_deg(v);
            ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(ang[0], 60.0) && near(ang[1], 90.0) && near(ang[2], 90.0) && near(ang[3], 120.0),
                "hexagon quad angles {ang:?} ≠ [60, 90, 90, 120]"
            );
        }

        // Seed 1 — triangle vertex quads: kites similar to the seed-0 ones
        // at scale 1/√3 (sides 1/2, 1/2, √3/6, √3/6; same angle
        // multiset), three per substrate triangle, sharing that triangle's
        // centroid (1, √3/3) for t0 and (0, 2√3/3) for t1. Area √3/12.
        let c_t0 = v2(1.0, RT3 / 3.0);
        let c_t1 = v2(0.0, 2.0 * RT3 / 3.0);
        let mut n_t0 = 0;
        let mut n_t1 = 0;
        for c in t.cells.iter().filter(|c| c.seed == 1) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 4);
            assert!((c.poly.area() - RT3 / 12.0).abs() < 1e-12, "triangle quad area = √3/12");
            let mut sides: Vec<f64> = (0..4).map(|i| norm(sub(v[(i + 1) % 4], v[i]))).collect();
            sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(sides[0], RT3 / 6.0) && near(sides[1], RT3 / 6.0) && near(sides[2], 0.5) && near(sides[3], 0.5),
                "triangle quad sides {sides:?} ≠ [√3/6, √3/6, 1/2, 1/2]"
            );
            let mut ang = angles_deg(v);
            ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(ang[0], 60.0) && near(ang[1], 90.0) && near(ang[2], 90.0) && near(ang[3], 120.0),
                "triangle quad angles {ang:?} ≠ [60, 90, 90, 120]"
            );
            if v.iter().any(|p| norm(sub(*p, c_t0)) < 1e-12) {
                n_t0 += 1;
            } else if v.iter().any(|p| norm(sub(*p, c_t1)) < 1e-12) {
                n_t1 += 1;
            } else {
                panic!("triangle quad missing its centroid vertex");
            }
        }
        assert_eq!((n_t0, n_t1), (3, 3), "three quads per substrate triangle");

        // Corner census: exactly {60°, 90°, 120°} over all 48 corners —
        // the δ = 90° spoke partition's spike census.
        let mut census = [0usize; 3];
        for c in &t.cells {
            for a in angles_deg(&c.poly.pts) {
                if near(a, 60.0) {
                    census[0] += 1;
                } else if near(a, 90.0) {
                    census[1] += 1;
                } else {
                    assert!(near(a, 120.0), "angle {a} outside {{60, 90, 120}}");
                    census[2] += 1;
                }
            }
        }
        assert_eq!(census, [12, 24, 12], "corner census 60/90/120");
    }

    #[test]
    fn pic_3_6_3_6_90_symmetry_is_p6m() {
        let t = pic_3_6_3_6_90();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. Every centre
        // and axis below is an exact Q(√3) point and every map an exact
        // Q(√3) matrix (no trig). The rot180 centres are the hexagon
        // VERTICES (vertex-type 2-folds) — the edge midpoints are NOT
        // 2-fold centres of this centre-based spoke partition; the probe
        // set was verified face-by-face in exact Q(√3) arithmetic by the
        // spike.
        let o = v2(0.0, 0.0); // hexagon centre
        let w = v2(1.0, 0.0); // hexagon vertex (2-fold)
        let w2 = v2(0.5, RT3 / 2.0); // hexagon vertex (2-fold)
        let tri0 = v2(1.0, RT3 / 3.0); // t0 centroid (3-fold)
        let tri1 = v2(0.0, 2.0 * RT3 / 3.0); // t1 centroid (3-fold)
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot60 @ hexagon centre", rot(o, 1)),
            ("rot120 @ t0 centroid", rot(tri0, 2)),
            ("rot120 @ t1 centroid", rot(tri1, 2)),
            ("rot180 @ hexagon vertex (1, 0)", rot(w, 3)),
            ("rot180 @ hexagon vertex (1/2, √3/2)", rot(w2, 3)),
            ("mirror y = 0", refl(o, 1.0, 0.0)),
            ("mirror x = 0", refl(o, 0.0, 1.0)),
            ("mirror y = √3", refl(v2(0.0, RT3), 1.0, 0.0)),
            ("mirror x = 2", refl(v2(2.0, 0.0), 0.0, 1.0)),
            ("mirror at 60° through O", refl(o, 0.5, RT3 / 2.0)),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p6m — a right-angle
        // turn on the sixfold centre, sixfold turns on the 2-fold and 3-fold
        // sites, a half turn off the 2-fold sites and a mirror between two
        // mirror lines must all fail on some face.
        let negatives: Vec<(&str, Isometry)> = vec![
            ("rot90 @ hexagon centre", Box::new(|p| v2(-p.y, p.x))),
            ("rot60 @ hexagon vertex (1, 0) — a 2-fold, not 6-fold, site", rot(w, 1)),
            ("rot60 @ t0 centroid — a 3-fold, not 6-fold, site", rot(tri0, 1)),
            (
                "rot180 @ (3/8, √3/8)",
                Box::new(|p| v2(0.75 - p.x, RT3 / 4.0 - p.y)),
            ),
            ("mirror y = √3/4", refl(v2(0.0, RT3 / 4.0), 1.0, 0.0)),
        ];
        for (label, f) in &negatives {
            let fails = faces.iter().filter(|face| !image_is_a_face(&t, face, f)).count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_3_6_3_6_90_symmetry_metadata() {
        let t = pic_3_6_3_6_90();
        assert_eq!(t.id, "pic-3-6-3-6-90");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}

#[cfg(test)]
mod pic_square_45_tests {
    use crate::lattice::LatticeTiling;
    use super::pic_square_45::pic_square_45;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn sub(a: Vec2, b: Vec2) -> Vec2 {
        v2(a.x - b.x, a.y - b.y)
    }

    fn norm(a: Vec2) -> f64 {
        (a.x * a.x + a.y * a.y).sqrt()
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    type Isometry = Box<dyn Fn(Vec2) -> Vec2>;

    /// Is `k` an exact member of the (1/2)·Z dyadic grid? Exhaustive over
    /// the table's bounded range; distinct half-grid representatives
    /// differ by ≥ 1/2 ≫ 1e-9, so the decision is exact here.
    fn on_half_grid(k: f64) -> bool {
        let k2 = 2.0 * k;
        (-60..=60).any(|p| (k2 - p as f64).abs() < 1e-9)
    }

    /// Positive symmetry test: the image of the face `pts` under `f` must
    /// coincide, vertex for vertex, with some orbit face plus an EXACT
    /// lattice translation (integer multiples of the basis vectors — the
    /// lattice here is Z²). With all coordinates on the (1/2)·Z grid the
    /// nearest non-lattice offset is ≥ 1/2, so the 1e-9 tolerance cannot
    /// blur a genuine near-miss into a hit.
    fn image_is_a_face(t: &LatticeTiling, pts: &[Vec2], f: &dyn Fn(Vec2) -> Vec2) -> bool {
        let img: Vec<Vec2> = pts.iter().map(|p| f(*p)).collect();
        for cell in &t.cells {
            let v = &cell.poly.pts;
            if v.len() != img.len() {
                continue;
            }
            for i in 0..v.len() {
                let d = sub(img[0], v[i]);
                let (mx, my) = (d.x, d.y); // lattice = identity
                if (mx - mx.round()).abs() > 1e-9 || (my - my.round()).abs() > 1e-9 {
                    continue;
                }
                let shift = v2(mx.round(), my.round());
                // Vertex-SET match (orientation-free: mirrors reverse the
                // winding of the CCW-normalised table).
                let target: Vec<Vec2> = v.iter().map(|p| *p + shift).collect();
                let mut used = vec![false; target.len()];
                let mut ok = true;
                for p in &img {
                    let hit = target.iter().position(|q| norm(sub(*p, *q)) < 1e-9);
                    match hit {
                        Some(j) if !used[j] => used[j] = true,
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    return true;
                }
            }
        }
        false
    }

    fn all_faces(t: &LatticeTiling) -> Vec<Vec<Vec2>> {
        t.cells.iter().map(|c| c.poly.pts.clone()).collect()
    }

    /// Interior angles of the polygon in degrees, at each vertex in order.
    fn angles_deg(v: &[Vec2]) -> Vec<f64> {
        let n = v.len();
        (0..n)
            .map(|i| {
                let e1 = sub(v[(i + n - 1) % n], v[i]);
                let e2 = sub(v[(i + 1) % n], v[i]);
                (e1.x * e2.y - e1.y * e2.x)
                    .abs()
                    .atan2(e1.x * e2.x + e1.y * e2.y)
                    .to_degrees()
            })
            .collect()
    }

    #[test]
    fn pic_square_45_covers_region() {
        check_covers(
            &pic_square_45(),
            "pic-square-45",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
        );
    }

    #[test]
    fn pic_square_45_rotated_scaled() {
        check_rotated(
            &pic_square_45(),
            "pic-square-45(rot20,scale0.6)",
            BBox::new(v2(-24.0, -18.0), v2(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn pic_square_45_deterministic() {
        check_det(
            &pic_square_45(),
            "pic-square-45",
            BBox::new(v2(-12.0, -9.0), v2(12.0, 9.0)),
        );
    }

    #[test]
    fn pic_square_45_unit_structure() {
        let t = pic_square_45();
        assert_eq!(t.cells.len(), 5);
        // Two seed classes — seed = the pattern-colour class, the law
        // shared with pic_4_8_8_90's "12 faces in two seed classes":
        // seed 0 = the diamond (1 face), seed 1 = the four congruent
        // corner triangles (one class, one seed). Census (1, 4).
        assert_eq!(
            t.cells.iter().filter(|c| c.seed == 0).count(),
            1,
            "seed census: one diamond (seed 0)"
        );
        assert_eq!(
            t.cells.iter().filter(|c| c.seed == 1).count(),
            4,
            "seed census: four corner triangles in one class (seed 1)"
        );
        assert!(
            t.cells.iter().all(|c| c.seed <= 1),
            "no seed outside the two classes"
        );

        // Exact dyadic construction: every coordinate is a (1/2)·Z dyadic.
        for c in &t.cells {
            for p in &c.poly.pts {
                assert!(on_half_grid(p.x), "vertex x {} off the grid", p.x);
                assert!(on_half_grid(p.y), "vertex y {} off the grid", p.y);
            }
        }

        // Σ(cell areas) = |det(lattice)| = 1 exactly (dyadic spike):
        // 1/2 + 4·(1/8) = 1.
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 1.0).abs() < 1e-12);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-12, "Σ areas {sum} vs det {det}");

        // Seed 0 — inscribed midpoint diamond [M0, M1, M2, M3]: a square
        // of side √2/2 (all angles 90°), area 1/2, centred at (1/2, 1/2).
        let dia = &t.cells.iter().find(|c| c.seed == 0).unwrap().poly.pts;
        assert_eq!(dia.len(), 4);
        assert!(
            (t.cells.iter().find(|c| c.seed == 0).unwrap().poly.area() - 0.5).abs() < 1e-12,
            "diamond area = 1/2"
        );
        for i in 0..4 {
            assert!(
                near(norm(sub(dia[(i + 1) % 4], dia[i])), core::f64::consts::FRAC_1_SQRT_2),
                "diamond side = sqrt(2)/2"
            );
        }
        for a in angles_deg(dia) {
            assert!(near(a, 90.0), "diamond angle {a}");
        }
        let cx = dia.iter().map(|p| p.x).sum::<f64>() / 4.0;
        let cy = dia.iter().map(|p| p.y).sum::<f64>() / 4.0;
        assert!(near(cx, 0.5) && near(cy, 0.5), "diamond centre (1/2, 1/2)");

        // Seed 1 — the four corner 45-45-90 triangles at V0..V3 (one
        // class): legs 1/2 along the substrate edges, hypotenuse² 1/2 on
        // a wall chord, area 1/8; the right angle sits at the lattice
        // vertex.
        let vk = [v2(0.0, 0.0), v2(1.0, 0.0), v2(1.0, 1.0), v2(0.0, 1.0)];
        let mut covered = [false; 4];
        for c in t.cells.iter().filter(|c| c.seed == 1) {
            let v = &c.poly.pts;
            assert_eq!(v.len(), 3);
            assert!((c.poly.area() - 0.125).abs() < 1e-12, "triangle area = 1/8");
            let mut sides: Vec<f64> = (0..3).map(|i| norm(sub(v[(i + 1) % 3], v[i]))).collect();
            sides.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(sides[0], 0.5) && near(sides[1], 0.5)
                    && near(sides[2], core::f64::consts::FRAC_1_SQRT_2),
                "triangle sides {sides:?} ≠ [1/2, 1/2, sqrt(2)/2]"
            );
            let mut ang = angles_deg(v);
            ang.sort_by(|a, b| a.partial_cmp(b).unwrap());
            assert!(
                near(ang[0], 45.0) && near(ang[1], 45.0) && near(ang[2], 90.0),
                "triangle angles {ang:?} ≠ [45, 45, 90]"
            );
            // Exactly one lattice vertex per triangle, and the four
            // triangles cover V0..V3 exactly once each.
            let hits: Vec<usize> = (0..4)
                .filter(|k| v.iter().any(|p| norm(sub(*p, vk[*k])) < 1e-12))
                .collect();
            assert_eq!(hits.len(), 1, "triangle carries exactly one lattice vertex");
            covered[hits[0]] = true;
        }
        assert!(
            covered.iter().all(|&s| s),
            "the four seed-1 triangles cover V0..V3 once each"
        );

        // Corner census per cell: exactly {45°, 90°} × {8, 8} — the
        // δ = 45° partition's spike census (diamond 4×90°, each triangle
        // 45°+45°+90°).
        let mut census = [0usize; 2];
        for c in &t.cells {
            for a in angles_deg(&c.poly.pts) {
                if near(a, 45.0) {
                    census[0] += 1;
                } else {
                    assert!(near(a, 90.0), "angle {a} outside {{45, 90}}");
                    census[1] += 1;
                }
            }
        }
        assert_eq!(census, [8, 8], "corner census 45/90");
    }

    #[test]
    fn pic_square_45_symmetry_is_p4m() {
        let t = pic_square_45();
        let faces = all_faces(&t);

        // Positive probes: each must map every face to a face. All
        // matrices are exact integer/reflection maps (no trig). The probe
        // set was verified face-by-face in exact rational arithmetic by
        // the derivation spike (.scratch/pic-square-sweep/).
        let positives: Vec<(&str, Isometry)> = vec![
            ("rot90 @ lattice point (0, 0)", Box::new(|p| v2(-p.y, p.x))),
            (
                "rot90 @ diamond centre (1/2, 1/2)",
                Box::new(|p| v2(1.0 - p.y, p.x)),
            ),
            ("rot180 @ lattice point (0, 0)", Box::new(|p| v2(-p.x, -p.y))),
            ("rot180 @ midpoint (1/2, 0)", Box::new(|p| v2(1.0 - p.x, -p.y))),
            ("rot180 @ midpoint (0, 1/2)", Box::new(|p| v2(-p.x, 1.0 - p.y))),
            ("mirror x = 0", Box::new(|p| v2(-p.x, p.y))),
            ("mirror x = 1/2", Box::new(|p| v2(1.0 - p.x, p.y))),
            ("mirror y = 0", Box::new(|p| v2(p.x, -p.y))),
            ("mirror y = 1/2", Box::new(|p| v2(p.x, 1.0 - p.y))),
            ("mirror y = x", Box::new(|p| v2(p.y, p.x))),
            ("mirror y = 1 - x", Box::new(|p| v2(1.0 - p.y, 1.0 - p.x))),
        ];
        for (label, f) in &positives {
            for (i, face) in faces.iter().enumerate() {
                assert!(
                    image_is_a_face(&t, face, f),
                    "{label} must be a symmetry but fails on face {i}"
                );
            }
        }

        // Negative probes: the symmetry group is EXACTLY p4m — a
        // midpoint 4-fold (edge midpoints are 2-fold, not 4-fold), a
        // quarter-step rotation off every 4-fold site, and an off-axis
        // mirror must all fail on some face.
        let negatives: Vec<(&str, Isometry)> = vec![
            (
                "rot90 @ midpoint (1/2, 0)",
                Box::new(|p| v2(0.5 - p.y, p.x - 0.5)),
            ),
            (
                "rot90 @ (1/4, 1/4)",
                Box::new(|p| v2(0.25 - (p.y - 0.25), 0.25 + (p.x - 0.25))),
            ),
            ("mirror y = 1/4", Box::new(|p| v2(p.x, 0.5 - p.y))),
        ];
        for (label, f) in &negatives {
            let fails = faces.iter().filter(|face| !image_is_a_face(&t, face, f)).count();
            assert!(fails > 0, "{label} must NOT be a symmetry");
        }
    }

    #[test]
    fn pic_square_45_symmetry_metadata() {
        let t = pic_square_45();
        assert_eq!(t.id, "pic-square-45");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
    }
}


/// M94 Hankin-method engine tests: output equivalence with the validated
/// 40-dps Python prototype (machine-transcribed expectations), engine
/// invariants, and the standard registry checks for the three shipped
/// configurations.
#[cfg(test)]
mod hankin_engine_tests {
    use super::hankin;
    use super::hankin_3_12_12;
    use super::hankin_3_3_3_4_4;
    use super::hankin_3_3_4_3_4;
    use super::hankin_3_4_6_4;
    use super::hankin_3_6_3_6;
    use super::hankin_4_6_12;
    use super::hankin_4_8_8;
    use super::hankin_4_8_8_rosette_transform;
    use super::hankin_hex;
    use super::hankin_square_two_point;
    use tess_core::geometry::Vec2;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Rebuild canonical faces from the flat machine-transcribed arrays.
    fn expected_faces(verts: &[f64], lens: &[usize]) -> Vec<Vec<Vec2>> {
        let mut out = Vec::new();
        let mut k = 0;
        for &n in lens {
            let face: Vec<Vec2> = verts[k..k + 2 * n]
                .chunks_exact(2)
                .map(|c| v2(c[0], c[1]))
                .collect();
            k += 2 * n;
            out.push(face);
        }
        out
    }

    fn assert_faces_match(actual: &[Vec<Vec2>], expected: &[Vec<Vec2>], label: &str) {
        assert_eq!(
            actual.len(),
            expected.len(),
            "{label}: face count {} vs expected {}",
            actual.len(),
            expected.len()
        );
        for (a, e) in actual.iter().zip(expected.iter()) {
            assert_eq!(a.len(), e.len(), "{label}: vertex count differs");
            for (p, q) in a.iter().zip(e.iter()) {
                assert!(
                    (p.x - q.x).abs() < 1e-9 && (p.y - q.y).abs() < 1e-9,
                    "{label}: vertex {p} vs expected ({}, {})",
                    q.x,
                    q.y
                );
            }
        }
    }

    #[test]
    fn engine_matches_prototype_4_8_8() {
        let (cells, report) = hankin::build_cells(
            &hankin_4_8_8::tiles(),
            hankin_4_8_8::THETA_E_DEG,
            hankin_4_8_8::DELTA,
        );
        assert!(report.complete, "octagon+diamond pairing must be complete");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![9, 5], "face census per tile class");
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
            assert_eq!(r.rays, r.pairs * 2, "every ray paired exactly once");
        }
        // Output equivalence against the machine-transcribed prototype.
        let expected: Vec<Vec<Vec2>> = expected_faces(
            hankin_4_8_8::EXPECTED_0_VERTS,
            hankin_4_8_8::EXPECTED_0_LENS,
        )
        .into_iter()
        .chain(expected_faces(
            hankin_4_8_8::EXPECTED_1_VERTS,
            hankin_4_8_8::EXPECTED_1_LENS,
        ))
        .collect();
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-4-8-8");
    }

    #[test]
    fn engine_matches_prototype_4_6_12() {
        let (cells, report) = hankin::build_cells(
            &hankin_4_6_12::tiles(),
            hankin_4_6_12::THETA_E_DEG,
            hankin_4_6_12::DELTA,
        );
        assert!(report.complete);
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![13, 5, 5, 5, 7, 7], "face census per tile class");
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
            assert_eq!(r.rays, r.pairs * 2);
        }
        let mut expected: Vec<Vec<Vec2>> = Vec::new();
        for k in 0..6 {
            expected.extend(match k {
                0 => expected_faces(hankin_4_6_12::EXPECTED_0_VERTS, hankin_4_6_12::EXPECTED_0_LENS),
                1 => expected_faces(hankin_4_6_12::EXPECTED_1_VERTS, hankin_4_6_12::EXPECTED_1_LENS),
                2 => expected_faces(hankin_4_6_12::EXPECTED_2_VERTS, hankin_4_6_12::EXPECTED_2_LENS),
                3 => expected_faces(hankin_4_6_12::EXPECTED_3_VERTS, hankin_4_6_12::EXPECTED_3_LENS),
                4 => expected_faces(hankin_4_6_12::EXPECTED_4_VERTS, hankin_4_6_12::EXPECTED_4_LENS),
                _ => expected_faces(hankin_4_6_12::EXPECTED_5_VERTS, hankin_4_6_12::EXPECTED_5_LENS),
            });
        }
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-4-6-12");
    }

    #[test]
    fn engine_matches_prototype_hex_two_point() {
        let (cells, report) = hankin::build_cells(
            &hankin_hex::tiles(),
            hankin_hex::THETA_E_DEG,
            hankin_hex::DELTA,
        );
        assert!(report.complete);
        let r0 = &report.per_tile[0];
        assert_eq!((r0.rays, r0.pairs, r0.faces), (12, 6, 13));
        assert!((r0.area_sum - r0.tile_area).abs() < 1e-9);
        assert_faces_match(
            &cells.iter().map(|c| c.poly.pts.clone()).collect::<Vec<_>>(),
            &expected_faces(hankin_hex::EXPECTED_0_VERTS, hankin_hex::EXPECTED_0_LENS),
            "hankin-hex-two-point",
        );
    }

    #[test]
    fn engine_matches_emission_3_12_12() {
        // M99: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from the Rust engine itself, so
        // this test pins the self-consistency of that emission.
        let (cells, report) = hankin::build_cells(
            &hankin_3_12_12::tiles(),
            hankin_3_12_12::THETA_E_DEG,
            hankin_3_12_12::DELTA,
        );
        assert!(report.complete);
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![13, 4, 4], "face census per tile class");
        let rays: Vec<usize> = report.per_tile.iter().map(|r| r.rays).collect();
        let pairs: Vec<usize> = report.per_tile.iter().map(|r| r.pairs).collect();
        assert_eq!(rays, vec![24, 6, 6], "rays per tile class");
        assert_eq!(pairs, vec![12, 3, 3], "pairs per tile class");
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
            assert_eq!(r.rays, r.pairs * 2);
        }
        let mut expected: Vec<Vec<Vec2>> = Vec::new();
        for k in 0..3 {
            expected.extend(match k {
                0 => expected_faces(hankin_3_12_12::EXPECTED_0_VERTS, hankin_3_12_12::EXPECTED_0_LENS),
                1 => expected_faces(hankin_3_12_12::EXPECTED_1_VERTS, hankin_3_12_12::EXPECTED_1_LENS),
                _ => expected_faces(hankin_3_12_12::EXPECTED_2_VERTS, hankin_3_12_12::EXPECTED_2_LENS),
            });
        }
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-3-12-12");
    }

    #[test]
    fn engine_matches_emission_square_two_point() {
        // M99: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from the Rust engine itself, so
        // this test pins the self-consistency of that emission.
        let (cells, report) = hankin::build_cells(
            &hankin_square_two_point::tiles(),
            hankin_square_two_point::THETA_E_DEG,
            hankin_square_two_point::DELTA,
        );
        assert!(report.complete);
        let r0 = &report.per_tile[0];
        assert_eq!((r0.rays, r0.pairs, r0.faces), (8, 4, 7));
        assert!((r0.area_sum - r0.tile_area).abs() < 1e-9);
        assert_faces_match(
            &cells.iter().map(|c| c.poly.pts.clone()).collect::<Vec<_>>(),
            &expected_faces(
                hankin_square_two_point::EXPECTED_0_VERTS,
                hankin_square_two_point::EXPECTED_0_LENS,
            ),
            "hankin-square-two-point",
        );
    }

    #[test]
    fn engine_matches_emission_3_6_3_6() {
        // M100: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from the Rust engine itself, so
        // this test pins the self-consistency of that emission. The
        // hexagon tile pairs completely; the two triangle tiles pair
        // with nothing (0 pairs) and their motif stays the original
        // single-face triangle, so the whole-cell report is not
        // "complete" and per-tile completeness is asserted instead.
        let (cells, report) = hankin::build_cells(
            &hankin_3_6_3_6::tiles(),
            hankin_3_6_3_6::THETA_E_DEG,
            hankin_3_6_3_6::DELTA,
        );
        assert!(!report.complete, "triangle tiles are unpaired by design");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![7, 1, 1], "face census per tile class");
        let rays: Vec<usize> = report.per_tile.iter().map(|r| r.rays).collect();
        let pairs: Vec<usize> = report.per_tile.iter().map(|r| r.pairs).collect();
        assert_eq!(rays, vec![12, 6, 6], "rays per tile class");
        assert_eq!(pairs, vec![6, 0, 0], "pairs per tile class");
        assert!(report.per_tile[0].complete, "hexagon pairing must be complete");
        assert!(!report.per_tile[1].complete, "triangle tiles stay unpaired");
        assert!(!report.per_tile[2].complete, "triangle tiles stay unpaired");
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
        }
        let mut expected: Vec<Vec<Vec2>> = Vec::new();
        for k in 0..3 {
            expected.extend(match k {
                0 => expected_faces(hankin_3_6_3_6::EXPECTED_0_VERTS, hankin_3_6_3_6::EXPECTED_0_LENS),
                1 => expected_faces(hankin_3_6_3_6::EXPECTED_1_VERTS, hankin_3_6_3_6::EXPECTED_1_LENS),
                _ => expected_faces(hankin_3_6_3_6::EXPECTED_2_VERTS, hankin_3_6_3_6::EXPECTED_2_LENS),
            });
        }
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-3-6-3-6");
    }

    #[test]
    fn engine_matches_emission_3_4_6_4() {
        // M100: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from the Rust engine itself, so
        // this test pins the self-consistency of that emission. The
        // hexagon tile pairs completely; the three square tiles pair
        // with nothing (0 pairs) and their motif stays the original
        // single-face square; the two triangle tiles sit in the
        // 4-subdivision limit (3 pairs, 4 side-1/2 equilateral
        // faces each), so the whole-cell report is not "complete"
        // and per-tile completeness is asserted instead.
        let (cells, report) = hankin::build_cells(
            &hankin_3_4_6_4::tiles(),
            hankin_3_4_6_4::THETA_E_DEG,
            hankin_3_4_6_4::DELTA,
        );
        assert!(!report.complete, "square tiles are unpaired by design");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![7, 1, 1, 1, 4, 4], "face census per tile instance");
        let rays: Vec<usize> = report.per_tile.iter().map(|r| r.rays).collect();
        let pairs: Vec<usize> = report.per_tile.iter().map(|r| r.pairs).collect();
        assert_eq!(rays, vec![12, 8, 8, 8, 6, 6], "rays per tile instance");
        assert_eq!(pairs, vec![6, 0, 0, 0, 3, 3], "pairs per tile instance");
        assert!(report.per_tile[0].complete, "hexagon pairing must be complete");
        for i in 1..4 {
            assert!(!report.per_tile[i].complete, "square tiles stay unpaired");
            assert_eq!(report.per_tile[i].faces, 1, "square motif stays a single face");
        }
        assert!(report.per_tile[4].complete, "triangle 4-subdivision is complete");
        assert!(report.per_tile[5].complete, "triangle 4-subdivision is complete");
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
        }
        let mut expected: Vec<Vec<Vec2>> = Vec::new();
        for k in 0..6 {
            expected.extend(match k {
                0 => expected_faces(hankin_3_4_6_4::EXPECTED_0_VERTS, hankin_3_4_6_4::EXPECTED_0_LENS),
                1 => expected_faces(hankin_3_4_6_4::EXPECTED_1_VERTS, hankin_3_4_6_4::EXPECTED_1_LENS),
                2 => expected_faces(hankin_3_4_6_4::EXPECTED_2_VERTS, hankin_3_4_6_4::EXPECTED_2_LENS),
                3 => expected_faces(hankin_3_4_6_4::EXPECTED_3_VERTS, hankin_3_4_6_4::EXPECTED_3_LENS),
                4 => expected_faces(hankin_3_4_6_4::EXPECTED_4_VERTS, hankin_3_4_6_4::EXPECTED_4_LENS),
                _ => expected_faces(hankin_3_4_6_4::EXPECTED_5_VERTS, hankin_3_4_6_4::EXPECTED_5_LENS),
            });
        }
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-3-4-6-4");
    }

    #[test]
    fn engine_matches_emission_3_3_3_4_4() {
        // M107: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from the Rust engine itself, so
        // this test pins the self-consistency of that emission. All
        // three tile instances pair completely at θK = 60°: both
        // triangles in the side-1/2 4-subdivision limit (3 pairs, 4
        // equilateral faces each) and the square in its 5-face motif
        // (4 pairs, four corner quadrilaterals + central octagon).
        let (cells, report) = hankin::build_cells(
            &hankin_3_3_3_4_4::tiles(),
            hankin_3_3_3_4_4::THETA_E_DEG,
            hankin_3_3_3_4_4::DELTA,
        );
        assert!(report.complete, "all three tiles must pair completely");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(lens, vec![4, 4, 5], "face census per tile instance");
        let rays: Vec<usize> = report.per_tile.iter().map(|r| r.rays).collect();
        let pairs: Vec<usize> = report.per_tile.iter().map(|r| r.pairs).collect();
        assert_eq!(rays, vec![6, 6, 8], "rays per tile instance");
        assert_eq!(pairs, vec![3, 3, 4], "pairs per tile instance");
        for r in &report.per_tile {
            assert!(r.complete, "every tile pairs completely");
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
        }
        let mut expected: Vec<Vec<Vec2>> = Vec::new();
        for k in 0..3 {
            expected.extend(match k {
                0 => expected_faces(hankin_3_3_3_4_4::EXPECTED_0_VERTS, hankin_3_3_3_4_4::EXPECTED_0_LENS),
                1 => expected_faces(hankin_3_3_3_4_4::EXPECTED_1_VERTS, hankin_3_3_3_4_4::EXPECTED_1_LENS),
                _ => expected_faces(hankin_3_3_3_4_4::EXPECTED_2_VERTS, hankin_3_3_3_4_4::EXPECTED_2_LENS),
            });
        }
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-3-3-3-4-4");
    }

    #[test]
    fn engine_matches_emission_3_3_4_3_4() {
        // M111: no 40-dps Python prototype for this substrate — the
        // expectations were emitted from a faithful f64 port of the
        // Rust engine (the M111 spike) and cross-audited exactly in
        // the Q(√2, √3) ring, so this test pins the self-consistency
        // of that emission. All twelve tile instances pair completely
        // at θK = 60°: each of the four square tiles in its 5-face
        // motif (4 pairs: four corner quadrilaterals + central
        // octagon) and each of the eight triangle tiles in the
        // side-1/2 4-subdivision limit (3 pairs, four equilateral
        // faces each) — 52 faces per lattice cell.
        let (cells, report) = hankin::build_cells(
            &hankin_3_3_4_3_4::tiles(),
            hankin_3_3_4_3_4::THETA_E_DEG,
            hankin_3_3_4_3_4::DELTA,
        );
        assert!(report.complete, "all twelve tiles must pair completely");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        assert_eq!(
            lens,
            vec![5, 5, 5, 5, 4, 4, 4, 4, 4, 4, 4, 4],
            "face census per tile instance"
        );
        let rays: Vec<usize> = report.per_tile.iter().map(|r| r.rays).collect();
        let pairs: Vec<usize> = report.per_tile.iter().map(|r| r.pairs).collect();
        assert_eq!(
            rays,
            vec![8, 8, 8, 8, 6, 6, 6, 6, 6, 6, 6, 6],
            "rays per tile instance"
        );
        assert_eq!(
            pairs,
            vec![4, 4, 4, 4, 3, 3, 3, 3, 3, 3, 3, 3],
            "pairs per tile instance"
        );
        for r in &report.per_tile {
            assert!(r.complete, "every tile pairs completely");
            assert!((r.area_sum - r.tile_area).abs() < 1e-9);
        }
        let expected = expected_faces(
            hankin_3_3_4_3_4::EXPECTED_N_VERTS,
            hankin_3_3_4_3_4::EXPECTED_LENS,
        );
        let actual: Vec<Vec<Vec2>> = cells.iter().map(|c| c.poly.pts.clone()).collect();
        assert_faces_match(&actual, &expected, "hankin-3-3-4-3-4");
    }

    #[test]
    fn theta_parameters_are_conjugate() {
        // Engine angle θe = 90° − Kaplan contact angle θK, for every
        // shipped configuration (the constants were emitted separately,
        // so this pins their relationship independently).
        assert!((hankin_4_8_8::THETA_E_DEG - (90.0 - hankin_4_8_8::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_4_6_12::THETA_E_DEG - (90.0 - hankin_4_6_12::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_hex::THETA_E_DEG - (90.0 - hankin_hex::THETA_K_DEG)).abs() < 1e-12);
assert!((hankin_3_12_12::THETA_E_DEG - (90.0 - hankin_3_12_12::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_square_two_point::THETA_E_DEG - (90.0 - hankin_square_two_point::THETA_K_DEG)).abs() < 1e-12);
assert!((hankin_4_8_8_rosette_transform::THETA_E_DEG
            - (90.0 - hankin_4_8_8_rosette_transform::THETA_K_DEG))
            .abs()
            < 1e-12);
        assert!((hankin_3_6_3_6::THETA_E_DEG - (90.0 - hankin_3_6_3_6::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_3_4_6_4::THETA_E_DEG - (90.0 - hankin_3_4_6_4::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_3_3_3_4_4::THETA_E_DEG - (90.0 - hankin_3_3_3_4_4::THETA_K_DEG)).abs() < 1e-12);
        assert!((hankin_3_3_4_3_4::THETA_E_DEG - (90.0 - hankin_3_3_4_3_4::THETA_K_DEG)).abs() < 1e-12);
    }
}


/// M94 Hankin tiling tests: registry-level invariants for the three
/// configurations (cell census, seed orbits, area identity, symmetry
/// metadata, coverage).
#[cfg(test)]
mod hankin_4_8_8_tests {
    use super::hankin_4_8_8::hankin_4_8_8_rosette;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_4_8_8_covers_region() {
        check_covers(
            &hankin_4_8_8_rosette(),
            "hankin-4-8-8-rosette",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_rotated_scaled() {
        check_rotated(
            &hankin_4_8_8_rosette(),
            "hankin-4-8-8-rosette(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_4_8_8_deterministic() {
        check_det(
            &hankin_4_8_8_rosette(),
            "hankin-4-8-8-rosette",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_unit_structure() {
        let t = hankin_4_8_8_rosette();
        assert_eq!(t.cells.len(), 14);
        // Machine-transcribed seed layout: 4 orbit classes in canonical
        // face order.
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_4_8_8::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        let a = 1.0 + core::f64::consts::SQRT_2;
        assert!((det - a * a).abs() < 1e-9);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_4_8_8_symmetry_metadata() {
        let t = hankin_4_8_8_rosette();
        assert_eq!(t.id, "hankin-4-8-8-rosette");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}

#[cfg(test)]
mod hankin_4_6_12_tests {
    use super::hankin_4_6_12::hankin_4_6_12;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_4_6_12_covers_region() {
        check_covers(
            &hankin_4_6_12(),
            "hankin-4-6-12",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_4_6_12_rotated_scaled() {
        check_rotated(
            &hankin_4_6_12(),
            "hankin-4-6-12(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_4_6_12_deterministic() {
        check_det(
            &hankin_4_6_12(),
            "hankin-4-6-12",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_4_6_12_unit_structure() {
        let t = hankin_4_6_12();
        assert_eq!(t.cells.len(), 42, "13 + 3×5 + 2×7 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_4_6_12::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        let s = 3.0 + RT3;
        assert!((det - s * s * RT3 / 2.0).abs() < 1e-9);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_4_6_12_symmetry_metadata() {
        let t = hankin_4_6_12();
        assert_eq!(t.id, "hankin-4-6-12");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}

#[cfg(test)]
mod hankin_hex_tests {
    use super::hankin_hex::hankin_hex_two_point;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_hex_covers_region() {
        check_covers(
            &hankin_hex_two_point(),
            "hankin-hex-two-point",
            BBox::new(Vec2::new(-16.0, -14.0), Vec2::new(16.0, 14.0)),
        );
    }

    #[test]
    fn hankin_hex_rotated_scaled() {
        check_rotated(
            &hankin_hex_two_point(),
            "hankin-hex-two-point(rot20,scale0.6)",
            BBox::new(Vec2::new(-16.0, -14.0), Vec2::new(16.0, 14.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_hex_deterministic() {
        check_det(
            &hankin_hex_two_point(),
            "hankin-hex-two-point",
            BBox::new(Vec2::new(-8.0, -7.0), Vec2::new(8.0, 7.0)),
        );
    }

    #[test]
    fn hankin_hex_unit_structure() {
        let t = hankin_hex_two_point();
        assert_eq!(t.cells.len(), 13, "12 motif faces + 1 centre dodecagon");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_hex::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 3.0f64.sqrt() / 2.0 * 3.0).abs() < 1e-9, "det = |u1×u2| = 3√3/2");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_hex_symmetry_metadata() {
        let t = hankin_hex_two_point();
        assert_eq!(t.id, "hankin-hex-two-point");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M99 Hankin twelvefold khatam tests: registry-level invariants for the
/// 3.12.12 configuration (cell census, seed orbits, area identity,
/// symmetry metadata, coverage).
#[cfg(test)]
mod hankin_3_12_12_tests {
    use super::hankin_3_12_12::hankin_3_12_12;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_3_12_12_covers_region() {
        check_covers(
            &hankin_3_12_12(),
            "hankin-3-12-12",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_3_12_12_rotated_scaled() {
        check_rotated(
            &hankin_3_12_12(),
            "hankin-3-12-12(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_3_12_12_deterministic() {
        check_det(
            &hankin_3_12_12(),
            "hankin-3-12-12",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_3_12_12_unit_structure() {
        let t = hankin_3_12_12();
        assert_eq!(t.cells.len(), 21, "13 + 4 + 4 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_3_12_12::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        assert!((det - (6.0 + 7.0 * RT3 / 2.0)).abs() < 1e-9);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_3_12_12_symmetry_metadata() {
        let t = hankin_3_12_12();
        assert_eq!(t.id, "hankin-3-12-12");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M99 hankin-square-two-point tests: registry-level invariants
/// (cell census, seed orbits, area identity, symmetry metadata,
/// coverage).
#[cfg(test)]
mod hankin_square_two_point_tests {
    use super::hankin_square_two_point::hankin_square_two_point;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_square_two_point_covers_region() {
        check_covers(
            &hankin_square_two_point(),
            "hankin-square-two-point",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_square_two_point_rotated_scaled() {
        check_rotated(
            &hankin_square_two_point(),
            "hankin-square-two-point(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_square_two_point_deterministic() {
        check_det(
            &hankin_square_two_point(),
            "hankin-square-two-point",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_square_two_point_unit_structure() {
        let t = hankin_square_two_point();
        assert_eq!(t.cells.len(), 7, "4 + 2 + 1 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_square_two_point::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 1.0).abs() < 1e-9, "unit square lattice det");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_square_two_point_symmetry_metadata() {
        let t = hankin_square_two_point();
        assert_eq!(t.id, "hankin-square-two-point");
        assert_eq!(t.group, WallpaperGroup::Cmm);
        assert_eq!(t.lattice_kind, LatticeKind::CenteredRectangular);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M100 hankin-3-6-3-6 tests: registry-level invariants (cell census,
/// seed orbits, area identity, symmetry metadata, coverage).
#[cfg(test)]
mod hankin_3_6_3_6_tests {
    use super::hankin_3_6_3_6::hankin_3_6_3_6;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_3_6_3_6_covers_region() {
        check_covers(
            &hankin_3_6_3_6(),
            "hankin-3-6-3-6",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_3_6_3_6_rotated_scaled() {
        check_rotated(
            &hankin_3_6_3_6(),
            "hankin-3-6-3-6(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_3_6_3_6_deterministic() {
        check_det(
            &hankin_3_6_3_6(),
            "hankin-3-6-3-6",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_3_6_3_6_unit_structure() {
        let t = hankin_3_6_3_6();
        assert_eq!(t.cells.len(), 9, "7 + 1 + 1 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_3_6_3_6::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        assert!((det - 2.0 * RT3).abs() < 1e-9, "per-cell area 2√3");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_3_6_3_6_symmetry_metadata() {
        let t = hankin_3_6_3_6();
        assert_eq!(t.id, "hankin-3-6-3-6");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M100 hankin-3-4-6-4 tests: registry-level invariants (cell census,
/// seed orbits, area identity, symmetry metadata, coverage).
#[cfg(test)]
mod hankin_3_4_6_4_tests {
    use super::hankin_3_4_6_4::hankin_3_4_6_4;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_3_4_6_4_covers_region() {
        check_covers(
            &hankin_3_4_6_4(),
            "hankin-3-4-6-4",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_3_4_6_4_rotated_scaled() {
        check_rotated(
            &hankin_3_4_6_4(),
            "hankin-3-4-6-4(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_3_4_6_4_deterministic() {
        check_det(
            &hankin_3_4_6_4(),
            "hankin-3-4-6-4",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_3_4_6_4_unit_structure() {
        let t = hankin_3_4_6_4();
        assert_eq!(t.cells.len(), 18, "7 + 3 + 8 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_3_4_6_4::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        assert!((det - (2.0 * RT3 + 3.0)).abs() < 1e-9, "per-cell area 4√3/2 + 3");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_3_4_6_4_symmetry_metadata() {
        let t = hankin_3_4_6_4();
        assert_eq!(t.id, "hankin-3-4-6-4");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M107 hankin-3-3-3-4-4 tests: registry-level invariants (cell census,
/// seed orbits, area identity, symmetry metadata, coverage).
#[cfg(test)]
mod hankin_3_3_3_4_4_tests {
    use super::hankin_3_3_3_4_4::hankin_3_3_3_4_4;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_3_3_3_4_4_covers_region() {
        check_covers(
            &hankin_3_3_3_4_4(),
            "hankin-3-3-3-4-4",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_3_3_3_4_4_rotated_scaled() {
        check_rotated(
            &hankin_3_3_3_4_4(),
            "hankin-3-3-3-4-4(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_3_3_3_4_4_deterministic() {
        check_det(
            &hankin_3_3_3_4_4(),
            "hankin-3-3-3-4-4",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_3_3_3_4_4_unit_structure() {
        let t = hankin_3_3_3_4_4();
        assert_eq!(t.cells.len(), 13, "4 + 4 + 5 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_3_3_3_4_4::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        assert!((det - (1.0 + 0.5 * RT3)).abs() < 1e-9, "per-cell area 1 + √3/2");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_3_3_3_4_4_symmetry_metadata() {
        let t = hankin_3_3_3_4_4();
        assert_eq!(t.id, "hankin-3-3-3-4-4");
        assert_eq!(t.group, WallpaperGroup::Cmm);
        assert_eq!(t.lattice_kind, LatticeKind::CenteredRectangular);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


/// M111 hankin-3-3-4-3-4 tests: registry-level invariants (cell census,
/// seed orbits, area identity, symmetry metadata, coverage).
#[cfg(test)]
mod hankin_3_3_4_3_4_tests {
    use super::hankin_3_3_4_3_4::hankin_3_3_4_3_4;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_3_3_4_3_4_covers_region() {
        check_covers(
            &hankin_3_3_4_3_4(),
            "hankin-3-3-4-3-4",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_3_3_4_3_4_rotated_scaled() {
        check_rotated(
            &hankin_3_3_4_3_4(),
            "hankin-3-3-4-3-4(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_3_3_4_3_4_deterministic() {
        check_det(
            &hankin_3_3_4_3_4(),
            "hankin-3-3-4-3-4",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_3_3_4_3_4_unit_structure() {
        let t = hankin_3_3_4_3_4();
        assert_eq!(t.cells.len(), 52, "4×5 + 8×4 faces per lattice cell");
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(
            seeds,
            crate::hankin_3_3_4_3_4::EXPECTED_SEEDS.to_vec(),
            "seed layout"
        );
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        // √3 as a literal: std's SQRT_3 constant is still unstable.
        const RT3: f64 = 1.732_050_807_568_877_2;
        assert!((det - (4.0 + 2.0 * RT3)).abs() < 1e-9, "per-cell area (1 + √3)²");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_3_3_4_3_4_symmetry_metadata() {
        let t = hankin_3_3_4_3_4();
        assert_eq!(t.id, "hankin-3-3-4-3-4");
        assert_eq!(t.group, WallpaperGroup::P4g);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}


// ---------------------------------------------------------------------
// M99: rosette transform (Kaplan dissertation §3.8) — the r′ formula,
// the two per-tile rules on the 4.8.8 substrate shapes, and the
// edge-to-edge / exactly-once invariants of the transformed table
// (the dual.rs house patterns, applied to the pre-inference template).
// ---------------------------------------------------------------------
#[cfg(test)]
mod rosette_transform_tests {
    use super::hankin_4_8_8_rosette_transform::{transformed_cells, LATTICE, TILE_0, TILE_1};
    use super::rosette_transform::{self, Rule};
    use crate::lattice::{similarity_map, LatticeTiling, SeedPattern, SIMILARITY_PARAMS};
    use std::collections::HashMap;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::params::ParamSet;
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};
    use tess_core::tiling::{Query, Tiling};
    use tess_core::view::ColorMode;
    use tess_core::TilingCategory;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    /// Absolute shoelace area (house pattern, as in `dual::signed_area`).
    fn area(pts: &[Vec2]) -> f64 {
        let mut s = 0.0;
        for i in 0..pts.len() {
            let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
            s += a.x * b.y - b.x * a.y;
        }
        s.abs() / 2.0
    }

    /// Test-view lattice tiling of the transformed table: the edge
    /// census and exactly-once checks run through the Tiling trait.
    fn transformed_table() -> LatticeTiling {
        let (cells, _rep) = transformed_cells();
        LatticeTiling {
            id: "rosette-transformed-4-8-8",
            name: "rosette-transformed 4.8.8 (test view)",
            description: "test view of the M99 transformed substrate",
            lattice: LATTICE,
            cells,
            offset: Vec2::ZERO,
            group: WallpaperGroup::P4m,
            lattice_kind: LatticeKind::Square,
            category: TilingCategory::Islamic,
            secondary: &[],
            seed_pattern: SeedPattern::Uniform,
            params: &SIMILARITY_PARAMS,
            make_map: similarity_map,
            color_mode: ColorMode::Pattern,
        }
    }

    #[test]
    fn inner_radius_forms_agree_and_spoke_is_half_side() {
        // The two algebraic forms of the dissertation radius agree to
        // machine precision, and the spoke = half inner side identity
        // (the Rule-1 defining property) holds for the whole range.
        for n in 5usize..=12 {
            let a = rosette_transform::inner_radius(n, 1.0);
            let b = rosette_transform::inner_radius_closed(n, 1.0);
            assert!(
                (a - b).abs() <= 1e-12,
                "n={n}: dissertation form {a} vs closed form {b}"
            );
            let pi_n = std::f64::consts::PI / n as f64;
            let spoke = pi_n.cos() - a; // apothem (r=1) minus r′
            let half_side = a * pi_n.sin(); // s′/2 = r′·sin(π/n)
            assert!(
                (spoke - half_side).abs() <= 1e-12,
                "n={n}: spoke {spoke} vs half inner side {half_side}"
            );
        }
        // Anchor values (r = 1) at the ends of the range.
        assert!(
            (rosette_transform::inner_radius(5, 1.0) - 0.5095254494944288).abs() < 1e-12,
            "n=5 anchor"
        );
        assert!(
            (rosette_transform::inner_radius(12, 1.0) - 0.7673269879789604).abs() < 1e-12,
            "n=12 anchor"
        );
    }

    #[test]
    fn octagon_maps_to_inner_octagon_and_8_pentagons() {
        let (faces, rep) = rosette_transform::transform_tile(&TILE_0);
        assert_eq!(rep.rule, Rule::RegularPolygon);
        assert_eq!(rep.n, 8);
        assert_eq!(faces.len(), 9, "inner octagon + 8 corner pentagons");
        let n5 = faces.iter().filter(|f| f.len() == 5).count();
        let n8 = faces.iter().filter(|f| f.len() == 8).count();
        assert_eq!((n5, n8), (8, 1), "face census");
        let sum: f64 = faces.iter().map(|f| area(f)).sum();
        assert!(
            (sum - rep.tile_area).abs() < 1e-9,
            "area closure {sum} vs {}",
            rep.tile_area
        );
        // Pentagon side multiset: two spokes (s′/2), two half outer
        // edges (the substrate octagon has edge 1 → ½), one inner edge
        // (s′) — all derived from the dissertation formula.
        let mut acc = Vec2::ZERO;
        for p in TILE_0 {
            acc += p;
        }
        let c = acc / 8.0;
        let r = (TILE_0[0] - c).length();
        let pi8 = std::f64::consts::PI / 8.0;
        let rp = rosette_transform::inner_radius(8, r);
        let half_side = rp * pi8.sin(); // s′/2
        let s_prime = 2.0 * half_side;
        let mut want = [half_side, half_side, 0.5, 0.5, s_prime];
        want.sort_by(f64::total_cmp);
        for f in faces.iter().filter(|f| f.len() == 5) {
            let mut got: Vec<f64> = (0..5)
                .map(|k| (f[(k + 1) % 5] - f[k]).length())
                .collect();
            got.sort_by(f64::total_cmp);
            for (g, w) in got.iter().zip(want.iter()) {
                assert!((g - w).abs() < 1e-9, "pentagon side {g} vs {w}");
            }
        }
        // The inner face is the regular octagon of circumradius r′,
        // concentric with the substrate octagon.
        let inner = faces.iter().find(|f| f.len() == 8).unwrap();
        for &p in inner {
            assert!(
                ((p - c).length() - rp).abs() < 1e-9,
                "inner octagon vertex off radius: |{p} − c| vs r′"
            );
        }
    }

    #[test]
    fn square_maps_to_4_half_squares_centre_clustered() {
        // The n = 4 substrate tile falls to the bisector rule: the six
        // pairwise bisector intersections collapse to a single cluster
        // (all four meeting at the centre) and the map is four small
        // squares of side 1/2.
        let (faces, rep) = rosette_transform::transform_tile(&TILE_1);
        assert_eq!(rep.rule, Rule::Bisectors);
        assert_eq!(rep.n, 4);
        assert_eq!(faces.len(), 4, "four small squares");
        assert_eq!(
            rep.intersections,
            4,
            "4 of the 6 bisector pairs meet inside (opposite-side pairs are parallel)"
        );
        assert_eq!(rep.clusters, 1, "all 4 intersections cluster at the centre");
        assert!(rep.clustered, "Kaplan averaging heuristic must fire");
        let sum: f64 = faces.iter().map(|f| area(f)).sum();
        assert!(
            (sum - rep.tile_area).abs() < 1e-9,
            "area closure {sum} vs {}",
            rep.tile_area
        );
        // The only geometric points in the map: the centre, the 4
        // corners, and the 4 edge midpoints — every face vertex must
        // come from that set, and every point of the set must be used.
        let mut pts9: Vec<Vec2> = vec![Vec2::ZERO];
        for i in 0..4 {
            pts9.push(TILE_1[i]);
            pts9.push((TILE_1[i] + TILE_1[(i + 1) % 4]) / 2.0);
        }
        let mut used9 = [false; 9];
        for f in &faces {
            assert_eq!(f.len(), 4, "each face is a quadrilateral");
            for k in 0..4 {
                let e1 = f[(k + 1) % 4] - f[k];
                assert!((e1.length() - 0.5).abs() < 1e-9, "small square side");
                let e2 = f[(k + 2) % 4] - f[(k + 1) % 4];
                assert!(e1.dot(e2).abs() < 1e-9, "small square right angle");
            }
            for &p in f {
                let idx = pts9
                    .iter()
                    .position(|q| (*q - p).length() < 1e-9)
                    .unwrap_or_else(|| panic!("face vertex {p} not in the 9-point set"));
                used9[idx] = true;
            }
        }
        assert!(
            used9.iter().all(|&u| u),
            "every point of the 9-point set is a face vertex"
        );
    }

    #[test]
    fn transformed_488_area_census() {
        let (cells, rep) = transformed_cells();
        assert_eq!(cells.len(), 13, "1 oct + 8 pent + 4 sq per lattice cell");
        assert_eq!(rep.per_tile.len(), 2, "one report per substrate tile");
        for t in &rep.per_tile {
            assert!((t.area_sum - t.tile_area).abs() < 1e-9, "per-tile closure");
        }
        let a = 1.0 + core::f64::consts::SQRT_2;
        assert!((rep.lattice_area - a * a).abs() < 1e-12, "|det| = (1+√2)²");
        let sum: f64 = cells.iter().map(|c| area(&c.poly.pts)).sum();
        assert!(
            (sum - rep.lattice_area).abs() < 1e-9,
            "Σ face areas {sum} vs |det| {}",
            rep.lattice_area
        );
    }

    // ------------------------------------------------------------------
    // Edge census helpers (duplicates of the dual.rs test helpers —
    // those are private to the dual test module).
    // ------------------------------------------------------------------

    /// Inverse of the lattice matrix A = [a1 a2] (basis as columns).
    struct LatticeInv {
        m: [[f64; 2]; 2],
    }

    impl LatticeInv {
        fn new(a1: Vec2, a2: Vec2) -> Option<Self> {
            let det = a1.cross(a2);
            if det.abs() < 1e-12 {
                return None;
            }
            let d = 1.0 / det;
            Some(Self {
                m: [
                    [a2.y * d, -a2.x * d],
                    [-a1.y * d, a1.x * d],
                ],
            })
        }

        /// Lattice (u-space) coordinates of a cell-space point.
        fn apply(&self, p: Vec2) -> Vec2 {
            Vec2::new(
                self.m[0][0] * p.x + self.m[0][1] * p.y,
                self.m[1][0] * p.x + self.m[1][1] * p.y,
            )
        }
    }

    /// Undirected edge key on the 1e-6 grid (AGENTS.md edge-parity
    /// convention; shared edges between lattice translates agree to ~1
    /// ulp).
    fn edge_key(a: Vec2, b: Vec2) -> [i64; 4] {
        let mut k = [
            (a.x * 1e6).round() as i64,
            (a.y * 1e6).round() as i64,
            (b.x * 1e6).round() as i64,
            (b.y * 1e6).round() as i64,
        ];
        if (k[0], k[1]) > (k[2], k[3]) {
            k.swap(0, 2);
            k.swap(1, 3);
        }
        k
    }

    /// The partner table edge for every table edge of `t`: for each
    /// edge of cell `ci`, the unique `(cell, lattice offset)` whose
    /// drawn edge is a lattice translate of it. Panics if any edge has
    /// a different number of partners than one (a table that is not
    /// edge-to-edge at the period level). Result is indexed per cell:
    /// `partners[ci][e]`.
    fn edge_partners(t: &LatticeTiling) -> Vec<Vec<(usize, i64, i64)>> {
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        let inv = LatticeInv::new(a1, a2).expect("non-degenerate lattice");
        let n = t.cells.len();
        let mut partners = Vec::new();
        for ci in 0..n {
            let pts = &t.cells[ci].poly.pts;
            let m = pts.len();
            let mut row = Vec::new();
            for e in 0..m {
                let p = pts[e];
                let q = pts[(e + 1) % m];
                let mut found: Vec<(usize, i64, i64)> = Vec::new();
                for cj in 0..n {
                    let p2 = &t.cells[cj].poly.pts;
                    let m2 = p2.len();
                    for f in 0..m2 {
                        if cj == ci && f == e {
                            continue;
                        }
                        for (pa, pb) in [
                            (p2[f], p2[(f + 1) % m2]),
                            (p2[(f + 1) % m2], p2[f]),
                        ] {
                            for (ta, tb) in [(p, q), (q, p)] {
                                let s = pa - ta;
                                let u = inv.apply(s);
                                if (u.x - u.x.round()).abs() > 1e-6
                                    || (u.y - u.y.round()).abs() > 1e-6
                                {
                                    continue;
                                }
                                if (pb - tb - s).length() > 1e-9 {
                                    continue;
                                }
                                found.push((cj, u.x.round() as i64, u.y.round() as i64));
                                break;
                            }
                        }
                    }
                }
                // Dedup: the same partner edge is one solution, but a
                // non-edge-to-edge table could carry several.
                found.sort();
                found.dedup();
                assert_eq!(
                    found.len(),
                    1,
                    "table edge {} of cell {} has {} partners",
                    e,
                    ci,
                    found.len()
                );
                row.push(found[0]);
            }
            partners.push(row);
        }
        partners
    }

    #[test]
    fn transformed_488_is_edge_to_edge() {
        let t = transformed_table();
        // Period level: every table edge has exactly one partner table
        // edge (0 unpaired edges at the period level).
        let partners = edge_partners(&t);
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        // Tile the window and count each edge by rounded endpoints:
        // interior edges exactly twice (0 T-junctions → n ≤ 2), the
        // partner's window membership decides the expected count.
        let w = 4i64;
        let mut counts: HashMap<[i64; 4], (usize, bool)> = HashMap::new();
        for i in -w..=w {
            for j in -w..=w {
                let tr = a1 * i as f64 + a2 * j as f64;
                for (ci, cell) in t.cells.iter().enumerate() {
                    let pts = &cell.poly.pts;
                    for e in 0..pts.len() {
                        let pa = pts[e] + tr;
                        let pb = pts[(e + 1) % pts.len()] + tr;
                        let (_pc, poi, pojj) = partners[ci][e];
                        let pi = i - poi;
                        let pj = j - pojj;
                        let inwin = (-w..=w).contains(&pi) && (-w..=w).contains(&pj);
                        let entry = counts.entry(edge_key(pa, pb)).or_insert((0, false));
                        entry.0 += 1;
                        entry.1 |= inwin;
                    }
                }
            }
        }
        for (k, (n, inwin)) in &counts {
            assert!(
                *n <= 2,
                "edge {k:?} shared by {n} tiles (T-junction?)"
            );
            if *inwin {
                assert_eq!(*n, 2, "unpaired interior edge {k:?}");
            } else {
                assert_eq!(
                    *n, 1,
                    "edge {k:?} appears {n} times though its partner lies outside the window"
                );
            }
        }
    }

    #[test]
    fn transformed_488_fine_grid_exactly_once() {
        let t = transformed_table();
        let region = BBox::new(v2(-6.5, -6.5), v2(6.5, 6.5));
        let step = 0.25;
        let nsteps = (region.size().x / step) as usize;
        let p = ParamSet::default_for(t.params());
        let r = t.generate(&p, &Query { region });
        assert!(r.message.is_none(), "{:?}", r.message);
        let tiles = &r.tiles;
        for gy in 0..nsteps {
            for gx in 0..nsteps {
                let pt = region.min
                    + v2(step * (gx as f64 + 0.5), step * (gy as f64 + 0.5));
                let cnt = tiles.iter().filter(|t| t.poly.contains(pt)).count();
                assert!(cnt >= 1, "gap at {pt}");
                if cnt == 2 {
                    // Must be a point on the shared edge of the two tiles.
                    let idx: Vec<usize> = tiles
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.poly.contains(pt))
                        .map(|(i, _)| i)
                        .collect();
                    let a = &tiles[idx[0]].poly;
                    let b = &tiles[idx[1]].poly;
                    let mut on_shared = false;
                    for e0 in 0..a.pts.len() {
                        let p0 = a.pts[e0];
                        let p1 = a.pts[(e0 + 1) % a.pts.len()];
                        let k = edge_key(p0, p1);
                        for e1 in 0..b.pts.len() {
                            if edge_key(b.pts[e1], b.pts[(e1 + 1) % b.pts.len()]) == k {
                                let ab = p1 - p0;
                                let tt =
                                    ((pt - p0).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
                                on_shared = (p0 + ab * tt - pt).length() <= 1e-6;
                                break;
                            }
                        }
                        if on_shared {
                            break;
                        }
                    }
                    assert!(
                        on_shared,
                        "double-covered point {pt} not on a shared edge"
                    );
                } else if cnt > 2 {
                    let near = tiles
                        .iter()
                        .filter(|t| t.poly.pts.iter().any(|&v| (v - pt).length() <= 1e-6))
                        .count();
                    assert_eq!(
                        near, cnt,
                        "vertex fan count {near} != coverage {cnt} at {pt}"
                    );
                }
            }
        }
        // Clipped area closes against the region area.
        let mut area = 0.0;
        for t in tiles {
            if let Some(cl) = t.poly.clipped_to(&region) {
                area += cl.area();
            }
        }
        let ra = region.area();
        assert!(
            (area - ra).abs() <= 1e-6 * ra,
            "clipped area {area} vs region {ra} (rel {})",
            (area - ra) / ra
        );
    }
}


// ---------------------------------------------------------------------
// M99: hankin-4-8-8-rosette-transform — registry checks, inference
// census, and the p4m cell-table probe.
// ---------------------------------------------------------------------
#[cfg(test)]
mod hankin_4_8_8_rosette_transform_tests {
    use super::hankin;
    use super::hankin_4_8_8_rosette_transform::{
        hankin_4_8_8_rosette_transform, transformed_cells, DELTA, EXPECTED_LENS,
        EXPECTED_SEEDS, LATTICE, THETA_E_DEG,
    };
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::lattice::{Cell, LatticeTiling};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    /// Shared lazy transform + inference-table fixtures: the rosette
    /// transform pipeline (13-cell substrate → 93-cell inference) runs
    /// for every test and — via `assert_p4m_exact` — 7× per symmetry
    /// table check. Memoized once per test binary.
    static HANKIN_TILING: OnceLock<LatticeTiling> = OnceLock::new();

    fn hankin_shared() -> &'static LatticeTiling {
        HANKIN_TILING.get_or_init(hankin_4_8_8_rosette_transform)
    }

    static HANKIN_CELLS: OnceLock<Vec<Cell>> = OnceLock::new();

    fn hankin_inference_cells() -> &'static Vec<Cell> {
        HANKIN_CELLS.get_or_init(|| transformed_cells().0)
    }
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_4_8_8_rosette_transform_covers_region() {
        check_covers(
            hankin_shared(),
            "hankin-4-8-8-rosette-transform",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_rotated_scaled() {
        check_rotated(
            hankin_shared(),
            "hankin-4-8-8-rosette-transform(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_deterministic() {
        check_det(
            hankin_shared(),
            "hankin-4-8-8-rosette-transform",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_unit_structure() {
        let t = hankin_shared();
        assert_eq!(
            t.cells.len(),
            93,
            "16×3 + 36×4 + 32×5 + 8×6 + 1×16 faces per lattice cell"
        );
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, EXPECTED_SEEDS.to_vec(), "seed layout");
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, EXPECTED_LENS.to_vec(), "face census layout");
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        let a = 1.0 + core::f64::consts::SQRT_2;
        assert!((det - a * a).abs() < 1e-9, "det = (1+√2)²");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_symmetry_metadata() {
        let t = hankin_shared();
        assert_eq!(t.id, "hankin-4-8-8-rosette-transform");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_inference_census() {
        let sub = hankin_inference_cells();
        let tiles: Vec<&[Vec2]> = sub.iter().map(|c| c.poly.pts.as_slice()).collect();
        let (cells, report) = hankin::build_cells(&tiles, THETA_E_DEG, DELTA);
        assert!(report.complete, "pairing must be complete at the selected θK");
        let lens: Vec<usize> = report.per_tile.iter().map(|r| r.faces).collect();
        // 8 pentagons → 8 faces each, inner octagon → 9, 4 small
        // squares → 5 each (machine-transcribed order).
        assert_eq!(
            lens,
            vec![8, 8, 8, 8, 8, 8, 8, 8, 9, 5, 5, 5, 5],
            "face census per transformed tile"
        );
        for r in &report.per_tile {
            assert!((r.area_sum - r.tile_area).abs() < 1e-9, "per-tile closure");
            assert_eq!(r.rays, r.pairs * 2, "every ray paired exactly once");
        }
        assert_eq!(cells.len(), 93, "inference table size");
        let a = 1.0 + core::f64::consts::SQRT_2;
        let sum: f64 = cells.iter().map(|c| c.poly.area().abs()).sum();
        assert!((sum - a * a).abs() < 1e-9, "Σ inference areas {sum} vs (1+√2)²");
    }

    /// Canonical face key: CCW (flipped images reversed), rotated to
    /// the lexicographically smallest vertex, rounded to a 1e-10 grid.
    fn canon_pts(pts: &[Vec2], flip: bool) -> Vec<Vec2> {
        let mut v: Vec<Vec2> = if flip {
            pts.iter().rev().copied().collect()
        } else {
            pts.to_vec()
        };
        let mut k = 0;
        for i in 1..v.len() {
            let dx = v[i].x - v[k].x;
            let dy = v[i].y - v[k].y;
            if dx < -1e-12 || (dx.abs() <= 1e-12 && dy < -1e-12) {
                k = i;
            }
        }
        v.rotate_left(k);
        v
    }

    fn key_of(v: &[Vec2]) -> (usize, Vec<i64>) {
        let mut k = Vec::with_capacity(v.len() * 2);
        for p in v {
            k.push((p.x * 1e10).round() as i64);
            k.push((p.y * 1e10).round() as i64);
        }
        (v.len(), k)
    }

    /// Multiset invariance of the cell table under a point symmetry
    /// `g` of the infinite tiling: the image of every table cell (up to
    /// a lattice translation and, for mirrors, orientation reversal)
    /// must coincide with a unique, still-unmatched table cell to
    /// 1e-9. Returns the worst vertex mismatch.
    fn assert_p4m_exact(label: &str, flip: bool, g: impl Fn(Vec2) -> Vec2) -> f64 {
        let t = hankin_shared();
        let (a1, a2) = (LATTICE[0], LATTICE[1]);
        let mut unused: HashMap<(usize, Vec<i64>), Vec<usize>> = HashMap::new();
        for (j, c) in t.cells.iter().enumerate() {
            let cp = canon_pts(&c.poly.pts, false);
            unused.entry(key_of(&cp)).or_default().push(j);
        }
        let mut worst = 0.0f64;
        for (i, c) in t.cells.iter().enumerate() {
            let img: Vec<Vec2> = c.poly.pts.iter().map(|p| g(*p)).collect();
            let mut best: Option<(f64, usize)> = None;
            for ta in -1i64..=1 {
                for tb in -1i64..=1 {
                    let tr = a1 * ta as f64 + a2 * tb as f64;
                    let shifted: Vec<Vec2> = img.iter().map(|p| *p + tr).collect();
                    let cp = canon_pts(&shifted, flip);
                    let key = key_of(&cp);
                    if let Some(v) = unused.get(&key) {
                        if let Some(&j) = v.first() {
                            let cj = canon_pts(&t.cells[j].poly.pts, false);
                            let d = (0..cp.len())
                                .map(|k| (cp[k] - cj[k]).length())
                                .fold(0.0f64, f64::max);
                            if d <= 1e-9 && best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, j));
                            }
                        }
                    }
                }
            }
            let (d, j) = best.unwrap_or_else(|| {
                panic!("{label}: image of table cell {i} matches no table cell")
            });
            if let Some(v) = unused.get_mut(&key_of(&canon_pts(&t.cells[j].poly.pts, false)))
            {
                v.retain(|&x| x != j);
            }
            worst = worst.max(d);
        }
        let residual: usize = unused.values().map(Vec::len).sum();
        assert_eq!(
            residual,
            0,
            "{label}: {residual} table cells unmatched by the point symmetry"
        );
        assert!(worst <= 1e-9, "{label}: worst mismatch {worst}");
        worst
    }

    #[test]
    fn hankin_4_8_8_rosette_transform_cell_table_is_p4m_exact() {
        let a = LATTICE[0].x; // 1 + √2, the period side
        let c = a / 2.0;
        let mut worst = 0.0f64;
        worst = worst.max(assert_p4m_exact(
            "R90 about cell centre",
            false,
            |p| Vec2::new(c - (p.y - c), c + (p.x - c)),
        ));
        worst = worst.max(assert_p4m_exact(
            "R180 about cell centre",
            false,
            |p| Vec2::new(2.0 * c - p.x, 2.0 * c - p.y),
        ));
        worst = worst.max(assert_p4m_exact(
            "R270 about cell centre",
            false,
            |p| Vec2::new(c + (p.y - c), c - (p.x - c)),
        ));
        worst = worst.max(assert_p4m_exact(
            "x-mirror (line x = A/2)",
            true,
            |p| Vec2::new(a - p.x, p.y),
        ));
        worst = worst.max(assert_p4m_exact(
            "y-mirror (line y = A/2)",
            true,
            |p| Vec2::new(p.x, a - p.y),
        ));
        worst = worst.max(assert_p4m_exact(
            "diagonal mirror y = x",
            true,
            |p| Vec2::new(p.y, p.x),
        ));
        worst = worst.max(assert_p4m_exact(
            "anti-diagonal mirror y = A − x",
            true,
            |p| Vec2::new(a - p.y, a - p.x),
        ));
        assert!(
            worst <= 1e-9,
            "p4m point group not exact on the cell table (worst {worst})"
        );
    }
}

#[cfg(test)]
mod najm_tests {
    use crate::tests::{check_covers, check_det, check_rotated};
    use crate::najm::{self, Axis, Diad, Feature, Inflation, NajmSpec};
    use tess_core::geometry::{BBox, Vec2};

    const PI: f64 = std::f64::consts::PI;

    fn v2(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn spec_63() -> NajmSpec {
        NajmSpec {
            p: 6,
            q: 3,
            mult: [2, 0, 3],
            orient: [Feature::Edge, Feature::Vertex, Feature::Edge],
            inflation: Inflation::Pair(Diad::Ac),
        }
    }

    fn spec_44() -> NajmSpec {
        NajmSpec {
            p: 4,
            q: 4,
            mult: [3, 0, 0],
            orient: [Feature::Edge, Feature::Vertex, Feature::Vertex],
            inflation: Inflation::Order(&[najm::Step::Inflate(Axis::A)]),
        }
    }

    /// Signed interior angle (degrees, may be reflex) at vertex `i` of a
    /// CCW polygon.
    fn interior_angle_deg(pts: &[Vec2], i: usize) -> f64 {
        let n = pts.len();
        let (p0, p1, p2) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
        let (u, w) = (p0 - p1, p2 - p1);
        let unsigned = u.cross(w).abs().atan2(u.dot(w)) * 180.0 / PI;
        if u.cross(w) < 0.0 {
            unsigned
        } else {
            360.0 - unsigned
        }
    }

    fn centroid(pts: &[Vec2]) -> Vec2 {
        let mut c = Vec2::ZERO;
        for &p in pts {
            c += p;
        }
        c * (1.0 / pts.len() as f64)
    }

    fn angles(pts: &[Vec2]) -> Vec<f64> {
        let mut a: Vec<f64> = (0..pts.len())
            .map(|i| interior_angle_deg(pts, i))
            .collect();
        a.sort_by(|x, y| x.total_cmp(y));
        a
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-10
    }

    #[test]
    fn radii_match_the_spike() {
        // 60-digit spike values (t22b_spike.py), case 3 on AC.
        let rr = spec_63().radii();
        assert_eq!(rr[1], 0.0);
        assert!((rr[0] - 0.5962939229190058).abs() < 1e-14, "r_A = {}", rr[0]);
        assert!((rr[2] - 0.45123723482970224).abs() < 1e-14, "r_C = {}", rr[2]);
        // Exact identities of the case-3 solution.
        let x = 2.0 * rr[0] * (PI / 12.0).sin();
        assert!((x - 2.0 * rr[2] * (PI / 9.0).sin()).abs() < 1e-14, "equal chords");
        assert!(
            (rr[0] * (PI / 12.0).cos() + rr[2] * (PI / 9.0).cos() - 1.0).abs() < 1e-14,
            "extents sum to |AC| = 1"
        );
        let closed = 0.5 * x * ((PI / 12.0).cos() / (PI / 12.0).sin()
            + (PI / 9.0).cos() / (PI / 9.0).sin());
        assert!((closed - 1.0).abs() < 1e-14, "x = 2/(cot 15° + cot 20°)");

        // Case 2 at unit |AC|: r_A = |AB|/cos 15° = cos 45°/cos 15°;
        // rescaled to |AB| = 1 this is 1/cos 15° = √6 − √2 (exact).
        let r44 = spec_44().radii()[0];
        assert!((r44 - (PI / 4.0).cos() / (PI / 12.0).cos()).abs() < 1e-14);
        let ra = r44 / (PI / 4.0).cos();
        assert!((ra - (6.0f64.sqrt() - 2.0f64.sqrt())).abs() < 1e-14);
        assert!((ra * (PI / 12.0).cos() - 1.0).abs() < 1e-14, "apothem = 1");
    }

    #[test]
    fn najm_63_covers_region() {
        let t = najm::najm_63_2e_0_3e_ac();
        check_covers(&t, "najm-63-2e-0-3e-ac", BBox::new(v2(-2.5, -2.0), v2(7.5, 5.5)));
    }

    #[test]
    fn najm_63_rotated_scaled() {
        let t = najm::najm_63_2e_0_3e_ac();
        check_rotated(
            &t,
            "najm-63-2e-0-3e-ac",
            BBox::new(v2(-3.0, -3.0), v2(6.0, 5.0)),
            1.5,
            37.0,
        );
    }

    #[test]
    fn najm_63_deterministic() {
        let t = najm::najm_63_2e_0_3e_ac();
        check_det(&t, "najm-63-2e-0-3e-ac", BBox::new(v2(-2.5, -2.0), v2(7.5, 5.5)));
    }

    #[test]
    fn najm_44_covers_region() {
        let t = najm::najm_44_3e_0_0_a();
        check_covers(&t, "najm-44-3e-0-0-a", BBox::new(v2(-2.0, -2.0), v2(8.0, 8.0)));
    }

    #[test]
    fn najm_44_rotated_scaled() {
        let t = najm::najm_44_3e_0_0_a();
        check_rotated(
            &t,
            "najm-44-3e-0-0-a",
            BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)),
            2.5,
            64.0,
        );
    }

    #[test]
    fn najm_44_deterministic() {
        let t = najm::najm_44_3e_0_0_a();
        check_det(&t, "najm-44-3e-0-0-a", BBox::new(v2(-2.0, -2.0), v2(8.0, 8.0)));
    }

    #[test]
    fn najm_63_tile_shapes_and_orientations() {
        let t = najm::najm_63_2e_0_3e_ac();
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, vec![0, 1, 1, 2, 2, 2]);
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, vec![12, 9, 9, 6, 6, 6]);

        let dod = &t.cells[0].poly.pts;
        let c = centroid(dod);
        let r = (dod[0] - c).length();
        let side = (dod[1] - dod[0]).length();
        for i in 0..12 {
            assert!(((dod[i] - c).length() - r).abs() < 1e-12);
            assert!(((dod[(i + 1) % 12] - dod[i]).length() - side).abs() < 1e-12);
            assert!(close(interior_angle_deg(dod, i), 150.0));
        }

        // Both enneagons regular (radius/side/140° angles), equal areas.
        for k in 1..=2 {
            let e = &t.cells[k].poly.pts;
            let c = centroid(e);
            let r = (e[0] - c).length();
            let side = (e[1] - e[0]).length();
            for i in 0..9 {
                assert!(((e[i] - c).length() - r).abs() < 1e-12);
                assert!(((e[(i + 1) % 9] - e[i]).length() - side).abs() < 1e-12);
                assert!(close(interior_angle_deg(e, i), 140.0));
            }
        }
        assert!((t.cells[1].poly.area() - t.cells[2].poly.area()).abs() < 1e-14);

        // Orientation witnesses: a vertex ray of enne0 points at the
        // 2-fold point (√3/2, 0) (m_C = 3 flips the CB edge to a vertex);
        // an edge-midpoint ray of enne1 points at its partner a1.
        let s3 = 3.0f64.sqrt();
        let e0 = &t.cells[1].poly.pts;
        let c0 = centroid(e0);
        assert!(
            e0.iter()
                .any(|v| ((*v - c0).y.atan2((*v - c0).x) + PI / 2.0).abs() < 1e-9),
            "no enne0 vertex on the ray toward the 2-fold point"
        );
        let e1 = &t.cells[2].poly.pts;
        let c1 = centroid(e1);
        assert!(
            (0..9).any(|i| {
                let m = (e1[i] + e1[(i + 1) % 9]) * 0.5 - c1;
                (m.y.atan2(m.x) + PI / 2.0).abs() < 1e-9
            }),
            "no enne1 edge-midpoint ray toward a1"
        );

        // 2-fold witness: rot180 about (√3/2, 0) maps enne0's vertices
        // exactly onto enne1's translated by −a2 (phases 190° + 180° =
        // 250° mod 40° — the classes' orientations differ).
        let b0 = v2(s3 / 2.0, 0.0);
        let a2 = v2(s3 / 2.0, 1.5);
        for v in e0 {
            let w = b0 * 2.0 - *v + a2;
            assert!(
                e1.iter().any(|u| (*u - w).length() < 1e-12),
                "rot180(B0) does not map enne0 onto enne1 − a2"
            );
        }

        // Bowties: equilateral with the common edge x, angles
        // {70, 70, 70, 70, 220, 220}, equal areas.
        let x = 2.0 * r * (PI / 12.0).sin();
        for k in 3..6 {
            let b = &t.cells[k].poly.pts;
            for i in 0..6 {
                assert!(((b[(i + 1) % 6] - b[i]).length() - x).abs() < 1e-12);
            }
            let angs = angles(b);
            for (&want, &got) in [70.0, 70.0, 70.0, 70.0, 220.0, 220.0].iter().zip(&angs) {
                assert!(close(want, got), "bowtie angles {angs:?}");
            }
            assert!((t.cells[k].poly.area() - t.cells[3].poly.area()).abs() < 1e-14);
        }
    }

    #[test]
    fn najm_44_tile_shapes() {
        let t = najm::najm_44_3e_0_0_a();
        assert_eq!(t.cells.len(), 2);
        let s = 4.0 - 2.0 * 3.0f64.sqrt();

        let dod = &t.cells[0].poly.pts;
        assert_eq!(dod.len(), 12);
        for i in 0..12 {
            assert!(((dod[(i + 1) % 12] - dod[i]).length() - s).abs() < 1e-13);
            assert!(close(interior_angle_deg(dod, i), 150.0));
        }
        // The ±15° vertices sit exactly on x = 1 (the chord through B).
        assert_eq!(dod.iter().filter(|p| (p.x - 1.0).abs() < 1e-12).count(), 2);

        let star = &t.cells[1].poly.pts;
        assert_eq!(star.len(), 8);
        let c = v2(1.0, 1.0);
        let td = 3.0f64.sqrt() - 1.0;
        let nqr = (2.0 - 3.0f64.sqrt()) * 2.0f64.sqrt();
        let mut tips = 0;
        let mut notches = 0;
        for i in 0..8 {
            assert!(((star[(i + 1) % 8] - star[i]).length() - s).abs() < 1e-13);
            let rad = (star[i] - c).length();
            let ang = interior_angle_deg(star, i);
            if (rad - td).abs() < 1e-12 {
                assert!(close(ang, 60.0), "star tip angle {ang}");
                tips += 1;
            } else if (rad - nqr).abs() < 1e-12 {
                assert!(close(ang, 210.0), "star notch angle {ang}");
                notches += 1;
            } else {
                panic!("star vertex at unexpected radius {rad}");
            }
        }
        assert_eq!((tips, notches), (4, 4));
    }

    #[test]
    fn area_census_matches_the_cell() {
        let t1 = najm::najm_63_2e_0_3e_ac();
        let det1 = t1.lattice[0].cross(t1.lattice[1]).abs();
        assert!((det1 - 3.0 * 3.0f64.sqrt() / 2.0).abs() < 1e-14);
        let rr = spec_63().radii();
        let a12 = t1.cells[0].poly.area();
        let a9 = t1.cells[1].poly.area();
        let abt = t1.cells[3].poly.area();
        assert!((a12 - 3.0 * rr[0] * rr[0]).abs() < 1e-13, "12-gon = 3 r_A²");
        assert!(
            (a9 - 4.5 * rr[2] * rr[2] * (2.0 * PI / 9.0).sin()).abs() < 1e-13,
            "9-gon = (9/2) r_C² sin 40°"
        );
        assert!(
            (a12 + 2.0 * a9 + 3.0 * abt - det1).abs() < 1e-13,
            "1·A12 + 2·A9 + 3·Abt = |det|"
        );

        let t2 = najm::najm_44_3e_0_0_a();
        let det2 = t2.lattice[0].cross(t2.lattice[1]).abs();
        assert!((det2 - 4.0).abs() < 1e-14);
        let s3 = 3.0f64.sqrt();
        let a12 = t2.cells[0].poly.area();
        let ast = t2.cells[1].poly.area();
        assert!((a12 - (24.0 - 12.0 * s3)).abs() < 1e-12, "24 − 12√3");
        assert!((ast - (12.0 * s3 - 20.0)).abs() < 1e-12, "12√3 − 20");
        assert!((a12 + ast - det2).abs() < 1e-12, "sum = |det| = 4");
    }

    #[test]
    fn translation_lattices_are_primitive() {
        // Each entry holds exactly one 12-gon class per cell (centered at
        // the origin), and no other class has 12 vertices. Any translation
        // symmetry must map the dodecagon orbit to itself, so the
        // translation group is contained in the orbit's center set;
        // generating a patch and checking that the emitted dodecagon
        // centers are *precisely* the declared lattice points witnesses
        // the declared basis is primitive (no denser lattice underlies
        // the tiling).
        use tess_core::params::ParamSet;
        use tess_core::tiling::{Query, Tiling};
        for t in [najm::najm_63_2e_0_3e_ac(), najm::najm_44_3e_0_0_a()] {
            let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
            assert_eq!(
                lens.iter().filter(|&&n| n == 12).count(),
                1,
                "{}: exactly one 12-gon class witnesses primitivity",
                t.id
            );
            let (a, b) = (t.lattice[0], t.lattice[1]);
            let det = a.cross(b);
            let coords =
                |p: Vec2| ((p.x * b.y - p.y * b.x) / det, (a.x * p.y - a.y * p.x) / det);
            let region = BBox::new(v2(-6.0, -6.0), v2(6.0, 6.0));
            // Mirrors generate()'s inclusion rule: the cell's AABB,
            // translated to each lattice point, must intersect the region.
            let cell = t.cells.iter().find(|c| c.poly.pts.len() == 12).unwrap();
            let cc = centroid(&cell.poly.pts);
            let la = cell.poly.aabb();
            let hits = |c: Vec2| {
                c.x + la.max.x - cc.x > region.min.x
                    && c.x + la.min.x - cc.x < region.max.x
                    && c.y + la.max.y - cc.y > region.min.y
                    && c.y + la.min.y - cc.y < region.max.y
            };
            let pset = ParamSet::default_for(t.params());
            let r = t.generate(&pset, &Query { region });
            let mut counts: std::collections::BTreeMap<(i32, i32), u32> =
                std::collections::BTreeMap::new();
            let mut total = 0;
            for tile in &r.tiles {
                if tile.poly.pts.len() != 12 {
                    continue;
                }
                total += 1;
                let c = centroid(&tile.poly.pts);
                let (u, v) = coords(c);
                assert!(
                    (u - u.round()).abs() < 1e-7 && (v - v.round()).abs() < 1e-7,
                    "{}: dodecagon center {c:?} off the declared lattice ({u}, {v})",
                    t.id
                );
                *counts.entry((u.round() as i32, v.round() as i32)).or_insert(0) += 1;
            }
            assert!(total >= 9, "{}: patch too small to witness", t.id);
            // Every lattice point whose dodecagon meets the region appears
            // exactly once, and there are no others.
            let mut expected = 0;
            for iu in -8..=8i32 {
                for iv in -8..=8i32 {
                    if hits(a * iu as f64 + b * iv as f64) {
                        expected += 1;
                        assert_eq!(
                            counts.get(&(iu, iv)).copied(),
                            Some(1),
                            "{}: lattice point ({iu}, {iv}) has no unique dodecagon",
                            t.id
                        );
                    }
                }
            }
            assert_eq!(
                counts.values().sum::<u32>() as usize,
                expected,
                "{}: no dodecagon outside the lattice-point window",
                t.id
            );
        }
    }

    fn spec_44ac() -> NajmSpec {
        NajmSpec {
            p: 4,
            q: 4,
            mult: [2, 0, 3],
            orient: [Feature::Edge, Feature::Vertex, Feature::Edge],
            inflation: Inflation::Pair(Diad::Ac),
        }
    }

    #[test]
    fn najm_44ac_covers_region() {
        let t = najm::najm_44_2e_0_3e_ac();
        check_covers(&t, "najm-44-2e-0-3e-ac", BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)));
    }

    #[test]
    fn najm_44ac_rotated_scaled() {
        let t = najm::najm_44_2e_0_3e_ac();
        check_rotated(
            &t,
            "najm-44-2e-0-3e-ac",
            BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)),
            1.5,
            37.0,
        );
    }

    #[test]
    fn najm_44ac_deterministic() {
        let t = najm::najm_44_2e_0_3e_ac();
        check_det(&t, "najm-44-2e-0-3e-ac", BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)));
    }

    #[test]
    fn najm_44ac_radii_match_the_spike() {
        // 60-digit spike pins (SPIKE-812), case 3 on AC.
        let rr = spec_44ac().radii();
        assert_eq!(rr[1], 0.0);
        let x60 = 0.325400906895725061763188381477152842360868975078126246404274;
        let ra60 = 0.425156773687140292573072824087273630436538010340182311112773;
        let rc60 = 0.62862627973693081763133739046747378881433932654746767360448;
        let x = 2.0 * rr[0] * (PI / 8.0).sin();
        assert!((rr[0] - ra60).abs() < 1e-14, "r_A = {}", rr[0]);
        assert!((rr[2] - rc60).abs() < 1e-14, "r_C = {}", rr[2]);
        assert!((x - x60).abs() < 1e-14, "x = {}", x);
        // Exact identities of the case-3 solution.
        assert!(
            (x - 2.0 * rr[2] * (PI / 12.0).sin()).abs() < 1e-14,
            "equal chords"
        );
        assert!(
            (rr[0] * (PI / 8.0).cos() + rr[2] * (PI / 12.0).cos() - 1.0).abs() < 1e-14,
            "extents sum to |AC| = 1"
        );
        let closed = 0.5
            * x
            * ((PI / 8.0).cos() / (PI / 8.0).sin() + (PI / 12.0).cos() / (PI / 12.0).sin());
        assert!((closed - 1.0).abs() < 1e-14, "x = 2/(cot 22.5° + cot 15°)");
        // Radical forms: x = (5√2 + 4√3 − 6 − 3√6)/2; r_C = x(√6+√2)/2
        // (Q(√2,√3,√6)-exact); r_A = x/√(2−√2) (rides f64).
        let s2 = 2.0f64.sqrt();
        let s3 = 3.0f64.sqrt();
        let s6 = 6.0f64.sqrt();
        assert!((x - (5.0 * s2 + 4.0 * s3 - 6.0 - 3.0 * s6) / 2.0).abs() < 1e-14, "x radical");
        assert!((rr[2] - x * (s6 + s2) / 2.0).abs() < 1e-14, "r_C = x(√6+√2)/2");
        assert!((rr[0] - x / (2.0 - s2).sqrt()).abs() < 1e-14, "r_A = x/√(2−√2)");
    }

    #[test]
    fn najm_44ac_tile_shapes_and_census() {
        let t = najm::najm_44_2e_0_3e_ac();
        let s2 = 2.0f64.sqrt();
        let h = s2 / 2.0;
        assert_eq!(t.cells.len(), 4);
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, vec![0, 1, 2, 2]);
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, vec![12, 8, 6, 6]);

        // Lattice: square, |det| = 2.
        let det = t.lattice[0].cross(t.lattice[1]).abs();
        assert!((det - 2.0).abs() < 1e-14, "|det| = 2");

        // Octagon (cell 1): regular, r_A, 135° interior angles.
        let oct = &t.cells[1].poly.pts;
        let co = centroid(oct);
        let r_a = (oct[0] - co).length();
        for i in 0..8 {
            assert!(((oct[i] - co).length() - r_a).abs() < 1e-12);
            assert!(close(interior_angle_deg(oct, i), 135.0));
        }
        // Dodecagon (cell 0): regular, r_C, 150° interior angles.
        let dod = &t.cells[0].poly.pts;
        let cd = centroid(dod);
        let r_c = (dod[0] - cd).length();
        for i in 0..12 {
            assert!(((dod[i] - cd).length() - r_c).abs() < 1e-12);
            assert!(close(interior_angle_deg(dod, i), 150.0));
        }

        // Hexagon fillers (cells 2, 3): equilateral with the common edge
        // x, angles {75, 75, 75, 75, 210, 210}, equal areas, and the
        // 60-digit filler area of the spike.
        let x = 2.0 * r_a * (PI / 8.0).sin();
        const FILLER_AREA: f64 =
            0.151612686420602877934074504495160473226735175734670713600103;
        for k in [2usize, 3] {
            let b = &t.cells[k].poly.pts;
            for i in 0..6 {
                assert!(
                    ((b[(i + 1) % 6] - b[i]).length() - x).abs() < 1e-12,
                    "hex {k} edge {i} != x"
                );
            }
            let angs = angles(b);
            for (&want, &got) in [75.0, 75.0, 75.0, 75.0, 210.0, 210.0].iter().zip(&angs) {
                assert!(close(want, got), "hex {k} angles {angs:?}");
            }
            assert!((t.cells[k].poly.area() - FILLER_AREA).abs() < 1e-13, "hex {k} area");
        }

        // Cell areas close exactly to |det| = 2 (2√2·r_A² + 3·r_C² + 2·A_fill).
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-13, "cell area sum != |det|: {sum}");
        assert!((t.cells[0].poly.area() - 3.0 * r_c * r_c).abs() < 1e-13, "dod = 3 r_C²");
        assert!((t.cells[1].poly.area() - 2.0 * s2 * r_a * r_a).abs() < 1e-13, "oct = 2√2 r_A²");

        // The six closure identities against the EMITTED table geometry:
        // every hexagon vertex coincides with a vertex of a surrounding
        // octagon or dodecagon. The B0 hex's hosts are the top dodec
        // (cell 0), the bottom dodec (cell 0 − a2), the origin octagon
        // (cell 1) and the a1 octagon (cell 1 + a1); the B1 hex's hosts
        // are the top dodec, the left dodec (cell 0 − a1), the origin
        // octagon and the a2 octagon (cell 1 + a2).
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        let mut env: Vec<Vec2> = Vec::new();
        env.extend(dod.iter().copied());
        env.extend(dod.iter().map(|p| *p - a2));
        env.extend(dod.iter().map(|p| *p - a1));
        env.extend(oct.iter().copied());
        env.extend(oct.iter().map(|p| *p + a1));
        env.extend(oct.iter().map(|p| *p + a2));
        for k in [2usize, 3] {
            for q in &t.cells[k].poly.pts {
                let d = env
                    .iter()
                    .map(|p| (*p - *q).length())
                    .fold(f64::INFINITY, f64::min);
                assert!(
                    d < 1e-14,
                    "hex {k} vertex {q:?} has no coincident host vertex (d = {d})"
                );
            }
        }
        // The reverse direction: the six host corners are exactly the
        // emitted hexagon vertices (no stray hex corner, no missing one).
        let d_a = r_a * (PI / 8.0).cos();
        let xh2 = r_a * (PI / 8.0).sin();
        let expected = [
            v2(d_a, xh2),
            v2(h, h - r_c),
            v2(s2 - d_a, xh2),
            v2(s2 - d_a, -xh2),
            v2(h, -h + r_c),
            v2(d_a, -xh2),
        ];
        for q in &expected {
            let d = t.cells[2]
                .poly
                .pts
                .iter()
                .map(|p| (*p - *q).length())
                .fold(f64::INFINITY, f64::min);
            assert!(
                d < 1e-14,
                "host corner {q:?} not in the emitted B0 hexagon (d = {d})"
            );
        }
    }

    #[test]
    fn najm_44ac_p4m_rot90_witnesses() {
        let t = najm::najm_44_2e_0_3e_ac();
        let s2 = 2.0f64.sqrt();
        let h = s2 / 2.0;
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        let rot90 = |p: Vec2| Vec2::new(-p.y, p.x);

        // Canonical face key (same idiom as the p4m cell-table probes):
        // the CCW list rotated to its lexicographically smallest vertex,
        // rounded to a 1e-10 grid.
        fn canon_pts(pts: &[Vec2]) -> Vec<Vec2> {
            let mut v = pts.to_vec();
            let mut k = 0;
            for i in 1..v.len() {
                let dx = v[i].x - v[k].x;
                let dy = v[i].y - v[k].y;
                if dx < -1e-12 || (dx.abs() <= 1e-12 && dy < -1e-12) {
                    k = i;
                }
            }
            v.rotate_left(k);
            v
        }
        fn key_of(v: &[Vec2]) -> (usize, Vec<i64>) {
            let mut k = Vec::with_capacity(v.len() * 2);
            for p in v {
                k.push((p.x * 1e10).round() as i64);
                k.push((p.y * 1e10).round() as i64);
            }
            (v.len(), k)
        }

        // (1) rot90 about the origin is an isometry of the tiling: the
        // multiset of table cells maps to itself up to a lattice
        // translation (octagon → itself; dodec @ (h, h) → dodec @ (h, h) −
        // a1; hex B0 → hex B1; hex B1 → hex B0 − a1).
        let mut unused: std::collections::HashMap<(usize, Vec<i64>), Vec<usize>> =
            std::collections::HashMap::new();
        for (j, c) in t.cells.iter().enumerate() {
            unused.entry(key_of(&canon_pts(&c.poly.pts))).or_default().push(j);
        }
        let mut worst = 0.0f64;
        for (i, c) in t.cells.iter().enumerate() {
            let img: Vec<Vec2> = c.poly.pts.iter().map(|p| rot90(*p)).collect();
            let mut best: Option<(f64, usize)> = None;
            for ta in -1i64..=1 {
                for tb in -1i64..=1 {
                    let tr = a1 * ta as f64 + a2 * tb as f64;
                    let shifted: Vec<Vec2> = img.iter().map(|p| *p + tr).collect();
                    let cp = canon_pts(&shifted);
                    let key = key_of(&cp);
                    if let Some(v) = unused.get(&key) {
                        if let Some(&j) = v.first() {
                            let cj = canon_pts(&t.cells[j].poly.pts);
                            let d = (0..cp.len())
                                .map(|k| (cp[k] - cj[k]).length())
                                .fold(0.0f64, f64::max);
                            if d <= 1e-9 && best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, j));
                            }
                        }
                    }
                }
            }
            let (d, j) = best
                .unwrap_or_else(|| panic!("rot90(origin): image of cell {i} matches no cell"));
            if let Some(v) = unused.get_mut(&key_of(&canon_pts(&t.cells[j].poly.pts))) {
                v.retain(|&x| x != j);
            }
            worst = worst.max(d);
        }
        let residual: usize = unused.values().map(Vec::len).sum();
        assert_eq!(
            residual, 0,
            "rot90(origin): {residual} table cells unmatched by the 4-fold symmetry"
        );
        assert!(worst <= 1e-9, "rot90(origin): worst mismatch {worst}");

        // (2) rot90 about C = (h, h) (the 4-fold dodecagon center): the
        // origin octagon maps onto the a1 octagon, and the B0 hexagon
        // maps onto the B1 hexagon + a1 (verified vertex-for-vertex
        // against the EMITTED table cells).
        let cctr = Vec2::new(h, h);
        let rot90c = |p: Vec2| cctr + rot90(p - cctr);
        fn nearest(pts: &[Vec2], q: Vec2) -> f64 {
            pts.iter()
                .map(|p| (*p - q).length())
                .fold(f64::INFINITY, f64::min)
        }
        let oct = &t.cells[1].poly.pts;
        let oct_a1: Vec<Vec2> = oct.iter().map(|p| *p + a1).collect();
        for p in oct {
            assert!(
                nearest(&oct_a1, rot90c(*p)) < 1e-12,
                "rot90(C) does not map the origin octagon onto the a1 octagon"
            );
        }
        let b0 = &t.cells[2].poly.pts;
        let b1_a1: Vec<Vec2> = t.cells[3].poly.pts.iter().map(|p| *p + a1).collect();
        for p in b0 {
            assert!(
                nearest(&b1_a1, rot90c(*p)) < 1e-12,
                "rot90(C) does not map the B0 hexagon onto the B1 hexagon + a1"
            );
        }
    }

    // ---- najm-63-3v-0-3e-ac — the {9,18} strange star (SPIKE-918) ----
    //
    // The case-B 18-gon at A (vertex on the AB ray) is the only
    // instantiation of the [6,3] template; the m_B = 0 2-fold orbit is
    // filled by a new concave equilateral octagon (SPIKE-918 §4), not by
    // the naive 680° hexagon filler (refuted).

    fn spec_63_3v() -> NajmSpec {
        NajmSpec {
            p: 6,
            q: 3,
            mult: [3, 0, 3],
            orient: [Feature::Vertex, Feature::Vertex, Feature::Edge],
            inflation: Inflation::Pair(Diad::Ac),
        }
    }

    #[test]
    fn najm_63_3v_covers_region() {
        let t = najm::najm_63_3v_0_3e_ac();
        check_covers(&t, "najm-63-3v-0-3e-ac", BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)));
    }

    #[test]
    fn najm_63_3v_rotated_scaled() {
        let t = najm::najm_63_3v_0_3e_ac();
        check_rotated(
            &t,
            "najm-63-3v-0-3e-ac",
            BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)),
            1.5,
            37.0,
        );
    }

    #[test]
    fn najm_63_3v_deterministic() {
        let t = najm::najm_63_3v_0_3e_ac();
        check_det(&t, "najm-63-3v-0-3e-ac", BBox::new(v2(-3.0, -3.0), v2(7.0, 7.0)));
    }

    #[test]
    fn najm_63_3v_radii_match_the_spike() {
        // 60-digit spike pins (SPIKE-918 §1), case 3 on AC with the
        // 18-gon / enneagon pair.
        let rr = spec_63_3v().radii();
        assert_eq!(rr[1], 0.0);
        let x60 = 0.237564698455538825206039707673173660398481249629304209524245;
        let ra60 = 0.684040286651337466088199229364519161526166735028321256930097;
        let rc60 = 0.347296355333860697703433253538629592000751354368138774472483;
        let x = 2.0 * rr[0] * (PI / 18.0).sin();
        assert!((rr[0] - ra60).abs() < 1e-14, "r_A = {}", rr[0]);
        assert!((rr[2] - rc60).abs() < 1e-14, "r_C = {}", rr[2]);
        assert!((x - x60).abs() < 1e-14, "x = {}", x);
        // Exact identities of the case-3 solution.
        assert!(
            (x - 2.0 * rr[2] * (PI / 9.0).sin()).abs() < 1e-14,
            "equal chords"
        );
        assert!(
            (rr[0] * (PI / 18.0).cos() + rr[2] * (PI / 9.0).cos() - 1.0).abs() < 1e-14,
            "extents sum to |AC| = 1"
        );
        let closed = 0.5
            * x
            * ((PI / 18.0).cos() / (PI / 18.0).sin()
                + (PI / 9.0).cos() / (PI / 9.0).sin());
        assert!((closed - 1.0).abs() < 1e-14, "x = 2/(cot 10 + cot 20)");
        assert!(
            (x - 4.0 * (PI / 18.0).sin() * (PI / 9.0).sin()).abs() < 1e-14,
            "x = 4 sin 10 sin 20"
        );
        assert!((rr[0] - 2.0 * (PI / 9.0).sin()).abs() < 1e-14, "r_A = 2 sin 20");
        // r_C = 2 sin 10 = b_9^2 - 2 (K9-exact; b_9 = 2cos(2pi/9)).
        let b9 = 2.0 * (2.0 * PI / 9.0).cos();
        assert!(
            (rr[2] - (b9 * b9 - 2.0)).abs() < 1e-14,
            "r_C = b_9^2 - 2"
        );
    }

    #[test]
    fn najm_63_3v_census_areas_close() {
        let t = najm::najm_63_3v_0_3e_ac();
        assert_eq!(t.cells.len(), 6);
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, vec![0, 1, 1, 2, 2, 2]);
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, vec![18, 9, 9, 8, 8, 8]);

        // Lattice: hexagonal, |det| = 3*sqrt(3)/2.
        let s3 = 3.0f64.sqrt();
        let det = t.lattice[0].cross(t.lattice[1]).abs();
        assert!((det - 1.5 * s3).abs() < 1e-14, "|det| = 3*sqrt(3)/2");

        // 18-gon (cell 0): regular, 160 deg interior angles, side x.
        let g18 = &t.cells[0].poly.pts;
        let cg = centroid(g18);
        let r_a = (g18[0] - cg).length();
        let x = 2.0 * r_a * (PI / 18.0).sin();
        for i in 0..18 {
            assert!(((g18[i] - cg).length() - r_a).abs() < 1e-12);
            assert!(close(interior_angle_deg(g18, i), 160.0));
            assert!(((g18[(i + 1) % 18] - g18[i]).length() - x).abs() < 1e-12);
        }

        // Enneagons (cells 1, 2): regular, 140 deg interior angles,
        // equal areas; the two C classes differ in absolute orientation
        // (delta 20 deg), not in shape.
        let e0 = &t.cells[1].poly.pts;
        let e1 = &t.cells[2].poly.pts;
        let c0e = centroid(e0);
        let r_c = (e0[0] - c0e).length();
        for e in [e0, e1] {
            let ce = centroid(e);
            for i in 0..9 {
                assert!(((e[i] - ce).length() - r_c).abs() < 1e-12);
                assert!(close(interior_angle_deg(e, i), 140.0));
            }
        }
        assert!(
            (t.cells[1].poly.area() - t.cells[2].poly.area()).abs() < 1e-13,
            "enneagon areas differ"
        );

        // 60-digit spike area pins (SPIKE-918).
        const A18: f64 =
            1.44031523573310797131718105964458302936062728073562414230518;
        const A9: f64 =
            0.348883525183370727768588154706989957112851982964056871706511;
        const FILLER_AREA: f64 =
            0.15333130841782217114560404773341520227595887801727768545517;
        assert!((t.cells[0].poly.area() - A18).abs() < 1e-13, "18-gon area");
        assert!(
            (t.cells[0].poly.area() - 36.0 * (PI / 9.0).sin().powi(3)).abs() < 1e-13,
            "18-gon area = 36 sin^3 20"
        );
        assert!((t.cells[1].poly.area() - A9).abs() < 1e-13, "enneagon area");
        assert!(
            (t.cells[1].poly.area()
                - 18.0 * (PI / 18.0).sin().powi(2) * (2.0 * PI / 9.0).sin())
            .abs()
                < 1e-13,
            "enneagon area = 18 sin^2 10 sin 40"
        );
        for k in [3usize, 4, 5] {
            assert!(
                (t.cells[k].poly.area() - FILLER_AREA).abs() < 1e-13,
                "octagon {k} area"
            );
        }

        // Cell areas close exactly to |det| = 3*sqrt(3)/2:
        // 36 sin^3 20 + 2 * (18 sin^2 10 sin 40) + 3 * A_oct.
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-13, "cell area sum != |det|: {sum}");
    }

    #[test]
    fn najm_63_3v_p6m_exact() {
        let t = najm::najm_63_3v_0_3e_ac();
        let s3 = 3.0f64.sqrt();
        let s3h = s3 / 2.0;
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        let bm = v2(s3h, 0.0);
        let c0 = v2(s3h, 0.5);

        // Canonical face key (same idiom as the M262 p4m witnesses):
        // the CCW list rotated to its lexicographically smallest vertex,
        // rounded to a 1e-10 grid.
        fn canon_pts(pts: &[Vec2]) -> Vec<Vec2> {
            let mut v = pts.to_vec();
            let mut k = 0;
            for i in 1..v.len() {
                let dx = v[i].x - v[k].x;
                let dy = v[i].y - v[k].y;
                if dx < -1e-12 || (dx.abs() <= 1e-12 && dy < -1e-12) {
                    k = i;
                }
            }
            v.rotate_left(k);
            v
        }
        fn key_of(v: &[Vec2]) -> (usize, Vec<i64>) {
            let mut k = Vec::with_capacity(v.len() * 2);
            for p in v {
                k.push((p.x * 1e10).round() as i64);
                k.push((p.y * 1e10).round() as i64);
            }
            (v.len(), k)
        }

        // The three p6m witnesses: rot60 about the origin (a 6-fold A
        // vertex), rot120 about C0 (a 3-fold C vertex), rot180 about
        // bm = a1/2 (a 2-fold B edge midpoint). Each must carry the
        // multiset of table cells onto itself up to one lattice
        // translation (5x5 window: rot180(bm) sends the (a2-a1)/2
        // octagon to itself + 2a1 - a2; all candidates in a key's list
        // are tried, so a key collision can never mask a real miss).
        let transforms: Vec<(Box<dyn Fn(Vec2) -> Vec2>, &str)> = vec![
            (
                Box::new(move |p: Vec2| {
                    Vec2::new(0.5 * p.x - s3h * p.y, s3h * p.x + 0.5 * p.y)
                }),
                "rot60(origin)",
            ),
            (
                Box::new(move |p: Vec2| {
                    let q = p - c0;
                    c0 + Vec2::new(-0.5 * q.x - s3h * q.y, s3h * q.x - 0.5 * q.y)
                }),
                "rot120(C0)",
            ),
            (Box::new(move |p: Vec2| bm * 2.0 - p), "rot180(bm)"),
        ];
        for (tf, tag) in &transforms {
            let mut unused: std::collections::HashMap<(usize, Vec<i64>), Vec<usize>> =
                std::collections::HashMap::new();
            for (j, c) in t.cells.iter().enumerate() {
                unused
                    .entry(key_of(&canon_pts(&c.poly.pts)))
                    .or_default()
                    .push(j);
            }
            let mut worst = 0.0f64;
            for (i, c) in t.cells.iter().enumerate() {
                let img: Vec<Vec2> = c.poly.pts.iter().map(|p| tf(*p)).collect();
                let mut best: Option<(f64, usize)> = None;
                for ta in -2i64..=2 {
                    for tb in -2i64..=2 {
                        let tr = a1 * ta as f64 + a2 * tb as f64;
                        let shifted: Vec<Vec2> = img.iter().map(|p| *p + tr).collect();
                        let cp = canon_pts(&shifted);
                        let key = key_of(&cp);
                        if let Some(v) = unused.get(&key) {
                            for &j in v {
                                let cj = canon_pts(&t.cells[j].poly.pts);
                                let d = (0..cp.len())
                                    .map(|k| (cp[k] - cj[k]).length())
                                    .fold(0.0f64, f64::max);
                                if d <= 1e-9 && best.is_none_or(|(bd, _)| d < bd) {
                                    best = Some((d, j));
                                }
                            }
                        }
                    }
                }
                let (d, j) = best
                    .unwrap_or_else(|| panic!("{tag}: image of cell {i} matches no cell"));
                if let Some(v) = unused.get_mut(&key_of(&canon_pts(&t.cells[j].poly.pts))) {
                    v.retain(|&x| x != j);
                }
                worst = worst.max(d);
            }
            let residual: usize = unused.values().map(Vec::len).sum();
            assert_eq!(
                residual, 0,
                "{tag}: {residual} table cells unmatched by the symmetry"
            );
            assert!(worst <= 1e-9, "{tag}: worst mismatch {worst}");
        }

        // Vertex-level spot checks (direct images, no translation):
        fn nearest(pts: &[Vec2], q: Vec2) -> f64 {
            pts.iter()
                .map(|p| (*p - q).length())
                .fold(f64::INFINITY, f64::min)
        }
        let rot60 = |p: Vec2| Vec2::new(0.5 * p.x - s3h * p.y, s3h * p.x + 0.5 * p.y);
        let rot180b = |p: Vec2| bm * 2.0 - p;
        let rot120c = |p: Vec2| {
            let q = p - c0;
            c0 + Vec2::new(-0.5 * q.x - s3h * q.y, s3h * q.x - 0.5 * q.y)
        };
        let g18 = &t.cells[0].poly.pts;
        let g18_a1: Vec<Vec2> = g18.iter().map(|p| *p + a1).collect();
        let e0 = &t.cells[1].poly.pts;
        let e1 = &t.cells[2].poly.pts;
        let o0 = &t.cells[3].poly.pts;
        let o1 = &t.cells[4].poly.pts;
        let o2a1: Vec<Vec2> = t.cells[5].poly.pts.iter().map(|p| *p + a1).collect();
        // rot60 about the origin: 18-gon invariant; oct0 -> oct1.
        for p in g18 {
            assert!(nearest(g18, rot60(*p)) < 1e-12, "rot60: 18-gon not invariant");
        }
        for p in o0 {
            assert!(nearest(o1, rot60(*p)) < 1e-12, "rot60: oct0 not onto oct1");
        }
        // rot180 about bm: enneagons swap; 18@0 -> 18@a1; oct0 D2-invariant.
        for p in e0 {
            assert!(nearest(e1, rot180b(*p)) < 1e-12, "rot180: enne0 not onto enne1");
        }
        for p in e1 {
            assert!(nearest(e0, rot180b(*p)) < 1e-12, "rot180: enne1 not onto enne0");
        }
        for p in g18 {
            assert!(nearest(&g18_a1, rot180b(*p)) < 1e-12, "rot180: 18@0 not onto 18@a1");
        }
        for p in o0 {
            assert!(nearest(o0, rot180b(*p)) < 1e-12, "rot180: oct0 not D2-invariant");
        }
        // rot120 about C0: 18@0 -> 18@a1; oct0 -> oct2 + a1.
        for p in g18 {
            assert!(nearest(&g18_a1, rot120c(*p)) < 1e-12, "rot120: 18@0 not onto 18@a1");
        }
        for p in o0 {
            assert!(nearest(&o2a1, rot120c(*p)) < 1e-12, "rot120: oct0 not onto oct2 + a1");
        }
    }

    #[test]
    fn najm_63_3v_octagon_geometry() {
        let t = najm::najm_63_3v_0_3e_ac();
        let s3 = 3.0f64.sqrt();
        let (a1, a2) = (t.lattice[0], t.lattice[1]);
        let bm = v2(s3 / 2.0, 0.0);

        // Common edge x from the emitted 18-gon.
        let g18 = &t.cells[0].poly.pts;
        let cg = centroid(g18);
        let r_a = (g18[0] - cg).length();
        let x = 2.0 * r_a * (PI / 18.0).sin();

        // The three octagon fillers (cells 3, 4, 5): all 8 edges = x,
        // angle multiset {60 x4, 200 x2, 220 x2}, D2-symmetric about
        // their 2-fold center (bm, a2/2, (a2 - a1)/2).
        let centers = [bm, a2 * 0.5, (a2 - a1) * 0.5];
        for (k, ctr) in [3usize, 4, 5].iter().zip(centers) {
            let o = &t.cells[*k].poly.pts;
            assert_eq!(o.len(), 8);
            for i in 0..8 {
                assert!(
                    ((o[(i + 1) % 8] - o[i]).length() - x).abs() < 1e-12,
                    "oct {k} edge {i} != x"
                );
            }
            let angs = angles(o);
            for (&want, &got) in [60.0, 60.0, 60.0, 60.0, 200.0, 200.0, 220.0, 220.0]
                .iter()
                .zip(&angs)
            {
                assert!(close(want, got), "oct {k} angles {angs:?}");
            }
            // D2: rot180 about the 2-fold center maps the octagon onto
            // itself, vertex-wise.
            for p in o {
                let q = ctr * 2.0 - *p;
                let d = o
                    .iter()
                    .map(|u| (*u - q).length())
                    .fold(f64::INFINITY, f64::min);
                assert!(d < 1e-12, "oct {k} not rot180-invariant about {ctr:?}");
            }
        }

        // Closure identities: every oct0 vertex coincides with a vertex
        // of a surrounding 18-gon or enneagon (18@0, 18@a1, C0, C0'),
        // and the reverse pin set (SPIKE-918 §4) lands in oct0 exactly.
        let e0 = &t.cells[1].poly.pts;
        let e1 = &t.cells[2].poly.pts;
        let o0 = &t.cells[3].poly.pts;
        let mut env: Vec<Vec2> = Vec::new();
        env.extend(g18.iter().copied());
        env.extend(g18.iter().map(|p| *p + a1));
        env.extend(e0.iter().copied());
        env.extend(e1.iter().copied());
        for q in o0 {
            let d = env
                .iter()
                .map(|p| (*p - *q).length())
                .fold(f64::INFINITY, f64::min);
            assert!(
                d < 1e-14,
                "oct0 vertex {q:?} has no coincident host vertex (d = {d})"
            );
        }
        // Reverse pin check: the eight host corners of the bm octagon.
        let a20 = PI / 9.0; // 20 degrees
        let u = r_a * a20.cos();
        let v = r_a * a20.sin();
        let r_c = 2.0 * (PI / 18.0).sin();
        let expected = [
            v2(r_a, 0.0),
            v2(u, v),
            v2(s3 / 2.0, 0.5 - r_c),
            v2(s3 - u, v),
            v2(s3 - r_a, 0.0),
            v2(s3 - u, -v),
            v2(s3 / 2.0, r_c - 0.5),
            v2(u, -v),
        ];
        for q in &expected {
            let d = o0
                .iter()
                .map(|p| (*p - *q).length())
                .fold(f64::INFINITY, f64::min);
            assert!(
                d < 1e-14,
                "host corner {q:?} not in the emitted oct0 (d = {d})"
            );
        }
    }
}



/// kaplan-22a motif-instance tests: trio + cell-table census (machine-
/// transcribed face tables), motif segment counts and symmetry metadata
/// for `hankin-4-8-8-motifs`.
#[cfg(test)]
mod hankin_4_8_8_motifs_tests {
    use super::hankin_4_8_8_motifs::{hankin_4_8_8_motifs, motifs, EXPECTED_CELL_LENS, EXPECTED_SEEDS, EXPECTED_VERTS};
    use super::hankin_motifs::motif_segments;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_4_8_8_motifs_covers_region() {
        check_covers(
            &hankin_4_8_8_motifs(),
            "hankin-4-8-8-motifs",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_motifs_rotated_scaled() {
        check_rotated(
            &hankin_4_8_8_motifs(),
            "hankin-4-8-8-motifs(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_4_8_8_motifs_deterministic() {
        check_det(
            &hankin_4_8_8_motifs(),
            "hankin-4-8-8-motifs",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_4_8_8_motifs_unit_structure() {
        let t = hankin_4_8_8_motifs();
        assert_eq!(t.cells.len(), 14);
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, EXPECTED_SEEDS.to_vec(), "seed layout");
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, EXPECTED_CELL_LENS.to_vec(), "cell vertex counts");
        let flat: Vec<f64> = t
            .cells
            .iter()
            .flat_map(|c| c.poly.pts.iter().flat_map(|p| [p.x, p.y]))
            .collect();
        assert_eq!(flat.len(), EXPECTED_VERTS.len());
        for (a, e) in flat.iter().zip(EXPECTED_VERTS) {
            assert!((a - e).abs() < 1e-9, "cell vertex {a} vs expected {e}");
        }
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        let a1 = 1.0 + core::f64::consts::SQRT_2;
        assert!((det - a1 * a1).abs() < 1e-9);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_4_8_8_motifs_face_census() {
        // Ideal rosette (s = 3) on the octagon: 32 segments; extension
        // rosette (s = 2) on the diamond: 8 segments (4 spurs + 4
        // post-knee rays).
        let tiles = super::hankin_4_8_8::tiles();
        let ms = motifs();
        let segs: Vec<usize> = tiles
            .iter()
            .zip(&ms)
            .map(|(t, m)| m.as_ref().map_or(0, |m| motif_segments(t, m).len()))
            .collect();
        assert_eq!(segs, vec![32, 8], "motif segment counts");
        let t = hankin_4_8_8_motifs();
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &t.cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        assert_eq!(
            hist.into_iter().collect::<Vec<_>>(),
            vec![(4, 4), (6, 8), (8, 1), (32, 1)],
            "face lens census: 8 hexagonal petals + 32-gon core (octagon), 4 quads + octagon core (diamond)"
        );
    }

    #[test]
    fn hankin_4_8_8_motifs_symmetry_metadata() {
        let t = hankin_4_8_8_motifs();
        assert_eq!(t.id, "hankin-4-8-8-motifs");
        assert_eq!(t.group, WallpaperGroup::P4m);
        assert_eq!(t.lattice_kind, LatticeKind::Square);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}

/// kaplan-22a motif-instance tests for `hankin-hex-motifs`.
#[cfg(test)]
mod hankin_hex_motifs_tests {
    use super::hankin_hex_motifs::{hankin_hex_motifs, motifs, tiles, EXPECTED_CELL_LENS, EXPECTED_SEEDS, EXPECTED_VERTS};
    use super::hankin_motifs::motif_segments;
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn hankin_hex_motifs_covers_region() {
        check_covers(
            &hankin_hex_motifs(),
            "hankin-hex-motifs",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
        );
    }

    #[test]
    fn hankin_hex_motifs_rotated_scaled() {
        check_rotated(
            &hankin_hex_motifs(),
            "hankin-hex-motifs(rot20,scale0.6)",
            BBox::new(Vec2::new(-24.0, -18.0), Vec2::new(24.0, 18.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn hankin_hex_motifs_deterministic() {
        check_det(
            &hankin_hex_motifs(),
            "hankin-hex-motifs",
            BBox::new(Vec2::new(-12.0, -9.0), Vec2::new(12.0, 9.0)),
        );
    }

    #[test]
    fn hankin_hex_motifs_unit_structure() {
        let t = hankin_hex_motifs();
        assert_eq!(t.cells.len(), 14);
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, EXPECTED_SEEDS.to_vec(), "seed layout");
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, EXPECTED_CELL_LENS.to_vec(), "cell vertex counts");
        let flat: Vec<f64> = t
            .cells
            .iter()
            .flat_map(|c| c.poly.pts.iter().flat_map(|p| [p.x, p.y]))
            .collect();
        assert_eq!(flat.len(), EXPECTED_VERTS.len());
        for (a, e) in flat.iter().zip(EXPECTED_VERTS) {
            assert!((a - e).abs() < 1e-9, "cell vertex {a} vs expected {e}");
        }
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        let rt3 = 1.7320508075688772;
        assert!((det - 3.0 * rt3).abs() < 1e-9);
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
    }

    #[test]
    fn hankin_hex_motifs_face_census() {
        // Ideal rosette (s = 2) on hexagon A: 24 segments; extension
        // star (s = 1) on hexagon B: 12 spurs (a star's leg line is
        // already the spur — extended stars emit spurs only).
        let ts = tiles();
        let ms = motifs();
        let segs: Vec<usize> = ts
            .iter()
            .zip(&ms)
            .map(|(t, m)| m.as_ref().map_or(0, |m| motif_segments(t, m).len()))
            .collect();
        assert_eq!(segs, vec![24, 12], "motif segment counts");
        let t = hankin_hex_motifs();
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &t.cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        assert_eq!(
            hist.into_iter().collect::<Vec<_>>(),
            vec![(4, 6), (6, 6), (12, 1), (24, 1)],
            "face lens census: 6 hexagonal petals + 24-gon core (A), 6 quads + 12-gon core (B)"
        );
    }

    #[test]
    fn hankin_hex_motifs_symmetry_metadata() {
        let t = hankin_hex_motifs();
        assert_eq!(t.id, "hankin-hex-motifs");
        assert_eq!(t.group, WallpaperGroup::Pmm);
        assert_eq!(t.lattice_kind, LatticeKind::Rectangular);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}

/// kaplan-22a motif-instance tests for `najm-63-motifs`.
#[cfg(test)]
mod najm_63_motifs_tests {
    use super::hankin_motifs::motif_segments;
    use super::najm_63_motifs::{motifs, substrate_tiles};
    use crate::tests::{check_covers, check_det, check_rotated};
    use tess_core::category::TilingCategory;
    use tess_core::geometry::{BBox, Vec2};
    use tess_core::symmetry::{LatticeKind, WallpaperGroup};

    #[test]
    fn najm_63_motifs_covers_region() {
        check_covers(
            &super::najm_63_motifs::najm_63_motifs(),
            "najm-63-motifs",
            BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
        );
    }

    #[test]
    fn najm_63_motifs_rotated_scaled() {
        check_rotated(
            &super::najm_63_motifs::najm_63_motifs(),
            "najm-63-motifs(rot20,scale0.6)",
            BBox::new(Vec2::new(-10.0, -10.0), Vec2::new(10.0, 10.0)),
            0.6,
            20.0,
        );
    }

    #[test]
    fn najm_63_motifs_deterministic() {
        check_det(
            &super::najm_63_motifs::najm_63_motifs(),
            "najm-63-motifs",
            BBox::new(Vec2::new(-6.0, -6.0), Vec2::new(6.0, 6.0)),
        );
    }

    #[test]
    fn najm_63_motifs_unit_structure() {
        use super::najm_63_motifs::{EXPECTED_CELL_LENS, EXPECTED_SEEDS, EXPECTED_VERTS};
        let t = super::najm_63_motifs::najm_63_motifs();
        assert_eq!(t.cells.len(), 36);
        let seeds: Vec<u32> = t.cells.iter().map(|c| c.seed).collect();
        assert_eq!(seeds, EXPECTED_SEEDS.to_vec(), "seed layout");
        let lens: Vec<usize> = t.cells.iter().map(|c| c.poly.pts.len()).collect();
        assert_eq!(lens, EXPECTED_CELL_LENS.to_vec(), "cell vertex counts");
        let flat: Vec<f64> = t
            .cells
            .iter()
            .flat_map(|c| c.poly.pts.iter().flat_map(|p| [p.x, p.y]))
            .collect();
        assert_eq!(flat.len(), EXPECTED_VERTS.len());
        for (a, e) in flat.iter().zip(EXPECTED_VERTS) {
            assert!((a - e).abs() < 1e-9, "cell vertex {a} vs expected {e}");
        }
        let det = t.lattice[0].x * t.lattice[1].y - t.lattice[0].y * t.lattice[1].x;
        assert!((det - 2.598076211353316).abs() < 1e-9, "det = 3√3/2");
        let sum: f64 = t.cells.iter().map(|c| c.poly.area()).sum();
        assert!((sum - det).abs() < 1e-9, "Σ areas {sum} vs det {det}");
        // The substrate table is reused verbatim: the motif-free
        // substrate tiles are the registered Najm cells.
        let base = super::najm::najm_63_2e_0_3e_ac();
        let tiles = substrate_tiles(&base);
        assert_eq!(tiles.len(), 6);
    }

    #[test]
    fn najm_63_motifs_face_census() {
        // Ideal rosette (s = 3) on the dodecagon: 48 segments; star
        // (theta = 35 degrees, s = 2) on each enneagon: 18 segments;
        // bowties Motif::None: 0 segments each.
        let base = super::najm::najm_63_2e_0_3e_ac();
        let tiles = substrate_tiles(&base);
        let ms = motifs();
        let segs: Vec<usize> = tiles
            .iter()
            .zip(&ms)
            .map(|(t, m)| m.as_ref().map_or(0, |m| motif_segments(t, m).len()))
            .collect();
        assert_eq!(segs, vec![48, 18, 18, 0, 0, 0], "motif segment counts");
        let t = super::najm_63_motifs::najm_63_motifs();
        let mut hist: std::collections::BTreeMap<usize, usize> = Default::default();
        for c in &t.cells {
            *hist.entry(c.poly.pts.len()).or_default() += 1;
        }
        assert_eq!(
            hist.into_iter().collect::<Vec<_>>(),
            vec![(4, 18), (6, 15), (18, 2), (48, 1)],
            "face lens census: 12 petals + 48-gon core (dodecagon), 2 × (9 quads + 18-gon core) (enneagons), 3 plain bowties"
        );
    }

    #[test]
    fn najm_63_motifs_symmetry_metadata() {
        let t = super::najm_63_motifs::najm_63_motifs();
        assert_eq!(t.id, "najm-63-motifs");
        assert_eq!(t.group, WallpaperGroup::P6m);
        assert_eq!(t.lattice_kind, LatticeKind::Hexagonal);
        assert_eq!(t.category, TilingCategory::Islamic);
        assert_eq!(t.secondary, &[]);
    }
}

