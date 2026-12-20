//! The curated EXPERIMENTAL entry table backing the experimental pane
//! in BOTH front ends — the posting surface for **original patterns**
//! (user directives 2026-11-28 and 2026-11-30).
//!
//! The pane is where original experimental tiling patterns are posted,
//! evaluated at full resolution, and judged. The user is the visual
//! evaluator; the orchestrator promotes a well-reviewed entry to a
//! real M-landing or drops it. Promotion graduates the entry OUT of
//! this table (the pattern becomes a registry card — the pane is the
//! queue, not the archive); dropped entries are removed by their
//! posting micro-landing.
//!
//! **Admission bar (ruling of 2026-11-30, broadened).** An entry
//! belongs on the pane iff it answers its [`ExpEntry::origin`]
//! question honestly with a composition or novel-construction
//! contribution: compositions, derivations and extrapolations USING
//! existing published formulae and machinery qualify (e.g. "a
//! combination of rosettes using existing formulae, interspersed with
//! straps or some creative interstitial pattern"); plain single-knob
//! re-parameterizations of published tilings do NOT — they belong to
//! the registry's own interactive surface, not the pane.
//!
//! This is a **separate surface**, not a registry change: the built-ins
//! census (294 tilings / 389 tab memberships at this tree; update on
//! registry census landings — the pinned source is
//! `tess-tilings/src/census.rs`; per-tab counts, survival, secondaries,
//! color modes) and the CLI flags census (34 — 30 through
//! M262, +3 θ-freedom export flags at M263, +1 --abs at M266) are
//! untouched — the pane adds no [`TilingCategory`](crate::category::TilingCategory),
//! no card to [`crate::browse`]'s card model, and no CLI flag. (Distinct
//! from the registry's own `TilingCategory::Experimental` tab, M254 — a
//! category whose members are registered built-ins, first resident
//! `rosette-transform-penrose`; this pane lists unregistered design
//! configurations and shares only the name.)
//!
//! Each entry is a *design configuration*: an existing registered tiling
//! id plus the exact shipped export flags that draw it, with provenance
//! to the measurement/derivation report under tracked
//! `docs/experimental-reports/` that produced it. The table lives here,
//! in zero-dep tess-core, because both UIs
//! render it; registry membership of the base tilings is verified by
//! the tess-tui test that consumes [`ENTRIES`] (tess-core cannot depend
//! on the registry crate).
//!
//! The entries are pinned by [`entry_count_and_ids`] (this surface's
//! OWN count assert — deliberately separate from the built-ins census
//! asserts, the M228/22e lesson), updated at every posting/drop
//! micro-landing, and smoke-rendered through the real export path by
//! the TUI's per-entry render-smoke test.

/// The only status an entry carries initially: it is an unproven
/// design configuration awaiting the user's visual review. Promotion
/// (to a shipped default or a landed feature) graduates the config out
/// of this table; the pane therefore only ever holds `experimental`.
pub const EXPERIMENTAL_STATUS: &str = "experimental";

/// One curated design configuration. All string fields are
/// `'static` (a const table); `flags` is the exact space-separated
/// export-flag set (no `--tiling`, no `--out`, no view size — the
/// size is the viewer's business, the flags are the design).
#[derive(Debug, Clone, Copy)]
pub struct ExpEntry {
    /// Stable id, `exp-…` prefixed (the pane's citation handle).
    pub id: &'static str,
    /// Human title shown in the pane.
    pub title: &'static str,
    /// The registered base tiling id the config renders on.
    pub tiling: &'static str,
    /// Exact export flags, e.g. `--strapwork 45 --strapwork-bands`.
    pub flags: &'static str,
    /// Experiment name + report path under tracked
    /// `docs/experimental-reports/`.
    pub provenance: &'static str,
    /// One honest line stating the CREATIVE CONTRIBUTION and what is
    /// inherited machinery (ruling 3: compositions/derivations/
    /// extrapolations using existing machinery qualify; plain
    /// single-knob re-parameterizations of published tilings do not —
    /// class (a) stays off the pane). Honest, not maximalist.
    pub origin: &'static str,
    /// One line on why this is experimental / what is unproven.
    pub note: &'static str,
    /// Always [`EXPERIMENTAL_STATUS`] initially.
    pub status: &'static str,
}

/// The curated surface (19 entries): the penrose flagship
/// composition plus the seventeen flag-free AH θ-field postings and
/// the finite Moroccan zellij posting. The 2026-12-02 pane-surgery
/// ruling cleared the pane to the penrose
/// residue (pane 4 → 1 — the armchair and hat three-machinery
/// triples and the girih-qp prototype-1 posting were removed; their
/// machineries stay shipped) and posted the six per-class θ-field
/// cards of the AH series (pane 1 → 7); the 2026-12-03 pass B posted
/// the five pass-B cards — the ah-check ×3 checkerboard family (the
/// user's checkerboard arrangement ruling) and the ah-hsq ×2
/// orthogonal-hexagon substrate family (pane 7 → 12); the 2026-12-03
/// pass C posted the six extended-ray octagon cards of the AHO series
/// (the user's 2026-12-03 octagon directive — the 4.8.8 substrate
/// with rays extended inside AND outside each octagon: three uniform
/// registers 45/60/30 + the higher registers 70/80 + the 50/70
/// true-2-color checkerboard; pane 12 → 18); the 2026-12-11 zellij
/// posting added the finite Moroccan card of the 22h(a) piece-library
/// foundation (M314) — the card IS the REGION-SPIKE §1–§3 pinned
/// 9-tile example region, so the posting is flag-free at posting time
/// too (pane 18 → 19). Every AH posting was flag-free AT POSTING TIME —
/// the θ-field was baked into the cards'
/// per-class seeds, so a plain `tess-tui export --tiling <id>` WAS
/// the θ-field render (`--strapwork` on these cards re-fires a
/// uniform angle and does NOT portray the field). The 2026-12-06
/// parametric consolidation retired the seventeen separate θ-field
/// registers into FIVE parametric carriers; the ten affected postings
/// (the check ×3, the hsq ×2 and the uniform oct ×5) keep their
/// ids/titles/notes and ride the merged carriers through repeatable
/// `--param ID=VALUE` overrides, so every posting still renders its
/// exact original configuration — a registry consolidation must never
/// move a pane posting's pixels.
/// Measurement values quoted in the notes are the cited reports' numbers at
/// their capture size (the cited reports live in tracked
/// `docs/experimental-reports/`); the gallery renders
/// (`.scratch/experimental-tab/gallery/`) are reference renders, not
/// pins. The six class-(a) seeds M253 shipped are REMOVED under the
/// admission bar (their configs stay documented in the cited reports).
pub const ENTRIES: &[ExpEntry] = &[
    // --- exp-pairs: the flagship r12 composed render — the ONE clean
    // composed render in the tab-entry roster (docs/experimental-reports/exp-pairs.md).
    ExpEntry {
        id: "exp-penrose-motif22e-orbits",
        title: "Penrose motif-22e × vertex-orbits (δ=60)",
        tiling: "penrose",
        flags: "--strapwork 60 --motif 22e --vertex-orbits",
        provenance: "exp-pairs — docs/experimental-reports/exp-pairs.md",
        origin: "Composed motif-22e × vertex-orbits on the published \
                 Penrose carrier — two orthogonal machinery layers \
                 (strapwork motif 22e + vertex-orbits overlay), \
                 rulebook BOTH-VISIBLE; inherited: the published \
                 P3/penrose substrate, Kaplan rosette/motif \
                 machinery, and the vertex-orbits orbit overlay.",
        note: "1200×800: 17,884,294 B / FNV 3b1052495e307cea \
               (4255992122931444970). 3/3 determinism \
               byte-identical; gate collapse CLEAN (δ=55 −3.64%, \
               δ=65 −2.78%). The ONE clean composed render in the \
               tab-entry roster (108-row plan: 1 OK / 77 REFUSED). \
               Not (c) — both machineries exist.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- AH θ-field postings (2026-12-02 pane surgery, pane 1 → 7;
    // 2026-12-03 pass B, pane 7 → 12): the per-class θ-field
    // cards of the AH series, flag-free at posting time.
    // The θ-field is baked into the card's per-class seeds, so a plain
    // `tess-tui export --tiling <id>` IS the θ-field render; writing
    // `--strapwork DEG` on these cards re-fires a UNIFORM angle and
    // does NOT portray the field (the strapwork probe — decisive: the
    // flag is live and byte-different on these cards; see the
    // provenance reports). The 2026-12-06 parametric consolidation
    // later folded the check/hsq/oct registers into five parametric
    // carriers: those ten postings below keep their ids/titles/notes
    // and carry `--param ID=VALUE` overrides on the merged carriers.
    // --- ah5: extreme columns θK 20°/80° (docs/experimental-reports/ah5-col-20-80.md).
    // 2026-12-15 wave-2 consolidation: the fixed ah-col-20-80 card merged
    // into the parametric ah-col-35-60 carrier; this posting keeps its
    // id/title/note and rides the carrier with --param overrides (the
    // M306 wave-1 precedent).
    ExpEntry {
        id: "exp-ah-col-20-80",
        title: "Hankin theta-field extreme columns (6³, 20/80)",
        tiling: "ah-col-35-60",
        flags: "--param theta_k_a=20 --param theta_k_b=80",
        provenance: "ah5-col-20-80 — docs/experimental-reports/ah5-col-20-80.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                 θ-field (θK 20°/80°) prescribed on the 6³ hexagonal \
                 substrate via the stitch composition (per-class \
                 `build_cells` + seed remap); inherited: Hankin contact \
                 machinery (Kaplan PIC lineage), the 6³ lattice \
                 substrate, the public `build_cells` API. Unproven — \
                 pending user evaluation.",
        note: "Flag-free 480×480: 158,349 B / FNV f5024bf8bce75c47 \
                (17654757020939017287) / md5 \
                ce22df7b63fd355453aad99a13e1de98 (double export \
                byte-identical). Per-class \
                completeness (12 rays → 6 pairs → 7 faces each); exact \
                partition |Σ faces − 3√3/2| < 1e−9. θK=20° class: 6 \
                quads (area 0.075192, angles 120/20/200/20) + 12-gon \
                core (area 2.146925, alternating 160°/140°); θK=80° \
                class: 6 quads (0.331707, 120/80/80/80) + 12-gon core \
                (0.607834, alternating 20°/280°). Distinctness vs \
                uniform baselines: 0.787365 (45°) / 0.787956 (60°) \
                (kit raster, post ray-only fix). Wallpaper P2; \
                rectangular supercell.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- ah6: mid columns θK 35°/60° (docs/experimental-reports/ah6-col-35-60.md).
    ExpEntry {
        id: "exp-ah-col-35-60",
        title: "Hankin theta-field mid columns (6³, 35/60)",
        tiling: "ah-col-35-60",
        flags: "",
        provenance: "ah6-col-35-60 — docs/experimental-reports/ah6-col-35-60.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                 θ-field (θK 35°/60°) prescribed on the 6³ hexagonal \
                 substrate via the stitch composition (per-class \
                 `build_cells` + seed remap); inherited: Hankin contact \
                 machinery (Kaplan PIC lineage), the 6³ lattice \
                 substrate, the public `build_cells` API. Unproven — \
                 pending user evaluation.",
        note: "Flag-free 480×480: 158,349 B / FNV cbd83d01cbef0809 \
                (14688557262594574345) / md5 \
                1d7389f4014ed9522e3d9521fdbaed26 (double export \
                byte-identical). THE \
                truncated-12-gon transition: the 35° class core is a \
                truncated 12-gon (area 1.8501324120, min interior \
                110.000° — neither plain hexagon nor hexagram) + 6 \
                quads (0.1246572999, min interior 35.000°); the 60° \
                class: 6 quads (0.2165063509, 60.000°) + 12-gon core \
                (1.2990381057, 60.000°). Per-class completeness 12 \
                rays → 6 pairs → 7 faces; exact partition (−4.44e−16). \
                Wallpaper pmm.",
        status: EXPERIMENTAL_STATUS,
    },
    // --- ah-field: the four-card θ-field round (docs/experimental-reports/ah-field.md).
    ExpEntry {
        id: "exp-ah-col-45-60",
        title: "Hankin theta-field duotone columns (6³, 45/60)",
        tiling: "ah-col-45-60",
        flags: "",
        provenance: "ah-field — docs/experimental-reports/ah-field.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                 θ-field (θK 45°/60°) prescribed on the 6³ hexagonal \
                 substrate via the per-class θ-field engine (per-class \
                 `build_cells_theta_field` + seed remap); inherited: \
                 Hankin contact machinery (Kaplan PIC lineage), the 6³ \
                 lattice substrate, the public `build_cells` API. \
                 Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 158,341 B / FNV b68aa227394ffb95 \
                (13153503951037922197) / md5 \
                793f1a73d58025ce8d527302a4ac670e (double export \
                byte-identical). Per-class \
                completeness 12 rays → 6 \
                pairs → 7 faces (every class); exact partition |Σ \
                faces − 3√3/2| < 1e−9. θK 45°/60° in alternating \
                columns: truncated-12-gon register vs full {6/2} \
                hexagram; 15° kinks at the slanted inter-column \
                midpoints. Measured wallpaper pmm (class-tagged D6 \
                probe). Closest pair in the six-render flag-free \
                pane matrix (post ray-only fix): 14.0091% (vs \
                ah-col-35-60 — the two nearest angle combos, \
                shared 60° class; the old 45-60 vs 30-60 pair is \
                now 62.3845%).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-col-30-60",
        title: "Hankin theta-field contrast columns (6³, 30/60)",
        tiling: "ah-col-45-60",
        flags: "--param theta_k_a=30 --param theta_k_b=60",
        provenance: "ah-field — docs/experimental-reports/ah-field.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                 θ-field (θK 30°/60°) prescribed on the 6³ hexagonal \
                 substrate via the per-class θ-field engine (per-class \
                 `build_cells_theta_field` + seed remap); inherited: \
                 Hankin contact machinery (Kaplan PIC lineage), the 6³ \
                 lattice substrate, the public `build_cells` API. \
                 Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 126,281 B / FNV b5bddf60f8546a04 \
                (13095868899039406596) / md5 \
                0285f2543a2de44030b7de4920720561 (double export \
                byte-identical). Per-class \
                completeness 12 rays → 6 \
                pairs → 7 faces (every class); exact partition |Σ \
                faces − 3√3/2| < 1e−9. θK 30°/60° in alternating \
                columns: plain hexagon-core columns against full {6/2} \
                hexagram columns; 30° kinks at every column-boundary \
                midpoint. Measured wallpaper pmm (class-tagged D6 \
                probe). Closest pair in the six-render flag-free \
                pane matrix (post ray-only fix): 59.4345% (vs \
                ah-col-35-60 — the two nearest angle combos, \
                shared 60° class).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-3col-30-45-60",
        title: "Hankin theta-field tricolor sweep (6³, 30/45/60)",
        tiling: "ah-3col-45-60-67p5",
        flags: "--param theta_k_a=30 --param theta_k_b=45 --param theta_k_c=60",
        provenance: "ah-field — docs/experimental-reports/ah-field.md",
        origin: "Creative derivation — a three-angle per-class Hankin \
                 θ-field (θK 30°/45°/60°) prescribed on the 6³ \
                 hexagonal substrate via the per-class θ-field engine \
                 (per-class `build_cells_theta_field` + seed remap \
                 over the (m+2n) mod 3 tricoloring); inherited: \
                 Hankin contact machinery (Kaplan PIC lineage), the 6³ \
                 lattice substrate, the public `build_cells` API. \
                 Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 135,624 B / FNV fa356ac28c6a9a92 \
                (18029434067059645074) / md5 \
                451465e028b944affb0f5231d6151dad (double export \
                byte-identical). Per-class \
                completeness 12 rays \
                → 6 pairs → 7 faces (all three classes); exact \
                partition |Σ faces − 3√3/2| < 1e−9. θK 30°/45°/60° \
                over the (m+2n) mod 3 tricoloring: plain hexagon \
                cores, truncated-12-gon registers, full {6/2} \
                hexagrams; kink spectrum 15°/30°/15° at the \
                inter-class midpoints. Measured wallpaper p3m1 \
                (class-tagged D6 probe; 541 faces probed).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-3col-45-60-67p5",
        title: "Hankin theta-field tricolor stars (6³, 45/60/67.5)",
        tiling: "ah-3col-45-60-67p5",
        flags: "",
        provenance: "ah-field — docs/experimental-reports/ah-field.md",
        origin: "Creative derivation — a three-angle per-class Hankin \
                 θ-field (θK 45°/60°/67.5°) prescribed on the 6³ \
                 hexagonal substrate via the per-class θ-field engine \
                 (per-class `build_cells_theta_field` + seed remap \
                 over the (m+2n) mod 3 tricoloring); inherited: \
                 Hankin contact machinery (Kaplan PIC lineage), the 6³ \
                 lattice substrate, the public `build_cells` API. \
                 Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 158,415 B / FNV fd9f3f713310b66b \
                (18275395568313349739) / md5 \
                0d4a83de1bd1295e61965062b0816b76 (double export \
                byte-identical). Per-class \
                completeness 12 \
                rays → 6 pairs → 7 faces (all three classes); exact \
                partition |Σ faces − 3√3/2| < 1e−9. θK 45°/60°/67.5° \
                over the (m+2n) mod 3 tricoloring: truncated-12-gon \
                registers, {6/2} hexagrams, 45°-notch stars; the \
                gentlest kink spectrum of the round, 7.5°/15°/22.5°, \
                at the inter-class midpoints. Measured wallpaper p3m1 \
                (class-tagged D6 probe; 535 faces probed).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- ah7-check: the checkerboard family — the user's 2026-12-02
    // arrangement ruling, three θ mappings on ONE shared 6³ tricolor
    // substrate (class 0 = θa islands, never adjacent; classes 1+2 =
    // θb). (docs/experimental-reports/ah7-check.md)
    ExpEntry {
        id: "exp-ah-check-30-60",
        title: "Hankin theta-field checkerboard (tricolor 6³, 30/60)",
        tiling: "ah-check-45-60",
        flags: "--param theta_k_island=30 --param theta_k_ring=60",
        provenance: "ah7-check — docs/experimental-reports/ah7-check.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                  θ-field (θK 30°/60°) on the corrected Avenue-B \
                  tricolor analysis, arranged per the user's 2026-12-02 \
                  checkerboard ruling (class 0 = the θa islands, classes \
                  1+2 = θb); inherited: Hankin contact machinery \
                  (Kaplan PIC lineage), the ray-face stitch composition \
                  (M290), the published 6³ tricolor substrate. Unproven \
                  — pending user evaluation.",
        note: "Flag-free 480×480: 135,596 B (0x211ac) / FNV \
                 5171c68470bdb8ce (5868690061569931470) (double export \
                 byte-identical). Merged ray-face census: 9 faces (6 \
                 pentagons + 1 hexagon core + 2 dodecagon cores), orbit \
                 areas [1.948557, 1.299038, 1.299038, 0.541266×6], min \
                 area 0.5412658774, 30 edge classes; Σ orbit areas = \
                 9√3/2 exact, torus edge parity exact; per-class \
                 scaffold 12 rays → 6 pairs → 7 faces, Σ = 3√3/2 per \
                 class. Checkerboard census (substrate property — \
                 identical across all 3 cards): class counts \
                 [17,16,16], θa density 0.3469, 32/32 ring-alternation, \
                 17/17 class-0 islands, 96 same-θ 1↔2 adjacency \
                 endpoints, 0 same-class. Wallpaper p6m (D6 \
                 two-tone-tag probe). Distinctness minima: 0.5462 (vs \
                 45-60), 0.6269 (vs ah-col-30-60), 0.2248 (vs \
                 ah-3col-30-45-60), 0.4126 (vs uniform 60°).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-check-45-60",
        title: "Hankin theta-field checkerboard (tricolor 6³, 45/60)",
        tiling: "ah-check-45-60",
        flags: "--param theta_k_island=45 --param theta_k_ring=60",
        provenance: "ah7-check — docs/experimental-reports/ah7-check.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                  θ-field (θK 45°/60°) on the corrected Avenue-B \
                  tricolor analysis, arranged per the user's 2026-12-02 \
                  checkerboard ruling (class 0 = the θa islands, classes \
                  1+2 = θb); inherited: Hankin contact machinery \
                  (Kaplan PIC lineage), the ray-face stitch composition \
                  (M290), the published 6³ tricolor substrate. Unproven \
                  — pending user evaluation.",
        note: "Flag-free 480×480: 158,355 B (0x26a93) / FNV \
                 3e45d90944ce2b7e (4487231237576862590) (double export \
                 byte-identical). Merged ray-face census: 9 faces (6 \
                 hexagons + 3 dodecagon cores), orbit areas \
                 [1.647114, 1.299038, 1.299038, 0.591506×6], min area \
                 0.5915063509, 36 edge classes; Σ orbit areas = 9√3/2 \
                 exact, torus edge parity exact; per-class scaffold 12 \
                 rays → 6 pairs → 7 faces, Σ = 3√3/2 per class. The \
                 0x26a93 byte count is shared with 20-80 — same face \
                 topology, slightly different coordinates (the FNVs \
                 differ). Checkerboard census identical across all 3 \
                 cards (see 30-60's note). Wallpaper p6m (D6 \
                 two-tone-tag probe). Distinctness minima: 0.3458 (vs \
                 20-80 — the family's mutual minimum), 0.6795 (vs \
                 ah-col-45-60), 0.3552 (vs ah-3col-45-60-67p5), 0.2091 \
                 (vs uniform 60° — the family's uniform minimum).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-check-20-80",
        title: "Hankin theta-field checkerboard (tricolor 6³, 20/80)",
        tiling: "ah-check-45-60",
        flags: "--param theta_k_island=20 --param theta_k_ring=80",
        provenance: "ah7-check — docs/experimental-reports/ah7-check.md",
        origin: "Creative derivation — a two-angle per-class Hankin \
                  θ-field (θK 20°/80°, the extreme pair) on the \
                  corrected Avenue-B tricolor analysis, arranged per the \
                  user's 2026-12-02 checkerboard ruling (class 0 = the \
                  θa islands, classes 1+2 = θb); inherited: Hankin \
                  contact machinery (Kaplan PIC lineage), the ray-face \
                  stitch composition (M290), the published 6³ tricolor \
                  substrate. Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 158,355 B (0x26a93) / FNV \
                 c5edfd7ffddb63ee (14262334321113916398) (double export \
                 byte-identical). Merged ray-face census: 9 faces (6 \
                 hexagons + 3 dodecagon cores), orbit areas \
                 [2.146925, 0.738606×6, 0.607834×2], min area \
                 0.6078343668, min interior angle 20.000°, 36 edge \
                 classes; Σ orbit areas = 9√3/2 exact, torus edge \
                 parity exact; per-class scaffold 12 rays → 6 pairs → 7 \
                 faces, Σ = 3√3/2 per class. The 0x26a93 byte count is \
                 shared with 45-60 — same face topology, slightly \
                 different coordinates (the FNVs differ). Checkerboard \
                 census identical across all 3 cards (see 30-60's \
                 note). Wallpaper p6m (D6 two-tone-tag probe). \
                 Distinctness minima: 0.3458 (vs 45-60 — the family's \
                 mutual minimum), 0.7537 (vs ah-col-30-60), 0.5554 (vs \
                 ah-3col-45-60-67p5), 0.2786 (vs uniform 80°).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- ah8-hsq: the orthogonal-hexagon substrate family — the
    // user's 2026-12-02 ruling: stretched hexagons in an orthogonal
    // grid, the v−c=h square condition forcing complementary squares,
    // both classes ray-divided. (docs/experimental-reports/ah8-hsq.md)
    ExpEntry {
        id: "exp-ah-hsq-60-60",
        title: "Hankin theta-field hexagon+square (orthogonal AH, 60/60)",
        tiling: "ah-hsq-60-60",
        flags: "--param theta_k_hex=60 --param theta_k_sq=60",
        provenance: "ah8-hsq — docs/experimental-reports/ah8-hsq.md",
        origin: "Creative composition/derivation — the user's 2026-12-02 \
                  orthogonal-hexagon arrangement: stretched flat-top \
                  hexagons on the AH rectangular lattice with the \
                  square condition v−c=h forcing 45°-rotated \
                  complementary squares at the cell centers, the \
                  per-class θ-field (θH = θS = 60° — one continuous \
                  strap system through hexagons AND squares) through \
                  the ray-face engine; inherited: Hankin contact \
                  machinery (Kaplan PIC lineage), the ray-face emission \
                  (M290). Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 128,195 B / FNV 6da27bb73b27c905 \
                 (7900012723262966021) / md5 6f94896d9192718a9813fd40cb301ab9 \
                 (double export byte-identical). Substrate: stretched \
                 hexagons (90° at E/W, 135° at the oblique vertices) + \
                 45° squares (side √(3/2)), vertex types (6,6,4)/\
                 (6,6,4,4) — a NEW substrate for the family (not 6³); \
                 per lattice cell 1 hexagon + 1 square, Σ = 3√3 = |det| \
                 exact. Merged ray-face census: 5 orbits [hex \
                 1.0209119491 ×2, oct 0.9509618943, oct 0.5490381057, \
                 dodec 1.6543285245], min interior angle 60°, torus \
                 edge parity exact; per-class scaffold 12 rays/6 pairs \
                 /7 faces (hexagon) + 8/4/5 (square). The vs uniform-60° \
                 comparison is skipped by design (60-60 IS the \
                 uniform-60° construction on this substrate). \
                 Distinctness minima: 0.3995 (vs 60-90), 0.6874 (vs \
                 ah-check-30-60), 0.4154 (vs ah-col-20-80), 0.6527 (vs \
                 ah-3col-45-60-67p5).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-hsq-60-90",
        title: "Hankin theta-field hexagon+square (orthogonal AH, 60/90)",
        tiling: "ah-hsq-60-60",
        flags: "--param theta_k_hex=60 --param theta_k_sq=90",
        provenance: "ah8-hsq — docs/experimental-reports/ah8-hsq.md",
        origin: "Creative composition/derivation — the user's 2026-12-02 \
                  orthogonal-hexagon arrangement: stretched flat-top \
                  hexagons on the AH rectangular lattice with the \
                  square condition v−c=h forcing 45°-rotated \
                  complementary squares at the cell centers, the \
                  per-class θ-field (θH = 60°, θS = 90° — each square \
                  quarters into 4 congruent mini-diamonds, the user's \
                  \"interesting secondary tiling pattern\") through the \
                  ray-face engine; inherited: Hankin contact machinery \
                  (Kaplan PIC lineage), the ray-face emission (M290). \
                  Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 107,315 B / FNV 0341833bef7eadc6 \
                 (234612949044342214) / md5 42ab2c5b79fee5905048015416356a26 \
                 (double export byte-identical). Substrate: same as \
                 60-60 (stretched hexagons 90°/135° + 45° squares, \
                 vertex types (6,6,4)/(6,6,4,4), Σ = 3√3 = |det| exact). \
                 Merged ray-face census: 4 orbits [hex 1.1581714755 ×2, \
                 oct 1.2254809472, dodec 1.6543285245], min interior \
                 angle 60°, torus edge parity exact; the dodecagon face \
                 is IDENTICAL to 60-60's (area 1.6543285245). Per-class \
                 scaffold 12 rays/6 pairs/7 faces (hexagon) + 8/4/4 \
                 (square, no core at θe=0°). Distinctness minima: \
                 0.3995 (vs 60-60), 0.6013 (vs ah-check-30-60), 0.5283 \
                 (vs ah-col-30-60), 0.6704 (vs ah-3col-45-60-67p5), \
                 0.3995 (vs uniform 60° — the only uniform baseline \
                 kept; 80°/90° baselines panic the orbit-closure \
                 witness).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- ah-oct / ah-oct2: the extended-ray octagon family — the user's
    // 2026-12-03 directive: regular octagons in an orthogonal grid on the
    // 4.8.8 truncated-square substrate, rays extended BOTH inside each
    // octagon (until they meet other rays) and outside (where the octagon
    // edge is at a multiple of 45°) until they meet a ray from an adjacent
    // octagon, leaving the gap squares ray-crossed ("a secondary pattern of
    // smaller squares at the corner of each octagon"). Ray-law provenance:
    // the brief's "full straight lines through every midpoint" reading was
    // REFUTED at θe = 60/30 (line directions there have irrational
    // intercept ratios vs the lattice → dense parallel families, not
    // locally finite); the implemented law is the user's literal
    // stop-at-first-meeting rule (global greedy pairing + midpoint-slot
    // dedup + intrinsic-anchor orbit merge) via the additive engine entry
    // `hankin::build_cells_ray_lines` (M295). (docs/experimental-reports/
    // ah-oct.md + ah-oct2.md)
    ExpEntry {
        id: "exp-ah-oct-45",
        title: "Hankin theta-field extended-ray octagon (4.8.8, 45°)",
        tiling: "ah-oct-25",
        flags: "--param theta=45",
        provenance: "ah-oct — docs/experimental-reports/ah-oct.md",
        origin: "Creative derivation — the user's 2026-12-03 octagon \
                  directive: regular octagons on the published 4.8.8 \
                  truncated-square substrate (side-1 octagons on \
                  ⟨(1+√2,0),(0,1+√2)⟩, |det| = 3+2√2 EXACT, four \
                  45°-rotated side-1 gap squares at the corners where \
                  four octagons meet — the user's \"secondary pattern \
                  of smaller squares\"), Hankin rays fired from the \
                  edge midpoints and extended both inside and outside \
                  each octagon until they meet a ray from an adjacent \
                  octagon (stop-at-first-meeting — the outside-extension \
                  differentiates this from the same-substrate \
                  hankin-4-8-8 classics), the θe = 45° register through \
                  the build_cells_ray_lines engine; inherited: Hankin \
                  contact machinery (Kaplan PIC lineage), the ray-face \
                  emission (M290), the published 4.8.8 substrate. \
                  Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 125,919 B / FNV d6eedf8052eada63 \
                 (double export byte-identical). Merged ray-face \
                 census: 6 faces/cell — gap-square face exactly 1/2 \
                 (the inscribed axis square of side 1/√2 through the \
                 gap-square edge midpoints), axis pentagons ×4 at \
                 1/8+√2/4 exact, centred 16-gon 2+√2 exact — every \
                 area an exact Q(√2) closed form; Σ = |det| = 3+2√2 \
                 ≤ 2 ulp; scaffold 16 rays/8 pairs/9 faces COMPLETE, \
                 closure at k=3. Crossing geometry: orthogonal X at \
                 45°. δ=60 fill refuses (honest odd-degree gate). \
                 Wallpaper p4m (substrate-mirror argument). \
                 Distinctness: 0.4578 (vs 60), 0.5582 (vs 30), 0.9863 \
                 (vs hankin-4-8-8-rosette — same substrate, different \
                 ray law).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-oct-60",
        title: "Hankin theta-field extended-ray octagon (4.8.8, 60°)",
        tiling: "ah-oct-25",
        flags: "--param theta=60",
        provenance: "ah-oct — docs/experimental-reports/ah-oct.md",
        origin: "Creative derivation — the user's 2026-12-03 octagon \
                  directive (published 4.8.8 substrate, rays extended \
                  inside and outside each octagon, \
                  stop-at-first-meeting), the θe = 60° register \
                  (120/60 crossings) through the build_cells_ray_lines \
                  engine; inherited: Hankin contact machinery (Kaplan \
                  PIC lineage), the ray-face emission (M290), the \
                  published 4.8.8 substrate. Unproven — pending user \
                  evaluation.",
        note: "Flag-free 480×480: 144,202 B / FNV b6e6339733ef354c \
                 (double export byte-identical; byte count shared with \
                 70/80 — same 6-face topology, different coordinates, \
                 the FNVs differ). 6 faces/cell: axis hexagons ×4 \
                 (0.324469…), clipped gap octagon (0.633975…), centred \
                 16-gon (3.896575…); Σ = |det| ≤ 2 ulp; scaffold 16/8/9 \
                 COMPLETE, closure k=3. δ=60 refuses (odd-degree). \
                 Wallpaper p4m. Distinctness: 0.4578 (vs 45), 0.3252 \
                 (vs 30 — the uniform register's tightest), 0.8812 (vs \
                 hankin-4-8-8-rosette).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-oct-30",
        title: "Hankin theta-field extended-ray octagon (4.8.8, 30°)",
        tiling: "ah-oct-25",
        flags: "--param theta=30",
        provenance: "ah-oct — docs/experimental-reports/ah-oct.md",
        origin: "Creative derivation — the user's 2026-12-03 octagon \
                  directive (published 4.8.8 substrate, rays extended \
                  inside and outside each octagon, \
                  stop-at-first-meeting), the θe = 30° register (wide-X \
                  crossings at 30°) through the build_cells_ray_lines \
                  engine; inherited: Hankin contact machinery (Kaplan \
                  PIC lineage), the ray-face emission (M290), the \
                  published 4.8.8 substrate. Unproven — pending user \
                  evaluation.",
        note: "Flag-free 480×480: 153,082 B / FNV f560fde1e95717a0 \
                 (double export byte-identical). 6 faces/cell: axis \
                 hexagons ×4 (0.662748…), clipped gap octagon EXACTLY \
                 (√3−1)/2 = 0.366025…, centred 16-gon (2.811411…); \
                 Σ = |det| ≤ 2 ulp; closure k=3. δ=60 refuses \
                 (odd-degree, 1248 odd vertices in the ±5 census \
                 region). Wallpaper p4m. Distinctness: 0.5582 (vs 45), \
                 0.3252 (vs 60), 0.6752 (vs hankin-4-8-8-rosette).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-oct-70",
        title: "Hankin theta-field extended-ray octagon (4.8.8, 70°)",
        tiling: "ah-oct-25",
        flags: "--param theta=70",
        provenance: "ah-oct2 — docs/experimental-reports/ah-oct2.md",
        origin: "Creative derivation — the user's 2026-12-03 \"generate \
                  a few at higher contact angles\" directive (published \
                  4.8.8 substrate, rays extended inside and outside \
                  each octagon, stop-at-first-meeting), the θe = 70° \
                  register (θK = 20°; narrow X, 140°/40° crossings) \
                  through the build_cells_ray_lines engine; inherited: \
                  Hankin contact machinery (Kaplan PIC lineage), the \
                  ray-face emission (M290), the published 4.8.8 \
                  substrate. Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 144,202 B / FNV ff07ac262189e42c \
                 (double export byte-identical; byte count shared with \
                 60/80 — same 6-face topology). Closes by the same \
                 uniform-midpoint dedup law as 45/60/30: at a shared \
                 midpoint the two inward rays are exact colinear \
                 negations, deduped into one through-ray. 6 faces/cell \
                 (centred 16-gon + four axis hexagons + clipped gap \
                 8-gon), Σ = |det| = 3+2√2 ≤ 2 ulp, pairing COMPLETE \
                 at k=3. δ=60 refuses (odd-degree). Distinctness: \
                 0.1350 (vs 80 — BELOW the 0.2 uniform-register floor, \
                 FLAGGED for visual culling: near-normal rays make the \
                 global strap layouts near-duplicate at screen \
                 resolution though the cards are geometrically \
                 distinct), 0.9331 (vs 50-70).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-oct-80",
        title: "Hankin theta-field extended-ray octagon (4.8.8, 80°)",
        tiling: "ah-oct-25",
        flags: "--param theta=80",
        provenance: "ah-oct2 — docs/experimental-reports/ah-oct2.md",
        origin: "Creative derivation — the user's 2026-12-03 \"generate \
                  a few at higher contact angles\" directive (published \
                  4.8.8 substrate, rays extended inside and outside \
                  each octagon, stop-at-first-meeting), the θe = 80° \
                  register (θK = 10°; narrowest X, 160°/20° crossings) \
                  through the build_cells_ray_lines engine; inherited: \
                  Hankin contact machinery (Kaplan PIC lineage), the \
                  ray-face emission (M290), the published 4.8.8 \
                  substrate. Unproven — pending user evaluation.",
        note: "Flag-free 480×480: 144,202 B / FNV 120ebe0ddd0703c0 \
                 (double export byte-identical; byte count shared with \
                 60/70 — same 6-face topology). Closes by the \
                 uniform-midpoint dedup law. 6 faces/cell, Σ = |det| \
                 ≤ 2 ulp, pairing COMPLETE at k=3. δ=60 refuses \
                 (odd-degree). Distinctness: 0.1350 (vs 70 — the \
                 pane-flagged loose pair), 0.9668 (vs 50-70).",
        status: EXPERIMENTAL_STATUS,
    },
    ExpEntry {
        id: "exp-ah-oct-50-70",
        title: "Hankin theta-field octagon checkerboard (4.8.8, 50/70)",
        tiling: "ah-oct-50-70",
        flags: "",
        provenance: "ah-oct2 — docs/experimental-reports/ah-oct2.md",
        origin: "Creative composition — the user's 2026-12-03 \
                  checkerboard directive applied to the octagon \
                  directive: alternating octagons carry different \
                  contact angles (θe = 50°/70°) via a TRUE 2-color \
                  checkerboard on the 4.8.8 substrate (the axis-edge \
                  adjacency graph is the square lattice = bipartite; \
                  every edge-sharing pair opposite class, the four \
                  diagonal neighbors across gap squares same class, \
                  density exactly 1/2 — unlike the 6³ ah-check family \
                  which needed the tricolor), rays extended inside and \
                  outside each octagon, stop-at-first-meeting, through \
                  build_cells_ray_lines; inherited: Hankin contact \
                  machinery (Kaplan PIC lineage), the ray-face emission \
                  (M290), the published 4.8.8 substrate. Unproven — \
                  pending user evaluation.",
        note: "Flag-free 480×480: 247,103 B / FNV f3efcc6e0981dece \
                 (double export byte-identical). Parity supercell \
                 ⟨(2L,0),(0,L)⟩: 28 orbit faces (corner histogram \
                 {4:12, 5:8, 6:4, 8:1, 12:2, 16:1}), Σ = 2(3+2√2) \
                 EXACT; per-class scaffold 16 rays/8 pairs/9 faces \
                 COMPLETE, exact octagon-area partition 2(1+√2) per \
                 class; every gap square bordered by 2 class-0 + 2 \
                 class-1 octagons (both fields' rays cross it). \
                 Mixed-midpoint 8-arm multiset {2θa×2, (θb−θa)×4, \
                 (180−2θb)×2} pinned analytically AND via the 28-face \
                 interior-angle census (20°/40°/100° ×16 each). Sister \
                 checkerboards cb(70,80)/cb(30,70) genuinely REFUSE to \
                 close (stranded arms / distance-0 colinear \
                 degeneracies — documented, never bypassed). \
                 δ=60 refuses (kit-pinned). Distinctness: 0.9331 (vs \
                 70), 0.9668 (vs 80), 0.9583 (vs 45).",
        status: EXPERIMENTAL_STATUS,
    },
    // --- exp-zellij-star8-saft-patch: the finite Moroccan zellij card
    // of the 22h(a) piece-library foundation (M314). The card IS the
    // REGION-SPIKE §1–§3 pinned 9-tile example region (1 star8 + 8
    // safts), so the posting is flag-free: the default render IS the
    // design. (docs/experimental-reports/zellij-kit.md)
    ExpEntry {
        id: "exp-zellij-star8-saft-patch",
        title: "Zellij star-8 + 8 safts (finite 9-tile patch)",
        tiling: "zellij-star8-saft-patch",
        flags: "",
        provenance: "zellij-kit — docs/experimental-reports/zellij-kit.md",
        origin: "Creative derivation — the finite 9-tile zellij \
                 composition (1 star-8 + 8 safts, the REGION-SPIKE \
                 §1–§3 pinned example region) posted as the rendered \
                 evaluation surface of the 22h(a) piece-library \
                 foundation: the \
                 star's cusp radius √(2−√2) and tip→cusp side √2−1 \
                 are derived from the two-overlapping-squares \
                 construction, and the saft proportions (s = 2−√2, \
                 h = s/2) are undocumented in the open sources — \
                 pinned here as a derived choice, never claimed as \
                 Castéra's inventory; inherited: the \
                 medallion::zellij_kit piece machinery (exact Q(√2) \
                 pieces/edges/batteries), the published 8-point/45° \
                 skeleton family (Kaplan 2022, Castéra 2010), and the \
                 finite-patch data-table precedent \
                 (girih-decagon-patch). Unproven — pending user \
                 evaluation.",
        note: "Flag-free 480×480: 2,651 B / FNV 7c38adf830de273b \
                 (8951095540882220859) / md5 \
                 b7721e244fb69306dd0c6387990e9788 (double export \
                 byte-identical). The default render IS the design — \
                 the card is the REGION-SPIKE §1–§3 pinned 9-tile \
                 example region: \
                 1 star8 (R = 1, cusp radius √(2−√2) = \
                 0.76536686…, every side √2−1 = 0.41421356…) + 8 \
                 safts (s = 2−√2, h = s/2 — derived proportions); \
                 exact Q(√2) edge-to-edge disk: 52 unique segments, \
                 12 shared (8 star–saft diagonal legs + 4 saft–saft \
                 long edges), 40 boundary segments; area \
                 80 − 52√2 = 6.4608947565990…; the kit's exact \
                 batteries certify every shared edge mates (opposite \
                 directions), zero overlaps, and the nine piece areas \
                 sum to the boundary area exactly. δ=60 Fill refuses \
                 honestly (odd gate, 128 odd-degree vertices in the \
                 ±5 census region).",
        status: EXPERIMENTAL_STATUS,
    },
];

/// The curated table.
pub fn entries() -> &'static [ExpEntry] {
    ENTRIES
}

/// The full export command line for an entry (without `--out` or a
/// view size — the gallery/driver appends them).
pub fn command_line(e: &ExpEntry) -> String {
    format!("tess-tui export --tiling {} {}", e.tiling, e.flags)
}

/// The entry's config as `export`-ready argument tokens — exactly
/// what the `tess-tui export` subcommand takes (the subcommand token
/// stripped, as in `main`'s dispatch). Consumed by the render-smoke
/// test (`app_ui::tests::experimental_entries_export_smoke`); the
/// gallery driver runs the same tokens through the CLI, so it is not
/// wired into the binary's UI path.
pub fn export_args(e: &ExpEntry) -> Vec<String> {
    let mut args = vec!["--tiling".to_string(), e.tiling.to_string()];
    args.extend(e.flags.split_whitespace().map(str::to_string));
    args
}

/// The empty-state line both panes render when [`entries`] returns no
/// entries (ruled drops make 0 a reachable state even though it is
/// not the boot state): one honest sentence stating what the pane
/// curates, so an empty pane never reads as a bug.
pub fn empty_state_line() -> &'static str {
    "no experimental postings yet — this pane curates original \
     patterns (compositions and novel constructions, not \
     single-knob re-parameterizations of published tilings); \
     postings land here for full-resolution evaluation"
}

/// Which pane surface is asking for the caption split: the two UIs'
/// canvases honor different flag subsets (the GUI paints the aperiodic
/// toggles, the C4 marks/insets twins and the M245 bands twin; the TUI
/// raster carries only the two aperiodic toggles — its `m`/`i` toggles
/// deliberately draw nothing and its bands mode is export-only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaneSurface {
    /// tess-gui's egui canvas (the full-resolution evaluation surface).
    Gui,
    /// tess-tui's ratatui raster.
    Tui,
}

/// The canvas-relevant parse of an entry's `flags` string — the SAME
/// vocabulary [`export_args`] feeds the CLI's `parse_export`, parsed
/// here so BOTH pane surfaces can apply and caption an entry without
/// reaching into the binary crate. Vocabulary drift is caught by the
/// per-entry parity test in tess-tui (`parse_export` vs this parser on
/// every entry); an unknown token is a NAMED error, and the pane then
/// captions the whole entry instead of silently rendering a subset.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PaneFlags {
    /// `--strapwork DEG` — the wall-map contact angle. On the GUI this
    /// parameterizes the bands twin (when `strapwork_bands` is set) or
    /// a delta-driven wall map (medallion-weave / interstitial-weave /
    /// motif); otherwise it is export-only context, named by the
    /// captions. The plain delta-free construction render ignores it.
    pub strapwork: Option<f64>,
    /// `--two-point-theta DEG` — the θ-freedom engine angle. Export-only
    /// on BOTH surfaces: neither canvas re-renders the θ-freedom point
    /// (the canvas paints the carrier's classic wall map), so both
    /// captions name it as the export-only remainder, with the full
    /// float-precision value.
    pub two_point_theta: Option<f64>,
    /// `--two-point-delta FRAC` — the two-point truncation fraction in
    /// [0.0, 1.0] (the engine range). Export-only on BOTH surfaces, as
    /// [`Self::two_point_theta`].
    pub two_point_delta: Option<f64>,
    /// `--decoration STYLE` (the Kaplan §3.7 render styles;
    /// canvas-live on the GUI — the two-tone decoration render built
    /// from the wall map, never the bands Fill twin).
    pub decoration: Option<crate::strapwork::Decoration>,
    /// `--medallion-weave` (canvas-live on the GUI — the fused weave
    /// layer, interleaved with the band twin).
    pub medallion_weave: bool,
    /// `--interstitial-weave TOKEN` (canvas-live on the GUI — the fused
    /// interstitial layer; the raw `plain:<deg>` | `star:<deg>` value,
    /// parsed at the canvas).
    pub interstitial_weave: Option<String>,
    /// `--motif NAME` (canvas-live on the GUI — the §22e motif layer).
    pub motif: Option<String>,
    /// `--construction-lines` (canvas-live on the GUI — the δ-free
    /// construction render).
    pub construction_lines: bool,
    /// `--construction-classes SET` (canvas-live on the GUI, capped to
    /// the construction render; `None` when the flag is absent — the
    /// export then uses [`crate::construction::DEFAULT_CLASSES`]).
    pub construction_classes: Option<Vec<u8>>,
    /// `--symmetry-overlay` (canvas-live on the GUI — the C5 overlay
    /// derived from the rendered patch; periodic tilings only).
    pub symmetry_overlay: bool,
    /// `--vertex-orbits` (canvas-live on the GUI — the C1 vertex dots).
    pub vertex_orbits: bool,
    /// `--dual-overlay` (canvas-live on the GUI — the centered dual
    /// pair, primal + centroid dual).
    pub dual_overlay: bool,
    /// `--highlight-reflected` (canvas-live on BOTH surfaces).
    pub highlight_reflected: bool,
    /// `--large-tile-outline` (canvas-live on BOTH surfaces).
    pub large_tile_outline: bool,
    /// `--tile-marks` (canvas-live on the GUI only; the TUI raster
    /// draws nothing for it — status-line vocabulary there).
    pub tile_marks: bool,
    /// `--prototile-insets` (canvas-live on the GUI only).
    pub prototile_insets: bool,
    /// `--strapwork-bands` (canvas-live on the GUI only — the M245
    /// bands twin).
    pub strapwork_bands: bool,
    /// `--palette MODE` (the bands face-paint taxonomy; meaningful only
    /// with `strapwork_bands`, per the export's own carrier rule).
    pub palette: crate::svg::Palette,
    /// `--param ID=VALUE` (REPEATABLE) — the carrier's parameter
    /// overrides, raw `(id, value)` pairs in entry order. Canvas-live
    /// on BOTH surfaces: both canvases render through the carrier's
    /// App parameters, and each ID is resolved against the carrier's
    /// self-describing specs by kind at open time
    /// ([`apply_pane_params`] for the canvas state, [`pane_params`]
    /// for the preview path) — the CLI export's `--param` vocabulary
    /// and error contract, mirrored.
    pub params: Vec<(String, String)>,
}

/// Parse an entry's `flags` string into [`PaneFlags`]. Unknown tokens
/// and malformed values are named errors — the pane captions the whole
/// entry rather than rendering a silent subset. This is a VOCABULARY
/// parse only: the export's mutual-exclusion law (palette needs bands,
/// marks refuse decoration, …) stays in `parse_export` — the pane has
/// nothing to refuse (it applies what its canvas honors and captions
/// the rest), and the parity test pins the two parsers' agreement per
/// entry.
pub fn parse_pane_flags(flags: &str) -> Result<PaneFlags, String> {
    let mut pf = PaneFlags::default();
    let mut toks = flags.split_whitespace();
    while let Some(tok) = toks.next() {
        match tok {
            "--strapwork" => {
                let v = toks.next().ok_or("--strapwork requires a DEG value")?;
                let deg: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --strapwork '{v}': not a number"))?;
                if !deg.is_finite() {
                    return Err(format!("bad --strapwork '{v}': not finite"));
                }
                pf.strapwork = Some(deg);
            }
            "--two-point-theta" => {
                let v = toks.next().ok_or("--two-point-theta requires a DEG value")?;
                let deg: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --two-point-theta '{v}': not a number"))?;
                if !deg.is_finite() {
                    return Err(format!("bad --two-point-theta '{v}': not finite"));
                }
                pf.two_point_theta = Some(deg);
            }
            "--two-point-delta" => {
                let v = toks.next().ok_or("--two-point-delta requires a FRAC value")?;
                let frac: f64 = v
                    .parse()
                    .map_err(|_| format!("bad --two-point-delta '{v}': not a number"))?;
                if !frac.is_finite() || !(0.0..=1.0).contains(&frac) {
                    return Err(format!(
                        "bad --two-point-delta '{v}': expected a finite fraction in [0.0, 1.0]"
                    ));
                }
                pf.two_point_delta = Some(frac);
            }
            "--decoration" => {
                let v = toks.next().ok_or("--decoration requires a STYLE value")?;
                pf.decoration = Some(crate::strapwork::Decoration::parse(v).ok_or_else(
                    || {
                        format!(
                            "bad --decoration '{v}': expected fill | outline | interlace | outline-interlace"
                        )
                    },
                )?);
            }
            "--medallion-weave" => pf.medallion_weave = true,
            "--interstitial-weave" => {
                let v = toks
                    .next()
                    .ok_or("--interstitial-weave requires a plain:<deg>|star:<deg> value")?;
                let (kind, deg_s) = v.split_once(':').ok_or_else(|| {
                    format!("bad --interstitial-weave '{v}': expected plain:<deg> or star:<deg>")
                })?;
                if kind != "plain" && kind != "star" {
                    return Err(format!(
                        "bad --interstitial-weave '{v}': expected plain:<deg> or star:<deg>"
                    ));
                }
                let deg: f64 = deg_s
                    .parse()
                    .map_err(|_| format!("bad --interstitial-weave '{v}': angle is not a number"))?;
                if !deg.is_finite() || deg < 0.0 {
                    return Err(format!(
                        "bad --interstitial-weave '{v}': angle must be finite and >= 0"
                    ));
                }
                pf.interstitial_weave = Some(v.to_string());
            }
            "--motif" => {
                let v = toks.next().ok_or("--motif requires a NAME value")?;
                if v != "22e" && v != "aa" {
                    return Err(format!("bad --motif '{v}': expected 22e | aa"));
                }
                pf.motif = Some(v.to_string());
            }
            "--construction-lines" => pf.construction_lines = true,
            "--construction-classes" => {
                let v = toks
                    .next()
                    .ok_or("--construction-classes requires a SET value")?;
                pf.construction_classes = Some(crate::construction::parse_classes(v)?);
            }
            "--symmetry-overlay" => pf.symmetry_overlay = true,
            "--vertex-orbits" => pf.vertex_orbits = true,
            "--dual-overlay" => pf.dual_overlay = true,
            "--highlight-reflected" => pf.highlight_reflected = true,
            "--large-tile-outline" => pf.large_tile_outline = true,
            "--tile-marks" => pf.tile_marks = true,
            "--prototile-insets" => pf.prototile_insets = true,
            "--strapwork-bands" => pf.strapwork_bands = true,
            "--palette" => {
                let v = toks.next().ok_or("--palette requires a MODE value")?;
                pf.palette = crate::svg::Palette::parse(v).ok_or_else(|| {
                    format!("bad --palette '{v}': expected one of {:?}", crate::svg::PALETTE_MODES)
                })?;
            }
            "--param" => {
                let v = toks.next().ok_or("--param requires an ID=VALUE pair")?;
                let (id, value) = v
                    .split_once('=')
                    .ok_or_else(|| format!("bad --param '{v}': expected ID=VALUE"))?;
                if id.is_empty() || value.is_empty() {
                    return Err(format!("bad --param '{v}': expected ID=VALUE"));
                }
                // A value that parses as a number but is not finite is
                // a named parse error here — the CLI resolves the kind
                // and rejects non-finites at apply time, so this arm is
                // a strict subset of the CLI's acceptance (no posted
                // entry is affected; the pane never renders a silent
                // subset either way).
                if let Ok(f) = value.parse::<f64>() {
                    if !f.is_finite() {
                        return Err(format!("bad --param '{v}': value is not finite"));
                    }
                }
                pf.params.push((id.to_string(), value.to_string()));
            }
            other => {
                return Err(format!(
                    "unrecognized pane flag '{other}': the pane parser tracks parse_export's \
                     export vocabulary — extend both parsers together (the tess-tui parity \
                     test pins them per entry)"
                ));
            }
        }
    }
    Ok(pf)
}

/// The orientation classes back in degree form (the caption echoes the
/// user-facing token, `parse_classes` stores grid indices).
fn caption_classes(classes: &[u8]) -> String {
    classes
        .iter()
        .map(|c| (*c as u32 * 15).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

impl PaneFlags {
    /// The bands label the captions use: the flag plus the angle and
    /// palette that parameterize the render (the export requires
    /// `--strapwork DEG` with bands, so the 60° fallback is defensive).
    fn bands_label(&self) -> String {
        format!(
            "strapwork-bands @ {}° (palette {})",
            self.strapwork.unwrap_or(60.0),
            self.palette.name(),
        )
    }

    /// The wall-map flag set the GUI canvas paints for its wall map.
    /// The contact angle is consumed by any wall-map arm that is NOT
    /// the δ-free construction render: it stacks on top of (or beside)
    /// the bands render — the latter carrying it inside its own label —
    /// and the bare `strapwork {DEG}°` is applied by the canvas. The
    /// construction render is δ-free (its geometry ignores the contact
    /// angle), so there the angle is named export-only.
    fn delta_driven_walls(&self) -> bool {
        self.strapwork.is_some() && !self.strapwork_bands && !self.construction_lines
    }

    /// The flags `surface` paints on its canvas beyond the base
    /// tiling, in the pane census order (the class-(a) toggles first,
    /// then the decoration twins, then the wall-map layers, then the
    /// overlays, then dual).
    pub fn canvas_applied(&self, surface: PaneSurface) -> Vec<String> {
        let mut out = Vec::new();
        if self.highlight_reflected {
            out.push("highlight-reflected".to_string());
        }
        if self.large_tile_outline {
            out.push("large-tile-outline".to_string());
        }
        // The --param overrides: canvas-live on BOTH surfaces (both
        // canvases render through the carrier's App parameters), so
        // the surface split never applies — captioned in entry order.
        for (id, value) in &self.params {
            out.push(format!("param {id}={value}"));
        }
        if let PaneSurface::Gui = surface {
            if self.tile_marks {
                out.push("tile-marks".to_string());
            }
            if self.prototile_insets {
                out.push("prototile-insets".to_string());
            }
            if let Some(d) = self.decoration {
                out.push(format!("decoration {}", d.name()));
            }
            if self.medallion_weave {
                out.push("medallion-weave".to_string());
            }
            if let Some(w) = &self.interstitial_weave {
                out.push(format!("interstitial-weave {w}"));
            }
            if let Some(m) = &self.motif {
                out.push(format!("motif {m}"));
            }
            if self.construction_lines {
                out.push("construction-lines".to_string());
                if let Some(c) = &self.construction_classes {
                    out.push(format!("construction-classes {}", caption_classes(c)));
                }
            }
            if self.delta_driven_walls() {
                out.push(format!("strapwork {}°", self.strapwork.unwrap()));
            }
            if self.symmetry_overlay {
                out.push("symmetry-overlay".to_string());
            }
            if self.vertex_orbits {
                out.push("vertex-orbits".to_string());
            }
            if self.dual_overlay {
                out.push("dual-overlay".to_string());
            }
            if self.strapwork_bands {
                out.push(self.bands_label());
            }
        }
        out
    }

    /// The complement of [`Self::canvas_applied`]: every flag present
    /// in the entry that `surface`'s canvas does NOT render — the
    /// honest per-entry omission list, in the same census order.
    pub fn export_only(&self, surface: PaneSurface) -> Vec<String> {
        let mut out = Vec::new();
        // The wall-map angle: consumed by the bands label whenever the
        // bands render is selected (that label carries "@ DEG°"), by
        // the delta-driven wall-map arms (named in canvas_applied), or
        // silently for the δ-free construction render — in the last
        // case the export-only angle is named on its own.
        let angle_applied = surface == PaneSurface::Gui && self.delta_driven_walls();
        if self.strapwork.is_some() && !self.strapwork_bands && !angle_applied {
            out.push(format!("strapwork {}°", self.strapwork.unwrap()));
        }
        // The θ-freedom coordinates: export-only on BOTH canvases
        // (neither canvas re-renders the θ-freedom point), so the
        // surface split never applies — both surfaces caption them,
        // at full float precision (the `{}` Display is the shortest
        // round-trip of the exact engine value).
        if let Some(t) = self.two_point_theta {
            out.push(format!("two-point θ {t}°"));
        }
        if let Some(d) = self.two_point_delta {
            out.push(format!("two-point δ {d}"));
        }
        if self.strapwork_bands && surface == PaneSurface::Tui {
            out.push(self.bands_label());
        }
        if self.tile_marks && surface == PaneSurface::Tui {
            out.push("tile-marks".to_string());
        }
        if self.prototile_insets && surface == PaneSurface::Tui {
            out.push("prototile-insets".to_string());
        }
        if self.decoration.is_some() && surface == PaneSurface::Tui {
            out.push(format!("decoration {}", self.decoration.unwrap().name()));
        }
        if self.medallion_weave && surface == PaneSurface::Tui {
            out.push("medallion-weave".to_string());
        }
        if let Some(w) = &self.interstitial_weave {
            if surface == PaneSurface::Tui {
                out.push(format!("interstitial-weave {w}"));
            }
        }
        if let Some(m) = &self.motif {
            if surface == PaneSurface::Tui {
                out.push(format!("motif {m}"));
            }
        }
        if self.construction_lines && surface == PaneSurface::Tui {
            out.push("construction-lines".to_string());
            if let Some(c) = &self.construction_classes {
                out.push(format!("construction-classes {}", caption_classes(c)));
            }
        }
        // A bare classes set without the construction arm is inert on
        // both canvases — named export-only so it never reads as
        // applied.
        if !self.construction_lines {
            if let Some(c) = &self.construction_classes {
                out.push(format!("construction-classes {}", caption_classes(c)));
            }
        }
        if self.symmetry_overlay && surface == PaneSurface::Tui {
            out.push("symmetry-overlay".to_string());
        }
        if self.vertex_orbits && surface == PaneSurface::Tui {
            out.push("vertex-orbits".to_string());
        }
        if self.dual_overlay && surface == PaneSurface::Tui {
            out.push("dual-overlay".to_string());
        }
        out
    }
}

/// The per-entry detail-card caption lines for `surface`: what the
/// canvas carries beyond the base tiling, and the honest export-only
/// remainder. IDENTICAL text in both UIs (one source, no drift); the
/// second line is `None` when nothing is omitted. A parse failure is
/// itself captioned — the whole entry reads as export-only, never a
/// silent subset.
pub fn pane_caption_lines(flags: &str, surface: PaneSurface) -> (String, Option<String>) {
    match parse_pane_flags(flags) {
        Err(err) => (
            "canvas: base tiling only (flag parse failed — nothing applied)".to_string(),
            Some(format!("export-only here: {err}")),
        ),
        Ok(pf) => {
            let applied = pf.canvas_applied(surface);
            let omitted = pf.export_only(surface);
            let first = if applied.is_empty() {
                "canvas: base tiling only".to_string()
            } else {
                format!("canvas: + {}", applied.join(", "))
            };
            let second = if omitted.is_empty() {
                None
            } else {
                Some(format!("export-only here: {}", omitted.join(", ")))
            };
            (first, second)
        }
    }
}

/// A finite numeric `--param` value (the CLI export's `finite`
/// contract, mirrored): the parse error names the parameter, the
/// refusal names the finiteness law.
fn finite_param(id: &str, value: &str) -> Result<f64, String> {
    let f: f64 = value
        .parse()
        .map_err(|_| format!("bad value for parameter '{id}': {value}"))?;
    if !f.is_finite() {
        return Err(format!(
            "value for parameter '{id}' must be a finite number: {value}"
        ));
    }
    Ok(f)
}

/// One `--param` override resolved against the carrier's spec — the
/// SAME kind-aware resolution as the CLI export's `--param` arm
/// (Float/Angle → finite float, Int → integer, Bool → true/on/1 |
/// false/off/0), with the same named errors.
fn pane_param_value(
    spec: &crate::params::ParamSpec,
    id: &str,
    value: &str,
) -> Result<crate::params::ParamValue, String> {
    use crate::params::{ParamKind, ParamValue};
    match spec.kind {
        ParamKind::Float { .. } => Ok(ParamValue::Float(finite_param(id, value)?)),
        ParamKind::Angle { .. } => Ok(ParamValue::Angle(finite_param(id, value)?)),
        ParamKind::Int { .. } => Ok(ParamValue::Int(
            value
                .parse()
                .map_err(|_| format!("bad value for parameter '{id}': {value}"))?,
        )),
        ParamKind::Bool { .. } => match value {
            "true" | "on" | "1" => Ok(ParamValue::Bool(true)),
            "false" | "off" | "0" => Ok(ParamValue::Bool(false)),
            _ => Err(format!("bad boolean value for parameter '{id}': {value}")),
        },
    }
}

/// Apply an entry's `--param` overrides to the live [`App`] — the
/// pane's canvas state. Each ID is resolved against the CURRENT
/// tiling's self-describing specs by kind (the CLI export's `--param`
/// vocabulary and error contract, mirrored); an unknown ID or a bad
/// value is a NAMED error — the pane captions it, never renders a
/// silent subset. The UIs call this right after `select_id` + the
/// canvas-flag application on pane open and on pane walk.
pub fn apply_pane_params(app: &mut crate::app::App, flags: &str) -> Result<(), String> {
    let pf = parse_pane_flags(flags)?;
    if pf.params.is_empty() {
        return Ok(());
    }
    // Resolve everything against the immutable specs first (the App's
    // param sets are written after that borrow ends).
    let overrides: Vec<(crate::params::ParamId, crate::params::ParamValue)> = {
        let tiling = app.tiling();
        pf.params
            .iter()
            .map(|(id, value)| {
                let spec = tiling
                    .params()
                    .iter()
                    .find(|s| s.id.as_str() == id)
                    .ok_or_else(|| {
                        format!("unknown parameter '{id}' for tiling '{}'", tiling.id())
                    })?;
                Ok((spec.id, pane_param_value(spec, id, value)?))
            })
            .collect::<Result<Vec<_>, String>>()?
    };
    for (id, v) in overrides {
        app.set_param_value(id, v);
    }
    Ok(())
}

/// The effective [`ParamSet`] an entry's `--param` overrides resolve
/// to for tiling `t` — the preview path's mirror of
/// [`apply_pane_params`]: the carrier's defaults + the entry's
/// overrides, resolved against the specs by kind, with the same named
/// errors. The pane thumbnails call this; the card-grid previews keep
/// the plain defaults.
pub fn pane_params(
    t: &dyn crate::tiling::Tiling,
    flags: &str,
) -> Result<crate::params::ParamSet, String> {
    let mut params = crate::params::ParamSet::default_for(t.params());
    let pf = parse_pane_flags(flags)?;
    for (id, value) in &pf.params {
        let spec = t
            .params()
            .iter()
            .find(|s| s.id.as_str() == id)
            .ok_or_else(|| format!("unknown parameter '{id}' for tiling '{}'", t.id()))?;
        params.set(spec.id, pane_param_value(spec, id, value)?);
    }
    Ok(params)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shape-contract sample — NEVER a posted entry (it cites a
    /// placeholder provenance string and its `origin` line is a schema
    /// fixture, not a ruling). The `export_args_shape` and
    /// `schema_constructs_end_to_end` tests run against THIS, never
    /// against `entries()[0]`: the contracts must survive a posting
    /// batch or a ruled drop mutating the real table — including an
    /// empty one.
    const SAMPLE: ExpEntry = ExpEntry {
        id: "exp-sample",
        title: "Sample two-machinery composition",
        tiling: "square",
        flags: "--strapwork 45 --decoration outline",
        provenance: "exp-sample — schema fixture placeholder, no external report",
        origin: "sample composition of the strapwork and decoration \
                 layers; inherited: square substrate",
        note: "Shape-contract sample, never posted.",
        status: EXPERIMENTAL_STATUS,
    };

    /// This surface's OWN count assert: the pane lists exactly 19
    /// curated entries with these stable ids, in this order (the
    /// 2026-12-02 pane-surgery roster — the penrose flagship plus the
    /// six flag-free AH θ-field postings; the armchair and hat
    /// three-machinery triples and the girih-qp prototype-1 posting
    /// were removed by that ruling, pane 4 → 1 → 7; the 2026-12-03
    /// pass B posted the ah-check ×3 checkerboard family and the
    /// ah-hsq ×2 orthogonal-hexagon family, pane 7 → 12; the
    /// 2026-12-03 pass C posted the AHO ×6 extended-ray octagon
    /// family — 45/60/30 + 70/80 + the 50-70 checkerboard —
    /// pane 12 → 18; the 2026-12-11 zellij posting added the finite
    /// Moroccan card of the 22h(a) piece-library foundation,
    /// pane 18 → 19).
    /// Separate from — and never merged into — the built-ins census.
    /// Updated at every posting/drop micro-landing.
    #[test]
    fn entry_count_and_ids() {
        assert_eq!(entries().len(), 19);
        let ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        assert_eq!(
            ids,
            vec![
                "exp-penrose-motif22e-orbits",
                "exp-ah-col-20-80",
                "exp-ah-col-35-60",
                "exp-ah-col-45-60",
                "exp-ah-col-30-60",
                "exp-ah-3col-30-45-60",
                "exp-ah-3col-45-60-67p5",
                "exp-ah-check-30-60",
                "exp-ah-check-45-60",
                "exp-ah-check-20-80",
                "exp-ah-hsq-60-60",
                "exp-ah-hsq-60-90",
                "exp-ah-oct-45",
                "exp-ah-oct-60",
                "exp-ah-oct-30",
                "exp-ah-oct-70",
                "exp-ah-oct-80",
                "exp-ah-oct-50-70",
                "exp-zellij-star8-saft-patch",
            ]
        );
    }

    /// No entry without provenance: every entry cites a tracked
    /// `docs/experimental-reports/` measurement report, carries the one
    /// initial status, has a non-empty note, title and `origin` (the
    /// honest creative-
    /// contribution line, ruling 3), and ids are unique. `flags` MAY
    /// be empty — a flag-free posting renders the card's own stored
    /// configuration (the θ-field is baked into the cards' per-class
    /// seeds, so no export flag is needed, and `--strapwork` must
    /// never be posted on them; since the 2026-12-15 wave-2
    /// consolidation three redirected postings additionally carry
    /// `--param` overrides on their merged parametric carriers).
    #[test]
    fn every_entry_has_provenance_status_and_note() {
        for e in entries() {
            assert!(e.id.starts_with("exp-"), "entry id {}", e.id);
            assert!(
                e.provenance.contains("docs/experimental-reports/"),
                "entry {} provenance must cite a docs/experimental-reports/ report: {}",
                e.id,
                e.provenance
            );
            assert!(e.provenance.contains(".md"), "entry {}", e.id);
            assert_eq!(e.status, EXPERIMENTAL_STATUS, "entry {}", e.id);
            assert!(!e.note.trim().is_empty(), "entry {}", e.id);
            assert!(!e.title.trim().is_empty(), "entry {}", e.id);
            assert!(
                !e.origin.trim().is_empty(),
                "entry {} must state its creative contribution",
                e.id
            );
        }
        let mut ids: Vec<&str> = entries().iter().map(|e| e.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), entries().len(), "entry ids must be unique");
    }

    /// The export-args builder produces what the `export` subcommand
    /// consumes (subcommand token stripped): `--tiling <id>` first,
    /// then the flag tokens in order, and `command_line`'s prose
    /// matches. Runs on [`SAMPLE`], never on the live table (§9.2:
    /// postings mutate it).
    #[test]
    fn export_args_shape() {
        assert_eq!(
            export_args(&SAMPLE),
            vec![
                "--tiling",
                "square",
                "--strapwork",
                "45",
                "--decoration",
                "outline",
            ]
        );
        assert_eq!(
            command_line(&SAMPLE),
            "tess-tui export --tiling square --strapwork 45 \
             --decoration outline"
        );
    }

    /// Every field of [`ExpEntry`] fills from a const context and the
    /// derived accessors see it — the schema the posting protocol
    /// writes against, checked without touching the live table.
    #[test]
    fn schema_constructs_end_to_end() {
        assert_eq!(SAMPLE.id, "exp-sample");
        assert_eq!(SAMPLE.tiling, "square");
        assert_eq!(SAMPLE.status, EXPERIMENTAL_STATUS);
        assert!(SAMPLE.origin.contains("inherited"));
        assert!(SAMPLE.provenance.contains("exp-sample"));
        assert!(!SAMPLE.title.trim().is_empty());
        assert!(!SAMPLE.note.trim().is_empty());
    }

    /// The empty-state line asserts the CONTRACT (ruling ODM-3), not
    /// the exact prose: non-empty, names what the pane curates
    /// (original patterns), states the admission bar (compositions /
    /// novel constructions in, single-knob re-parameterizations out),
    /// and points at the evaluation purpose.
    #[test]
    fn empty_state_line_is_honest() {
        let line = empty_state_line();
        assert!(!line.trim().is_empty(), "empty state must say something");
        assert!(
            line.contains("original"),
            "empty state must name the originals bar, got {line:?}"
        );
        assert!(
            line.contains("single-knob"),
            "empty state must state the admission bar, got {line:?}"
        );
        assert!(
            line.contains("evaluation"),
            "empty state must point at full-resolution evaluation, \
             got {line:?}"
        );
    }

    /// The pane parser understands EVERY posted entry's flags: all
    /// live entries parse Ok — including the flag-free AH postings
    /// (empty flags parse to `PaneFlags::default()`) and the three
    /// wave-2 redirected postings (their `--param` tokens parse). The
    /// vocabulary parse covers the table; the tess-tui parity test
    /// additionally pins field agreement with the CLI's `parse_export`
    /// per entry.
    #[test]
    fn pane_flags_parse_every_entry() {
        for e in entries() {
            let pf = parse_pane_flags(e.flags)
                .unwrap_or_else(|err| panic!("{} must parse: {err}", e.id));
            // The export requires --strapwork with every wall-map mode
            // the entries use, so every Some is finite and sane.
            if let Some(deg) = pf.strapwork {
                assert!(deg.is_finite() && deg > 0.0, "{}: bad δ {deg}", e.id);
            }
        }
    }

    /// Unknown tokens are NAMED errors — the pane captions the whole
    /// entry rather than silently rendering a subset.
    #[test]
    fn pane_flags_refuse_unknown_tokens_by_name() {
        let err = parse_pane_flags("--strapwork 60 --some-future-flag").unwrap_err();
        assert!(err.contains("--some-future-flag"), "named token: {err}");
        assert!(err.contains("parse_export"), "names the law: {err}");
    }

    /// Verify-pair (i) — palette: the classic vs inverted bands
    /// flag SETS share the base render class, the bands mode and the
    /// δ; ONLY the palette differs, and the parsed pane state +
    /// captions must say so (param state, never pixels). The pair is
    /// driven PROGRAMMATICALLY as literal flag strings (the bands
    /// postings were removed by the 2026-12-01 curation ruling) — the
    /// contract under test is the parser/caption machinery, not any
    /// particular row.
    #[test]
    fn pane_flags_palette_pair_distinct() {
        const CLASSIC: &str = "--strapwork 60 --construction-lines --strapwork-bands";
        const INVERT: &str =
            "--strapwork 60 --construction-lines --strapwork-bands --palette invert";
        let base = parse_pane_flags(CLASSIC).unwrap();
        let invert = parse_pane_flags(INVERT).unwrap();
        assert_eq!(base.palette, crate::svg::Palette::Classic);
        assert_eq!(invert.palette, crate::svg::Palette::Invert);
        assert_eq!(base.strapwork, invert.strapwork, "same δ");
        assert!(base.strapwork_bands && invert.strapwork_bands, "same bands mode");
        let b_applied = base.canvas_applied(PaneSurface::Gui);
        let i_applied = invert.canvas_applied(PaneSurface::Gui);
        assert_ne!(b_applied, i_applied, "the applied caption must differ");
        assert!(
            i_applied.iter().any(|c| c.contains("palette invert")),
            "{i_applied:?}"
        );
        assert!(
            b_applied.iter().any(|c| c.contains("palette classic")),
            "{b_applied:?}"
        );
    }

    /// Verify-pair (ii) — δ: the weave flag sets differ ONLY in the
    /// contact angle (driven programmatically as literal flag strings
    /// after the 2026-12-01 curation removed the weave postings —
    /// the contract is the parser/caption machinery): 60 vs 75 are
    /// recorded, and the captions name the angle applied/export-only.
    #[test]
    fn pane_flags_delta_pair_distinct() {
        for (lo_name, lo_f, hi_f) in [
            (
                "weave-star",
                "--medallion-weave --strapwork 60 --decoration outline \
                 --interstitial-weave star:26",
                "--medallion-weave --strapwork 75 --decoration outline \
                 --interstitial-weave star:26",
            ),
            (
                "weave-plain",
                "--medallion-weave --strapwork 60 --decoration outline \
                 --interstitial-weave plain:26",
                "--medallion-weave --strapwork 75 --decoration outline \
                 --interstitial-weave plain:26",
            ),
        ] {
            let lo = parse_pane_flags(lo_f).unwrap();
            let hi = parse_pane_flags(hi_f).unwrap();
            assert_eq!(lo.strapwork, Some(60.0), "{lo_name}");
            assert_eq!(hi.strapwork, Some(75.0), "{lo_name}");
            // Same everything else: strip the angle and compare.
            let mut lo2 = lo.clone();
            let mut hi2 = hi.clone();
            lo2.strapwork = None;
            hi2.strapwork = None;
            assert_eq!(lo2, hi2, "{lo_name}: only δ differs");
            // The weave sets carry no bands mode: the angle is
            // consumed by the delta-driven wall-map arms on the GUI
            // canvas, and remains export-only context on the TUI.
            assert!(
                lo.canvas_applied(PaneSurface::Gui)
                    .iter()
                    .any(|c| c == "strapwork 60°"),
                "{lo_name}: Gui must name the applied angle: {:?}",
                lo.canvas_applied(PaneSurface::Gui)
            );
            for s in [PaneSurface::Tui] {
                assert!(
                    lo.export_only(s)
                        .iter()
                        .any(|c| c == "strapwork 60°"),
                    "{lo_name}: {s:?} must name the export-only angle: {:?}",
                    lo.export_only(s)
                );
            }
        }
    }

    /// Verify-pair (iii) — distinctness: the three same-base
    /// construction flag sets (triple / orbits pair / symmetry-overlay
    /// pair; the postings were removed by the 2026-12-01 curation
    /// ruling, so the sets are driven programmatically) carry three
    /// distinct caption pairs — the pane must never present them
    /// identically.
    #[test]
    fn pane_flags_construction_trio_caption_distinct() {
        let flags = [
            "--strapwork 60 --construction-lines --vertex-orbits \
             --symmetry-overlay",
            "--strapwork 60 --construction-lines --vertex-orbits",
            "--strapwork 60 --construction-lines --symmetry-overlay",
        ];
        let mut captions = Vec::new();
        for f in flags {
            let pf = parse_pane_flags(f).unwrap();
            captions.push((
                pf.canvas_applied(PaneSurface::Gui),
                pf.export_only(PaneSurface::Gui),
            ));
        }
        assert_ne!(captions[0], captions[1]);
        assert_ne!(captions[1], captions[2]);
        assert_ne!(captions[0], captions[2]);
        // The named layers land in the right slot: orbits and
        // symmetry-overlay are canvas-applied on the GUI (the mesh
        // layer draws both); the δ-free construction render leaves the
        // contact angle export-only on the Gui canvas.
        assert!(captions[0].0.contains(&"vertex-orbits".to_string()));
        assert!(captions[0].0.contains(&"symmetry-overlay".to_string()));
        assert!(captions[1].0.contains(&"vertex-orbits".to_string()));
        assert!(!captions[1].0.contains(&"symmetry-overlay".to_string()));
        assert!(captions[2].0.contains(&"symmetry-overlay".to_string()));
        assert!(!captions[2].0.contains(&"vertex-orbits".to_string()));
        for c in &captions {
            assert!(c.1.contains(&"strapwork 60°".to_string()));
        }
    }

    /// The surface split is the honesty contract: the GUI honors
    /// marks/insets/bands; the TUI captions them. The aperiodic pair
    /// is canvas-live on BOTH.
    #[test]
    fn pane_caption_surface_split_matches_canvas_reach() {
        let hl = "--highlight-reflected --large-tile-outline --vertex-orbits";
        let marks = "--symmetry-overlay --tile-marks --vertex-orbits";
        let bands = "--strapwork 60 --construction-lines --strapwork-bands";
        let (a, o) = pane_caption_lines(hl, PaneSurface::Gui);
        assert_eq!(
            a,
            "canvas: + highlight-reflected, large-tile-outline, vertex-orbits"
        );
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(marks, PaneSurface::Gui);
        assert_eq!(a, "canvas: + tile-marks, symmetry-overlay, vertex-orbits");
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(marks, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some("export-only here: tile-marks, symmetry-overlay, vertex-orbits")
        );
        let (a, o) = pane_caption_lines(bands, PaneSurface::Gui);
        assert_eq!(
            a,
            "canvas: + construction-lines, strapwork-bands @ 60° (palette classic)"
        );
        assert_eq!(o.as_deref(), None);
        let (a, o) = pane_caption_lines(bands, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: strapwork-bands @ 60° (palette classic), \
                 construction-lines"
            )
        );
    }

    /// The θ-freedom tokens (prototype-2's posting vocabulary; that
    /// pane entry was removed by the 2026-12-02 user evaluation ruling —
    /// the parse machinery stays and this test is its vector): both
    /// parse with the CLI's own value laws (theta finite; delta finite
    /// in [0.0, 1.0] — the engine range, never clamped), refuse
    /// malformed values by NAME, and caption export-only on BOTH
    /// surfaces at full float precision (neither canvas re-renders the
    /// θ-freedom point). The literal flag string is the test vector —
    /// the caption text it produces is the pane's honest remainder.
    #[test]
    fn pane_flags_two_point_tokens() {
        const FLAGS: &str = "--strapwork 45 --two-point-theta 25.000252506123434 \
                             --two-point-delta 0.5997627517420715 --decoration outline";
        let pf = parse_pane_flags(FLAGS).unwrap();
        assert_eq!(pf.two_point_theta, Some(25.000252506123434));
        assert_eq!(pf.two_point_delta, Some(0.5997627517420715));
        // Neither token is canvas-applied anywhere: the captions carry
        // them as the export-only remainder on BOTH surfaces, at full
        // float precision.
        for s in [PaneSurface::Gui, PaneSurface::Tui] {
            let (applied, omitted) = pane_caption_lines(FLAGS, s);
            assert!(!applied.contains("two-point"), "{s:?}: {applied}");
            let o = omitted.expect("the two-point tokens must caption export-only");
            assert!(
                o.contains("two-point θ 25.000252506123434°"),
                "{s:?}: full-precision θ caption: {o}"
            );
            assert!(
                o.contains("two-point δ 0.5997627517420715"),
                "{s:?}: full-precision δ caption: {o}"
            );
        }
        // The GUI canvas DOES apply the δ=45 wall map + the outline
        // decoration on top of the classic cells; the TUI raster
        // carries nothing, so its export-only line also names the
        // angle and the decoration.
        let (a, o) = pane_caption_lines(FLAGS, PaneSurface::Gui);
        assert_eq!(a, "canvas: + decoration outline, strapwork 45°");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: two-point θ 25.000252506123434°, \
                 two-point δ 0.5997627517420715"
            )
        );
        let (a, o) = pane_caption_lines(FLAGS, PaneSurface::Tui);
        assert_eq!(a, "canvas: base tiling only");
        assert_eq!(
            o.as_deref(),
            Some(
                "export-only here: strapwork 45°, two-point θ 25.000252506123434°, \
                 two-point δ 0.5997627517420715, decoration outline"
            )
        );
        // Refusals, named (the CLI's own laws: theta finite, delta a
        // finite fraction in [0.0, 1.0] — the engine range; the
        // square-variant census rows were recorded, not clamped).
        let err = parse_pane_flags("--two-point-theta nan").unwrap_err();
        assert!(err.contains("not finite"), "{err}");
        let err = parse_pane_flags("--two-point-delta 1.5").unwrap_err();
        assert!(err.contains("in [0.0, 1.0]"), "{err}");
        let err = parse_pane_flags("--two-point-delta -0.0000733").unwrap_err();
        assert!(err.contains("in [0.0, 1.0]"), "{err}");
        let err = parse_pane_flags("--two-point-theta").unwrap_err();
        assert!(err.contains("requires a DEG value"), "{err}");
    }

    /// A parse failure captions the WHOLE entry (never a silent
    /// subset) on both surfaces.
    #[test]
    fn pane_caption_failure_is_honest() {
        for s in [PaneSurface::Gui, PaneSurface::Tui] {
            let (a, o) = pane_caption_lines("--not-a-flag", s);
            assert!(a.contains("base tiling only"), "{a}");
            assert!(a.contains("parse failed"), "{a}");
            let o = o.expect("failure must be named");
            assert!(o.contains("--not-a-flag"), "{o}");
        }
    }

    /// `--param ID=VALUE` is REPEATABLE and order-preserving: both
    /// `--param` arms land in `params` as raw (id, value) pairs, in
    /// entry order, interleaved with any other flags.
    #[test]
    fn pane_flags_param_repeatable_and_ordered() {
        let pf = parse_pane_flags(
            "--strapwork 45 --param theta_k_island=30 --param theta_k_ring=60",
        )
        .unwrap();
        assert_eq!(
            pf.params,
            vec![
                ("theta_k_island".to_string(), "30".to_string()),
                ("theta_k_ring".to_string(), "60".to_string()),
            ]
        );
        assert_eq!(pf.strapwork, Some(45.0), "other arms still live");
        // A single --param still parses to one pair.
        let pf = parse_pane_flags("--param theta=70").unwrap();
        assert_eq!(
            pf.params,
            vec![("theta".to_string(), "70".to_string())]
        );
        // No --param at all: empty, never an error.
        assert!(parse_pane_flags("").unwrap().params.is_empty());
    }

    /// Malformed `--param` arms are NAMED errors (the CLI's contract,
    /// mirrored): missing pair, missing `=`, empty id or value, and a
    /// numeric-but-non-finite value.
    #[test]
    fn pane_flags_param_malformed_is_named() {
        let err = parse_pane_flags("--param").unwrap_err();
        assert!(err.contains("--param"), "named arm: {err}");
        for bad in ["--param theta", "--param =70", "--param theta="] {
            let err = parse_pane_flags(bad).unwrap_err();
            assert!(err.contains("ID=VALUE"), "named contract: {err}");
        }
        for bad in ["--param theta=nan", "--param theta=inf", "--param theta=-inf"] {
            let err = parse_pane_flags(bad).unwrap_err();
            assert!(err.contains("not finite"), "finite law: {err}");
        }
        // A value that does not parse as a number passes the parser
        // (the kind resolution at apply time names it) — Int/Bool
        // values must not be rejected by the numeric arm.
        let pf = parse_pane_flags("--param on=true").unwrap();
        assert_eq!(pf.params, vec![("on".to_string(), "true".to_string())]);
    }

    /// The `--param` overrides caption on BOTH surfaces (canvas-live
    /// everywhere): `canvas_applied` appends `param {id}={value}` in
    /// entry order, after every other caption.
    #[test]
    fn pane_param_caption_both_surfaces() {
        for s in [PaneSurface::Gui, PaneSurface::Tui] {
            let pf =
                parse_pane_flags("--param theta=45 --param theta_k=60").unwrap();
            let applied = pf.canvas_applied(s);
            assert_eq!(
                applied,
                vec![
                    "param theta=45".to_string(),
                    "param theta_k=60".to_string(),
                ],
                "surface {s:?}"
            );
        }
        // Mixed with other flags: params come last (the caption
        // order is the pane census order, params tail).
        let pf =
            parse_pane_flags("--highlight-reflected --param theta=45").unwrap();
        assert_eq!(
            pf.canvas_applied(PaneSurface::Gui),
            vec!["highlight-reflected".to_string(), "param theta=45".to_string(),]
        );
    }

    /// The 2026-12-06 parametric-consolidation redirects (wave 1) and
    /// the 2026-12-15 wave-2 consolidation redirects: every posted
    /// entry whose flags carry `--param` rides one of the EIGHT
    /// parametric carriers, its params parse, and the ids/titles/notes
    /// of the redirected postings are untouched (the ordered-id test
    /// pins the roster itself). The three non-AH-flag rows and the
    /// remaining flag-free postings parse to EMPTY params.
    #[test]
    fn redirected_entries_ride_parametric_carriers() {
        const CARRIERS: &[&str] = &[
            "ah-oct-25",
            "ah-oct-k70",
            "ah-oct-col-50-70",
            "ah-hsq-60-60",
            "ah-check-45-60",
            // wave 2 (2026-12-15):
            "ah-col-35-60",
            "ah-col-45-60",
            "ah-3col-45-60-67p5",
        ];
        let mut redirected = 0;
        for e in entries() {
            let pf = parse_pane_flags(e.flags)
                .unwrap_or_else(|err| panic!("{} must parse: {err}", e.id));
            if e.flags.contains("--param") {
                redirected += 1;
                assert!(
                    CARRIERS.contains(&e.tiling),
                    "{} rides a non-parametric carrier {}",
                    e.id,
                    e.tiling
                );
                assert!(!pf.params.is_empty(), "{} must carry params", e.id);
            } else {
                assert!(
                    pf.params.is_empty(),
                    "{} has --param in no flag string",
                    e.id
                );
            }
        }
        assert_eq!(
            redirected, 13,
            "the consolidations redirected exactly 13 postings (10 wave-1 + 3 wave-2)"
        );
        // Spot-check the redirect table itself (the brief's rows).
        let find = |id: &str| {
            entries()
                .iter()
                .find(|e| e.id == id)
                .unwrap_or_else(|| panic!("no entry {id}"))
        };
        let e = find("exp-ah-oct-70");
        assert_eq!(e.tiling, "ah-oct-25");
        assert_eq!(e.flags, "--param theta=70");
        let e = find("exp-ah-check-20-80");
        assert_eq!(e.tiling, "ah-check-45-60");
        assert_eq!(e.flags, "--param theta_k_island=20 --param theta_k_ring=80");
        let e = find("exp-ah-hsq-60-90");
        assert_eq!(e.tiling, "ah-hsq-60-60");
        assert_eq!(e.flags, "--param theta_k_hex=60 --param theta_k_sq=90");
        // Non-targets untouched.
        let e = find("exp-ah-oct-50-70");
        assert_eq!(e.tiling, "ah-oct-50-70");
        assert_eq!(e.flags, "");
        // Wave-2 redirects (2026-12-15): the three absorbed-register
        // postings ride their merged parametric carriers.
        let e = find("exp-ah-col-20-80");
        assert_eq!(e.tiling, "ah-col-35-60");
        assert_eq!(e.flags, "--param theta_k_a=20 --param theta_k_b=80");
        let e = find("exp-ah-col-30-60");
        assert_eq!(e.tiling, "ah-col-45-60");
        assert_eq!(e.flags, "--param theta_k_a=30 --param theta_k_b=60");
        let e = find("exp-ah-3col-30-45-60");
        assert_eq!(e.tiling, "ah-3col-45-60-67p5");
        assert_eq!(
            e.flags,
            "--param theta_k_a=30 --param theta_k_b=45 --param theta_k_c=60"
        );
        let e = find("exp-penrose-motif22e-orbits");
        assert_eq!(e.tiling, "penrose");
    }
}
