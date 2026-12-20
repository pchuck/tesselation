//! The 24e underdetermined-θ search (docs/ROADMAP.md 24e; the 22h
//! "optimization-based motif correction" tool, scoped): a deterministic
//! search over **documented freedom sets**, scored by a **documented
//! aesthetic objective**, with ranked top-k leaderboards. No RNG, no
//! time, no filesystem — the same determinism policy as [`crate::sweep`]
//! (whose δ/θ sweep machinery this module reuses rather than duplicates).
//!
//! # Freedom sets (all documented, none invented)
//!
//! Three axes, each over a freedom set the repo already documents:
//!
//! * **Contact axis** (wall surface, any registered substrate): the
//!   Kaplan/PIC contact angle δ at every substrate-edge midpoint — the
//!   exact freedom swept by M170's δ axis. The grid is [`crate::sweep`]'s
//!   δ grid (5°..85° multiples of 5° plus the M165 envelope refinement
//!   points, e.g. the 90° square/truncated-square envelope points).
//! * **Two-point axis** (cell surface, hankin two-point substrates): the
//!   two-point contact freedom of the landed Hankin engine
//!   (`families/islamic/hankin.rs`): the contact angle θ_e (here swept
//!   30°..60° in 5° steps, absolute engine angle; the landed classic is
//!   45°) together with the two-point split δ as a **fraction of the
//!   class-0 substrate edge length** (0.0..0.5 in 0.1 steps; the landed
//!   classic is 0.5). This is the "contact position along the edge"
//!   freedom: the split places the two contact points at midpoint ∓
//!   (δ/2)·t̂, so δ = 0 is the one-point (midpoint) regime and δ → edge
//!   length walks the contacts to the corners.
//! * **Motif-θ axis** (cell surface, the two M163 motif substrates): the
//!   per-tile-class design-element angle θ (Kaplan §3.5 via
//!   `hankin_motifs.rs`) — the underdetermined θ of the 22h/Bonner
//!   corrections. M170's θ axis swept ONE offset applied to every class
//!   simultaneously; the freedom is actually per-class, so this axis
//!   sweeps the full per-class offset grid {−10°, −5°, 0°, +5°, +10°}
//!   over k classes (5^k rows: 25 for the 2-class `hankin-4-8-8-motifs`,
//!   125 for the 3-class `hankin-3-12-12`), offsets relative to each
//!   class's classic motif angle. The classic assignment (all offsets 0)
//!   is in-grid.
//!
//! Documented freedom-space size of the default check run
//! ([`CONTACT_CHECK_IDS`] + both hankin axes): 2 substrates × 18 contact
//! rows (17 base grid + the 90° envelope point; 45° is already on the
//! base grid) + 2 × 42 two-point rows + 150 motif-θ rows = **270 rows**.
//! The contact axis accepts any registered substrate; its per-substrate
//! row count is `|delta_grid(id)|` (17 base + envelope refinement).
//!
//! # The objective (exact, pinned in tests)
//!
//! Two components, both computed from geometry the search does not
//! control, mirroring [`crate::sweep`]'s documented-score convention
//! (lower is better, refused rows never compete):
//!
//! * **Band balance** B ∈ (−∞, 1] — inspired by Castéra's band-width
//!   balance analysis of classical patterns (his "correct" band widths
//!   are an open derivation in this repo, see docs/ROADMAP.md); the
//!   exact formula is THIS module's definition, pinned here. Every face
//!   f of the pattern gets the uniform-strip width w_f = 2·|A_f|/P_f
//!   (the width of the equal-area, equal-perimeter uniform strip — the
//!   inradius exactly when the face is tangential). Over the **interior**
//!   faces of the region (contact axis: faces whose vertices are all
//!   STRICTLY inside the open region; cell axes: all faces of the
//!   complete fundamental-domain partition), B = 1 − CV({w_f}) with CV
//!   the population coefficient of variation (std/mean). A pattern whose
//!   bands all have the same width — e.g. every centroid-dual pattern at
//!   δ = 90°, whose faces are congruent — scores B = 1.
//! * **Crossing density** D = (weave-crossing nodes inside the region) /
//!   (region area) — the strand-level crossing census of the wall map.
//!   One subtlety is documented here because it is load-bearing: the
//!   strapwork engine (`tess_core::strapwork::walls`) builds each tile's
//!   rays **split at every same-tile crossing** (the registered
//!   partitions ground truth, see the strapwork module docs), so on the
//!   raw piece list every crossing is a shared *endpoint* and a piece-
//!   level strict-segment census is structurally zero. The crossings
//!   live at the strand level: a weave crossing is a wall-map vertex of
//!   degree ≥ 4 whose darts pair **antiparallel** — the strands pass
//!   straight through — which is exactly the `VKind::Joint` count of
//!   [`tess_core::strapwork::validity_stats`], computed by the same
//!   merged-map/dart-pairing pipeline as the fill plan (audit tolerance
//!   |sin| ≤ 1e-4; bend/termination nodes never count). Denser interlace
//!   = larger D. D is defined only on the wall surface; the cell axes
//!   record it as absent (the M170 θ-axis precedent: cells are an exact
//!   face partition, there is no wall map to census).
//!
//! Composite scores (lower is better):
//! * contact axis: `score = 100·(1 − B) + 1/(1 + D)` — the balance term
//!   dominates (a factor-100 decade, the M170 integrity convention); the
//!   density term breaks ties between equally balanced candidates and
//!   mildly rewards richer weaves. Rows whose wall map admits no fill
//!   faces (non-Eulerian map — the open regimes outside the M165
//!   envelope) or fewer than two interior faces have B undefined and are
//!   REFUSED with an explicit reason (rank 0), exactly like infeasible
//!   rows on the M170 θ axis.
//! * cell axes: `score = 100·(1 − B)`; rows whose partition is
//!   infeasible (engine panic) or fails the area identity (|Σ face
//!   areas − Σ tile areas| > 1e-6) are refused with a reason.
//!
//! # Validation
//!
//! The module's falsifiable check (the brief's Bonner leg is book-gated,
//! so in-repo pins substitute): on the contact axis over the square and
//! truncated-square substrates, the truncated-square δ = 90° row must
//! rank FIRST and its fill faces must be the registered `tetrakis-square`
//! Laves tiling itself (tests
//! `contact_axis_tetrakis_square_dual_top_ranked_at_90` and
//! `..._faces_equal_registered_tetrakis_square` — interior face multiset
//! equality against the registered tiling, reproducing the M170 finding
//! "truncated-square δ=90° IS tetrakis-square" through the 24e objective
//! instead of the M170 sliver score). That half of the check HOLDS: the
//! dual row scores perfect balance B = 1 (every face a tetrakis triangle
//! of uniform width exactly 1/2) and wins the balance decade outright —
//! its δ = 45° competitor is also Eulerian and even has the denser weave
//! (912 X-nodes, D = 2.28, vs 145 = 64 octagon centers with four
//! straight-through strand pairs + 81 square centers with one pair,
//! D = 0.3625), but its faces are wildly mixed (octagon-interior cells
//! against diamond corners, B ≈ 0.27675), so 100·(1−B) ≈ 72.3 swamps the
//! density term.
//!
//! The square half of the draft check — "δ = 90° ranks first there too" —
//! was FALSIFIED by the engine, and the falsification is recorded rather
//! than tuned away (test
//! `contact_axis_square_delta45_wins_balance_tie_on_density`): the draft's
//! hand model assumed the δ = 45° square fill leaves mixed per-tile face
//! widths (diamond + four corner triangles per tile), but the wall map is
//! tile-agnostic — the per-tile inscribed diamonds chain colinearly
//! through every shared edge midpoint into two global diagonal line
//! families whose cells are all congruent 45° diamonds (685 fully inside
//! the view: 361 centred on host lattice points + 324 on host tile
//! centers), so B = 1 exactly as at δ = 90° (361 congruent unit squares
//! of width 1/2). With balance tied at 1, the documented density term
//! decides and the denser weave wins: δ = 45° has an X-node at every
//! shared edge midpoint of the generated patch inside the closed region
//! (21·20 + 20·21 = 840, D = 2.1) against the midline grid's 20×20 = 400
//! host-tile-center nodes (D = 1.0); scores 10/31 ≈ 0.3226 vs 0.5. This
//! matches the M170 leaderboard record, which already listed
//! "square δ=90°/45°" together at the top of the grid. The lesson is
//! documented because it is the objective doing its job: band balance
//! alone cannot distinguish the two perfect weaves, and the density
//! tiebreak selects the richer interlace.
//!
//! Crossing-census closed forms pinned by the tests (all re-derived
//! independently in the Python battery,
//! `.scratch/theta-search-24e/battery_theta_24e.py`). The registered
//! hosts generate a one-ring-larger patch than the region (square:
//! 22×22 = 484 unit tiles covering [−11,11]²; truncated-square: 100
//! octagons at ((i+½)A,(j+½)A) + 81 unit squares at (iA,jA), A = 1+√2,
//! covering ±(4.5A + A/2)): square δ=90° → 400 (one node per host tile
//! center inside the region); square δ=45° → 840 (one node per shared
//! edge midpoint of the patch, closed region inclusive:
//! 21·20 + 20·21); truncated-square δ=90° → 145 (64 octagon centers,
//! four strand pairs each, + 81 square centers, one pair each);
//! truncated-square δ=45° → 912 = 512 octagon-interior web crossings
//! (the octagon's eight midpoint chords form two overlapping inscribed
//! squares crossing twice per edge — 8 per octagon for the 64 octagons
//! centered inside the region; the patch-rim octagons' crossings all
//! fall outside) + 144 octagon–octagon axis-edge midpoints (two 90°
//! strands) + 256 octagon–square diagonal-edge midpoints (octagon and
//! square chords are colinear there: two 90° strands). The ts-90 fill
//! faces count derives too: 49 fully-interior tetrakis cells (4
//! triangles each) + 28 rim cells contributing their single inner
//! triangle = 224 — the same count the registered `tetrakis-square`
//! generates, which is what the multiset test asserts.
//!
//! The Bonner documented-corrections validation leg (brief: "validate
//! against Bonner's documented corrections before trusting it") is
//! **BLOCKED, source-gated**: Bonner 2003 figures are raster-only and no
//! text pins the corrections (24g STOPPED 2026-11-25, see
//! docs/ROADMAP.md). In-repo pins (this module's tests + the M170
//! leaderboard findings) are the validation substitute, as for 24g.
//!
//! The 24b fill freedom (the `medallion::infer::Report` freedom sets) is
//! a documented fourth freedom class deliberately OUT of this module's
//! first scope: its candidates are whole jigsaw completions, and scoring
//! them under this objective means re-running the 24b backtracking
//! enumeration per candidate — staged as the follow-up once this
//! objective layer is validated on the hankin freedoms (the brief's
//! "and/or" allows either freedom class to land first).
//!
//! # v2 extension (additive; the 22h(b) extension brief, items 1 + 2)
//!
//! [`leaderboard_json_v2`] emits the same document with the same
//! top-level field order under the schema id
//! `theta-search-leaderboard/v2`; the v1 270-row emission stays
//! byte-identical (hard gate, pinned in the tests). Two additive items:
//!
//! * **Item 1 — continuous refinement (all three axes).** Each
//!   substrate's rank-1 winner plus its strict local optima (a scored
//!   row strictly below BOTH grid-order neighbours; boundary rows and
//!   rows with a refused neighbour never qualify), deduplicated and
//!   capped at [`REFINEMENT_ROW_CAP`] rows per substrate (rank-1 first,
//!   then grid order), receive ONE deterministic coordinate-wise
//!   golden-section refinement ([`INV_PHI`] = (√5−1)/2; refused
//!   evaluations score +infinity; exact f-ties keep the left bracket
//!   half; the refined point is the best-evaluated point, exact ties to
//!   the first-evaluated point). Brackets: contact δ over parent ± 5°;
//!   two-point θ_e over parent ± 5° at the parent split, then δ_frac
//!   over parent ± 0.1 at the refined θ_e (fixed order θ_e → δ_frac,
//!   one pass); motif-θ per class over parent ± 5° in class-index
//!   order. Each coordinate sweep stops at [`REFINEMENT_EVAL_CAP`]
//!   total evaluations (one evaluation = one iteration; the initial two
//!   points plus up to 38 bracket updates) or bracket width below
//!   [`REFINEMENT_MIN_WIDTH`] (degrees for angles, absolute for
//!   δ_frac); which one terminated is recorded per coordinate
//!   (`cap_hit`). Refined rows appear ONLY in the v2 `refined_rows`
//!   array, each carrying provenance (parent grid-row coordinates,
//!   per-coordinate bracket, evaluation count, final bracket width,
//!   cap-hit) and rank 0 — they never join the 270-row grid ranking.
//!   Pinned findings: the contact axis scores only at the closed grid
//!   angles, so both contact refinements are all-refused deterministic
//!   negative results (no new closed angle within ± 5° of 45° or 90°);
//!   the cell axes have continuous feasible landscapes, and every
//!   cell-axis refined row scores strictly below its grid parent
//!   (test `refinement_set_selection_and_provenance`).
//! * **Item 2 — breadth on the cell axes only.** The additive
//!   `exterior_area_fraction` (D_cell) = 1 − (Σ bounded face
//!   areas)/(fundamental-domain tile area), computed from the SAME
//!   fundamental-domain cell partition v1 already scores (no new
//!   machinery, no strand census — the module-docs precedent). The v2
//!   cell score is `100·(1 − B) + 1/(1 + D_cell)`
//!   ([`documented_cell_score_v2`], [`BALANCE_WEIGHT`] = 100); the v1
//!   `score` is untouched and both are carried side by side as additive
//!   columns (`exterior_area_fraction`, `score_v2`). The contact axis
//!   is untouched (no additive fields). No new sliver term. Pinned
//!   finding: the hankin engines produce an EXACT partition of the
//!   fundamental-domain tiles (the engine asserts |Σ face areas − tile
//!   area| < 1e-9 and the row pipeline gates on ≤ [`AREA_IDENTITY_TOL`]
//!   = 1e-6), so D_cell is structurally degenerate — at most ~1e-6 per
//!   scored row, a per-substrate constant — every v2 cell score is its
//!   v1 score plus ≈ 1, and the v2 cell ordering equals the v1 ordering
//!   (tests `v2_scores_track_v1_plus_constant` and
//!   `v2_leaderboard_is_additive_to_v1`). The documented v2 consumer
//!   tie-break is score_v2 asc, then D_cell asc (equal balance), then
//!   the v1 deterministic coordinate tie-break ([`v2_cell_tie_break`]).
//!
//! # Export freedoms (the CLI rebuild-cells route) and the
//! hankin-3-12-12 engine split
//!
//! [`two_point_cells`] and [`motif_offset_cells`] are the CLI-facing
//! rebuild-cells route: they re-run the landed engines for ONE substrate
//! at ONE caller-chosen freedom value so `tess-tui export` can render a
//! freedom value the registered cards do not bake. They own the named
//! refusals (non-carrier ids, class-count mismatches, out-of-range
//! values, engine-infeasible freedom points) and never touch the
//! registration bakes.
//!
//! **The hankin-3-12-12 engine split (documented, never silently
//! unified).** One registered id can reach its cells through TWO
//! different engines:
//!
//! * the **registered** `hankin-3-12-12` card bakes the single-point
//!   ray-inference engine at registration —
//!   `hankin::build_cells(&tiles(), THETA_E_DEG = 45°, DELTA = 0.5)`
//!   (`families/islamic/hankin_3_12_12.rs`);
//! * the **motif-θ axis** (and [`motif_offset_cells`]) evaluates the
//!   SAME id through the design-element MOTIF engine —
//!   `hankin_motifs::build_cells_with_motifs` over the canonical Kaplan
//!   reading [`crate::sweep::classic_motifs_3_12_12`].
//!
//! MEASURED at the classic assignment (all-zero offsets): the two
//! engines produce ONE partition — same cell census (21 = 21), same
//! pairing seeds — encoded ≤ 2 ulp apart per vertex coordinate, so the
//! rebuilt render is byte-identical to the bare export there. (The
//! landing brief anticipated two different partitions at offset 0; the
//! census falsified that, and the falsification is pinned in the
//! wrapper test rather than tuned away.) What the split preserves is
//! ROUTING, not bytes: a bare export always renders the registered
//! single-point bake (its card bytes never move), while
//! [`motif_offset_cells`] always re-runs the motif-path engine — which
//! is the only path that can express non-zero offsets (partitions the
//! registered bake cannot represent). Silently swapping the registered
//! engine — or silently falling back to it under `--motif-offset` —
//! would move existing card bytes and is out of scope by ruling.

use tess_core::geometry::{signed_area, BBox, Vec2};
use tess_core::strapwork::{plan_decoration, validity_stats, walls, Decoration};
use tess_core::tiling::{Query, Tile};

use crate::sweep::{bbox_area, delta_grid, params_at_default, REGION};

// ---------------------------------------------------------------------------
// Documented search-space constants
// ---------------------------------------------------------------------------

/// The two-substrate falsifiable check space of the brief.
pub const CONTACT_CHECK_IDS: [&str; 2] = ["square", "truncated-square"];

/// Two-point axis substrates (the landed hankin two-point engines).
pub const TWO_POINT_SUBSTRATES: [&str; 2] = [
    "hankin-square-two-point",
    "hankin-hex-two-point",
];

/// Motif-θ axis substrates (the M163 motif-assignment substrates).
pub const MOTIF_THETA_SUBSTRATES: [&str; 2] = ["hankin-4-8-8-motifs", "hankin-3-12-12"];

/// Two-point contact-angle grid (absolute engine angle θ_e, degrees; the
/// landed classic 45° is in-grid).
pub const TWO_POINT_THETA_GRID: [f64; 7] = [30.0, 35.0, 40.0, 45.0, 50.0, 55.0, 60.0];

/// Two-point split grid as a fraction of the class-0 substrate edge
/// length (the landed classic 0.5 is the grid maximum; 0.0 = midpoint
/// contacts).
pub const TWO_POINT_DELTA_GRID: [f64; 6] = [0.0, 0.1, 0.2, 0.3, 0.4, 0.5];

/// Per-class motif-θ offset grid, degrees, relative to each class's
/// classic angle.
pub const MOTIF_OFFSET_GRID: [f64; 5] = [-10.0, -5.0, 0.0, 5.0, 10.0];

/// Balance-decade weight: one point of (1 − B) costs 100 score points,
/// the M170 integrity-decade convention.
pub const BALANCE_WEIGHT: f64 = 100.0;

/// Band width handed to `plan_decoration` (the Fill style's faces do not
/// depend on it; the argument is the engine's signature).
const PLAN_BAND_W: f64 = 0.1;

/// Partition area-identity tolerance for the cell axes.
// T-9: consumed only by the islamic-gated cell axes below.
#[cfg(feature = "islamic")]
const AREA_IDENTITY_TOL: f64 = 1e-6;

/// Golden-section shrink factor (√5−1)/2 (the v2 refinement sweep).
pub const INV_PHI: f64 = 0.6180339887498949;

/// Maximum total evaluations per coordinate refinement sweep.
/// One evaluation IS one iteration: the sweep seeds two evaluations
/// and then performs at most 38 bracket updates.
pub const REFINEMENT_EVAL_CAP: usize = 40;

/// A coordinate refinement sweep stops as soon as its bracket width
/// drops below this (degrees for angle coordinates, absolute for
/// δ_frac), regardless of the evaluation cap.
pub const REFINEMENT_MIN_WIDTH: f64 = 1e-3;

/// Maximum refined rows per substrate: the rank-1 winner first, then
/// the strict local optima in grid order.
pub const REFINEMENT_ROW_CAP: usize = 4;

/// Refinement bracket half-width for angle coordinates (parent ± 5°).
pub const REFINEMENT_ANGLE_BRACKET: f64 = 5.0;

/// Refinement bracket half-width for the two-point δ_frac coordinate
/// (parent ± 0.1).
pub const REFINEMENT_FRAC_BRACKET: f64 = 0.1;

// ---------------------------------------------------------------------------
// The objective
// ---------------------------------------------------------------------------

/// Signed area of a face ring — delegates to the canonical
/// [`tess_core::geometry::signed_area`] (same accumulation order,
/// bit-for-bit; the canonical n<3 guard returns the 0.0 the loop
/// arithmetic produced for degenerate rings). Name kept for the engine's
/// objective call sites.
fn shoelace_area(pts: &[Vec2]) -> f64 {
    signed_area(pts)
}

fn perimeter(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    let mut acc = 0.0;
    for i in 0..n {
        acc += (pts[(i + 1) % n] - pts[i]).length();
    }
    acc
}

/// Uniform-strip width of one face: w = 2·|A|/P (the objective's band
/// width; equals the inradius exactly for tangential faces).
pub fn face_width(pts: &[Vec2]) -> Option<f64> {
    if pts.len() < 3 {
        return None;
    }
    let per = perimeter(pts);
    if per <= 1e-12 {
        return None;
    }
    Some(2.0 * shoelace_area(pts).abs() / per)
}

/// Band balance over the given faces: B = 1 − CV({w_f}), population
/// std/mean of the face widths. `None` = undefined (fewer than two
/// measurable faces — the objective refuses to rank degenerate rows).
pub fn band_balance_of(faces: &[&[Vec2]]) -> Option<f64> {
    let mut widths = Vec::with_capacity(faces.len());
    for f in faces {
        widths.push(face_width(f)?);
    }
    if widths.len() < 2 {
        return None;
    }
    let mean = widths.iter().sum::<f64>() / widths.len() as f64;
    if !(mean > 1e-12) {
        return None;
    }
    let var = widths.iter().map(|w| (w - mean) * (w - mean)).sum::<f64>() / widths.len() as f64;
    Some(1.0 - var.sqrt() / mean)
}

fn strictly_inside(region: &BBox, p: Vec2) -> bool {
    p.x > region.min.x && p.x < region.max.x && p.y > region.min.y && p.y < region.max.y
}

/// Band balance over a wall-map/fill face list inside `region`: only
/// faces whose vertices are all STRICTLY inside the open region count
/// (rim fragments must not skew the balance), then [`band_balance_of`].
pub fn band_balance(faces: &[Vec<Vec2>], region: &BBox) -> Option<f64> {
    let refs: Vec<&[Vec2]> = faces
        .iter()
        .filter(|f| f.iter().all(|&p| strictly_inside(region, p)))
        .map(|f| f.as_slice())
        .collect();
    band_balance_of(&refs)
}

/// Contact-axis composite score: `100·(1 − B) + 1/(1 + D)`, lower is
/// better; `None` (refused) when the balance is undefined.
pub fn documented_contact_score(balance: Option<f64>, crossing_density: f64) -> Option<f64> {
    let b = balance?;
    Some(BALANCE_WEIGHT * (1.0 - b) + 1.0 / (1.0 + crossing_density))
}

/// Cell-axis composite score: `100·(1 − B)`, lower is better.
pub fn documented_cell_score(balance: Option<f64>) -> Option<f64> {
    let b = balance?;
    Some(BALANCE_WEIGHT * (1.0 - b))
}

/// D_cell: the fraction of the fundamental domain left unaccounted for
/// by the bounded partition cells — `1 − (Σ cell areas)/(region area)`,
/// region = the fundamental domain (Σ tile areas), from the SAME
/// partition data v1 already scores.
pub fn exterior_area_fraction(cell_area_sum: f64, region_area: f64) -> f64 {
    if region_area <= 0.0 {
        return 0.0;
    }
    1.0 - cell_area_sum / region_area
}

/// Cell-axis composite score, v2 (additive over v1):
/// `100·(1 − B) + 1/(1 + D_cell)`, lower is better. The v1 score is the
/// first term, untouched; `None` (refused) when the balance is
/// undefined.
pub fn documented_cell_score_v2(balance: Option<f64>, exterior_area_fraction: f64) -> Option<f64> {
    let b = balance?;
    Some(BALANCE_WEIGHT * (1.0 - b) + 1.0 / (1.0 + exterior_area_fraction))
}

// ---------------------------------------------------------------------------
// Contact axis (wall surface; any registered substrate)
// ---------------------------------------------------------------------------

/// One ranked contact-axis row (per-substrate leaderboard).
#[derive(Debug, Clone)]
pub struct ContactRow {
    pub substrate_id: String,
    /// Contact angle at the substrate-edge midpoints, degrees.
    pub delta_deg: f64,
    /// Band balance over the interior fill faces (`None` = refused).
    pub balance: Option<f64>,
    /// Interior faces the balance was computed over (0 when refused).
    pub interior_faces: usize,
    /// Total fill faces found by the wall-map face traversal.
    pub face_count: usize,
    /// Strict wall-pair crossings inside the region (the census).
    ///
    /// Strand-level: the number of degree-≥4 antiparallel-crossing
    /// vertices (`validity_stats().joint`) — see the module docs.
    pub crossing_count: usize,
    /// Crossing nodes / region area.
    pub crossing_density: f64,
    /// Documented composite score; `None` = refused (never competes).
    pub score: Option<f64>,
    /// 1-based rank among scored rows of THIS substrate; 0 for refused.
    pub rank: usize,
    /// Honest refusal reason.
    pub feasibility_reason: Option<String>,
}

/// The fixed, small fan-out for the scoped row parallelism below (brief:
/// 4–6 threads).
const PAR_THREADS: usize = 6;

/// Map `items` through `f` on a small scoped thread pool, reassembling the
/// results by original index (so the caller sees exactly the serial loop's
/// order). Every row evaluator here is a pure function of shared immutable
/// data (the strapwork engine keeps no shared mutable state — see
/// `walls_are_deterministic` in tess-core; the hankin `build_cells*` family
/// is likewise local-arithmetic only), each row's arithmetic is
/// deterministic per input, and the ranking/tie-break fns run afterwards on
/// the reassembled grid-order rows — so the emitted rankings, JSON bytes,
/// and provenance are unchanged. A worker panic propagates through `scope`
/// exactly like the serial loop's panic would.
fn par_map<T: Sync, R: Send, F>(items: &[T], f: F) -> Vec<R>
where
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return items.iter().map(|x| f(x)).collect();
    }
    let chunk = (items.len() + PAR_THREADS - 1) / PAR_THREADS;
    let f_ref = &f;
    let mut partials: Vec<Vec<R>> = Vec::new();
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for part in items.chunks(chunk) {
            handles.push(scope.spawn(move || {
                part.iter().map(|x| f_ref(x)).collect::<Vec<R>>()
            }));
        }
        for handle in handles {
            partials.push(handle.join().expect("theta row worker panicked"));
        }
    });
    partials.into_iter().flatten().collect()
}

/// Run the contact axis for one registered substrate over
/// [`crate::sweep`]'s δ grid (base grid + M165 envelope refinement).
pub fn run_contact_axis(substrate_id: &str, region: &BBox) -> Vec<ContactRow> {
    rank_contact_rows(contact_grid(substrate_id, region))
}

/// The contact-axis rows in grid order (δ ascending), unranked: the raw
/// per-grid-point evaluations of the axis run. `run_contact_axis` is
/// this list plus [`rank_contact_rows`].
fn contact_grid(substrate_id: &str, region: &BBox) -> Vec<ContactRow> {
    let reg = crate::registry();
    let Some(tiling) = reg.get(substrate_id) else {
        return Vec::new();
    };
    let grid = delta_grid(substrate_id);
    let params = params_at_default(tiling);
    let result = tiling.generate(&params, &Query { region: *region });
    let mut rows = Vec::with_capacity(grid.len());
    if let Some(msg) = result.message {
        for &delta in &grid {
            rows.push(ContactRow {
                substrate_id: substrate_id.to_string(),
                delta_deg: delta,
                balance: None,
                interior_faces: 0,
                face_count: 0,
                crossing_count: 0,
                crossing_density: 0.0,
                score: None,
                rank: 0,
                feasibility_reason: Some(msg.to_string()),
            });
        }
        return rows;
    }
    let tiles = &result.tiles;
    // PERF (helper-internal): the per-δ evaluations are pure and
    // independent — they run on the scoped pool and reassemble in grid
    // order, so `rank_contact_rows` sees byte-identical input.
    par_map(&grid, |&delta| contact_delta_row(substrate_id, tiles, region, delta))
}

/// One contact row at an arbitrary (possibly off-grid) δ: the
/// per-grid-point body of the axis run, shared with the v2 refinement
/// evaluator.
fn contact_delta_row(substrate_id: &str, tiles: &[Tile], region: &BBox, delta_deg: f64) -> ContactRow {
    // Strand-level crossing census: the merged wall map's
    // antiparallel-crossing (Joint) vertices inside the region — the
    // same pipeline as the fill plan (see the module docs).
    let w = walls(tiles, delta_deg);
    let count = validity_stats(&w, region).joint;
    let density = count as f64 / bbox_area(region);
    let plan = plan_decoration(&w, PLAN_BAND_W, Decoration::Fill, &region.padding(-1e-9));
    let (balance, interior, face_count, reason) = match plan {
        Err(e) => (None, 0usize, 0usize, Some(format!("fill precondition failed: {e}"))),
        Ok(p) => {
            let face_count = p.faces.len();
            let interior = p
                .faces
                .iter()
                .filter(|(f, _)| f.iter().all(|&pt| strictly_inside(region, pt)))
                .count();
            match band_balance(&faces_of(&p.faces), region) {
                Some(b) => (Some(b), interior, face_count, None),
                None => (
                    None,
                    interior,
                    face_count,
                    Some("band balance undefined (fewer than two interior faces)".to_string()),
                ),
            }
        }
    };
    let score = documented_contact_score(balance, density);
    ContactRow {
        substrate_id: substrate_id.to_string(),
        delta_deg,
        balance,
        interior_faces: interior,
        face_count,
        crossing_count: count,
        crossing_density: density,
        score,
        rank: 0,
        feasibility_reason: reason,
    }
}

fn faces_of(faces: &[(Vec<Vec2>, u8)]) -> Vec<Vec<Vec2>> {
    faces.iter().map(|(f, _)| f.clone()).collect()
}

/// Rank one substrate's contact rows: scored rows sorted by score
/// ascending (δ ascending as the tie-break) come first, refused rows
/// sink to the tail in grid order with rank 0 (the M170 sort contract).
fn rank_contact_rows(mut rows: Vec<ContactRow>) -> Vec<ContactRow> {
    let mut scored: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.score.is_some())
        .map(|(i, _)| i)
        .collect();
    scored.sort_by(|&ia, &ib| {
        let a = &rows[ia];
        let b = &rows[ib];
        a.score
            .unwrap()
            .total_cmp(&b.score.unwrap())
            .then(a.delta_deg.total_cmp(&b.delta_deg))
    });
    let ordered: Vec<ContactRow> = scored
        .iter()
        .enumerate()
        .map(|(pos, &i)| {
            let mut r = rows[i].clone();
            r.rank = pos + 1;
            r
        })
        .chain(
            rows.iter()
                .filter(|r| r.score.is_none())
                .cloned(),
        )
        .collect();
    rows = ordered;
    rows
}

// ---------------------------------------------------------------------------
// Two-point axis (cell surface; islamic-gated hankin substrates)
// ---------------------------------------------------------------------------

/// One ranked two-point row.
#[derive(Debug, Clone)]
pub struct TwoPointRow {
    pub substrate_id: String,
    /// Absolute engine contact angle θ_e, degrees.
    pub theta_e_deg: f64,
    /// Two-point split as a fraction of the class-0 edge length.
    pub delta_frac: f64,
    /// Cells (faces) of the fundamental-domain partition.
    pub n_cells: usize,
    /// Smallest cell area (sliver honesty; 0.0 when refused).
    pub min_cell_area: f64,
    /// |Σ cell areas − Σ tile areas| (the partition identity).
    pub max_area_error: f64,
    /// Σ cell areas of the fundamental-domain partition (0.0 when the
    /// engine is infeasible): the D_cell numerator complement (v2).
    pub cell_area_sum: f64,
    /// Fundamental-domain region area (Σ substrate tile areas): the
    /// D_cell denominator (v2).
    pub region_area: f64,
    /// Band balance over all partition cells (`None` = refused).
    pub balance: Option<f64>,
    pub score: Option<f64>,
    pub rank: usize,
    pub feasibility_reason: Option<String>,
}

/// The class-0 edge length of a two-point substrate (the δ fraction's
/// unit; both landed two-point substrates have one class with unit
/// edges — asserted by the caller's engine round-trip).
// T-9: all callers (two-point/motif axes) are islamic-gated.
#[cfg(feature = "islamic")]
fn class0_edge_len(tiles: &[&[Vec2]]) -> f64 {
    (tiles[0][1] - tiles[0][0]).length()
}

/// The template tiles of one two-point substrate (None when the id is
/// not a registered two-point substrate).
#[cfg(feature = "islamic")]
fn two_point_template(substrate_id: &str) -> Option<Vec<&'static [Vec2]>> {
    match substrate_id {
        "hankin-square-two-point" => Some(crate::families::islamic::hankin_square_two_point::tiles()),
        "hankin-hex-two-point" => Some(crate::families::islamic::hankin_hex::tiles()),
        _ => None,
    }
}

/// One two-point row at an arbitrary (θ_e, δ_frac): the per-grid-point
/// body of the axis run, shared with the v2 refinement evaluator.
#[cfg(feature = "islamic")]
fn two_point_row(
    substrate_id: &str,
    tiles: &[&[Vec2]],
    edge0: f64,
    tile_area: f64,
    theta: f64,
    frac: f64,
) -> TwoPointRow {
    use crate::families::islamic::hankin::build_cells;
    use crate::sweep::panic_payload_message;

    let mut cell_area_sum: f64 = 0.0;
    let (cells, max_err, reason) =
        match std::panic::catch_unwind(|| build_cells(&tiles, theta, frac * edge0)) {
            Err(payload) => (
                Vec::new(),
                0.0,
                Some(format!(
                    "hankin engine infeasible: {}",
                    panic_payload_message(&payload)
                )),
            ),
            Ok((cells, report)) => {
                cell_area_sum =
                    cells.iter().map(|c| shoelace_area(&c.poly.pts).abs()).sum();
                let err = (cell_area_sum - tile_area).abs();
                let reason = if !report.complete {
                    Some("hankin pairing incomplete".to_string())
                } else if err > AREA_IDENTITY_TOL {
                    Some(format!("partition area identity failed: {err:.3e}"))
                } else {
                    None
                };
                (cells, err, reason)
            }
        };
    let face_refs: Vec<&[Vec2]> = cells.iter().map(|c| c.poly.pts.as_slice()).collect();
    let min_cell_area = cells
        .iter()
        .map(|c| shoelace_area(&c.poly.pts).abs())
        .fold(f64::INFINITY, f64::min);
    let min_cell_area = if min_cell_area.is_finite() { min_cell_area } else { 0.0 };
    let balance = if reason.is_some() {
        None
    } else {
        match band_balance_of(&face_refs) {
            Some(b) => Some(b),
            None => {
                return TwoPointRow {
                    substrate_id: substrate_id.to_string(),
                    theta_e_deg: theta,
                    delta_frac: frac,
                    n_cells: cells.len(),
                    min_cell_area,
                    max_area_error: max_err,
                    cell_area_sum,
                    region_area: tile_area,
                    balance: None,
                    score: None,
                    rank: 0,
                    feasibility_reason: Some(
                        "band balance undefined (fewer than two cells)".to_string(),
                    ),
                };
            }
        }
    };
    let score = documented_cell_score(balance);
    TwoPointRow {
        substrate_id: substrate_id.to_string(),
        theta_e_deg: theta,
        delta_frac: frac,
        n_cells: cells.len(),
        min_cell_area,
        max_area_error: max_err,
        cell_area_sum,
        region_area: tile_area,
        balance,
        score,
        rank: 0,
        feasibility_reason: reason,
    }
}

/// Run the two-point axis for one hankin two-point substrate: the full
/// [`TWO_POINT_THETA_GRID`] × [`TWO_POINT_DELTA_GRID`] freedom grid
/// through the landed `build_cells` engine.
#[cfg(feature = "islamic")]
pub fn run_two_point_axis(substrate_id: &str) -> Vec<TwoPointRow> {
    let Some(tiles) = two_point_template(substrate_id) else {
        return Vec::new();
    };
    let edge0 = class0_edge_len(&tiles);
    let tile_area: f64 = tiles.iter().map(|t| shoelace_area(t).abs()).sum();
    // PERF (helper-internal): the θ_e × δ_frac grid rows are pure and
    // independent — evaluated on the scoped pool in odometer order (θ
    // outer × frac inner, exactly the serial loop's order) and reassembled
    // by index, so `rank_two_point_rows` sees byte-identical input.
    let coords: Vec<(f64, f64)> = TWO_POINT_THETA_GRID
        .iter()
        .flat_map(|&theta| TWO_POINT_DELTA_GRID.iter().map(move |&frac| (theta, frac)))
        .collect();
    let rows = par_map(&coords, |(theta, frac)| {
        two_point_row(substrate_id, &tiles, edge0, tile_area, *theta, *frac)
    });
    rank_two_point_rows(rows)
}

#[cfg(feature = "islamic")]
fn rank_two_point_rows(mut rows: Vec<TwoPointRow>) -> Vec<TwoPointRow> {
    let mut scored: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.score.is_some())
        .map(|(i, _)| i)
        .collect();
    scored.sort_by(|&ia, &ib| {
        let a = &rows[ia];
        let b = &rows[ib];
        a.score
            .unwrap()
            .total_cmp(&b.score.unwrap())
            .then(a.theta_e_deg.total_cmp(&b.theta_e_deg))
            .then(a.delta_frac.total_cmp(&b.delta_frac))
    });
    rows = scored
        .iter()
        .enumerate()
        .map(|(pos, &i)| {
            let mut r = rows[i].clone();
            r.rank = pos + 1;
            r
        })
        .chain(rows.iter().filter(|r| r.score.is_none()).cloned())
        .collect();
    rows
}

// ---------------------------------------------------------------------------
// Motif-θ axis (cell surface; per-class offsets over the M163 substrates)
// ---------------------------------------------------------------------------

/// One ranked motif-θ row: one offset per tile class.
#[derive(Debug, Clone)]
pub struct MotifThetaRow {
    pub substrate_id: String,
    /// Per-class offsets, degrees, in the substrate's class order.
    pub offsets: Vec<f64>,
    /// Per-class motif spec string (the M170 θ-axis format).
    pub motifs: String,
    pub n_cells: usize,
    pub min_cell_area: f64,
    /// |Σ cell areas − Σ tile areas|.
    pub max_area_error: f64,
    /// Σ cell areas of the fundamental-domain partition (0.0 when the
    /// engine is infeasible): the D_cell numerator complement (v2).
    pub cell_area_sum: f64,
    /// Fundamental-domain region area (Σ substrate tile areas): the
    /// D_cell denominator (v2).
    pub region_area: f64,
    pub balance: Option<f64>,
    pub score: Option<f64>,
    pub rank: usize,
    pub feasibility_reason: Option<String>,
}

/// Every per-class offset tuple over [`MOTIF_OFFSET_GRID`] for k classes,
/// class-0 outermost (deterministic odometer order).
// T-9: sole caller `motif_grid` is islamic-gated.
#[cfg(feature = "islamic")]
fn offset_tuples(k: usize) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = vec![Vec::new()];
    for _ in 0..k {
        let mut next = Vec::with_capacity(out.len() * MOTIF_OFFSET_GRID.len());
        for base in &out {
            for &g in &MOTIF_OFFSET_GRID {
                let mut v = base.clone();
                v.push(g);
                next.push(v);
            }
        }
        out = next;
    }
    out
}

/// Add `off` degrees to one motif's theta_deg (all four variants).
#[cfg(feature = "islamic")]
fn shift_motif(
    m: &crate::families::islamic::hankin_motifs::Motif,
    off: f64,
) -> crate::families::islamic::hankin_motifs::Motif {
    use crate::families::islamic::hankin_motifs::Motif;
    match *m {
        Motif::Star { n, theta_deg, s } => Motif::Star { n, theta_deg: theta_deg + off, s },
        Motif::Rosette { n, theta_deg, s, h, phi_deg } => Motif::Rosette {
            n,
            theta_deg: theta_deg + off,
            s,
            h,
            phi_deg,
        },
        Motif::ExtendedStar { n, theta_deg, s } => {
            Motif::ExtendedStar { n, theta_deg: theta_deg + off, s }
        }
        Motif::ExtendedRosette { n, theta_deg, s, h, phi_deg } => Motif::ExtendedRosette {
            n,
            theta_deg: theta_deg + off,
            s,
            h,
            phi_deg,
        },
    }
}

/// The template tiles and classic motifs of one motif-θ substrate
/// (None when the id is not a registered motif-θ substrate).
#[cfg(feature = "islamic")]
fn motif_template(
    substrate_id: &str,
) -> Option<(
    Vec<&'static [Vec2]>,
    Vec<Option<crate::families::islamic::hankin_motifs::Motif>>,
)> {
    match substrate_id {
        "hankin-4-8-8-motifs" => Some((
            crate::families::islamic::hankin_4_8_8::tiles(),
            crate::families::islamic::hankin_4_8_8_motifs::motifs(),
        )),
        "hankin-3-12-12" => Some((
            crate::families::islamic::hankin_3_12_12::tiles(),
            crate::sweep::classic_motifs_3_12_12(),
        )),
        _ => None,
    }
}

/// One motif-θ row at arbitrary (possibly off-grid) per-class offsets:
/// the per-grid-point body of the axis run, shared with the v2
/// refinement evaluator.
#[cfg(feature = "islamic")]
fn motif_row_for(
    substrate_id: &str,
    tiles: &[&[Vec2]],
    base: &[Option<crate::families::islamic::hankin_motifs::Motif>],
    tile_area: f64,
    offsets: Vec<f64>,
) -> MotifThetaRow {
    use crate::families::islamic::hankin_motifs::{build_cells_with_motifs, Motif};
    use crate::sweep::panic_payload_message;

    assert_eq!(offsets.len(), base.len(), "one offset per substrate tile class");
    let motifs: Vec<Option<Motif>> = base
        .iter()
        .zip(&offsets)
        .map(|(m, off)| m.as_ref().map(|motif| shift_motif(motif, *off)))
        .collect();
    let spec = motif_spec(&motifs);
    let mut cell_area_sum: f64 = 0.0;
    let (cells, max_err, reason) =
        match std::panic::catch_unwind(|| build_cells_with_motifs(&tiles, &motifs)) {
            Err(payload) => (
                Vec::new(),
                0.0,
                Some(format!(
                    "motif engine infeasible: {}",
                    panic_payload_message(&payload)
                )),
            ),
            Ok((cells, report)) => {
                cell_area_sum = cells
                    .iter()
                    .map(|c| shoelace_area(&c.poly.pts).abs())
                    .sum();
                let err = (cell_area_sum - tile_area).abs();
                let reason = if !report.complete {
                    Some("motif pairing incomplete".to_string())
                } else if err > AREA_IDENTITY_TOL {
                    Some(format!("partition area identity failed: {err:.3e}"))
                } else {
                    None
                };
                (cells, err, reason)
            }
        };
    let face_refs: Vec<&[Vec2]> = cells.iter().map(|c| c.poly.pts.as_slice()).collect();
    let min_cell_area = cells
        .iter()
        .map(|c| shoelace_area(&c.poly.pts).abs())
        .fold(f64::INFINITY, f64::min);
    let min_cell_area = if min_cell_area.is_finite() { min_cell_area } else { 0.0 };
    let balance = if reason.is_some() {
        None
    } else {
        match band_balance_of(&face_refs) {
            Some(b) => Some(b),
            None => {
                return MotifThetaRow {
                    substrate_id: substrate_id.to_string(),
                    offsets,
                    motifs: spec,
                    n_cells: cells.len(),
                    min_cell_area,
                    max_area_error: max_err,
                    cell_area_sum,
                    region_area: tile_area,
                    balance: None,
                    score: None,
                    rank: 0,
                    feasibility_reason: Some(
                        "band balance undefined (fewer than two cells)".to_string(),
                    ),
                };
            }
        }
    };
    let score = documented_cell_score(balance);
    MotifThetaRow {
        substrate_id: substrate_id.to_string(),
        offsets,
        motifs: spec,
        n_cells: cells.len(),
        min_cell_area,
        max_area_error: max_err,
        cell_area_sum,
        region_area: tile_area,
        balance,
        score,
        rank: 0,
        feasibility_reason: reason,
    }
}

/// Run the motif-θ axis for one M163 motif substrate: the full per-class
/// offset grid (5^k rows) through the landed `build_cells_with_motifs`
/// engine, offsets relative to each class's classic angle.
#[cfg(feature = "islamic")]
pub fn run_motif_theta_axis(substrate_id: &str) -> Vec<MotifThetaRow> {
    rank_motif_rows(motif_grid(substrate_id))
}

/// The motif-θ axis rows in grid order (odometer, class-0 outermost),
/// unranked: the raw per-grid-point evaluations of the axis run.
/// `run_motif_theta_axis` is this list plus [`rank_motif_rows`].
#[cfg(feature = "islamic")]
fn motif_grid(substrate_id: &str) -> Vec<MotifThetaRow> {
    let Some((tiles, base)) = motif_template(substrate_id) else {
        return Vec::new();
    };
    let k = tiles.len();
    assert_eq!(k, base.len(), "one classic motif per substrate tile class");
    let tile_area: f64 = tiles.iter().map(|t| shoelace_area(t).abs()).sum();
    // PERF (helper-internal): the 5^k offset tuples are pure and
    // independent — evaluated on the scoped pool in odometer order
    // (class-0 outermost, exactly the serial loop's order) and reassembled
    // by index, so `rank_motif_rows` sees byte-identical input.
    let tuples = offset_tuples(k);
    par_map(&tuples, |offs| {
        motif_row_for(substrate_id, &tiles, &base, tile_area, offs.clone())
    })
}

/// The M170 θ-axis motif spec format, one class per ` | ` separator.
#[cfg(feature = "islamic")]
fn motif_spec(motifs: &[Option<crate::families::islamic::hankin_motifs::Motif>]) -> String {
    use crate::families::islamic::hankin_motifs::Motif;
    motifs
        .iter()
        .map(|m| match m {
            None => "plain".to_string(),
            Some(Motif::Star { n, theta_deg, s }) => {
                format!("Star(n={n}, θ={theta_deg:.3}°, s={s})")
            }
            Some(Motif::Rosette { n, theta_deg, s, h, phi_deg }) => format!(
                "Rosette(n={n}, θ={theta_deg:.3}°, s={s}, h={h:.2}, φ={phi_deg:.3}°)"
            ),
            Some(Motif::ExtendedStar { n, theta_deg, s }) => {
                format!("ExtendedStar(n={n}, θ={theta_deg:.3}°, s={s})")
            }
            Some(Motif::ExtendedRosette { n, theta_deg, s, h, phi_deg }) => format!(
                "ExtendedRosette(n={n}, θ={theta_deg:.3}°, s={s}, h={h:.2}, φ={phi_deg:.3}°)"
            ),
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

/// Lexicographic total order over fixed-length float tuples.
#[cfg(feature = "islamic")] // both consumers (rank_motif_rows, grid_order_motif) are islamic-gated
fn total_cmp_f64_slices(a: &[f64], b: &[f64]) -> std::cmp::Ordering {
    for (x, y) in a.iter().zip(b) {
        let c = x.total_cmp(y);
        if c != std::cmp::Ordering::Equal {
            return c;
        }
    }
    a.len().cmp(&b.len())
}

#[cfg(feature = "islamic")]
fn rank_motif_rows(mut rows: Vec<MotifThetaRow>) -> Vec<MotifThetaRow> {
    let mut scored: Vec<usize> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.score.is_some())
        .map(|(i, _)| i)
        .collect();
    scored.sort_by(|&ia, &ib| {
        let a = &rows[ia];
        let b = &rows[ib];
        a.score
            .unwrap()
            .total_cmp(&b.score.unwrap())
            .then_with(|| total_cmp_f64_slices(&a.offsets, &b.offsets))
    });
    rows = scored
        .iter()
        .enumerate()
        .map(|(pos, &i)| {
            let mut r = rows[i].clone();
            r.rank = pos + 1;
            r
        })
        .chain(rows.iter().filter(|r| r.score.is_none()).cloned())
        .collect();
    rows
}

// ---------------------------------------------------------------------------
// Whole search + leaderboard emission
// ---------------------------------------------------------------------------

/// The full documented search outcome: per-substrate ranked rows for
/// every axis (the M170 per-substrate outcome shape).
#[derive(Debug, Clone)]
pub struct SearchOutcome {
    pub contact_rows: Vec<ContactRow>,
    #[cfg(feature = "islamic")]
    pub two_point_rows: Vec<TwoPointRow>,
    #[cfg(feature = "islamic")]
    pub motif_rows: Vec<MotifThetaRow>,
}

/// Run the documented search: the contact axis over `contact_ids` plus
/// both hankin freedom axes over their documented substrates.
pub fn run_search(contact_ids: &[&str], region: &BBox) -> SearchOutcome {
    let mut contact_rows = Vec::new();
    for id in contact_ids {
        contact_rows.extend(run_contact_axis(id, region));
    }
    SearchOutcome {
        contact_rows,
        #[cfg(feature = "islamic")]
        two_point_rows: TWO_POINT_SUBSTRATES
            .iter()
            .flat_map(|id| run_two_point_axis(id))
            .collect(),
        #[cfg(feature = "islamic")]
        motif_rows: MOTIF_THETA_SUBSTRATES
            .iter()
            .flat_map(|id| run_motif_theta_axis(id))
            .collect(),
    }
}

// ---------------------------------------------------------------------------
// Export freedoms (the CLI rebuild-cells route; module docs carry the
// hankin-3-12-12 engine-split note)
// ---------------------------------------------------------------------------

/// Rebuild the hankin cells of one two-point substrate at one
/// caller-chosen freedom point: `theta_e_deg` in degrees (absolute
/// engine angle; the landed classic is 45°) and `delta_frac` as a
/// fraction of the substrate's class-0 edge length in [0.0, 1.0] (the
/// engine range; the v2 search grid is [0.0, 0.5]; the landed classic is
/// 0.5). The engine call is exactly the two-point axis's —
/// `hankin::build_cells(&tiles, theta_e_deg, delta_frac * class0_edge_len)`
/// — so a rebuilt render at the registered classic values is
/// byte-identical to the registered card (pinned). Named refusals:
/// non-carrier ids, non-finite/out-of-range values, and
/// engine-infeasible freedom points (the axis's catch_unwind convention,
/// surfaced as an `Err` instead of a process panic).
#[cfg(feature = "islamic")]
pub fn two_point_cells(
    substrate_id: &str,
    theta_e_deg: f64,
    delta_frac: f64,
) -> Result<(Vec<crate::lattice::Cell>, crate::families::islamic::hankin::HankinReport), String> {
    use crate::families::islamic::hankin::build_cells;
    use crate::sweep::panic_payload_message;

    let tiles = two_point_template(substrate_id).ok_or_else(|| {
        format!(
            "--two-point-theta/--two-point-delta apply only to the two-point carriers ({}); tiling '{substrate_id}' is not one",
            TWO_POINT_SUBSTRATES.join(", ")
        )
    })?;
    if !theta_e_deg.is_finite() {
        return Err(format!(
            "bad two-point theta {theta_e_deg}: expected a finite angle"
        ));
    }
    if !delta_frac.is_finite() || !(0.0..=1.0).contains(&delta_frac) {
        return Err(format!(
            "bad two-point delta {delta_frac}: expected a finite fraction in [0.0, 1.0]"
        ));
    }
    let edge0 = class0_edge_len(&tiles);
    std::panic::catch_unwind(|| build_cells(&tiles, theta_e_deg, delta_frac * edge0)).map_err(
        |payload| {
            format!(
                "two-point engine infeasible at theta_e = {theta_e_deg} degrees, delta = {delta_frac}: {}",
                panic_payload_message(&payload)
            )
        },
    )
}

/// Rebuild the motif cells of one motif-θ substrate with per-class
/// offsets (degrees, relative to each class's classic motif angle; the
/// all-zero list IS the classic assignment). See the module-doc
/// hankin-3-12-12 engine-split note: `hankin-3-12-12` dispatches to the
/// MOTIF-path engine over the canonical Kaplan reading
/// ([`crate::sweep::classic_motifs_3_12_12`]) — never to the registered
/// single-point engine (the route preserves engine routing; at the
/// classic assignment the two engines encode one partition ≤ 2 ulp
/// apart). Named refusals: non-carrier ids, class-count
/// mismatches, non-finite offsets, engine-infeasible assignments.
#[cfg(feature = "islamic")]
pub fn motif_offset_cells(
    substrate_id: &str,
    offsets: &[f64],
) -> Result<(Vec<crate::lattice::Cell>, crate::families::islamic::hankin::HankinReport), String> {
    use crate::families::islamic::hankin_motifs::{build_cells_with_motifs, Motif};
    use crate::sweep::panic_payload_message;

    let (tiles, base): (Vec<&'static [Vec2]>, Vec<Option<Motif>>) = match substrate_id {
        "hankin-4-8-8-motifs" => (
            crate::families::islamic::hankin_4_8_8::tiles(),
            crate::families::islamic::hankin_4_8_8_motifs::motifs(),
        ),
        // ENGINE SPLIT (module docs): the motif-θ surface evaluates
        // this id on the motif-path engine over the canonical Kaplan
        // reading — the registered card bakes the single-point engine.
        // At the classic assignment the two encode one partition ≤ 2 ulp
        // apart; at non-zero offsets only this route can express the
        // partition. Never fall back to the registered engine here.
        "hankin-3-12-12" => (
            crate::families::islamic::hankin_3_12_12::tiles(),
            crate::sweep::classic_motifs_3_12_12(),
        ),
        other => {
            return Err(format!(
                "--motif-offset applies only to the motif-theta carriers ({}); tiling '{other}' is not one",
                MOTIF_THETA_SUBSTRATES.join(", ")
            ))
        }
    };
    if offsets.len() != base.len() {
        return Err(format!(
            "--motif-offset expects one offset per tile class of '{substrate_id}' ({} classes, classic assignment order), got {}",
            base.len(),
            offsets.len()
        ));
    }
    for &off in offsets {
        if !off.is_finite() {
            return Err(format!(
                "bad --motif-offset value {off}: offsets must be finite"
            ));
        }
    }
    let motifs: Vec<Option<Motif>> = base
        .iter()
        .zip(offsets)
        .map(|(m, off)| m.as_ref().map(|motif| shift_motif(motif, *off)))
        .collect();
    std::panic::catch_unwind(|| build_cells_with_motifs(&tiles, &motifs)).map_err(|payload| {
        format!(
            "motif engine infeasible at offsets [{}]: {}",
            offsets
                .iter()
                .map(|o| format!("{o}"))
                .collect::<Vec<_>>()
                .join(", "),
            panic_payload_message(&payload)
        )
    })
}

impl SearchOutcome {
    /// Rows that never competed, across all axes.
    pub fn refused_count(&self) -> usize {
        // `mut` is unneeded only in builds without the islamic feature
        // (the two-point/motif rows do not exist there).
        #[allow(unused_mut)]
        let mut n = self.contact_rows.iter().filter(|r| r.score.is_none()).count();
        #[cfg(feature = "islamic")]
        {
            n += self
                .two_point_rows
                .iter()
                .filter(|r| r.score.is_none())
                .count()
                + self.motif_rows.iter().filter(|r| r.score.is_none()).count();
        }
        n
    }
}

fn json_str(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""))
}

/// Render one f64 as a JSON value. FINITE values keep the exact
/// `format!("{v}")` bytes (unchanged by the F5 fix — every certified
/// workload is finite-by-construction, so its emitted bytes are
/// untouched). NON-FINITE values (NaN/±∞) render as the JSON *strings*
/// `"NaN"`, `"Infinity"`, `"-Infinity"`: JSON has no numeric literal for
/// these, so a string is the only valid-JSON representation. Crucially
/// these tokens are NOT `null` — `null` is RESERVED for refusal/absence
/// ([`json_opt`]'s `None` arm, [`json_opt_str`]'s `None` arm), so a
/// measured-but-non-finite value can never be conflated with a refused
/// one (M8 residual F5; pre-fix, non-finite rendered as `"null"`,
/// byte-identical to a refused score).
fn json_f(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else if v.is_nan() {
        "\"NaN\"".to_string()
    } else if v.is_sign_negative() {
        "\"-Infinity\"".to_string()
    } else {
        "\"Infinity\"".to_string()
    }
}

/// `Some(x)` → [`json_f`] (finite → number bytes, non-finite → its own
/// string token); `None` — a refused/absent measurement — → the `null`
/// literal. The two cases are deliberately distinct tokens (M8 F5).
fn json_opt(v: Option<f64>) -> String {
    match v {
        Some(x) => json_f(x),
        None => "null".to_string(),
    }
}

/// `Some(s)` → JSON string; `None` (absent) → the `null` literal —
/// `null` stays reserved for absence on this surface too (M8 F5
/// companion note).
fn json_opt_str(v: &Option<String>) -> String {
    match v {
        Some(s) => json_str(s),
        None => "null".to_string(),
    }
}

fn contact_row_json(r: &ContactRow) -> String {
    format!(
        "{{\"axis\": \"contact\", \"substrate_id\": {}, \"delta_deg\": {}, \"rank\": {}, \"score\": {}, \"balance\": {}, \"interior_faces\": {}, \"face_count\": {}, \"crossing_count\": {}, \"crossing_density\": {}, \"feasibility_reason\": {}}}",
        json_str(&r.substrate_id),
        json_f(r.delta_deg),
        r.rank,
        json_opt(r.score),
        json_opt(r.balance),
        r.interior_faces,
        r.face_count,
        r.crossing_count,
        json_f(r.crossing_density),
        json_opt_str(&r.feasibility_reason),
    )
}

#[cfg(feature = "islamic")]
fn two_point_row_json(r: &TwoPointRow) -> String {
    format!(
        "{{\"axis\": \"two_point\", \"substrate_id\": {}, \"theta_e_deg\": {}, \"delta_frac\": {}, \"rank\": {}, \"score\": {}, \"balance\": {}, \"n_cells\": {}, \"min_cell_area\": {}, \"max_area_error\": {}, \"feasibility_reason\": {}}}",
        json_str(&r.substrate_id),
        json_f(r.theta_e_deg),
        json_f(r.delta_frac),
        r.rank,
        json_opt(r.score),
        json_opt(r.balance),
        r.n_cells,
        json_f(r.min_cell_area),
        json_f(r.max_area_error),
        json_opt_str(&r.feasibility_reason),
    )
}

#[cfg(feature = "islamic")]
fn motif_row_json(r: &MotifThetaRow) -> String {
    let offs = r
        .offsets
        .iter()
        .map(|&o| json_f(o))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{\"axis\": \"motif_theta\", \"substrate_id\": {}, \"offsets\": [{}], \"rank\": {}, \"score\": {}, \"balance\": {}, \"motifs\": {}, \"n_cells\": {}, \"min_cell_area\": {}, \"max_area_error\": {}, \"feasibility_reason\": {}}}",
        json_str(&r.substrate_id),
        offs,
        r.rank,
        json_opt(r.score),
        json_opt(r.balance),
        json_str(&r.motifs),
        r.n_cells,
        json_f(r.min_cell_area),
        json_f(r.max_area_error),
        json_opt_str(&r.feasibility_reason),
    )
}

/// The leaderboard document (byte-deterministic): the fixed region, the
/// documented freedom space, the sort contract, the score formulas, and
/// every axis's rows — mirroring the `pic-explorer-leaderboard/v1`
/// conventions (per-row feature vectors, refused sink with rank 0, lower
/// score better) under this module's own schema id. Pure string builder;
/// a CLI surface is a follow-up chore.
pub fn leaderboard_json(outcome: &SearchOutcome) -> String {
    let contact: Vec<String> = outcome.contact_rows.iter().map(contact_row_json).collect();
    #[cfg(feature = "islamic")]
    let tp: Vec<String> = outcome.two_point_rows.iter().map(two_point_row_json).collect();
    #[cfg(feature = "islamic")]
    let mo: Vec<String> = outcome.motif_rows.iter().map(motif_row_json).collect();
    #[cfg(not(feature = "islamic"))]
    let tp: Vec<String> = Vec::new();
    #[cfg(not(feature = "islamic"))]
    let mo: Vec<String> = Vec::new();
    let contact_ids = contact_ids_of(&outcome.contact_rows);
    format!(
        "{{\"schema\": \"theta-search-leaderboard/v1\", \"region\": {{\"min\": [{}, {}], \"max\": [{}, {}]}}, \"substrates\": {{\"contact\": [{}], \"two_point\": [{}], \"motif_theta\": [{}]}}, \"sort\": {{\"contact\": \"score asc, delta_deg asc (refused sink, rank 0)\", \"two_point\": \"score asc, theta_e_deg asc, delta_frac asc (refused sink, rank 0)\", \"motif_theta\": \"score asc, offsets lexicographic (refused sink, rank 0)\"}}, \"score_formula_contact\": \"{} * (1 - band_balance) + 1/(1 + crossing_density); band_balance = 1 - CV(2*abs(area)/perimeter over interior fill faces); refused rows (no fill faces / < 2 interior faces) sink with rank 0\", \"score_formula_cells\": \"{} * (1 - band_balance) over the complete fundamental-domain partition; refused rows (engine infeasible / area identity failed) sink with rank 0\", \"freedom_space\": {{\"contact\": \"|delta_grid(substrate)| rows per substrate (17 base + M165 envelope refinement)\", \"two_point\": \"|THETA grid| * |DELTA grid| = 7 * 6 = 42 rows per substrate\", \"motif_theta\": \"5^k rows per substrate (k = tile classes) = 25 + 125\"}}, \"refused_count\": {}, \"contact_rows\": [{}], \"two_point_rows\": [{}], \"motif_theta_rows\": [{}]}}",
        json_f(REGION.min.x),
        json_f(REGION.min.y),
        json_f(REGION.max.x),
        json_f(REGION.max.y),
        contact_ids.join(", "),
        TWO_POINT_SUBSTRATES.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(", "),
        MOTIF_THETA_SUBSTRATES.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(", "),
        BALANCE_WEIGHT,
        BALANCE_WEIGHT,
        outcome.refused_count(),
        contact.join(", "),
        tp.join(", "),
        mo.join(", "),
    )
}

fn contact_ids_of(rows: &[ContactRow]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for r in rows {
        if !seen.contains(&r.substrate_id) {
            seen.push(r.substrate_id.clone());
        }
    }
    seen.into_iter().map(|s| json_str(&s)).collect()
}

// ---------------------------------------------------------------------------
// v2 item 1 — deterministic golden-section refinement (additive; v2 doc only)
// ---------------------------------------------------------------------------

/// Per-coordinate refinement provenance (one entry per refined
/// coordinate, in refinement order).
#[derive(Debug, Clone)]
pub struct SweepProvenance {
    /// The coordinate name (`delta_deg` / `theta_e_deg` / `delta_frac` /
    /// `offset_{i}`).
    pub coordinate: String,
    /// The sweep bracket endpoints (lo, hi).
    pub bracket: [f64; 2],
    /// Total evaluations performed (one evaluation = one iteration;
    /// the initial two points plus the bracket updates).
    pub iterations: usize,
    /// Bracket width at termination.
    pub final_bracket_width: f64,
    /// True when [`REFINEMENT_EVAL_CAP`], not the width floor,
    /// terminated the sweep.
    pub cap_hit: bool,
}

/// The result of one coordinate sweep: the refined value plus its
/// provenance.
#[derive(Debug, Clone)]
pub struct CoordSweep {
    /// The best-evaluated point (the refined coordinate value).
    pub value: f64,
    /// The objective value at `value` (`None` = every point of the
    /// sweep was refused).
    pub score: Option<f64>,
    pub provenance: SweepProvenance,
}

/// One refined (off-grid) row: the parent grid row, the per-coordinate
/// golden-section provenance, and the row at the refined coordinates
/// (rank 0 — refined rows never join the 270-row grid ranking).
#[derive(Debug, Clone)]
pub struct RefinedRow {
    /// `"contact"`, `"two_point"`, or `"motif_theta"`.
    pub axis: &'static str,
    pub substrate_id: String,
    /// Parent grid-row coordinates, one per refined coordinate, in
    /// refinement order (contact: `[δ]`; two-point: `[θ_e, δ_frac]`;
    /// motif-θ: the per-class offsets).
    pub parent: Vec<f64>,
    /// The refined coordinates (same order as `parent`).
    pub refined: Vec<f64>,
    pub provenance: Vec<SweepProvenance>,
    /// The v2-shaped row document at the refined coordinates (rank 0;
    /// cell rows carry the additive `exterior_area_fraction` /
    /// `score_v2` columns, the contact row carries none).
    pub row_json: String,
    /// The documented score at the refined point (`None` = refused).
    pub score: Option<f64>,
}

impl RefinedRow {
    /// The `refined_rows` array entry (byte-deterministic).
    pub fn json(&self) -> String {
        let coord_body = |vals: &[f64]| match self.axis {
            "contact" => format!("\"delta_deg\": {}", json_f(vals[0])),
            "two_point" => format!(
                "\"theta_e_deg\": {}, \"delta_frac\": {}",
                json_f(vals[0]),
                json_f(vals[1])
            ),
            _ => {
                let offs = vals.iter().map(|v| json_f(*v)).collect::<Vec<_>>().join(", ");
                format!("\"offsets\": [{offs}]")
            }
        };
        let provenance = self
            .provenance
            .iter()
            .map(|p| {
                format!(
                    "{{\"coordinate\": {}, \"bracket\": [{}, {}], \"iterations\": {}, \"final_bracket_width\": {}, \"cap_hit\": {}}}",
                    json_str(&p.coordinate),
                    json_f(p.bracket[0]),
                    json_f(p.bracket[1]),
                    p.iterations,
                    json_f(p.final_bracket_width),
                    p.cap_hit,
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "{{\"axis\": {}, \"substrate_id\": {}, \"parent\": {{{}}}, \"refined\": {{{}}}, \"provenance\": [{provenance}], \"row\": {}}}",
            json_str(self.axis),
            json_str(&self.substrate_id),
            coord_body(&self.parent),
            coord_body(&self.refined),
            self.row_json,
        )
    }
}

/// One deterministic coordinate-wise golden-section sweep of a single
/// parameter over `[a, b]` under `f` (lower is better; `None` =
/// refused = +infinity). Terminates at the FIRST of: bracket width
/// below [`REFINEMENT_MIN_WIDTH`], or [`REFINEMENT_EVAL_CAP`] total
/// evaluations (one evaluation = one iteration; the initial two points
/// plus up to 38 bracket updates); which one terminated is recorded
/// (`cap_hit`). No clamping: a coordinate value outside the engine's
/// domain is refused, not projected back.
///
/// Determinism rules: an exact f-tie keeps the LEFT bracket half
/// (`f(x1) <= f(x2)` → keep `[a, x2]`); the returned point is the
/// best-evaluated point, exact ties going to the first-evaluated point
/// (tracked with a strict `<`).
pub fn golden_section_sweep(
    coordinate: &str,
    a: f64,
    b: f64,
    mut f: impl FnMut(f64) -> Option<f64>,
) -> CoordSweep {
    let mut lo = a;
    let mut hi = b;
    // The two golden interior points: x1 = lo + (1−φ)w, x2 = lo + φw.
    let w = hi - lo;
    let mut x1 = lo + (1.0 - INV_PHI) * w;
    let mut x2 = lo + INV_PHI * w;
    let mut f1 = f(x1);
    let mut f2 = f(x2);
    let mut iterations: usize = 2;
    let mut best_x = x1;
    let mut best_v = f1.unwrap_or(f64::INFINITY);
    let mut best_opt = f1;
    if f2.unwrap_or(f64::INFINITY) < best_v {
        best_x = x2;
        best_opt = f2;
    }
    let mut cap_hit = false;
    while hi - lo >= REFINEMENT_MIN_WIDTH && iterations < REFINEMENT_EVAL_CAP {
        let keep_left = f1.unwrap_or(f64::INFINITY) <= f2.unwrap_or(f64::INFINITY);
        iterations += 1;
        if keep_left {
            // Keep [lo, x2]: x1 becomes the right golden point of the
            // new bracket; one new point (the left) is evaluated.
            let new_hi = x2;
            let new_w = new_hi - lo;
            let nx = lo + (1.0 - INV_PHI) * new_w;
            let nf = f(nx);
            let v = nf.unwrap_or(f64::INFINITY);
            if v < best_v {
                best_x = nx;
                best_v = v;
                best_opt = nf;
            }
            let (kept_x, kept_f) = (x1, f1);
            hi = new_hi;
            (x1, f1) = (nx, nf);
            (x2, f2) = (kept_x, kept_f);
        } else {
            // Keep [x1, hi]: x2 becomes the left golden point of the
            // new bracket; one new point (the right) is evaluated.
            let new_lo = x1;
            let new_w = hi - new_lo;
            let nx = new_lo + INV_PHI * new_w;
            let nf = f(nx);
            let v = nf.unwrap_or(f64::INFINITY);
            if v < best_v {
                best_x = nx;
                best_v = v;
                best_opt = nf;
            }
            let (kept_x, kept_f) = (x2, f2);
            lo = new_lo;
            (x1, f1) = (kept_x, kept_f);
            (x2, f2) = (nx, nf);
        }
    }
    // Cap-hit only when the evaluation cap bound the sweep while the
    // width floor was still not met (width termination wins ties).
    if iterations >= REFINEMENT_EVAL_CAP && hi - lo >= REFINEMENT_MIN_WIDTH {
        cap_hit = true;
    }
    CoordSweep {
        value: best_x,
        score: best_opt,
        provenance: SweepProvenance {
            coordinate: coordinate.to_string(),
            bracket: [a, b],
            iterations,
            final_bracket_width: hi - lo,
            cap_hit,
        },
    }
}

/// Grid indices of the rows selected for refinement on one substrate:
/// the rank-1 winner first, then the strict local optima in grid order,
/// deduplicated and capped at [`REFINEMENT_ROW_CAP`].
///
/// `scored` is the per-grid-row score in GRID order (row-generation
/// order: contact δ ascending; two-point θ outer × frac inner; motif-θ
/// odometer, class-0 outermost). Grid order equals each axis's documented
/// coordinate tie-break, so the first min-score row in grid order is rank 1.
fn refinement_targets(scored: &[Option<f64>]) -> Vec<usize> {
    let n = scored.len();
    let mut out: Vec<usize> = Vec::new();
    // Rank-1: the global min score, first occurrence in grid order.
    let mut best: Option<f64> = None;
    for &s in scored.iter() {
        if let Some(s) = s {
            best = Some(match best {
                Some(b) => b.min(s),
                None => s,
            });
        }
    }
    if let Some(b) = best {
        if let Some(i) = scored.iter().position(|&s| s == Some(b)) {
            out.push(i);
        }
    }
    // Strict local optima in grid order: a scored row strictly below BOTH
    // linear neighbours. Boundary rows never qualify; a refused (None)
    // neighbour disqualifies the row.
    for i in 1..n.saturating_sub(1) {
        let (Some(s), Some(sl), Some(sr)) = (scored[i], scored[i - 1], scored[i + 1]) else {
            continue;
        };
        if s < sl && s < sr {
            out.push(i);
        }
    }
    // Dedup, preserving first occurrence (rank-1 may also be a local optimum).
    let mut deduped: Vec<usize> = Vec::new();
    for &i in &out {
        if !deduped.contains(&i) {
            deduped.push(i);
        }
    }
    deduped.truncate(REFINEMENT_ROW_CAP);
    deduped
}

/// Distinct contact substrate ids, in first-appearance order.
fn distinct_ids_contact(rows: &[ContactRow]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for r in rows {
        if !seen.contains(&r.substrate_id) {
            seen.push(r.substrate_id.clone());
        }
    }
    seen
}

/// One substrate's contact rows restored to grid order (δ ascending —
/// which equals the documented δ tie-break, so this recovers the
/// row-generation order the ranking fn then re-sorts).
fn grid_order_contact<'a>(rows: &'a [ContactRow], id: &str) -> Vec<&'a ContactRow> {
    let mut v: Vec<&'a ContactRow> = rows.iter().filter(|r| r.substrate_id == id).collect();
    v.sort_by(|a, b| a.delta_deg.total_cmp(&b.delta_deg));
    v
}

/// Refine the selected contact-axis rows for one substrate: one δ bracket
/// over parent ± [`REFINEMENT_ANGLE_BRACKET`]. The substrate tiling is
/// generated once and reused across every evaluation of the sweep.
fn refine_contact_axis(substrate_id: &str, region: &BBox, targets: &[&ContactRow]) -> Vec<RefinedRow> {
    if targets.is_empty() {
        return Vec::new();
    }
    let reg = crate::registry();
    let Some(tiling) = reg.get(substrate_id) else {
        return Vec::new();
    };
    let params = params_at_default(tiling);
    let result = tiling.generate(&params, &Query { region: *region });
    if result.message.is_some() {
        // The whole axis is refused: no scored rows to refine.
        return Vec::new();
    }
    let tiles = result.tiles;
    // PERF (helper-internal): each target's golden-section sweep is an
    // independent bracket search over the shared tiles (the sweep itself
    // stays strictly sequential — golden-section evaluations are
    // order-dependent), so the ≤ REFINEMENT_ROW_CAP targets run on the
    // scoped pool and reassemble in target order.
    par_map(targets, |parent| {
        let delta = parent.delta_deg;
        let sweep = golden_section_sweep(
            "delta_deg",
            delta - REFINEMENT_ANGLE_BRACKET,
            delta + REFINEMENT_ANGLE_BRACKET,
            |d| contact_delta_row(substrate_id, &tiles, region, d).score,
        );
        let row = contact_delta_row(substrate_id, &tiles, region, sweep.value);
        RefinedRow {
            axis: "contact",
            substrate_id: substrate_id.to_string(),
            parent: vec![delta],
            refined: vec![sweep.value],
            provenance: vec![sweep.provenance],
            row_json: contact_row_json(&row),
            score: row.score,
        }
    })
}

/// One substrate's two-point rows restored to grid order (θ outer × frac
/// inner, both ascending — the documented (θ_e, δ_frac) tie-break).
#[cfg(feature = "islamic")]
fn grid_order_two_point<'a>(rows: &'a [TwoPointRow], id: &str) -> Vec<&'a TwoPointRow> {
    let mut v: Vec<&'a TwoPointRow> = rows.iter().filter(|r| r.substrate_id == id).collect();
    v.sort_by(|a, b| {
        a.theta_e_deg
            .total_cmp(&b.theta_e_deg)
            .then(a.delta_frac.total_cmp(&b.delta_frac))
    });
    v
}

/// Refine the selected two-point rows for one substrate: θ_e over parent
/// ± [`REFINEMENT_ANGLE_BRACKET`] at the parent split, then δ_frac over
/// parent ± [`REFINEMENT_FRAC_BRACKET`] at the refined θ_e (fixed order
/// θ_e → δ_frac, one pass).
#[cfg(feature = "islamic")]
fn refine_two_point_axis(substrate_id: &str, targets: &[&TwoPointRow]) -> Vec<RefinedRow> {
    if targets.is_empty() {
        return Vec::new();
    }
    let Some(tiles) = two_point_template(substrate_id) else {
        return Vec::new();
    };
    let edge0 = class0_edge_len(&tiles);
    let tile_area: f64 = tiles.iter().map(|t| shoelace_area(t).abs()).sum();
    // PERF (helper-internal): targets are independent (each runs its own
    // fixed θ_e → δ_frac pass over the shared tiles); the ≤
    // REFINEMENT_ROW_CAP targets run on the scoped pool and reassemble in
    // target order.
    par_map(targets, |parent| {
        let sweep_theta = golden_section_sweep(
            "theta_e_deg",
            parent.theta_e_deg - REFINEMENT_ANGLE_BRACKET,
            parent.theta_e_deg + REFINEMENT_ANGLE_BRACKET,
            |t| two_point_row(substrate_id, &tiles, edge0, tile_area, t, parent.delta_frac).score,
        );
        let sweep_frac = golden_section_sweep(
            "delta_frac",
            parent.delta_frac - REFINEMENT_FRAC_BRACKET,
            parent.delta_frac + REFINEMENT_FRAC_BRACKET,
            |fr| {
                two_point_row(substrate_id, &tiles, edge0, tile_area, sweep_theta.value, fr).score
            },
        );
        let row = two_point_row(
            substrate_id,
            &tiles,
            edge0,
            tile_area,
            sweep_theta.value,
            sweep_frac.value,
        );
        RefinedRow {
            axis: "two_point",
            substrate_id: substrate_id.to_string(),
            parent: vec![parent.theta_e_deg, parent.delta_frac],
            refined: vec![sweep_theta.value, sweep_frac.value],
            provenance: vec![sweep_theta.provenance, sweep_frac.provenance],
            row_json: two_point_row_json_v2(&row),
            score: row.score,
        }
    })
}

/// One substrate's motif-θ rows restored to grid order (odometer,
/// class-0 outermost — lexicographic over the offset tuple).
#[cfg(feature = "islamic")]
fn grid_order_motif<'a>(rows: &'a [MotifThetaRow], id: &str) -> Vec<&'a MotifThetaRow> {
    let mut v: Vec<&'a MotifThetaRow> = rows.iter().filter(|r| r.substrate_id == id).collect();
    v.sort_by(|a, b| total_cmp_f64_slices(&a.offsets, &b.offsets));
    v
}

/// Refine the selected motif-θ rows for one substrate: each class's offset
/// over parent ± [`REFINEMENT_ANGLE_BRACKET`] in class-index order
/// (coordinate-wise — an earlier class holds its refined value while a
/// later class is still at its parent offset).
#[cfg(feature = "islamic")]
fn refine_motif_axis(substrate_id: &str, targets: &[&MotifThetaRow]) -> Vec<RefinedRow> {
    if targets.is_empty() {
        return Vec::new();
    }
    let Some((tiles, base)) = motif_template(substrate_id) else {
        return Vec::new();
    };
    let tile_area: f64 = tiles.iter().map(|t| shoelace_area(t).abs()).sum();
    // PERF (helper-internal): targets are independent (each runs its own
    // coordinate-wise class sweep over the shared tiles — the per-class
    // sweeps stay sequential, an earlier class holding its refined value
    // while a later class is still at its parent offset); the ≤
    // REFINEMENT_ROW_CAP targets run on the scoped pool and reassemble in
    // target order.
    par_map(targets, |parent| {
        let mut cur = parent.offsets.clone();
        let mut provenance = Vec::new();
        for i in 0..cur.len() {
            let sweep = golden_section_sweep(
                &format!("offset_{i}"),
                cur[i] - REFINEMENT_ANGLE_BRACKET,
                cur[i] + REFINEMENT_ANGLE_BRACKET,
                |off| {
                    let mut o = cur.clone();
                    o[i] = off;
                    motif_row_for(substrate_id, &tiles, &base, tile_area, o).score
                },
            );
            cur[i] = sweep.value;
            provenance.push(sweep.provenance);
        }
        let row = motif_row_for(substrate_id, &tiles, &base, tile_area, cur.clone());
        RefinedRow {
            axis: "motif_theta",
            substrate_id: substrate_id.to_string(),
            parent: parent.offsets.clone(),
            refined: cur,
            provenance,
            row_json: motif_row_json_v2(&row),
            score: row.score,
        }
    })
}

/// The full v2 refinement pass over a search outcome: for each substrate
/// on each axis, the rank-1 winner plus its strict local optima (capped at
/// [`REFINEMENT_ROW_CAP`]) each get one deterministic coordinate-wise
/// golden-section sweep. Axis order is contact → two-point → motif-θ
/// (k=2 before k=3 within motif-θ, matching substrate order); within a
/// substrate, rank-1 first then grid order.
pub fn run_refinement(outcome: &SearchOutcome, region: &BBox) -> Vec<RefinedRow> {
    let mut out: Vec<RefinedRow> = Vec::new();

    // Contact axis (not islamic-gated).
    for id in distinct_ids_contact(&outcome.contact_rows) {
        let grid = grid_order_contact(&outcome.contact_rows, &id);
        let scored: Vec<Option<f64>> = grid.iter().map(|r| r.score).collect();
        let targets: Vec<&ContactRow> =
            refinement_targets(&scored).iter().map(|&i| grid[i]).collect();
        out.extend(refine_contact_axis(&id, region, &targets));
    }

    #[cfg(feature = "islamic")]
    {
        for &id in TWO_POINT_SUBSTRATES.iter() {
            let grid = grid_order_two_point(&outcome.two_point_rows, id);
            if grid.is_empty() {
                continue;
            }
            let scored: Vec<Option<f64>> = grid.iter().map(|r| r.score).collect();
            let targets: Vec<&TwoPointRow> =
                refinement_targets(&scored).iter().map(|&i| grid[i]).collect();
            out.extend(refine_two_point_axis(id, &targets));
        }
        for &id in MOTIF_THETA_SUBSTRATES.iter() {
            let grid = grid_order_motif(&outcome.motif_rows, id);
            if grid.is_empty() {
                continue;
            }
            let scored: Vec<Option<f64>> = grid.iter().map(|r| r.score).collect();
            let targets: Vec<&MotifThetaRow> =
                refinement_targets(&scored).iter().map(|&i| grid[i]).collect();
            out.extend(refine_motif_axis(id, &targets));
        }
    }

    out
}

// ---------------------------------------------------------------------------
// v2 item 2 — additive cell-axis breadth (D_cell) + v2 leaderboard emission
// ---------------------------------------------------------------------------

/// The documented v2 cell-axis consumer ordering (the v2 document's
/// `tie_break_cells` field): score_v2 ascending, then
/// exterior_area_fraction (D_cell) ascending — the equal-balance case
/// where the v1 scores tie — then the v1 deterministic coordinate
/// tie-breaks (two-point: theta_e_deg asc, delta_frac asc; motif-θ:
/// offsets lexicographic asc). v2 does NOT re-rank the emitted grid rows
/// (they keep their v1 ranks); this comparator documents and pins the
/// order a v2 consumer would apply.
///
/// Key tuple: (score_v2, exterior_area_fraction, theta_e_deg, delta_frac,
/// &offsets). motif-θ rows pass 0.0 for theta_e_deg/delta_frac and their
/// class offsets; two-point rows pass empty offsets.
pub fn v2_cell_tie_break(
    a: &(f64, f64, f64, f64, &[f64]),
    b: &(f64, f64, f64, f64, &[f64]),
) -> std::cmp::Ordering {
    a.0.total_cmp(&b.0)
        .then_with(|| a.1.total_cmp(&b.1))
        .then_with(|| a.2.total_cmp(&b.2))
        .then_with(|| a.3.total_cmp(&b.3))
        .then_with(|| {
            for i in 0..a.4.len().min(b.4.len()) {
                let c = a.4[i].total_cmp(&b.4[i]);
                if c != std::cmp::Ordering::Equal {
                    return c;
                }
            }
            a.4.len().cmp(&b.4.len())
        })
}

/// v2 two-point row: the v1 row JSON plus the additive
/// `exterior_area_fraction` (D_cell) and `score_v2` columns. The v1
/// fields (including `score` and `rank`) are untouched.
#[cfg(feature = "islamic")]
fn two_point_row_json_v2(r: &TwoPointRow) -> String {
    let d = exterior_area_fraction(r.cell_area_sum, r.region_area);
    let v2 = documented_cell_score_v2(r.balance, d);
    let base = two_point_row_json(r);
    debug_assert!(base.ends_with('}'));
    let body = &base[..base.len() - 1];
    format!(
        "{body}, \"exterior_area_fraction\": {}, \"score_v2\": {}}}",
        json_f(d),
        json_opt(v2)
    )
}

/// v2 motif-θ row: the v1 row JSON plus the additive
/// `exterior_area_fraction` (D_cell) and `score_v2` columns. The v1
/// fields (including `score` and `rank`) are untouched.
#[cfg(feature = "islamic")]
fn motif_row_json_v2(r: &MotifThetaRow) -> String {
    let d = exterior_area_fraction(r.cell_area_sum, r.region_area);
    let v2 = documented_cell_score_v2(r.balance, d);
    let base = motif_row_json(r);
    debug_assert!(base.ends_with('}'));
    let body = &base[..base.len() - 1];
    format!(
        "{body}, \"exterior_area_fraction\": {}, \"score_v2\": {}}}",
        json_f(d),
        json_opt(v2)
    )
}

/// The v2 leaderboard document (byte-deterministic): the v1 document's
/// shape and top-level field order, with the additive v2 items layered
/// on — the schema id becomes `theta-search-leaderboard/v2`,
/// `score_formula_cells` documents the v2 formula, cell-axis rows carry
/// `exterior_area_fraction` + `score_v2` as additive trailing columns
/// (the v1 `score`/`rank` are untouched), an additive `tie_break_cells`
/// field documents the v2 consumer ordering, and an additive
/// `refined_rows` array carries the continuous-refinement results. The
/// 270 v1 grid rows are byte-identical between v1 and v2 (hard gate).
pub fn leaderboard_json_v2(outcome: &SearchOutcome, region: &BBox) -> String {
    let refined = run_refinement(outcome, region);
    leaderboard_json_v2_with(outcome, &refined)
}

/// The v2 leaderboard document built from a precomputed refinement pass
/// (the same emission as [`leaderboard_json_v2`], minus the refinement
/// run itself — the test-bundle entry point that refines once).
pub fn leaderboard_json_v2_with(outcome: &SearchOutcome, refined: &[RefinedRow]) -> String {
    let contact: Vec<String> = outcome.contact_rows.iter().map(contact_row_json).collect();
    #[cfg(feature = "islamic")]
    let tp: Vec<String> = outcome.two_point_rows.iter().map(two_point_row_json_v2).collect();
    #[cfg(feature = "islamic")]
    let mo: Vec<String> = outcome.motif_rows.iter().map(motif_row_json_v2).collect();
    #[cfg(not(feature = "islamic"))]
    let tp: Vec<String> = Vec::new();
    #[cfg(not(feature = "islamic"))]
    let mo: Vec<String> = Vec::new();
    let contact_ids = contact_ids_of(&outcome.contact_rows);
    let refined_json: Vec<String> = refined.iter().map(RefinedRow::json).collect();
    format!(
        "{{\"schema\": \"theta-search-leaderboard/v2\", \"region\": {{\"min\": [{}, {}], \"max\": [{}, {}]}}, \"substrates\": {{\"contact\": [{}], \"two_point\": [{}], \"motif_theta\": [{}]}}, \"sort\": {{\"contact\": \"score asc, delta_deg asc (refused sink, rank 0)\", \"two_point\": \"score asc, theta_e_deg asc, delta_frac asc (refused sink, rank 0)\", \"motif_theta\": \"score asc, offsets lexicographic (refused sink, rank 0)\"}}, \"score_formula_contact\": \"{} * (1 - band_balance) + 1/(1 + crossing_density); band_balance = 1 - CV(2*abs(area)/perimeter over interior fill faces); refused rows (no fill faces / < 2 interior faces) sink with rank 0\", \"score_formula_cells\": \"{} * (1 - band_balance) + 1/(1 + exterior_area_fraction); exterior_area_fraction = 1 - (sum of bounded cell areas / fundamental-domain tile area); over the complete fundamental-domain partition; refused rows (engine infeasible / area identity failed) sink with rank 0\", \"tie_break_cells\": \"score_v2 asc, then exterior_area_fraction asc (equal balance), then v1 coordinate tie-breaks (theta_e_deg/delta_frac asc; offsets lexicographic)\", \"refinement\": \"golden-section, per-coordinate, one deterministic sweep per refined row: angle brackets parent ± 5.0 degrees, delta_frac ± 0.1 absolute; terminate at 40 evaluations or bracket width < 1e-3 (degrees for angles, absolute for delta_frac), whichever comes first (per-coordinate cap_hit records cap termination); selected rows = rank-1 winner + strict local optima (score strictly below both grid neighbors, in grid order), capped at 4 per substrate (rank-1 first); priority contact → two_point → motif_theta (k=2 before k=3); refined rows carry rank 0 and never join the 270-row grid ranking\", \"freedom_space\": {{\"contact\": \"|delta_grid(substrate)| rows per substrate (17 base + M165 envelope refinement)\", \"two_point\": \"|THETA grid| * |DELTA grid| = 7 * 6 = 42 rows per substrate\", \"motif_theta\": \"5^k rows per substrate (k = tile classes) = 25 + 125\"}}, \"refused_count\": {}, \"contact_rows\": [{}], \"two_point_rows\": [{}], \"motif_theta_rows\": [{}], \"refined_rows\": [{}]}}",
        json_f(REGION.min.x),
        json_f(REGION.min.y),
        json_f(REGION.max.x),
        json_f(REGION.max.y),
        contact_ids.join(", "),
        TWO_POINT_SUBSTRATES.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(", "),
        MOTIF_THETA_SUBSTRATES.iter().map(|s| json_str(s)).collect::<Vec<_>>().join(", "),
        BALANCE_WEIGHT,
        BALANCE_WEIGHT,
        outcome.refused_count(),
        contact.join(", "),
        tp.join(", "),
        mo.join(", "),
        refined_json.join(", "),
    )
}

/// The whole-search v2 leaderboard document via the caller-computed
/// path — [`run_search`] → [`run_refinement`] → [`leaderboard_json_v2_with`]
/// — the exact call order of the landed V2_BUNDLE probe and the
/// `tess-tui theta` CLI (which delegates here). NOT
/// [`leaderboard_json_v2`] (which re-runs the refinement internally —
/// the module-test-only entry): the CLI mirrors the banked-document
/// probe call order so byte-identity with the banked artifact holds by
/// construction. No RNG, no time, no filesystem in the search itself.
/// Returns the document and the refined-row count.
///
/// Review 2026-12-12 T-8: promoted from tess-tui's `theta_v2_document`
/// so the UI and the engine-output-contract tests
/// (`tests/engine_output_contract.rs`) call one library function.
pub fn v2_document() -> (String, usize) {
    let outcome = run_search(&CONTACT_CHECK_IDS, &REGION);
    let refined = run_refinement(&outcome, &REGION);
    let refined_n = refined.len();
    (leaderboard_json_v2_with(&outcome, &refined), refined_n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tess_core::tiling::Tile;

    fn registry_tiles(id: &str, region: &BBox) -> Vec<Tile> {
        let reg = crate::tests::test_registry();
        let tiling = reg.get(id).expect("registered");
        let params = params_at_default(tiling);
        tiling.generate(&params, &Query { region: *region }).tiles
    }

    /// Interior (all vertices strictly inside) polygon list.
    fn interior_polys(polys: &[Vec<Vec2>], region: &BBox) -> Vec<Vec<Vec2>> {
        polys
            .iter()
            .filter(|f| f.iter().all(|&p| strictly_inside(region, p)))
            .cloned()
            .collect()
    }

    #[test]
    fn band_balance_hand_pinned() {
        // Two squares: width 2·1/4 = 0.5 and 2·4/8 = 1.0 →
        // mean 0.75, population std 0.25, CV = 1/3, B = 2/3.
        let sq1 = vec![Vec2::new(0.0, 0.0), Vec2::new(1.0, 0.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 1.0)];
        let sq2 = vec![Vec2::new(0.0, 0.0), Vec2::new(2.0, 0.0), Vec2::new(2.0, 2.0), Vec2::new(0.0, 2.0)];
        let b = band_balance_of(&[&sq1, &sq2]).unwrap();
        assert!((b - (2.0 / 3.0)).abs() < 1e-12, "B = {b}");
        // Congruent faces → CV = 0 → B = 1 exactly.
        let sq3 = vec![Vec2::new(5.0, 5.0), Vec2::new(6.0, 5.0), Vec2::new(6.0, 6.0), Vec2::new(5.0, 6.0)];
        let b1 = band_balance_of(&[&sq1, &sq3]).unwrap();
        assert!((b1 - 1.0).abs() < 1e-12, "B = {b1}");
        // Fewer than two faces → undefined (refused).
        assert!(band_balance_of(&[&sq1]).is_none());
        // The uniform-strip width equals the inradius for tangential faces:
        // the 0.5-square's width is 0.25.
        let half = vec![Vec2::new(0.0, 0.0), Vec2::new(0.5, 0.0), Vec2::new(0.5, 0.5), Vec2::new(0.0, 0.5)];
        assert!((face_width(&half).unwrap() - 0.25).abs() < 1e-12);
    }

    /// Drop vertices collinear with their neighbours (relative cross
    /// tolerance): canonicalizes fill-face polygons that carry junction
    /// midpoints on otherwise straight sides, so a hexagon-annotated
    /// triangle compares equal to the registered 3-corner triangle.
    fn canonical_pts(pts: &[Vec2]) -> Vec<Vec2> {
        let mut cur: Vec<Vec2> = pts.to_vec();
        for _ in 0..3 {
            let n = cur.len();
            if n < 3 {
                break;
            }
            let mut next: Vec<Vec2> = Vec::with_capacity(n);
            for i in 0..n {
                let (p, q, r) = (cur[(i + n - 1) % n], cur[i], cur[(i + 1) % n]);
                let e1 = q - p;
                let e2 = r - q;
                let scale = e1.length() * e2.length();
                if scale > 0.0 && e1.cross(e2).abs() / scale > 1e-9 {
                    next.push(q);
                }
            }
            if next.len() == cur.len() {
                break;
            }
            cur = next;
        }
        cur
    }

    #[test]
    fn contact_axis_square_delta45_wins_balance_tie_on_density() {
        // Hand-checked sample (independently cross-checked in Python,
        // scratch/theta-search-24e/battery_theta_24e.py). BOTH classic
        // angles close into face tilings on the square host, and BOTH
        // achieve perfect band balance — a fact the hand model in the
        // brief draft disputed (it assumed δ = 45° leaves mixed
        // octagon/triangle face widths per tile) until the strand-merge
        // census settled it: the wall map knows nothing about tile
        // boundaries, and at δ = 45° the per-tile inscribed diamonds
        // chain colinearly through every shared edge midpoint into two
        // global diagonal line families whose cells are ALL congruent
        // 45° diamonds (diagonals 1 × 1, area 1/2, width √2/4):
        // 685 of them lie fully inside the view (361 centred on host
        // lattice points + 324 on host tile centers), so B = 1. At
        // δ = 90° (the midline grid) the faces are 361 congruent unit
        // squares (width 1/2), B = 1 too. With balance tied, the
        // documented density term decides: the δ = 45° weave has an
        // X-node at EVERY shared edge midpoint of the generated patch
        // that lies in the closed region — 21·20 + 20·21 = 840,
        // D = 2.1 — while the midline grid crosses only at the 20×20
        // host tile centers, D = 1.0. Composite: 100·(1−B) ≈ 0 for
        // both, so score(45°) = 1/(1+2.1) = 10/31 ≈ 0.3226 beats
        // score(90°) = 1/2 = 0.5 and the denser weave ranks first.
        let rows = run_contact_axis("square", &REGION);
        assert_eq!(rows.len(), 18, "17 base grid + the 90° envelope point");
        let row45 = rows
            .iter()
            .find(|r| (r.delta_deg - 45.0).abs() < 1e-6)
            .expect("45° row");
        assert_eq!(row45.rank, 1, "the balanced denser weave ranks first");
        assert!(row45.balance.unwrap() > 1.0 - 1e-9, "B = {:?}", row45.balance);
        assert_eq!(row45.crossing_count, 840, "21·20 + 20·21 edge-midpoint X-nodes");
        assert!((row45.crossing_density - 2.1).abs() < 1e-9, "D = {}", row45.crossing_density);
        assert!((row45.score.unwrap() - 10.0 / 31.0).abs() < 1e-9, "score = {:?}", row45.score);
        assert_eq!(row45.face_count, 685, "361 lattice-centred + 324 tile-centred diamonds");
        let row90 = rows
            .iter()
            .find(|r| (r.delta_deg - 90.0).abs() < 1e-6)
            .expect("90° row");
        assert_eq!(row90.rank, 2, "the midline dual ranks second on this host");
        assert!(row90.balance.unwrap() > 1.0 - 1e-9, "B = {:?}", row90.balance);
        assert_eq!(row90.crossing_count, 400, "20×20 host tile centers");
        assert!((row90.crossing_density - 1.0).abs() < 1e-9, "D = {}", row90.crossing_density);
        assert!((row90.score.unwrap() - 0.5).abs() < 1e-9, "score = {:?}", row90.score);
        assert_eq!(row90.face_count, 361, "19×19 unit squares of width 1/2");
        assert!(row45.score.unwrap() < row90.score.unwrap());
        // Generic angles are open regimes: the fill precondition fails →
        // refused with a reason, recorded not dropped (rank 0). Their
        // strand-level census is still recorded (D = 6.1 at δ = 25°,
        // battery-cross-checked).
        let row25 = rows
            .iter()
            .find(|r| (r.delta_deg - 25.0).abs() < 1e-6)
            .expect("25° row");
        assert!(row25.score.is_none());
        assert!(row25
            .feasibility_reason
            .as_deref()
            .unwrap_or_default()
            .contains("fill precondition"));
        assert_eq!(row25.rank, 0);
        assert_eq!(row25.crossing_count, 2440);
        assert!((row25.crossing_density - 6.1).abs() < 1e-9);
        assert_eq!(rows.iter().filter(|r| r.score.is_some()).count(), 2);
    }

    #[test]
    fn contact_axis_tetrakis_square_dual_top_ranked_at_90() {
        // The module's falsifiable check (brief §24e asks the search to be
        // validated against in-repo pins since the Bonner leg is
        // book-gated): on the truncated-square substrate the search must
        // rank the δ = 90° centroid-dual row first. At δ = 90° the wall
        // map is the centroid-dual decomposition: weave-crossing nodes =
        // 64 octagon centers (four straight-through strand pairs each:
        // vertical, horizontal and both diagonal chords) + 81 square
        // centers (one pair: the two diagonal chords) = 145,
        // D = 145/400 = 0.3625; all faces
        // congruent tetrakis triangles (uniform width exactly 1/2,
        // B = 1), score = 1/(1 + 0.3625) = 80/109. The δ = 45° row (the
        // pic-4-8-8 regime) is ALSO Eulerian and scored, but its faces
        // are wildly mixed (octagon-interior cells vs diamond corners):
        // B ≈ 0.27675 → the balance term 100·(1−B) ≈ 72.32 swamps
        // everything (its weave is in fact denser: 912 X-nodes,
        // D = 2.28, so the density term alone would favour it — the
        // balance decade is what the dual wins on, matching the M170
        // leaderboard finding that ts δ=90° heads the grid).
        let rows = run_contact_axis("truncated-square", &REGION);
        assert_eq!(rows.len(), 18);
        let row = rows
            .iter()
            .find(|r| (r.delta_deg - 90.0).abs() < 1e-6)
            .expect("90° row");
        assert_eq!(row.rank, 1, "tetrakis dual must rank first: {:?}", row);
        assert!(row.balance.unwrap() > 1.0 - 1e-9, "B = {:?}", row.balance);
        assert!((row.crossing_density - 145.0 / 400.0).abs() < 1e-9, "D = {}", row.crossing_density);
        assert!((row.score.unwrap() - 80.0 / 109.0).abs() < 1e-9, "score = {:?}", row.score);
        let row45 = rows
            .iter()
            .find(|r| (r.delta_deg - 45.0).abs() < 1e-6)
            .expect("45° row");
        assert_eq!(row45.rank, 2);
        // 912 = 512 octagon-interior web crossings (8 per interior
        // octagon — the two inscribed squares of its midpoints cross
        // twice per edge — 4 per rim, 2 per corner) + 144
        // octagon–octagon axis-edge midpoints (two 45° strands) + 256
        // octagon–square diagonal-edge midpoints (the octagon's and the
        // square's chords are colinear there: two 90° strands).
        assert_eq!(row45.crossing_count, 912);
        assert!((row45.crossing_density - 2.28).abs() < 1e-9, "D = {}", row45.crossing_density);
        assert!((row45.balance.unwrap() - 0.2767532525240787).abs() < 1e-9,
            "B45 = {:?}", row45.balance);
        assert!((row45.score.unwrap() - 72.62955279637262).abs() < 1e-6,
            "score45 = {:?}", row45.score);
        assert!(row45.score.unwrap() > row.score.unwrap());
    }

    #[test]
    fn tetrakis_90_faces_equal_registered_tetrakis_square() {
        // The M170 finding reproduced through the 24e objective: the
        // δ = 90° fill faces of the truncated-square host are the
        // registered `tetrakis-square` tiling — interior multiset
        // equality of (collinear-canonical vertex-average, area, corner
        // count). The fill faces carry junction midpoints on their
        // sides (the wall map's degree-2 pass-through nodes), so the
        // polygons are canonicalized before comparison.
        let region = REGION;
        let tiles = registry_tiles("truncated-square", &region);
        let w = walls(&tiles, 90.0);
        let plan = plan_decoration(&w, PLAN_BAND_W, Decoration::Fill, &region.padding(-1e-9))
            .expect("90° map is fill-decomposable");
        let faces: Vec<Vec<Vec2>> = plan.faces.into_iter().map(|(f, _)| f).collect();
        let got = interior_polys(&faces, &region);

        let tet = registry_tiles("tetrakis-square", &region);
        let want: Vec<Vec<Vec2>> = tet.iter().map(|t| t.poly.pts.clone()).collect();
        let want = interior_polys(&want, &region);

        assert_eq!(got.len(), want.len(), "interior face counts");
        assert!(got.len() > 100, "a real patch, not a degenerate window");

        let key = |f: &Vec<Vec2>| -> (i64, i64, i64, usize) {
            let c = canonical_pts(f);
            let n = c.len() as f64;
            let cx = (c.iter().map(|p| p.x).sum::<f64>() / n * 1e6).round() as i64;
            let cy = (c.iter().map(|p| p.y).sum::<f64>() / n * 1e6).round() as i64;
            let a = (shoelace_area(&c).abs() * 1e6).round() as i64;
            (cx, cy, a, c.len())
        };
        let mut got_map: BTreeMap<(i64, i64, i64, usize), usize> = BTreeMap::new();
        for f in &got {
            *got_map.entry(key(f)).or_insert(0) += 1;
        }
        let mut want_map: BTreeMap<(i64, i64, i64, usize), usize> = BTreeMap::new();
        for f in &want {
            *want_map.entry(key(f)).or_insert(0) += 1;
        }
        assert_eq!(got_map, want_map, "face multiset equality");
        // And the balance identity behind the check: every tetrakis
        // triangle's uniform width is exactly 1/2.
        let widths: Vec<f64> = want.iter().filter_map(|f| face_width(f)).collect();
        assert!((widths.iter().sum::<f64>() / widths.len() as f64 - 0.5).abs() < 1e-9);
    }

    #[cfg(feature = "islamic")]
    #[test]
    fn two_point_axis_sizes_and_classic_pin() {
        // 7 θ_e × 6 δ_frac = 42 rows per substrate, 84 total.
        let sq = run_two_point_axis("hankin-square-two-point");
        assert_eq!(sq.len(), 42);
        let hex = run_two_point_axis("hankin-hex-two-point");
        assert_eq!(hex.len(), 42);
        // The classic (θ_e = 45°, δ = 0.5) row is complete and ranked;
        // its cell count is the landed engine pin (4 triangles + 2
        // pentagons + 1 decagon = 7 faces, the EXPECTED_0 face lens).
        let classic = sq
            .iter()
            .find(|r| (r.theta_e_deg - 45.0).abs() < 1e-9 && (r.delta_frac - 0.5).abs() < 1e-9)
            .expect("classic row");
        assert!(classic.feasibility_reason.is_none(), "{:?}", classic);
        assert_eq!(classic.n_cells, 7);
        assert!(classic.balance.unwrap() < 1.0, "mixed widths at the classic star");
        // Every row is either scored or carries an explicit reason.
        for r in sq.iter().chain(hex.iter()) {
            assert!(r.score.is_some() || r.feasibility_reason.is_some(), "{r:?}");
        }
        // The midpoint regime (δ = 0) is in-grid and feasible at 45°.
        let mid = sq
            .iter()
            .find(|r| (r.theta_e_deg - 45.0).abs() < 1e-9 && r.delta_frac.abs() < 1e-9)
            .expect("midpoint row");
        assert!(mid.score.is_some(), "{mid:?}");
    }

    #[cfg(feature = "islamic")]
    #[test]
    fn motif_theta_axis_sizes_and_classic_pin() {
        // 5² = 25 rows for the 2-class substrate, 5³ = 125 for the
        // 3-class substrate — the documented freedom-space sizes.
        let m48 = run_motif_theta_axis("hankin-4-8-8-motifs");
        assert_eq!(m48.len(), 25);
        let m312 = run_motif_theta_axis("hankin-3-12-12");
        assert_eq!(m312.len(), 125);
        // The classic assignment (offsets all 0) is in-grid and feasible.
        let classic = m48
            .iter()
            .find(|r| r.offsets.iter().all(|&o| o.abs() < 1e-9))
            .expect("classic row");
        assert!(classic.feasibility_reason.is_none(), "{:?}", classic);
        assert!(classic.score.is_some());
        assert!(classic.motifs.contains("Rosette(n=8"));
        // Every row is either scored or carries an explicit reason.
        for r in m48.iter().chain(m312.iter()) {
            assert!(r.score.is_some() || r.feasibility_reason.is_some(), "{r:?}");
        }
    }

    #[test]
    fn leaderboard_json_is_byte_deterministic() {
        // Two full runs over the documented check space → byte-identical
        // leaderboard documents (the M170 two-run byte-identity bar).
        let ids: Vec<&str> = CONTACT_CHECK_IDS.to_vec();
        let a = leaderboard_json(&run_search(&ids, &REGION));
        let b = leaderboard_json(&run_search(&ids, &REGION));
        assert_eq!(a, b, "byte identity across runs");
        assert!(a.contains("\"schema\": \"theta-search-leaderboard/v1\""));
        assert!(a.contains("\"refused_count\": "));
        // The documented freedom space of the default run: 36 contact
        // rows + 84 two-point rows + 150 motif-θ rows = 270.
        let count_axis = |needle: &str| a.matches(&format!("\"axis\": \"{needle}\"")).count();
        assert_eq!(count_axis("contact"), 36);
        #[cfg(feature = "islamic")]
        {
            assert_eq!(count_axis("two_point"), 84);
            assert_eq!(count_axis("motif_theta"), 150);
        }
        // The pinned check rows appear with their ranks.
        assert!(a.contains("\"delta_deg\": 90, \"rank\": 1"));
    }

    #[test]
    fn contact_refusals_are_honest_and_sunk() {
        let rows = run_contact_axis("truncated-square", &REGION);
        let refused: Vec<&ContactRow> = rows.iter().filter(|r| r.score.is_none()).collect();
        assert!(!refused.is_empty(), "generic angles must be refused");
        for r in refused {
            assert_eq!(r.rank, 0);
            assert!(r.feasibility_reason.is_some(), "{r:?}");
        }
        // Refused rows never precede scored rows in the leaderboard.
        let first_refused = rows.iter().position(|r| r.score.is_none());
        let last_scored = rows.iter().rposition(|r| r.score.is_some());
        if let (Some(fr), Some(ls)) = (first_refused, last_scored) {
            assert!(fr > ls, "refused rows must sink");
        }
    }

    // -----------------------------------------------------------------
    // v2 extension (22h(b) items 1 + 2): additive schema + refinement
    // -----------------------------------------------------------------

    /// One full v2 pipeline run, shared across the v2 tests: the search
    /// outcome, the v1 document, the refinement pass, and the v2
    /// document built from the precomputed refinement (the
    /// [`leaderboard_json_v2`] entry minus the refinement run, so the
    /// heavy pass happens exactly once per test binary).
    struct V2Bundle {
        outcome: SearchOutcome,
        v1: String,
        refined: Vec<RefinedRow>,
        v2: String,
    }

    static V2_BUNDLE: std::sync::OnceLock<V2Bundle> = std::sync::OnceLock::new();

    fn bundle() -> &'static V2Bundle {
        V2_BUNDLE.get_or_init(|| {
            let outcome = run_search(&CONTACT_CHECK_IDS, &REGION);
            let v1 = leaderboard_json(&outcome);
            let refined = run_refinement(&outcome, &REGION);
            let v2 = leaderboard_json_v2_with(&outcome, &refined);
            V2Bundle { outcome, v1, refined, v2 }
        })
    }

    #[test]
    fn v1_document_byte_identity_gate() {
        // The 22h(b) hard gate, made portable (review 2026-12-12 T-1):
        // the absolute byte-length pin (100323 B, banked on the M252
        // host) was dropped — full-precision float serialization differs
        // across toolchains/machines, so an absolute length only holds
        // on the banking host. What carries the gate now: the v1
        // document regenerates byte-identically from the shared bundle's
        // search outcome, and the search pipeline runs exactly once per
        // test binary (the OnceLock bundle; review T-1c). Fresh-run
        // search determinism stays covered by
        // `leaderboard_json_is_byte_deterministic` above.
        let b = bundle();
        assert!(b.v1.contains("\"schema\": \"theta-search-leaderboard/v1\""));
        let again = leaderboard_json(&b.outcome);
        assert_eq!(again, b.v1, "v1 two-run byte identity");
    }

    #[test]
    fn v2_leaderboard_is_additive_to_v1() {
        let b = bundle();
        // Schema bump; the v2 formula replaces v1's in
        // `score_formula_cells` (verbatim, as documented in the row
        // data), and the additive `tie_break_cells` + `refinement`
        // fields are present.
        assert!(b.v2.contains("\"schema\": \"theta-search-leaderboard/v2\""));
        assert!(
            b.v2.contains(
                "\"score_formula_cells\": \"100 * (1 - band_balance) + 1/(1 + \
                 exterior_area_fraction); exterior_area_fraction = 1 - (sum of bounded cell areas \
                 / fundamental-domain tile area); over the complete fundamental-domain partition; \
                 refused rows (engine infeasible / area identity failed) sink with rank 0\""
            ),
            "v2 score_formula_cells verbatim"
        );
        assert!(
            b.v2.contains(
                "\"tie_break_cells\": \"score_v2 asc, then exterior_area_fraction asc (equal \
                 balance), then v1 coordinate tie-breaks (theta_e_deg/delta_frac asc; offsets \
                 lexicographic)\""
            ),
            "v2 tie_break_cells verbatim"
        );
        assert!(b.v2.contains("\"refinement\": \"golden-section, per-coordinate"));
        // Top-level field order: the v1 order plus `tie_break_cells`
        // and `refinement` right after `score_formula_cells`, and
        // `refined_rows` appended last.
        let order = [
            "\"schema\"",
            "\"region\"",
            "\"substrates\"",
            "\"sort\"",
            "\"score_formula_contact\"",
            "\"score_formula_cells\"",
            "\"tie_break_cells\"",
            "\"refinement\"",
            "\"freedom_space\"",
            "\"refused_count\"",
            "\"contact_rows\"",
            "\"two_point_rows\"",
            "\"motif_theta_rows\"",
            "\"refined_rows\"",
        ];
        let mut pos = 0usize;
        for key in order {
            let p = b
                .v2
                .find(key)
                .unwrap_or_else(|| panic!("missing top-level key {key}"));
            assert!(p >= pos, "top-level key order broken at {key}");
            pos = p;
        }
        // Contact rows: the v1 rows are byte-identical inside the v2
        // document and carry NO additive columns (the contact axis is
        // untouched).
        for r in &b.outcome.contact_rows {
            let v1j = contact_row_json(r);
            assert!(b.v2.contains(&v1j), "v1 contact row absent from v2");
            assert!(
                !b.v2.contains(&format!("{}, \"exterior_area_fraction\":", &v1j[..v1j.len() - 1])),
                "contact rows must carry no additive columns"
            );
        }
        // Every refined row's embedded row document is present verbatim.
        for r in &b.refined {
            assert!(b.v2.contains(&r.row_json), "refined row_json absent from v2");
        }
        #[cfg(feature = "islamic")]
        {
            // Cell rows: the v2 row is the v1 row with two additive
            // trailing columns; the exact v1 row (closing brace
            // intact) must NOT survive into v2. The hankin engine
            // partitions the fundamental domain exactly (area identity
            // < 1e-9), so the D_cell term is degenerate: D_cell ≈ 0 and
            // score_v2 = score + 1/(1 + D_cell) = score + 1.
            let mut last = 0usize;
            for r in &b.outcome.two_point_rows {
                let v1j = two_point_row_json(r);
                let v2j = two_point_row_json_v2(r);
                assert!(b.v2.contains(&v2j), "two-point v2 row absent");
                assert!(
                    !b.v2.contains(&v1j),
                    "exact v1 two-point row must not survive into v2"
                );
                assert!(
                    b.v2.contains(&format!("{}, \"exterior_area_fraction\":", &v1j[..v1j.len() - 1])),
                    "two-point v2 row = v1 prefix + additive columns"
                );
                let p = b.v2.find(&v2j).expect("located above");
                assert!(p > last, "two-point row order preserved (v2 = v1 order)");
                last = p;
                let d = exterior_area_fraction(r.cell_area_sum, r.region_area);
                if let Some(s) = r.score {
                    assert!(d.abs() < 1e-6, "D_cell degenerate, got {d}");
                    assert!(
                        (r.cell_area_sum - r.region_area).abs() < 1e-6,
                        "partition area identity"
                    );
                    let v2s = documented_cell_score_v2(r.balance, d).unwrap();
                    assert!(
                        (v2s - (s + 1.0)).abs() < 1e-4,
                        "score_v2 = score + 1, got {v2s} (score {s})"
                    );
                } else {
                    assert_eq!(d, 1.0, "refused: empty partition → D_cell = 1");
                    assert!(v2j.contains("\"score_v2\": null"), "refused → score_v2 null");
                }
            }
            let mut last = 0usize;
            for r in &b.outcome.motif_rows {
                let v1j = motif_row_json(r);
                let v2j = motif_row_json_v2(r);
                assert!(b.v2.contains(&v2j), "motif v2 row absent");
                assert!(
                    !b.v2.contains(&v1j),
                    "exact v1 motif row must not survive into v2"
                );
                let p = b.v2.find(&v2j).expect("located above");
                assert!(p > last, "motif row order preserved (v2 = v1 order)");
                last = p;
                let d = exterior_area_fraction(r.cell_area_sum, r.region_area);
                if let Some(s) = r.score {
                    assert!(d.abs() < 1e-6, "D_cell degenerate, got {d}");
                    assert!(
                        (r.cell_area_sum - r.region_area).abs() < 1e-6,
                        "partition area identity"
                    );
                    let v2s = documented_cell_score_v2(r.balance, d).unwrap();
                    assert!(
                        (v2s - (s + 1.0)).abs() < 1e-4,
                        "score_v2 = score + 1, got {v2s} (score {s})"
                    );
                } else {
                    assert_eq!(d, 1.0, "refused: empty partition → D_cell = 1");
                    assert!(v2j.contains("\"score_v2\": null"), "refused → score_v2 null");
                }
            }
        }
    }

    #[cfg(feature = "islamic")]
    #[test]
    fn d_cell_pinned_on_hand_checkable_row() {
        // Pure-function pins (hand arithmetic): D_cell =
        // 1 − (Σ cell areas)/(region area).
        assert_eq!(exterior_area_fraction(1.0, 1.0), 0.0);
        assert_eq!(exterior_area_fraction(0.0, 1.0), 1.0);
        assert_eq!(exterior_area_fraction(0.5, 1.0), 0.5);
        assert_eq!(exterior_area_fraction(0.5, 0.0), 0.0, "empty region → 0");
        assert_eq!(documented_cell_score_v2(Some(1.0), 0.0), Some(1.0));
        assert_eq!(documented_cell_score_v2(Some(0.5), 0.0), Some(51.0));
        assert_eq!(documented_cell_score_v2(None, 0.5), None);
        // Hand-checkable row: the classic two-point square (θ_e = 45°,
        // δ_frac = 0.5). The substrate's fundamental domain is ONE unit
        // square (area exactly 1.0), and the hankin engine's 7-cell
        // classic partition (4 triangles + 2 pentagons + 1 decagon) is
        // area-exact (the v1 row's max_area_error is 0). So D_cell =
        // 1 − 1/1 = 0 exactly and score_v2 = score + 1 exactly — the
        // v1/v2 ordering is identical on this axis by construction.
        let b = bundle();
        let r = b
            .outcome
            .two_point_rows
            .iter()
            .find(|r| {
                r.substrate_id == "hankin-square-two-point"
                    && (r.theta_e_deg - 45.0).abs() < 1e-9
                    && (r.delta_frac - 0.5).abs() < 1e-9
            })
            .expect("classic (45°, 0.5) row");
        assert_eq!(r.region_area, 1.0, "unit-square fundamental domain");
        assert_eq!(r.n_cells, 7, "classic face count");
        assert_eq!(r.max_area_error, 0.0, "partition is area-exact");
        assert_eq!(r.cell_area_sum, 1.0, "Σ cell areas = tile area");
        let d = exterior_area_fraction(r.cell_area_sum, r.region_area);
        assert_eq!(d, 0.0, "D_cell = 0 on the exact partition");
        assert_eq!(
            documented_cell_score_v2(r.balance, d),
            r.score.map(|s| s + 1.0),
            "score_v2 = score + 1/(1 + 0) = score + 1"
        );
    }

    #[test]
    fn v2_tie_break_pins() {
        use std::cmp::Ordering::{Equal, Greater, Less};
        let base = (1.0, 0.25, 30.0, 0.5, &[] as &[f64]);
        assert_eq!(
            v2_cell_tie_break(&base, &(1.0, 0.25, 30.0, 0.5, &[] as &[f64])),
            Equal
        );
        // Level 1: score_v2 ascending.
        let hi_score = (2.0, 0.0, 0.0, 0.0, &[] as &[f64]);
        assert_eq!(v2_cell_tie_break(&base, &hi_score), Less);
        assert_eq!(v2_cell_tie_break(&hi_score, &base), Greater);
        // Level 2: D_cell ascending at equal score (the equal-balance
        // case the breadth term exists to break).
        let lo_d = (1.0, 0.1, 30.0, 0.5, &[] as &[f64]);
        assert_eq!(v2_cell_tie_break(&lo_d, &base), Less);
        assert_eq!(v2_cell_tie_break(&base, &lo_d), Greater);
        // Level 3: the v1 deterministic coordinate tie-breaks.
        assert_eq!(
            v2_cell_tie_break(&base, &(1.0, 0.25, 31.0, 0.5, &[] as &[f64])),
            Less
        );
        assert_eq!(
            v2_cell_tie_break(&(1.0, 0.25, 30.0, 0.4, &[] as &[f64]), &base),
            Less
        );
        // Level 4: offsets lexicographic (motif-θ shape passes 0.0 for
        // theta/frac), shorter tuple first at a full prefix tie.
        assert_eq!(
            v2_cell_tie_break(&(1.0, 0.25, 0.0, 0.0, &[1.0, 0.0] as &[f64]),
                              &(1.0, 0.25, 0.0, 0.0, &[1.0, 2.0] as &[f64])),
            Less
        );
        assert_eq!(
            v2_cell_tie_break(&(1.0, 0.25, 0.0, 0.0, &[] as &[f64]),
                              &(1.0, 0.25, 0.0, 0.0, &[5.0] as &[f64])),
            Less
        );
        // Full mixed order: D_cell decides before coordinates, the
        // higher score_v2 always sinks last.
        let mut v: Vec<(f64, f64, f64, f64, Vec<f64>)> = vec![
            (1.0, 0.25, 30.0, 0.5, vec![5.0]),
            (2.0, 0.00, 0.0, 0.0, vec![0.0]),
            (1.0, 0.10, 99.0, 9.0, vec![]),
            (1.0, 0.25, 30.0, 0.5, vec![]),
        ];
        v.sort_by(|a, b| {
            v2_cell_tie_break(&(a.0, a.1, a.2, a.3, &a.4), &(b.0, b.1, b.2, b.3, &b.4))
        });
        assert_eq!(v[0], (1.0, 0.10, 99.0, 9.0, Vec::new()), "D_cell before coordinates");
        assert_eq!(v[1], (1.0, 0.25, 30.0, 0.5, Vec::new()), "empty offsets first at full tie");
        assert_eq!(v[2], (1.0, 0.25, 30.0, 0.5, vec![5.0]));
        assert_eq!(v[3], (2.0, 0.0, 0.0, 0.0, vec![0.0]), "highest score_v2 sinks");
        assert!(v
            .iter()
            .zip(v.iter().skip(1))
            .all(|(a, b)| {
                v2_cell_tie_break(&(a.0, a.1, a.2, a.3, &a.4), &(b.0, b.1, b.2, b.3, &b.4)) == Less
            }));
    }

    /// Pin one refined row: axis, substrate, parent coordinates,
    /// refined coordinates (1e-9), the documented score, and the
    /// per-coordinate sweep provenance (bracket = parent ± half-width,
    /// width-floor termination — 22 evaluations on a 10° angle bracket,
    /// 14 on a 0.2 frac bracket — with `cap_hit` false and the final
    /// width inside (6e-4, 1e-3)).
    #[cfg(feature = "islamic")]
    fn pin_refined(
        r: &RefinedRow,
        axis: &str,
        substrate: &str,
        parent: &[f64],
        refined: &[f64],
        score: Option<f64>,
        half_widths: &[f64],
        iters: &[usize],
    ) {
        assert_eq!(r.axis, axis, "{substrate}: axis");
        assert_eq!(r.substrate_id, substrate);
        assert_eq!(r.parent, parent, "{substrate}: parent");
        assert_eq!(r.refined.len(), refined.len());
        for (i, &want) in refined.iter().enumerate() {
            assert!(
                (r.refined[i] - want).abs() < 1e-9,
                "{substrate} {axis} coord {i}: got {}, want {want}",
                r.refined[i]
            );
        }
        match (r.score, score) {
            (None, None) => {}
            (Some(g), Some(w)) => assert!((g - w).abs() < 1e-9, "{substrate}: score = {g} (want {w})"),
            other => panic!("{substrate}: score mismatch {other:?}"),
        }
        assert_eq!(r.provenance.len(), refined.len(), "{substrate}: provenance len");
        for (i, p) in r.provenance.iter().enumerate() {
            let hw = half_widths[i];
            assert_eq!(p.bracket, [parent[i] - hw, parent[i] + hw], "{substrate}: bracket {i}");
            assert_eq!(p.iterations, iters[i], "{substrate}: iterations {i}");
            assert!(
                p.final_bracket_width < 1e-3,
                "{substrate}: width {i} = {}",
                p.final_bracket_width
            );
            assert!(
                p.final_bracket_width > 6e-4,
                "{substrate}: width {i} = {}",
                p.final_bracket_width
            );
            assert!(!p.cap_hit, "{substrate}: cap hit {i}");
        }
    }

    #[cfg(feature = "islamic")]
    #[test]
    fn refinement_set_selection_and_provenance_pinned() {
        // The full v2 refinement census: 18 rows — 2 contact + 8
        // two-point (4 per substrate) + 8 motif-θ (4 per substrate),
        // in the documented priority order contact → two_point →
        // motif_theta (k=2 before k=3), rank-1 first then grid order
        // within each substrate. Every sweep terminates on the width
        // floor (22 evaluations, 10° angle bracket; 14 evaluations,
        // 0.2 frac bracket), no cap hit. Values pinned from the probe
        // run: shortest-roundtrip f64 literals at 1e-9.
        let b = bundle();
        assert_eq!(b.refined.len(), 18);
        let ang_hw: &[f64] = &[5.0];
        let ang_iters: &[usize] = &[22];
        let tp_hw: &[f64] = &[5.0, 0.1];
        let tp_iters: &[usize] = &[22, 14];
        let m2_hw: &[f64] = &[5.0, 5.0];
        let m2_iters: &[usize] = &[22, 22];
        let m3_hw: &[f64] = &[5.0, 5.0, 5.0];
        let m3_iters: &[usize] = &[22, 22, 22];

        // Contact axis: both parents refine (and are refused — see
        // `contact_refinement_is_all_refused`).
        pin_refined(&b.refined[0], "contact", "square",
            &[45.0], &[43.819660112501055], None, ang_hw, ang_iters);
        pin_refined(&b.refined[1], "contact", "truncated-square",
            &[90.0], &[88.81966011250105], None, ang_hw, ang_iters);

        // Two-point, hankin-square-two-point: targets (30,0) [rank-1
        // winner], (35,0), (35,0.5), (40,0.5) [strict local optima,
        // grid order].
        pin_refined(&b.refined[2], "two_point", "hankin-square-two-point",
            &[30.0, 0.0], &[25.000252506123434, -7.331374358573702e-5],
            Some(3.3974673471031114), tp_hw, tp_iters);
        pin_refined(&b.refined[3], "two_point", "hankin-square-two-point",
            &[35.0, 0.0], &[30.000252506123434, -7.331374358573702e-5],
            Some(13.657096162759252), tp_hw, tp_iters);
        pin_refined(&b.refined[4], "two_point", "hankin-square-two-point",
            &[35.0, 0.5], &[36.479700545730225, 0.57522426798755],
            Some(21.30095547630321), tp_hw, tp_iters);
        pin_refined(&b.refined[5], "two_point", "hankin-square-two-point",
            &[40.0, 0.5], &[36.479652321351836, 0.57522426798755],
            Some(21.30101488566466), tp_hw, tp_iters);

        // Two-point, hankin-hex-two-point: targets (30,0.5) [rank-1],
        // (35,0.5), (40,0.5), (45,0.5).
        pin_refined(&b.refined[6], "two_point", "hankin-hex-two-point",
            &[30.0, 0.5], &[25.000252506123434, 0.5997627517420715],
            Some(16.309879901646795), tp_hw, tp_iters);
        pin_refined(&b.refined[7], "two_point", "hankin-hex-two-point",
            &[35.0, 0.5], &[30.000252506123434, 0.5997627517420715],
            Some(16.86282323993076), tp_hw, tp_iters);
        pin_refined(&b.refined[8], "two_point", "hankin-hex-two-point",
            &[40.0, 0.5], &[35.00025250612344, 0.5997627517420715],
            Some(23.133479454467178), tp_hw, tp_iters);
        pin_refined(&b.refined[9], "two_point", "hankin-hex-two-point",
            &[45.0, 0.5], &[40.00025250612344, 0.5997627517420715],
            Some(31.280609324709374), tp_hw, tp_iters);

        // Motif-θ, hankin-4-8-8-motifs (k=2): targets [10,0] [rank-1],
        // [−10,0], [−5,0], [0,0].
        pin_refined(&b.refined[10], "motif_theta", "hankin-4-8-8-motifs",
            &[10.0, 0.0], &[14.999747493876566, 0.3791404248170359],
            Some(70.66083079024706), m2_hw, m2_iters);
        pin_refined(&b.refined[11], "motif_theta", "hankin-4-8-8-motifs",
            &[-10.0, 0.0], &[-10.47750113342266, -0.21174450504008602],
            Some(47.67587396888844), m2_hw, m2_iters);
        pin_refined(&b.refined[12], "motif_theta", "hankin-4-8-8-motifs",
            &[-5.0, 0.0], &[-0.00025250612343448523, 0.4037788263468338],
            Some(82.58889914164888), m2_hw, m2_iters);
        pin_refined(&b.refined[13], "motif_theta", "hankin-4-8-8-motifs",
            &[0.0, 0.0], &[4.999747493876566, 0.39981240866572015],
            Some(78.94534635988954), m2_hw, m2_iters);

        // Motif-θ, hankin-3-12-12 (k=3): targets [10,10,10] [rank-1],
        // [−10,−10,10], [−10,−5,10], [−10,0,10].
        pin_refined(&b.refined[14], "motif_theta", "hankin-3-12-12",
            &[10.0, 10.0, 10.0], &[14.999747493876566; 3],
            Some(60.79520834017828), m3_hw, m3_iters);
        pin_refined(&b.refined[15], "motif_theta", "hankin-3-12-12",
            &[-10.0, -10.0, 10.0],
            &[-5.000252506123434, -5.000252506123434, 14.999747493876566],
            Some(92.35348733333956), m3_hw, m3_iters);
        pin_refined(&b.refined[16], "motif_theta", "hankin-3-12-12",
            &[-10.0, -5.0, 10.0],
            &[-5.000252506123434, -0.00025250612343448523, 14.999747493876566],
            Some(91.16356510414053), m3_hw, m3_iters);
        pin_refined(&b.refined[17], "motif_theta", "hankin-3-12-12",
            &[-10.0, 0.0, 10.0],
            &[-5.000252506123434, 4.999747493876566, 14.999747493876566],
            Some(90.33121088242072), m3_hw, m3_iters);
    }

    #[test]
    fn contact_refinement_is_all_refused() {
        // 22h(b) negative result (open item 2): NO off-grid contact δ
        // escapes the fill precondition. Both contact parents — the
        // square δ = 45° rank-1 weave and the truncated-square δ = 90°
        // tetrakis dual — refine to refused points. The refined values
        // are still pinned: the sweep is deterministic even when the
        // objective is +∞ over the whole bracket (every candidate δ
        // outside the exact closure angles fails the fill
        // precondition), and the tie rule keeps the left bracket half
        // on exact +∞ ties, so the trajectory is fixed.
        let b = bundle();
        let contacts: Vec<&RefinedRow> = b
            .refined
            .iter()
            .take_while(|r| r.axis == "contact")
            .collect();
        assert_eq!(contacts.len(), 2, "exactly the two contact substrates");
        for r in &contacts {
            assert!(r.score.is_none(), "refined contact row must be refused");
            assert!(r.row_json.contains("\"score\": null"), "refused row json: {}", r.row_json);
            assert!(
                r.row_json.contains("fill precondition"),
                "honest reason: {}",
                r.row_json
            );
            // The contact axis is untouched by the v2 additive columns.
            assert!(!r.row_json.contains("exterior_area_fraction"));
            assert!(!r.row_json.contains("score_v2"));
            for p in &r.provenance {
                assert_eq!(p.iterations, 22, "all-+∞ sweep still width-terminated");
                assert!(!p.cap_hit);
            }
        }
        assert!(
            (contacts[0].refined[0] - 43.819660112501055).abs() < 1e-9,
            "square refined δ = {}",
            contacts[0].refined[0]
        );
        assert!(
            (contacts[1].refined[0] - 88.81966011250105).abs() < 1e-9,
            "truncated-square refined δ = {}",
            contacts[1].refined[0]
        );
    }

    #[test]
    fn v2_document_two_run_byte_identity() {
        // A second full refinement pass + emission over the same
        // outcome must reproduce the v2 document byte-for-byte (the
        // M170 two-run byte-identity bar applied to the v2 pipeline).
        let b = bundle();
        let refined_again = run_refinement(&b.outcome, &REGION);
        let v2_again = leaderboard_json_v2_with(&b.outcome, &refined_again);
        assert_eq!(b.v2, v2_again, "v2 two-run byte identity");
        assert!(v2_again.len() > b.v1.len(), "v2 extends v1 additively");
    }

    // ------------------------------------------------------------------
    // Export freedoms (the CLI rebuild-cells route) — wrapper pins
    // ------------------------------------------------------------------

    #[cfg(feature = "islamic")]
    #[test]
    fn export_wrappers_classic_agreement_and_refusals() {
        // Classic agreement (the export-route A1 gate, library side):
        // the rebuilt cells at the registered classic freedom values are
        // EXACTLY the registered card's baked cells on the carriers
        // whose rebuild engine coincides with the registration bake AND
        // whose classic δ encoding coincides. The SQUARE carrier's
        // class-0 edge is exactly 1.0, so the fraction route
        // (0.5 * edge0) reproduces the registration's absolute split
        // 0.5 bit-for-bit — exact cell equality.
        let registered = crate::families::islamic::hankin_square_two_point::hankin_square_two_point();
        let (cells, report) =
            two_point_cells("hankin-square-two-point", 45.0, 0.5).expect("classic rebuild");
        assert!(report.complete, "classic rebuild pairing complete");
        assert_eq!(cells.len(), registered.cells.len(), "square cell census");
        for (a, b) in cells.iter().zip(&registered.cells) {
            assert_eq!(a.seed, b.seed, "square seed");
            assert_eq!(a.poly.pts, b.poly.pts, "square cell vertices");
        }
        // The HEX carrier's class-0 edge is 1.0 only to 1 ulp
        // (edge0 = 0.9999999999999999, because 0.8660254037844386² ≠ 0.75
        // exactly), while the registration bakes the ABSOLUTE split
        // DELTA = 0.5 — so the fraction route at the classic fraction
        // (0.5 * edge0 = 0.49999999999999994, the v2 axis's own
        // delta_frac semantics) differs from the registered bake by
        // ≤ 2 ulp per vertex. This is a pre-existing landed-code nuance
        // (the landed v2 two-point axis evaluates the same fraction),
        // documented here and pinned NUMERICALLY (byte-identity is
        // asserted for the square and motif carriers instead).
        let registered = crate::families::islamic::hankin_hex::hankin_hex_two_point();
        let (cells, report) =
            two_point_cells("hankin-hex-two-point", 45.0, 0.5).expect("classic rebuild");
        assert!(report.complete, "classic rebuild pairing complete");
        assert_eq!(cells.len(), registered.cells.len(), "hex cell census");
        let mut max_d = 0.0_f64;
        for (a, b) in cells.iter().zip(&registered.cells) {
            assert_eq!(a.seed, b.seed, "hex seed");
            assert_eq!(a.poly.pts.len(), b.poly.pts.len(), "hex face vertex count");
            for (p, q) in a.poly.pts.iter().zip(&b.poly.pts) {
                max_d = max_d.max((p.x - q.x).abs()).max((p.y - q.y).abs());
            }
        }
        assert!(
            max_d < 1e-15,
            "hex classic rebuild must agree with the registered bake to << 1e-15 (measured max |Δ| = {max_d})"
        );
        let registered = crate::families::islamic::hankin_4_8_8_motifs::hankin_4_8_8_motifs();
        let (cells, report) =
            motif_offset_cells("hankin-4-8-8-motifs", &[0.0, 0.0]).expect("classic rebuild");
        assert!(report.complete, "classic rebuild pairing complete");
        assert_eq!(cells.len(), registered.cells.len(), "cell census");
        for (a, b) in cells.iter().zip(&registered.cells) {
            assert_eq!(a.seed, b.seed, "seed");
            assert_eq!(a.poly.pts, b.poly.pts, "cell vertices");
        }
        // THE 3-12-12 ENGINE-ENCODING PIN (the route's honesty anchor; see
        // the module-doc engine-split note). The registered card bakes
        // the single-point engine; the motif-θ route evaluates the SAME
        // id through the motif-path engine over the canonical Kaplan
        // reading. MEASURED at the classic assignment (offset 0): same
        // cell census, same pairing seeds — ONE partition, two engine
        // encodings that differ by ≤ 2 ulp per vertex coordinate (the
        // landing brief's anticipated "two different partitions at
        // offset 0" was FALSIFIED by this census: 21 = 21 cells, 0 seed
        // diffs, 26 vertex coordinates off by ≤ 4.45e-16, renders
        // byte-identical). The divergence materializes only at non-zero
        // offsets — partitions the registered single-point bake cannot
        // express — and the route still never rewrites the registered
        // bake. Pin: census + seeds equal, geometry NOT bit-identical,
        // all deltas < 1e-15.
        let registered = crate::families::islamic::hankin_3_12_12::hankin_3_12_12();
        let (cells, report) =
            motif_offset_cells("hankin-3-12-12", &[0.0, 0.0, 0.0]).expect("motif rebuild");
        assert!(report.complete, "motif rebuild pairing complete");
        assert_eq!(
            cells.len(),
            registered.cells.len(),
            "census: one partition, two engine encodings"
        );
        let mut seed_diffs = 0usize;
        let mut geo_diffs = 0usize;
        let mut max_d = 0.0_f64;
        for (a, b) in cells.iter().zip(&registered.cells) {
            if a.seed != b.seed {
                seed_diffs += 1;
            }
            assert_eq!(a.poly.pts.len(), b.poly.pts.len(), "face vertex count");
            for (p, q) in a.poly.pts.iter().zip(&b.poly.pts) {
                let d = (p.x - q.x).abs().max((p.y - q.y).abs());
                if d > 0.0 {
                    geo_diffs += 1;
                }
                max_d = max_d.max(d);
            }
        }
        assert_eq!(
            seed_diffs, 0,
            "the pairing structure must be identical at the classic assignment"
        );
        assert!(
            geo_diffs > 0,
            "the two engine encodings must not be bit-identical — if this fires the single-point and motif-path engines converged bit-for-bit and the engine-split documentation (module docs + USAGE --motif-offset row) needs re-derivation"
        );
        assert!(
            max_d < 1e-15,
            "the encodings differ only at float-ulp level (measured max |Δ| = {max_d:e})"
        );
        // Named refusals (never a silent fallback).
        let err = two_point_cells("hankin-4-8-8-motifs", 45.0, 0.5).map(|_| ()).unwrap_err();
        assert!(
            err.contains("two-point carriers") && err.contains("hankin-4-8-8-motifs"),
            "named refusal: {err}"
        );
        let err = motif_offset_cells("hankin-square-two-point", &[0.0, 0.0]).map(|_| ()).unwrap_err();
        assert!(
            err.contains("motif-theta carriers") && err.contains("hankin-square-two-point"),
            "named refusal: {err}"
        );
        let err = motif_offset_cells("hankin-4-8-8-motifs", &[0.0]).map(|_| ()).unwrap_err();
        assert!(
            err.contains("one offset per tile class") && err.contains("2 classes"),
            "named refusal: {err}"
        );
        let err = motif_offset_cells("hankin-3-12-12", &[0.0, 0.0]).map(|_| ()).unwrap_err();
        assert!(
            err.contains("one offset per tile class") && err.contains("3 classes"),
            "named refusal: {err}"
        );
        let err = two_point_cells("hankin-square-two-point", 45.0, 1.5).map(|_| ()).unwrap_err();
        assert!(err.contains("[0.0, 1.0]"), "named refusal: {err}");
    }

    // ------------------------------------------------------------------
    // M8 residual F5 — json_f non-finite tokens must not collide with
    // the refusal/absence `null` (json_opt / json_opt_str)
    // ------------------------------------------------------------------

    /// Tiny hand-rolled JSON value validator — the parse check that
    /// stands here (serde_json is NOT a dependency of tess-tilings, and
    /// tess-core ships no JSON helper; verified: tess-core's Cargo.toml
    /// has no dependencies). Accepts exactly one complete JSON value per
    /// input — `null`, string, number, `true`/`false`, array, object —
    /// the grammar subset the leaderboard emitter produces.
    fn json_value_valid(s: &str) -> bool {
        let b = s.as_bytes();
        let mut i = 0usize;
        json_value_at(b, &mut i) && i == b.len()
    }

    fn json_ws(b: &[u8], i: &mut usize) {
        while matches!(b.get(*i), Some(b' ') | Some(b'\t') | Some(b'\n') | Some(b'\r')) {
            *i += 1;
        }
    }

    fn json_value_at(b: &[u8], i: &mut usize) -> bool {
        json_ws(b, i);
        match b.get(*i) {
            Some(b'n') => {
                if b[*i..].starts_with(b"null") {
                    *i += 4;
                    true
                } else {
                    false
                }
            }
            Some(b't') => {
                if b[*i..].starts_with(b"true") {
                    *i += 4;
                    true
                } else {
                    false
                }
            }
            Some(b'f') => {
                if b[*i..].starts_with(b"false") {
                    *i += 5;
                    true
                } else {
                    false
                }
            }
            Some(b'"') => json_string_at(b, i),
            Some(b'[') => {
                *i += 1;
                json_ws(b, i);
                if b.get(*i) == Some(&b']') {
                    *i += 1;
                    return true;
                }
                loop {
                    if !json_value_at(b, i) {
                        return false;
                    }
                    json_ws(b, i);
                    match b.get(*i) {
                        Some(&c) if c == b',' => *i += 1,
                        Some(&c) if c == b']' => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(b'{') => {
                *i += 1;
                json_ws(b, i);
                if b.get(*i) == Some(&b'}') {
                    *i += 1;
                    return true;
                }
                loop {
                    json_ws(b, i);
                    if !json_string_at(b, i) {
                        return false;
                    }
                    json_ws(b, i);
                    if b.get(*i) != Some(&b':') {
                        return false;
                    }
                    *i += 1;
                    if !json_value_at(b, i) {
                        return false;
                    }
                    json_ws(b, i);
                    match b.get(*i) {
                        Some(&c) if c == b',' => *i += 1,
                        Some(&c) if c == b'}' => {
                            *i += 1;
                            return true;
                        }
                        _ => return false,
                    }
                }
            }
            Some(&c) if c == b'-' || c.is_ascii_digit() => json_number_at(b, i),
            _ => false,
        }
    }

    fn json_string_at(b: &[u8], i: &mut usize) -> bool {
        if b.get(*i) != Some(&b'"') {
            return false;
        }
        *i += 1;
        while let Some(&c) = b.get(*i) {
            *i += 1;
            match c {
                b'"' => return true,
                b'\\' => {
                    if b.get(*i).is_none() {
                        return false;
                    }
                    *i += 1;
                }
                _ => {}
            }
        }
        false // unterminated
    }

    fn json_number_at(b: &[u8], i: &mut usize) -> bool {
        if b.get(*i) == Some(&b'-') {
            *i += 1;
        }
        // int part: `0` | `[1-9][0-9]*`
        match b.get(*i) {
            Some(&b'0') => *i += 1,
            Some(&c) if c.is_ascii_digit() => {
                while matches!(b.get(*i), Some(&c) if c.is_ascii_digit()) {
                    *i += 1;
                }
            }
            _ => return false,
        }
        // optional fraction
        if b.get(*i) == Some(&b'.') {
            *i += 1;
            let mut digits = 0;
            while matches!(b.get(*i), Some(&c) if c.is_ascii_digit()) {
                *i += 1;
                digits += 1;
            }
            if digits == 0 {
                return false;
            }
        }
        // optional exponent
        if matches!(b.get(*i), Some(&b'e') | Some(&b'E')) {
            *i += 1;
            if matches!(b.get(*i), Some(&b'+') | Some(&b'-')) {
                *i += 1;
            }
            let mut digits = 0;
            while matches!(b.get(*i), Some(&c) if c.is_ascii_digit()) {
                *i += 1;
                digits += 1;
            }
            if digits == 0 {
                return false;
            }
        }
        true
    }

    #[test]
    fn json_f_finite_rendering_unchanged() {
        // Finite values keep the exact `format!("{v}")` bytes (the
        // pre-fix finite path, byte-for-byte): positional decimal, no
        // exponent, Display's own rounding.
        for v in [
            0.0,
            -0.0, // Display → "-0" (finite; must stay a number token)
            1.0,
            45.0,
            0.5,
            -2.25,
            1.0 / 3.0,
            1e-7,
            1e100,
            f64::MAX / 4.0,
        ] {
            assert_eq!(json_f(v), format!("{v}"), "finite bytes for {v}");
            assert!(
                json_value_valid(&json_f(v)),
                "finite token must be valid JSON: {}",
                json_f(v)
            );
        }
        // Explicit byte pins (guard against a silent Display/rounding
        // drift changing the certified bytes):
        assert_eq!(json_f(0.0), "0");
        assert_eq!(json_f(-0.0), "-0");
        assert_eq!(json_f(1.0), "1");
        assert_eq!(json_f(0.5), "0.5");
        assert_eq!(json_f(-2.25), "-2.25");
        assert_eq!(json_f(45.0), "45");
    }

    #[test]
    fn json_f_non_finite_tokens_are_distinct_valid_json_strings() {
        // Parser self-check first (a validator that accepts garbage
        // would make every green assert below meaningless):
        assert!(!json_value_valid(""));
        assert!(!json_value_valid("NaN")); // bare NaN is NOT valid JSON
        assert!(!json_value_valid("Infinity")); // bare Infinity is NOT valid JSON
        assert!(!json_value_valid("nulll"));
        assert!(!json_value_valid("\"unterminated"));
        assert!(!json_value_valid("01")); // leading zero
        assert!(!json_value_valid("{\"a\": 1,}")); // trailing comma
        assert!(json_value_valid("null"));
        assert!(json_value_valid("\"NaN\""));
        assert!(json_value_valid("-0"));
        // NaN/±∞ → JSON strings (JSON has no numeric literal for them),
        // each distinct from the refusal/absence `null`.
        assert_eq!(json_f(f64::NAN), "\"NaN\"");
        assert_eq!(json_f(f64::INFINITY), "\"Infinity\"");
        assert_eq!(json_f(f64::NEG_INFINITY), "\"-Infinity\"");
        for tok in [
            json_f(f64::NAN),
            json_f(f64::INFINITY),
            json_f(f64::NEG_INFINITY),
        ] {
            assert_ne!(tok, "null", "non-finite must not collide with refusal null");
            assert!(
                tok.starts_with('"') && tok.ends_with('"') && tok.len() > 2,
                "string-literal shape required: {tok}"
            );
            assert!(json_value_valid(&tok), "non-finite token must be valid JSON: {tok}");
        }
    }

    #[test]
    fn json_opt_null_is_refusal_and_some_non_finite_is_not() {
        // The F5 conflation, pinned gone: None → null; Some(non-finite)
        // → the non-finite's own string token.
        assert_eq!(json_opt(None), "null");
        assert_eq!(json_opt(Some(f64::NAN)), "\"NaN\"");
        assert_eq!(json_opt(Some(f64::INFINITY)), "\"Infinity\"");
        assert_eq!(json_opt(Some(f64::NEG_INFINITY)), "\"-Infinity\"");
        assert_eq!(json_opt(Some(1.5)), "1.5");
        assert_ne!(json_opt(Some(f64::NAN)), json_opt(None));
        // json_opt_str keeps null = absence only.
        assert_eq!(json_opt_str(&None), "null");
        assert_eq!(json_opt_str(&Some("refused".to_string())), "\"refused\"");
    }

    #[test]
    fn non_finite_row_json_stays_valid_json() {
        // Row-level consequence: a measured row carrying non-finite
        // fields still emits a complete, parseable JSON object, and the
        // tokens inside are the new string forms — never null. Absence
        // (feasibility_reason None) remains null.
        let row = ContactRow {
            substrate_id: "synthetic".to_string(),
            delta_deg: 45.0,
            balance: Some(f64::INFINITY),
            interior_faces: 3,
            face_count: 4,
            crossing_count: 1,
            crossing_density: f64::NEG_INFINITY,
            score: Some(f64::NAN),
            rank: 1,
            feasibility_reason: None,
        };
        let j = contact_row_json(&row);
        assert!(json_value_valid(&j), "row JSON must parse: {j}");
        assert!(j.contains("\"score\": \"NaN\""), "score token: {j}");
        assert!(j.contains("\"balance\": \"Infinity\""), "balance token: {j}");
        assert!(
            j.contains("\"crossing_density\": \"-Infinity\""),
            "density token: {j}"
        );
        assert!(j.contains("\"feasibility_reason\": null"), "absence stays null: {j}");
        // A refused row (score None + reason) still sinks to null.
        let refused = ContactRow {
            score: None,
            feasibility_reason: Some("no fill faces".to_string()),
            ..row.clone()
        };
        let rj = contact_row_json(&refused);
        assert!(json_value_valid(&rj), "refused row JSON must parse: {rj}");
        assert!(rj.contains("\"score\": null"), "refused score stays null: {rj}");
        assert!(
            rj.contains("\"feasibility_reason\": \"no fill faces\""),
            "refusal reason present: {rj}"
        );
    }

    /// `shoelace_area` delegates to the canonical
    /// `tess_core::geometry::signed_area` bit-for-bit (same accumulation
    /// order) over CCW, CW and concave rings.
    #[test]
    fn shoelace_area_is_the_canonical_signed_area() {
        /// The pre-R6 local body, inlined verbatim for the pin.
        fn legacy(pts: &[Vec2]) -> f64 {
            let n = pts.len();
            let mut acc = 0.0;
            for i in 0..n {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                acc += a.x * b.y - b.x * a.y;
            }
            acc * 0.5
        }
        let rings: Vec<Vec<Vec2>> = vec![
            vec![Vec2::ZERO, Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0)],
            vec![Vec2::new(0.0, 0.0), Vec2::new(0.0, 1.0), Vec2::new(1.0, 0.0)],
            vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(2.0, 0.0),
                Vec2::new(2.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, 2.0),
                Vec2::new(0.0, 2.0),
            ],
        ];
        for ring in rings {
            assert_eq!(
                shoelace_area(&ring).to_bits(),
                legacy(&ring).to_bits(),
                "shoelace_area != legacy body"
            );
            assert_eq!(
                shoelace_area(&ring).to_bits(),
                tess_core::geometry::signed_area(&ring).to_bits(),
                "shoelace_area != canonical signed_area"
            );
        }
    }
}